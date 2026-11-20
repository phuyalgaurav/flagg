//go:build linux

package dataplane

import (
	"bytes"
	"context"
	"crypto/sha256"
	"errors"
	"fmt"
	"io"
	"maps"
	"net/netip"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"time"
)

const table = "flagg_relay"

// HostEgress adds a second destination fence outside the WireGuard namespace.
// The host sees the egress interface's source after the namespace masquerade.
func HostEgress(config Config, uplink, outbound, source string) error {
	addr, err := netip.ParseAddr(source)
	if err != nil || !addr.Is4() || !contains(addr, privatePrefixes) ||
		!interfaceName.MatchString(uplink) || !interfaceName.MatchString(outbound) || uplink == outbound {
		return errors.New("expected distinct host interfaces and a private egress source")
	}
	var rules strings.Builder
	rules.WriteString("destroy table inet flagg_game_egress\ntable inet flagg_game_egress {\n")
	targets := make(map[Target]bool)
	for profile := range maps.Values(config.Profiles) {
		for _, target := range profile {
			targets[target] = true
		}
	}
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&rules, "set game_%s { type ipv4_addr . inet_service; flags interval;\n", protocol)
		var elements []string
		for target := range targets {
			if target.Protocol == protocol {
				elements = append(elements, fmt.Sprintf("%s . %s", target.Address, target.ports()))
			}
		}
		slices.Sort(elements)
		if len(elements) != 0 {
			fmt.Fprintf(&rules, "elements = { %s }\n", strings.Join(elements, ", "))
		}
		rules.WriteString("}\n")
	}
	fmt.Fprintf(&rules, `chain input {
		type filter hook input priority -20; policy accept;
		iifname %q counter drop
	}
	chain forward {
		type filter hook forward priority -20; policy accept;
		iifname %q ct status dnat counter drop
	`, uplink, uplink)
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&rules, "iifname %q oifname %q ip saddr %s ip daddr . %s dport @game_%s counter accept\n",
			uplink, outbound, addr, protocol, protocol)
		fmt.Fprintf(&rules, "iifname %q oifname %q ip daddr %s meta l4proto %s ct state established ct direction reply ct original ip daddr . ct original proto-dst @game_%s counter accept\n",
			outbound, uplink, addr, protocol, protocol)
	}
	fmt.Fprintf(&rules, `iifname %q counter drop
		oifname %q counter drop
	}
	chain nat {
		type nat hook postrouting priority srcnat; policy accept;
	`, uplink, uplink)
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&rules, "iifname %q oifname %q ip saddr %s ip daddr . %s dport @game_%s masquerade\n",
			uplink, outbound, addr, protocol, protocol)
	}
	rules.WriteString("}\n}\n")
	return nft(rules.String(), 5*time.Second)
}

func PolicyReady(config Config) error {
	return nft(fmt.Sprintf("list set inet %s %s\n", table, activeSet(config)), time.Second)
}

func activeSet(config Config) string {
	return "active_" + config.Digest[:24]
}

