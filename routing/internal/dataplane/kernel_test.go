//go:build linux

package dataplane

import (
	"bytes"
	"context"
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/netip"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

const gameAddress = "11.28.0.10"
const otherAddress = "11.28.0.11"
const relayEgress = "192.168.90.1"

type lab struct {
	t          *testing.T
	node       string
	client     string
	relay      string
	game       string
	policyFile string
	state      string
	binary     string
}

func (l lab) run(input, name string, args ...string) string {
	l.t.Helper()
	output, err := l.command(input, name, args...)
	if err != nil {
		l.t.Fatalf("%s %v: %v\n%s", name, args, err, output)
	}
	return strings.TrimSpace(output)
}

func (l lab) command(input, name string, args ...string) (string, error) {
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, name, args...)
	cmd.Stdin = strings.NewReader(input)
	output, err := cmd.CombinedOutput()
	return string(output), err
}

func (l lab) in(namespace string, args ...string) string {
	l.t.Helper()
	return l.run("", "ip", append([]string{"netns", "exec", namespace}, args...)...)
}

func (l lab) helper(namespace string, args ...string) *exec.Cmd {
	l.t.Helper()
	executable, err := os.Executable()
	if err != nil {
		l.t.Fatal(err)
	}
	prefix := []string{"netns", "exec", namespace, executable, "-test.run=^TestKernelHelper$", "--"}
	return exec.Command("ip", append(prefix, args...)...)
}

func (l lab) relayCommand(input string, args ...string) (string, error) {
	prefix := []string{"netns", "exec", l.relay, l.binary, "-policy", l.policyFile, "-state", l.state}
	return l.command(input, "ip", append(prefix, args...)...)
}

func (l lab) relayOK(input string, args ...string) {
	l.t.Helper()
	if output, err := l.relayCommand(input, args...); err != nil {
		l.t.Fatalf("%s %v: %v\n%s", l.node, args, err, output)
	}
}

func (l lab) expectDenied(input, message string, args ...string) {
	l.t.Helper()
	output, err := l.relayCommand(input, args...)
	if err == nil || !strings.Contains(output, message) {
		l.t.Fatalf("%s %v: expected rejection %q, got %v %s", l.node, args, message, err, output)
	}
}

func (l lab) wirePair(region string) Config {
	l.t.Helper()
	for _, ns := range []string{l.client, l.relay, l.game} {
		l.run("", "ip", "netns", "add", ns)
		l.t.Cleanup(func() { l.run("", "ip", "netns", "delete", ns) })
		l.in(ns, "ip", "link", "set", "lo", "up")
	}
	l.in(l.relay, "ip", "link", "add", "client0", "type", "veth", "peer", "name", "access0", "netns", l.client)
	l.in(l.relay, "ip", "link", "add", "egress0", "type", "veth", "peer", "name", "wan0", "netns", l.game)
	for _, link := range [][3]string{
		{l.relay, "client0", "172.20.1.1/24"}, {l.client, "access0", "172.20.1.2/24"},
		{l.relay, "egress0", relayEgress + "/24"}, {l.game, "wan0", "192.168.90.2/24"},
	} {
		l.in(link[0], "ip", "addr", "add", link[2], "dev", link[1])
		l.in(link[0], "ip", "link", "set", link[1], "up")
	}
	// These addresses exist only inside the isolated fixture network.
	l.in(l.game, "ip", "addr", "add", gameAddress+"/32", "dev", "lo")
	l.in(l.game, "ip", "addr", "add", otherAddress+"/32", "dev", "lo")
	l.in(l.relay, "ip", "route", "add", gameAddress+"/31", "via", "192.168.90.2")

	directory := filepath.Dir(l.policyFile)
	keyPaths := [2]string{filepath.Join(directory, "relay.key"), filepath.Join(directory, "client.key")}
	var keys [2]string
	for i, path := range keyPaths {
		key := l.run("", "wg", "genkey")
		if err := os.WriteFile(path, []byte(key+"\n"), 0600); err != nil {
			l.t.Fatal(err)
		}
		keys[i] = l.run(key+"\n", "wg", "pubkey")
	}

	relayAddr := "10." + region + ".50.1"
	clientAddr := "10." + region + ".50.2"
	for _, ns := range []string{l.client, l.relay} {
		l.in(ns, "ip", "link", "add", "wgflag0", "type", "wireguard")
	}
	l.in(l.relay, "ip", "addr", "add", relayAddr+"/24", "dev", "wgflag0")
	l.in(l.client, "ip", "addr", "add", clientAddr+"/24", "dev", "wgflag0")
	l.in(l.relay, "wg", "set", "wgflag0", "listen-port", "51820", "private-key", keyPaths[0],
		"peer", keys[1], "allowed-ips", clientAddr+"/32")
	l.in(l.client, "wg", "set", "wgflag0", "private-key", keyPaths[1],
		"peer", keys[0], "allowed-ips", gameAddress+"/31,"+relayAddr+"/32", "endpoint", "172.20.1.1:51820")
	l.in(l.relay, "ip", "link", "set", "wgflag0", "up")
	l.in(l.client, "ip", "link", "set", "wgflag0", "up")
	l.in(l.client, "ip", "route", "add", gameAddress+"/31", "dev", "wgflag0")
	return Config{
		Node: l.node, WireGuard: "wgflag0", Egress: "egress0", PolicyRevision: "test-v1",
		Pool: netip.MustParsePrefix("10." + region + ".50.0/24"),
		Profiles: map[string][]Target{
			"fixture-game": {
				{Address: netip.MustParseAddr(gameAddress), Protocol: "udp", Port: 27014, PortEnd: 27015},
				{Address: netip.MustParseAddr(gameAddress), Protocol: "tcp", Port: 27015},
			},
		},
		Peers: []Peer{{keys[1], netip.MustParseAddr(clientAddr), "fixture-game"}},
	}
}

