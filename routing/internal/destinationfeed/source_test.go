package destinationfeed

import (
	"bytes"
	"context"
	"crypto/ed25519"
	"encoding/base64"
	"net/http"
	"net/http/httptest"
	"net/netip"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestPublisherRotationAndDNSFreshness(t *testing.T) {
	var rotate bool
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/dns" {
			_, _ = w.Write([]byte(`{"Status":0,"Answer":[
			  {"name":"game.example.org.","type":5,"TTL":35,"data":"match.example.org."},
			  {"name":"match.example.org.","type":1,"TTL":90,"data":"155.133.224.31"},
			  {"name":"unrelated.example.org.","type":1,"TTL":100,"data":"1.1.1.1"}]}`))
			return
		}
		body := `{"success":true,"revision":1,"pops":{"bom2":{"relays":[{"ipv4":"155.133.224.20","port_range":[27015,27040]}]}}}`
		if rotate {
			body = `{"success":true,"revision":2,"pops":{"bom2":{"relays":[{"ipv4":"155.133.224.21","port_range":[27015,27040]}]}}}`
		}
		_, _ = w.Write([]byte(body))
	}))
	defer server.Close()
	newCollector := func() *Collector {
		collector := NewCollector(server.Client())
		collector.valveURL, collector.dnsURL = server.URL+"/steam", server.URL+"/dns"
		return collector
	}
	rule := Rule{AppID: 730, POPs: []string{"bom2"}, Protocol: "udp", MinPort: 27015, MaxPort: 27060,
		Prefixes: []netip.Prefix{netip.MustParsePrefix("155.133.224.0/24")}}
	now := time.Now().UTC()
	first, err := newCollector().Fetch(context.Background(), rule, now)
	if err != nil || first.Revision != "1" {
		t.Fatalf("first source: %v, %v", first, err)
	}
	rotate = true
	second, err := newCollector().Fetch(context.Background(), rule, now)
	if err != nil || second.Revision != "2" || first.Targets[0].Address == second.Targets[0].Address {
		t.Fatalf("rotation: %v, %v", second, err)
	}
	dns := rule
	dns.AppID, dns.POPs, dns.Hostname, dns.MaxPort = 0, nil, "game.example.org", dns.MinPort
	entry, err := newCollector().Fetch(context.Background(), dns, now)
	if err != nil || len(entry.Targets) != 1 || entry.Targets[0].Address.String() != "155.133.224.31" ||
		entry.FreshUntil.Sub(now) != 35*time.Second {
		t.Fatalf("trusted DNS and alias TTL: %v, %v", entry, err)
	}
	dns.Prefixes = []netip.Prefix{netip.MustParsePrefix("155.133.225.0/24")}
	if _, err := newCollector().Fetch(context.Background(), dns, now); err == nil {
		t.Fatal("accepted a DNS answer outside the gameplay scope")
	}
	key, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	config := Config{Node: "in-fixture", Rules: map[string]Rule{"fixture-in": rule}}
	snapshot := Snapshot{Node: config.Node, ObservedAt: now, Profiles: map[string]Entry{"fixture-in": second}}
	signed, err := Sign(snapshot, signer)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := Verify(signed, key, config, now); err != nil {
		t.Fatal(err)
	}
	signed[4] ^= 1
	if _, err := Verify(signed, key, config, now); err == nil {
		t.Fatal("verified a tampered snapshot")
	}
}

func TestReadSignerWithProtectedSystemdCredential(t *testing.T) {
	directory := t.TempDir()
	if err := os.Chmod(directory, 0750); err != nil {
		t.Fatal(err)
	}
	keyPath := filepath.Join(directory, "publisher-seed")
	key := base64.StdEncoding.EncodeToString(bytes.Repeat([]byte{1}, ed25519.SeedSize))
	if err := os.WriteFile(keyPath, []byte(key), 0440); err != nil {
		t.Fatal(err)
	}
	if _, err := ReadSigner(keyPath); err == nil {
		t.Fatal("a group-readable standalone seed was accepted")
	}
	t.Setenv("CREDENTIALS_DIRECTORY", directory)
	if _, err := ReadSigner(keyPath); err != nil {
		t.Fatal(err)
	}
	if err := os.Chmod(directory, 0755); err != nil {
		t.Fatal(err)
	}
	if _, err := ReadSigner(keyPath); err == nil {
		t.Fatal("a seed in a public credential directory was accepted")
	}
}