// The forwarding rules touch only the dedicated tunnel. Return traffic has
// to match both the original tuple and a live permit even on an established flow.
func baseline(config Config) string {
	var out strings.Builder
	active := activeSet(config)
	maxPeers := len(config.Peers)
	tupleOptions := " flags interval;"
	if config.ManagedPeers {
		maxPeers = (1 << (32 - config.Pool.Bits())) - 3
		tupleOptions = " flags interval,timeout;"
	}
	fmt.Fprintf(&out, "destroy table inet %s\ntable inet %s {\n", table, table)
	fmt.Fprintf(&out, "set %s { type ipv4_addr; flags timeout; size %d; }\n", active, maxPeers)
	for _, protocol := range []string{"udp", "tcp"} {
		fmt.Fprintf(&out, "set allowed_%s { type ipv4_addr . ipv4_addr . inet_service;%s\n", protocol, tupleOptions)
		var tuples []string
		for _, peer := range config.Peers {
			for _, target := range config.Profiles[peer.Profile] {
				if target.Protocol == protocol {
					tuples = append(tuples, fmt.Sprintf("%s . %s . %s", peer.Address, target.Address, target.ports()))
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
	if config.ManagedPeers && len(bytes.TrimSpace(output)) == 0 {
		return nil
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
	if config.ManagedPeers {
		return errors.New("managed peer policies accept grants through lease delivery")
	}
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
		return installPermit(config, permit)
	})
}

func installPermit(config Config, permit Permit) error {
	timeout := time.Until(permit.Expires).Milliseconds() - DeadlineGuard.Milliseconds()
	if timeout <= 0 {
		return errors.New("permit expired before installation")
	}
	active := activeSet(config)
	var script strings.Builder
	if config.ManagedPeers {
		writeTupleRemoval(&script, config, permit.Address)
		for _, target := range config.Profiles[permit.Profile] {
			fmt.Fprintf(&script, "add element inet %s allowed_%s { %s . %s . %s timeout %dms }\n",
				table, target.Protocol, permit.Address, target.Address, target.ports(), timeout)
		}
	}
	fmt.Fprintf(&script, "destroy element inet %s %s { %s }\nadd element inet %s %s { %s timeout %dms }\n",
		table, active, permit.Address, table, active, permit.Address, timeout)
	return nft(script.String(), time.Second)
}

func writeTupleRemoval(script *strings.Builder, config Config, address netip.Addr) {
	seen := make(map[Target]bool)
	for targets := range maps.Values(config.Profiles) {
		for _, target := range targets {
			if !seen[target] {
				seen[target] = true
				fmt.Fprintf(script, "destroy element inet %s allowed_%s { %s . %s . %s }\n",
					table, target.Protocol, address, target.Address, target.ports())
			}
		}
	}
}

func wireGuardPeer(config Config, permit Permit, remove bool) error {
	ctx, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	args := []string{"set", config.WireGuard, "peer", permit.PeerKey}
	if remove {
		args = append(args, "remove")
	} else {
		args = append(args, "allowed-ips", netip.PrefixFrom(permit.Address, 32).String())
	}
	if err := exec.CommandContext(ctx, "wg", args...).Run(); err != nil {
		return fmt.Errorf("update managed WireGuard peer: %w", err)
	}
	return nil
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

// ApplyManaged verifies a command and creates a receipt only after kernel
// application. Redelivery can recover a lost receipt without rearming a grant.
func ApplyManaged(config Config, statePath, token string, revoke bool) (Permit, error) {
	var applied Permit
	err := withLock(statePath, func() error {
		permit, err := verifyCommand(config, token, time.Now(), revoke)
		if err != nil {
			return err
		}
		if permit.SessionID == "" {
			return errors.New("managed command requires a session identity")
		}
		if !revoke && !config.ManagedPeers {
			if err := verifyWireGuard(config); err != nil {
				return err
			}
		}
		highest, err := lastSequence(statePath, permit)
		if err != nil || permit.Sequence < highest {
			return errors.New("permit sequence is stale or state is unreadable")
		}
		receiptPath := filepath.Join(statePath, permit.Address.String()+".receipt")
		digest := fmt.Sprintf("%x", sha256.Sum256([]byte(strings.TrimSpace(token))))
		if permit.Sequence == highest {
			confirmed, err := os.ReadFile(receiptPath)
			if err != nil || string(confirmed) != digest {
				return errors.New("permit application needs a fresh signed sequence")
			}
			if revoke {
				if err := revokeManaged(config, permit); err != nil {
					return err
				}
			} else {
				probe := fmt.Sprintf("get element inet %s %s { %s }\n", table, activeSet(config), permit.Address)
				if err := nft(probe, time.Second); err != nil {
					return errors.New("confirmed grant is no longer in the kernel")
				}
			}
			applied = permit
			return nil
		}
		if err := advanceSequence(statePath, permit); err != nil {
			return err
		}
		if revoke {
			err = revokeManaged(config, permit)
		} else {
			if config.ManagedPeers {
				if err := wireGuardPeer(config, permit, false); err != nil {
					return err
				}
			}
			err = installPermit(config, permit)
		}
		if err != nil {
			return err
		}
		if err := saveState(receiptPath, digest); err != nil {
			return err
		}
		applied = permit
		return nil
	})
	return applied, err
}

func revokeManaged(config Config, permit Permit) error {
	if err := removePermit(config, permit.Address); err != nil {
		return err
	}
	if config.ManagedPeers {
		return wireGuardPeer(config, permit, true)
	}
	return nil
}

func removePermit(config Config, address netip.Addr) error {
	var script strings.Builder
	if config.ManagedPeers {
		writeTupleRemoval(&script, config, address)
	}
	fmt.Fprintf(&script, "destroy element inet %s %s { %s }\n", table, activeSet(config), address)
	return nft(script.String(), time.Second)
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