func (l lab) startEcho(namespace, address string) {
	l.t.Helper()
	cmd := l.helper(namespace, "echo", address)
	out, err := cmd.StdoutPipe()
	if err != nil {
		l.t.Fatal(err)
	}
	cmd.Stderr = os.Stderr
	if err := cmd.Start(); err != nil {
		l.t.Fatal(err)
	}
	l.t.Cleanup(func() {
		_ = cmd.Process.Kill()
		_ = cmd.Wait()
	})
	var marker [1]byte
	if _, err := io.ReadFull(out, marker[:]); err != nil || marker[0] != '+' {
		l.t.Fatalf("echo fixture failed to start at %s: %v", address, err)
	}
}

func (l lab) probe(protocol, address string, wantOK bool) {
	l.t.Helper()
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	cmd := l.helper(l.client, "probe", protocol, address)
	executable := exec.CommandContext(ctx, cmd.Path, cmd.Args[1:]...)
	output, err := executable.CombinedOutput()
	want := "blocked"
	if wantOK {
		want = "forwarded from " + relayEgress
	}
	if err != nil || !strings.Contains(string(output), want) {
		l.t.Fatalf("%s %s expected %s: %v %s", protocol, address, want, err, output)
	}
}

func TestKernelForwarding(t *testing.T) {
	binary := os.Getenv("FLAGG_KERNEL_TEST_BINARY")
	if binary == "" {
		t.Skip("run tests/kernel.sh to exercise real kernel forwarding")
	}
	for i, node := range []string{"in-01", "sg-01"} {
		t.Run(node, func(t *testing.T) {
			t.Parallel()
			directory := t.TempDir()
			l := lab{t, node, node + "-client", node + "-relay", node + "-game",
				filepath.Join(directory, "policy.json"), filepath.Join(directory, "state"), binary}
			if err := os.Mkdir(l.state, 0700); err != nil {
				t.Fatal(err)
			}

			config := l.wirePair(fmt.Sprint(22 + i))
			public, signer, err := ed25519.GenerateKey(nil)
			if err != nil {
				t.Fatal(err)
			}
			config.AuthorityKey = base64.StdEncoding.EncodeToString(public)
			body, err := json.Marshal(config)
			if err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(l.policyFile, body, 0600); err != nil {
				t.Fatal(err)
			}
			config, err = LoadConfig(l.policyFile)
			if err != nil {
				t.Fatal(err)
			}
			l.relayOK("", "init")
			l.in(l.relay, "sysctl", "-w", "net.ipv4.ip_forward=1")
			for _, target := range []string{gameAddress + ":27015", gameAddress + ":27016", otherAddress + ":27015"} {
				l.startEcho(l.game, target)
			}
			tunnelHost := fmt.Sprintf("10.%d.50.1:27015", 22+i)
			l.startEcho(l.relay, tunnelHost)
			target := gameAddress + ":27015"
			l.probe("udp", target, false)

			now := time.Now().UTC()
			wrong := makePermit(config, now, 15*time.Second, 1)
			wrong.Node = "other-relay"
			l.expectDenied(signedPermit(t, signer, wrong), "does not match the node", "grant")
			initial := makePermit(config, time.Now().UTC(), 10*time.Second, 1)
			token := signedPermit(t, signer, initial)
			l.relayOK(token, "grant")
			l.expectDenied(token, "sequence is stale", "grant")
			l.probe("udp", target, true)
			l.probe("tcp", target, true)
			l.probe("udp", gameAddress+":27016", false)
			l.probe("udp", otherAddress+":27015", false)
			l.probe("udp", tunnelHost, false)
			t.Log("UDP and TCP reached the approved destination through WireGuard with relay-side NAT. Wrong port, wrong host and relay-local service were blocked.")

			// The probe reuses its UDP source port to exercise the same conntrack
			// flow. The grant process has already exited.
			time.Sleep(time.Until(initial.Expires))
			l.probe("udp", target, false)
			renewed := signedPermit(t, signer, makePermit(config, time.Now().UTC(), 20*time.Second, 2))
			l.relayOK(renewed, "grant")
			l.probe("udp", target, true)
			queued := signedPermit(t, signer, makePermit(config, time.Now().UTC(), 30*time.Second, 3))
			revoke := makePermit(config, time.Now().UTC(), 20*time.Second, 4)
			revoke.Action = "revoke"
			revokeToken := signedPermit(t, signer, revoke)
			l.expectDenied(revokeToken, "different action", "grant")
			l.relayOK(revokeToken, "revoke-signed")
			l.probe("udp", target, false)
			l.expectDenied(queued, "sequence is stale", "grant")
			l.relayOK("", "init")
			l.expectDenied(renewed, "sequence is stale", "grant")
			l.probe("udp", target, false)

			managed := makePermit(config, time.Now().UTC(), 20*time.Second, 5)
			managed.Action, managed.SessionID = "grant", "session-fixture"
			managedToken := signedPermit(t, signer, managed)
			applyManaged := func() (string, error) {
				cmd := l.helper(l.relay, "managed", l.policyFile, l.state)
				cmd.Stdin = strings.NewReader(managedToken)
				output, err := cmd.CombinedOutput()
				return string(output), err
			}
			for range 2 {
				if output, err := applyManaged(); err != nil {
					t.Fatalf("managed grant or receipt retry failed: %v %s", err, output)
				}
			}
			l.probe("udp", target, true)
			l.relayOK("", "init")
			if output, err := applyManaged(); err == nil || !strings.Contains(output, "no longer in the kernel") {
				t.Fatalf("managed retry reopened an old permit: %v %s", err, output)
			}
			l.probe("udp", target, false)
			t.Log("Kernel expiry, revocation fencing, receipt retry and fail-closed reinitialization passed.")
		})
	}
}

