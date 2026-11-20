//go:build linux

package dataplane

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net/netip"
	"os/exec"
	"slices"
	"strings"
	"time"
)

const table = "flagg_relay"

func activeSet(config Config) string {
	return "active_" + config.Digest[:24]
}

// The forwarding rules touch only the dedicated tunnel. Return traffic has
// to match both the original tuple and a live permit even on an established flow.
func baseline(config Config) string {
	var out strings.Builder
	active := activeSet(config)
	fmt.Fprintf(&out, "destroy table inet %s\ntable inet %s {\n", table, table)
	fmt.Fprintf(&out, "set %s { type ipv4_addr; flags timeout; size %d; }\n", active, len(config.Peers))
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&out, "set allowed_%s { type ipv4_addr . ipv4_addr . inet_service;\n", protocol)
		var tuples []string
		for _, peer := range config.Peers {
			for _, target := range config.Profiles[peer.Profile] {
				if target.Protocol == protocol {
					tuples = append(tuples, fmt.Sprintf("%s . %s . %d", peer.Address, target.Address, target.Port))
				}
			}
		}
		slices.Sort(tuples)
		if len(tuples) != 0 {
			fmt.Fprintf(&out, "elements = { %s }\n", strings.Join(tuples, ", "))
		}
		out.WriteString("}\n")
	}
	fmt.Fprintf(&out, `chain protect_host {
		type filter hook input priority -10; policy accept;
		iifname %q counter drop
	}
	chain forward {
		type filter hook forward priority -10; policy accept;
		iifname %q ct status dnat counter drop
	`, config.WireGuard, config.WireGuard)
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&out, "iifname %q oifname %q ct direction original ip saddr @%s ip saddr . ip daddr . %s dport @allowed_%s counter accept\n",
			config.WireGuard, config.Egress, active, protocol, protocol)
		fmt.Fprintf(&out, "iifname %q oifname %q meta l4proto %s ct state established ct direction reply ip daddr @%s ct original ip saddr . ct original ip daddr . ct original proto-dst @allowed_%s counter accept\n",
			config.Egress, config.WireGuard, protocol, active, protocol)
	}
	fmt.Fprintf(&out, `iifname %q counter drop
		oifname %q counter drop
	}
	chain source_nat {
		type nat hook postrouting priority srcnat; policy accept;
		iifname %q oifname %q ip saddr @%s masquerade
	}
}
`, config.WireGuard, config.WireGuard, config.WireGuard, config.Egress, active)
	return out.String()
}

func nft(script string, timeout time.Duration) error {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	cmd := exec.CommandContext(ctx, "nft", "-f", "-")
	cmd.Stdin = strings.NewReader(script)
	output, err := cmd.CombinedOutput()
	if err != nil {
		return fmt.Errorf("apply relay firewall: %w: %s", err, strings.TrimSpace(string(output)))
	}
	return nil
}

func Init(config Config, statePath string) error {
	return withLock(statePath, func() error {
		if err := verifyWireGuard(config); err != nil {
			return err
		}
		return nft(baseline(config), 5*time.Second)
	})
}

func verifyWireGuard(config Config) error {
	ctx, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	output, err := exec.CommandContext(ctx, "wg", "show", config.WireGuard, "allowed-ips").Output()
	if err != nil {
		return fmt.Errorf("read WireGuard allowed addresses: %w", err)
	}
	lines := strings.Split(strings.TrimSpace(string(output)), "\n")
	if len(lines) != len(config.Peers) {
		return errors.New("WireGuard peer count does not match relay policy")
	}
	expected := make(map[string]string, len(config.Peers))
	for _, peer := range config.Peers {
		expected[peer.PublicKey] = netip.PrefixFrom(peer.Address, 32).String()
	}
	for _, line := range lines {
		fields := strings.Fields(line)
		if len(fields) != 2 || expected[fields[0]] != fields[1] {
			return errors.New("WireGuard requires the exact /32 policy address for every peer")
		}
		delete(expected, fields[0])
	}
	return nil
}

func Grant(config Config, statePath string, reader io.Reader) error {
	data, err := io.ReadAll(io.LimitReader(reader, 4097))
	if err != nil || len(data) > 4096 {
		return errors.New("could not read permit within its size limit")
	}
	return withLock(statePath, func() error {
		permit, err := VerifyPermit(config, string(data), time.Now())
		if err != nil {
			return err
		}
		if err := verifyWireGuard(config); err != nil {
			return err
		}
		if err := advanceSequence(statePath, permit); err != nil {
			return err
		}
		timeout := time.Until(permit.Expires).Milliseconds() - DeadlineGuard.Milliseconds()
		if timeout <= 0 {
			return errors.New("permit expired before installation")
		}
		active := activeSet(config)
		script := fmt.Sprintf("destroy element inet %s %s { %s }\nadd element inet %s %s { %s timeout %dms }\n",
			table, active, permit.Address, table, active, permit.Address, timeout)
		return nft(script, time.Second)
	})
}

// ApplySignedRevoke fences issued grants for the addressed peer before removing
// kernel state. A permit signed earlier cannot reopen forwarding.
func ApplySignedRevoke(config Config, statePath string, reader io.Reader) error {
	data, err := io.ReadAll(io.LimitReader(reader, 4097))
	if err != nil || len(data) > 4096 {
		return errors.New("could not read revocation within its size limit")
	}
	return withLock(statePath, func() error {
		permit, err := verifyCommand(config, string(data), time.Now(), true)
		if err != nil {
			return err
		}
		if err := advanceSequence(statePath, permit); err != nil {
			return err
		}
		return removePermit(config, permit.Address)
	})
}

func removePermit(config Config, address netip.Addr) error {
	script := fmt.Sprintf("destroy element inet %s %s { %s }\n", table, activeSet(config), address)
	return nft(script, time.Second)
}

func Revoke(config Config, statePath, rawAddress string) error {
	address, err := netip.ParseAddr(rawAddress)
	if err != nil {
		return errors.New("expected a configured peer address")
	}
	for _, peer := range config.Peers {
		if address == peer.Address {
			return withLock(statePath, func() error {
				return removePermit(config, address)
			})
		}
	}
	return errors.New("expected a configured peer address")
}
