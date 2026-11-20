package destinationfeed

import (
	"context"
	"encoding/json"
	"net/netip"
	"os"
	"path/filepath"
	"testing"
	"time"

	"flagg.app/routing/internal/dataplane"
)

func TestReviewedCaptureScopeRotationAndExpiry(t *testing.T) {
	const profile = "valorant-in"
	dir := t.TempDir()
	path := filepath.Join(dir, profile+".json")
	rule := Rule{ReviewedCapture: profile, Protocol: "udp", MinPort: 7000, MaxPort: 8000,
		Prefixes: []netip.Prefix{netip.MustParsePrefix("11.28.0.0/24")}}
	configPath := filepath.Join(dir, "config.json")
	raw, err := json.Marshal(Config{Node: "in-fixture", Rules: map[string]Rule{profile: rule}})
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(configPath, raw, 0644); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(configPath); err != nil {
		t.Fatalf("reviewed profile should support the publisher's documented UDP bounds: %v", err)
	}
	collector := NewCollector(nil)
	collector.reviews = dir
	now := time.Now().UTC()
	review := reviewedObservation{
		Profile: profile, Revision: "match-v1", CapturedAt: now.Add(-time.Hour),
		VerifiedAt: now.Add(-time.Minute), ValidUntil: now.Add(time.Hour),
		Evidence: "sandbox-match-proof", Targets: []dataplane.Target{{
			Address: netip.MustParseAddr("11.28.0.10"), Protocol: "udp", Port: 7400,
		}},
	}
	save := func() {
		t.Helper()
		raw, err := json.Marshal(review)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, raw, 0644); err != nil {
			t.Fatal(err)
		}
	}
	fetch := func() (Entry, error) { return collector.Fetch(context.Background(), rule, now) }
	save()
	first, err := fetch()
	if err != nil || len(first.Targets) != 1 || first.Targets[0].Address.String() != "11.28.0.10" {
		t.Fatalf("initial reviewed destination rejected: %v %v", first, err)
	}
	review.Revision = "match-v2"
	review.Targets[0].Address = netip.MustParseAddr("11.28.0.11")
	save()
	second, err := fetch()
	if err != nil || second.Revision != "match-v2" || second.Targets[0].Address.String() != "11.28.0.11" {
		t.Fatalf("rotated destination rejected: %v %v", second, err)
	}
	review.Targets[0].PortEnd = 7450
	save()
	if _, err := fetch(); err == nil {
		t.Fatal("reviewed capture granted an unobserved port range")
	}
	review.Targets[0].PortEnd = 0
	review.Targets[0].Address = netip.MustParseAddr("11.29.0.11")
	save()
	if _, err := fetch(); err == nil {
		t.Fatal("reviewed capture escaped the approved address scope")
	}
	review.Targets[0].Address = netip.MustParseAddr("11.28.0.11")
	review.ValidUntil = now
	save()
	if _, err := fetch(); err == nil {
		t.Fatal("expired review was refreshed")
	}
}
