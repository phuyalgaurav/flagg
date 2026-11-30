package leases

import (
	"crypto/ed25519"
	"encoding/base64"
	"net/netip"
	"strings"
	"testing"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/games"
)

func TestClientGrantBindsTunnelAndCannotActAsRelayCommand(t *testing.T) {
	pub, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	authority := &Authority{key: signer}
	now := time.Now().UTC().Truncate(time.Second)
	peerKey := base64.StdEncoding.EncodeToString(pub)
	permit := dataplane.Permit{
		Version: 1, Action: "grant", SessionID: "2ff2cd46-e3f3-4f5f-9781-c6de33aa48b7",
		Node: "in-fixture", PolicyRevision: "release", PolicySHA256: strings.Repeat("a", 64),
		PeerKey: peerKey, Address: netip.MustParseAddr("10.78.0.2"), Profile: "approved-game",
		Sequence: 3, NotBefore: now, Expires: now.Add(15 * time.Second),
	}
	request := Request{GameID: "counter-strike-2", Platform: games.Windows, GameRegion: "in"}
	endpoint := netip.MustParseAddrPort("11.28.1.1:51821")
	targets := []dataplane.Target{{Address: netip.MustParseAddr("11.28.0.10"), Protocol: "udp", Port: 27015}}
	token, err := authority.SignClientGrant(request, permit, endpoint, peerKey, "steam-sdr", targets)
	if err != nil {
		t.Fatal(err)
	}
	got, err := VerifyClientGrant(token, pub, now)
	deadline := permit.Expires.Add(-dataplane.DeadlineGuard)
	if err != nil || got.SessionID != permit.SessionID || got.Endpoint != endpoint ||
		got.PeerKey != permit.PeerKey || got.PolicySHA256 != permit.PolicySHA256 ||
		!got.ValidUntil.Equal(deadline) || len(got.Destinations) != 1 || got.Destinations[0] != targets[0] {
		t.Fatalf("verified client grant does not match the authorized route: %v", err)
	}
	if _, err := VerifyClientGrant(token, pub, deadline); err == nil {
		t.Fatal("accepted expired client grant")
	}
	body, signature, _ := strings.Cut(token, ".")
	data, _ := base64.RawURLEncoding.DecodeString(body)
	altered := base64.RawURLEncoding.EncodeToString([]byte(strings.Replace(string(data), "11.28.1.1", "11.28.1.2", 1))) + "." + signature
	if _, err := VerifyClientGrant(altered, pub, now); err == nil {
		t.Fatal("accepted an unsigned endpoint change")
	}
	command, err := authority.Sign(permit)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := VerifyClientGrant(command, pub, now); err == nil {
		t.Fatal("accepted a relay command as a client grant")
	}
}