func TestKernelHelper(t *testing.T) {
	var args []string
	for i, arg := range os.Args {
		if arg == "--" {
			args = os.Args[i+1:]
			break
		}
	}
	if len(args) == 0 {
		return
	}
	switch args[0] {
	case "echo":
		if err := serveEcho(args[1]); err != nil {
			t.Fatal(err)
		}
	case "probe":
		if err := probeEcho(args[1], args[2]); err != nil {
			t.Fatal(err)
		}
	case "managed":
		config, err := LoadConfig(args[1])
		if err != nil {
			t.Fatal(err)
		}
		payload, err := io.ReadAll(io.LimitReader(os.Stdin, 4097))
		if err != nil {
			t.Fatal(err)
		}
		if _, err := ApplyManaged(config, args[2], string(payload), len(args) > 3 && args[3] == "revoke"); err != nil {
			t.Fatal(err)
		}
	default:
		t.Fatal("unknown lab process")
	}
}

func TestManagedSessionSwitch(t *testing.T) {
	binary := os.Getenv("FLAGG_KERNEL_TEST_BINARY")
	if binary == "" {
		t.Skip("run tests/kernel.sh to exercise real kernel forwarding")
	}
	dir := t.TempDir()
	l := lab{t, "in-managed", "managed-client", "managed-relay", "managed-game",
		filepath.Join(dir, "policy.json"), filepath.Join(dir, "state"), binary}
	if err := os.Mkdir(l.state, 0700); err != nil {
		t.Fatal(err)
	}
	config := l.wirePair("27")
	peer := config.Peers[0]
	l.in(l.relay, "wg", "set", config.WireGuard, "peer", peer.PublicKey, "remove")
	config.Peers = nil
	config.ManagedPeers = true
	config.Profiles["second-game"] = []Target{
		{Address: netip.MustParseAddr(otherAddress), Protocol: "udp", Port: 27015, PortEnd: 27016},
	}
	pub, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	config.AuthorityKey = base64.StdEncoding.EncodeToString(pub)
	raw, err := json.Marshal(config)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(l.policyFile, raw, 0600); err != nil {
		t.Fatal(err)
	}
	config, err = LoadConfig(l.policyFile)
	if err != nil {
		t.Fatal(err)
	}
	l.relayOK("", "init")
	l.in(l.relay, "sysctl", "-w", "net.ipv4.ip_forward=1")
	first, second := gameAddress+":27013", otherAddress+":27016"
	l.startEcho(l.game, first)
	l.startEcho(l.game, second)
	apply := func(action, profile, session string, sequence uint64) {
		t.Helper()
		now := time.Now().UTC()
		permit := Permit{Version: 1, SessionID: session, Action: action, Node: config.Node, PolicyRevision: config.PolicyRevision,
			PolicySHA256: config.Digest, PeerKey: peer.PublicKey, Address: peer.Address, Profile: profile, Sequence: sequence,
			NotBefore: now, Expires: now.Add(20 * time.Second)}
		if profile == "fixture-game" && action == "grant" {
			permit.Destinations = []Target{{Address: netip.MustParseAddr(gameAddress), Protocol: "udp", Port: 27013, PortEnd: 27014}}
		}
		cmd := l.helper(l.relay, "managed", l.policyFile, l.state, action)
		cmd.Stdin = strings.NewReader(signedPermit(t, signer, permit))
		if output, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("%s %s: %v %s", action, profile, err, output)
		}
	}
	apply("grant", "fixture-game", "session-one", 1)
	l.probe("udp", first, true)
	l.probe("udp", second, false)
	apply("revoke", "fixture-game", "session-one", 2)
	l.probe("udp", first, false)
	apply("grant", "second-game", "session-two", 3)
	l.probe("udp", second, true)
	l.probe("udp", first, false)
}

