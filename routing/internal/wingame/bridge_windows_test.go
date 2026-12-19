//go:build windows && amd64

package wingame

import (
	"bytes"
	"crypto/ecdh"
	"crypto/rand"
	"encoding/base64"
	"fmt"
	"net"
	"net/netip"
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/leases"
	"golang.org/x/sys/windows"
	"golang.zx2c4.com/wireguard/conn"
	"golang.zx2c4.com/wireguard/device"
	"golang.zx2c4.com/wireguard/tun/netstack"
)

// Use a local WireGuard peer with a private netstack. Only the tagged child
// sends game UDP, and the documentation address has no public destination.
func TestSignedDriverForwardsWindowsGameSocket(t *testing.T) {
	directory := os.Getenv("FLAGG_TEST_WINDIVERT_DIR")
	if directory == "" {
		t.Skip("set FLAGG_TEST_WINDIVERT_DIR to the pinned signed driver directory")
	}
	driver, err := OpenDriver(directory)
	if err != nil {
		t.Fatal(err)
	}
	defer driver.Close()

	user, err := windows.GetCurrentProcessToken().GetTokenUser()
	if err != nil {
		t.Fatal(err)
	}
	game := filepath.Join(t.TempDir(), "cs2.exe")
	image, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	binary, err := os.ReadFile(image)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(game, binary, 0700); err != nil {
		t.Fatal(err)
	}
	game, err = filepath.EvalSymlinks(game)
	if err != nil {
		t.Fatal(err)
	}

	destination := netip.MustParseAddrPort("203.0.113.74:27042")
	clientAddress := netip.MustParsePrefix("10.63.1.2/32")
	clientKey, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	relayKey, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	tun, network, err := netstack.CreateNetTUN([]netip.Addr{destination.Addr()}, nil, 1280)
	if err != nil {
		t.Fatal(err)
	}
	peer := device.NewDevice(tun, conn.NewDefaultBind(), device.NewLogger(device.LogLevelError, "fixture: "))
	defer peer.Close()
	if err := peer.IpcSet(fmt.Sprintf("private_key=%x\npublic_key=%x\nallowed_ip=%s\n",
		relayKey.Bytes(), clientKey.PublicKey().Bytes(), clientAddress)); err != nil {
		t.Fatal(err)
	}
	if err := peer.Up(); err != nil {
		t.Fatal(err)
	}
	config, err := peer.IpcGet()
	if err != nil {
		t.Fatal(err)
	}
	var port uint16
	for _, line := range bytes.Split([]byte(config), []byte("\n")) {
		if _, err := fmt.Sscanf(string(line), "listen_port=%d", &port); err == nil {
			break
		}
	}
	if port == 0 {
		t.Fatal("WireGuard did not bind a fixture port")
	}
	echo, err := network.ListenUDPAddrPort(destination)
	if err != nil {
		t.Fatal(err)
	}
	defer echo.Close()
	peerReceived := make(chan error, 1)
	go func() {
		var message [128]byte
		_ = echo.SetDeadline(time.Now().Add(12 * time.Second))
		n, from, err := echo.ReadFrom(message[:])
		if err == nil {
			_, err = echo.WriteTo(append([]byte("flagg-reply:"), message[:n]...), from)
		}
		peerReceived <- err
	}()

	grant := leases.ClientGrant{
		Platform: games.Windows, GameID: "counter-strike-2", TrafficScope: "steam-sdr",
		Address: clientAddress, Endpoint: netip.AddrPortFrom(netip.MustParseAddr("127.0.0.1"), port),
		RelayKey:     base64.StdEncoding.EncodeToString(relayKey.PublicKey().Bytes()),
		Destinations: []dataplane.Target{{Address: destination.Addr(), Protocol: "udp", Port: destination.Port()}},
		ValidUntil:   time.Now().Add(15 * time.Second),
	}
	bridge, err := Start(driver, clientKey, grant, game, user.User.Sid.String())
	if err != nil {
		t.Fatal(err)
	}
	defer bridge.Close()

	child := exec.Command(game, "-test.run=^TestWindowsGameSocketHelper$", "-test.v")
	child.Env = append(os.Environ(), "FLAGG_TEST_GAME_DESTINATION="+destination.String())
	output, err := child.CombinedOutput()
	if err != nil {
		sent, received := bridge.Counts()
		t.Fatalf("Windows game received no relayed response (sent=%d received=%d): %v\n%s",
			sent, received, err, output)
	}
	if err := <-peerReceived; err != nil {
		t.Fatal(err)
	}
	if sent, received := bridge.Counts(); sent == 0 || received == 0 || !bridge.Forwarding() {
		t.Fatalf("missing forwarding evidence: sent=%d received=%d", sent, received)
	}
	traffic := bridge.TrafficDetails()
	if traffic.SentBytes < uint64(len("fixture-packet")) ||
		traffic.ReceivedBytes != uint64(len("flagg-reply:fixture-packet")) ||
		traffic.LastReplyAgeMS == nil {
		t.Fatalf("missing game payload telemetry: %+v", traffic)
	}
	bridge.Close()
	if bridge.Live() || bridge.Forwarding() {
		t.Fatal("Disconnect left a live game bridge")
	}
}

func TestWindowsGameSocketHelper(t *testing.T) {
	target := os.Getenv("FLAGG_TEST_GAME_DESTINATION")
	if target == "" {
		t.Skip("fixture subprocess only")
	}
	socket, err := net.Dial("udp4", target)
	if err != nil {
		t.Fatal(err)
	}
	defer socket.Close()
	var reply [128]byte
	for deadline := time.Now().Add(10 * time.Second); time.Now().Before(deadline); {
		_ = socket.SetDeadline(time.Now().Add(time.Second))
		if _, err := socket.Write([]byte("fixture-packet")); err != nil {
			t.Fatal(err)
		}
		n, err := socket.Read(reply[:])
		if err == nil && string(reply[:n]) == "flagg-reply:fixture-packet" {
			return
		}
	}
	t.Fatal("no relay reply reached the real Windows UDP socket")
}
