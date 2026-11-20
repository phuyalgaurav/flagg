package dataplane

import (
	"crypto/ed25519"
	"encoding/base64"
	"encoding/json"
	"net/netip"
	"strings"
	"testing"
	"time"
)

func signedPermit(t *testing.T, key ed25519.PrivateKey, permit Permit) string {
	t.Helper()
	raw, err := json.Marshal(permit)
	if err != nil {
		t.Fatal(err)
	}
	encode := base64.RawURLEncoding.EncodeToString
	return encode(raw) + "." + encode(ed25519.Sign(key, raw))
}

func makePermit(config Config, now time.Time, duration time.Duration, sequence uint64) Permit {
	peer := config.Peers[0]
	return Permit{
		Version: 1, Node: config.Node, PolicyRevision: config.PolicyRevision, PolicySHA256: config.Digest,
		PeerKey: peer.PublicKey, Address: peer.Address, Profile: peer.Profile, Sequence: sequence,
		NotBefore: now, Expires: now.Add(duration),
	}
}

func TestPermitAuthority(t *testing.T) {
	public, key, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	config := Config{
		Node: "sg-01", PolicyRevision: "test-rev", Digest: strings.Repeat("b", 64),
		AuthorityKey: base64.StdEncoding.EncodeToString(public),
		Peers:        []Peer{{"test-peer", netip.MustParseAddr("10.30.0.2"), "test-game"}},
	}
	now := time.Now().UTC()
	valid := makePermit(config, now, 20*time.Second, 10)
	if _, err := VerifyPermit(config, signedPermit(t, key, valid), now); err != nil {
		t.Fatal(err)
	}
	tests := map[string]func(*Permit){
		"wrong relay":       func(p *Permit) { p.Node = "in-01" },
		"old policy":        func(p *Permit) { p.PolicySHA256 = strings.Repeat("a", 64) },
		"wrong profile":     func(p *Permit) { p.Profile = "another-game" },
		"wrong peer key":    func(p *Permit) { p.PeerKey = "another-peer" },
		"wrong address":     func(p *Permit) { p.Address = netip.MustParseAddr("10.30.0.3") },
		"too long":          func(p *Permit) { p.Expires = now.Add(time.Minute + time.Second) },
		"expired":           func(p *Permit) { p.Expires = now },
		"not started":       func(p *Permit) { p.NotBefore = now.Add(time.Second) },
		"zero sequence":     func(p *Permit) { p.Sequence = 0 },
		"unknown version":   func(p *Permit) { p.Version = 2 },
		"no deadline guard": func(p *Permit) { p.Expires = now.Add(time.Second) },
	}
	for name, change := range tests {
		t.Run(name, func(t *testing.T) {
			permit := valid
			change(&permit)
			if _, err := VerifyPermit(config, signedPermit(t, key, permit), now); err == nil {
				t.Fatal("accepted an invalid signed permit")
			}
		})
	}
	_, wrongKey, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := VerifyPermit(config, signedPermit(t, wrongKey, valid), now); err == nil {
		t.Fatal("accepted a permit from the wrong authority")
	}
}