func serveEcho(address string) error {
	udp, err := net.ListenPacket("udp4", address)
	if err != nil {
		return err
	}
	defer udp.Close()
	tcp, err := net.Listen("tcp4", address)
	if err != nil {
		return err
	}
	defer tcp.Close()
	go func() {
		for {
			conn, err := tcp.Accept()
			if err != nil {
				return
			}
			_ = conn.SetDeadline(time.Now().Add(time.Second))
			raw := make([]byte, 3)
			if _, err := io.ReadFull(conn, raw); err == nil {
				fmt.Fprintf(conn, "%s|%s", conn.RemoteAddr().(*net.TCPAddr).IP, raw)
			}
			_ = conn.Close()
		}
	}()
	fmt.Print("+")
	buffer := make([]byte, 512)
	for {
		n, remote, err := udp.ReadFrom(buffer)
		if err != nil {
			return err
		}
		reply := fmt.Sprintf("%s|%s", remote.(*net.UDPAddr).IP, buffer[:n])
		if _, err := udp.WriteTo([]byte(reply), remote); err != nil {
			return err
		}
	}
}

func probeEcho(protocol, address string) error {
	dialer := net.Dialer{Timeout: 350 * time.Millisecond}
	if protocol == "udp" {
		dialer.LocalAddr = &net.UDPAddr{Port: 30001}
	}
	conn, err := dialer.Dial(protocol+"4", address)
	if err == nil {
		defer conn.Close()
		_ = conn.SetDeadline(time.Now().Add(350 * time.Millisecond))
		if _, err = conn.Write([]byte("qx3")); err == nil {
			expected := []byte(relayEgress + "|qx3")
			buffer := make([]byte, 128)
			var n int
			n, err = conn.Read(buffer)
			if protocol == "tcp" && err == nil && n < len(expected) {
				var read int
				read, err = io.ReadFull(conn, buffer[n:len(expected)])
				n += read
			}
			if err == nil {
				if !bytes.Equal(buffer[:n], expected) {
					return fmt.Errorf("unexpected echo %q", buffer[:n])
				}
				fmt.Println("forwarded from " + relayEgress)
				return nil
			}
		}
	}
	if timeout, ok := err.(net.Error); ok && timeout.Timeout() {
		fmt.Println("blocked")
		return nil
	}
	return err
}
