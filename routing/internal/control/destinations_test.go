package control

import (
	"bytes"
	"context"
	"crypto/ed25519"
	"errors"
	"net/http"
	"net/http/httptest"
	"net/netip"
	"testing"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/destinationfeed"
	"flagg.app/routing/internal/leases"
)

type destinationFixture struct {
	payload []byte
}

func (store *destinationFixture) PublishDestinations(_ context.Context, _ string, _ time.Time, data []byte) error {
	store.payload = bytes.Clone(data)
	return nil
}

func (store *destinationFixture) DestinationSnapshot(context.Context, string) ([]byte, error) {
	return store.payload, nil
}

func TestDestinationFeedPublishesOnlyBoundedSignedSnapshots(t *testing.T) {
	key, signer, err := ed25519.GenerateKey(nil)
	if err != nil {
		t.Fatal(err)
	}
	config := destinationfeed.Config{Node: "in-fixture", Rules: map[string]destinationfeed.Rule{
		"game-in": {AppID: 730, Protocol: "udp", MinPort: 27015, MaxPort: 27060,
			Prefixes: []netip.Prefix{netip.MustParsePrefix("155.133.224.0/24")}},
	}}
	now := time.Now().UTC()
	snapshot := destinationfeed.Snapshot{Node: config.Node, ObservedAt: now, Profiles: map[string]destinationfeed.Entry{
		"game-in": {Revision: "123", ObservedAt: now, FreshUntil: now.Add(time.Hour),
			Targets: []dataplane.Target{{Address: netip.MustParseAddr("155.133.224.42"), Protocol: "udp", Port: 27015}}},
	}}
	store := &destinationFixture{}
	api := API{feed: &destinationEndpoint{key: key, config: config, store: store}}
	send := func(body []byte, expected int) {
		t.Helper()
		req := httptest.NewRequest(http.MethodPost, "/internal/v1/nodes/in-fixture/lease-commands", bytes.NewReader(body))
		req.SetPathValue("id", config.Node)
		req.Header.Set("Content-Type", "application/vnd.flagg.destinations")
		reply := httptest.NewRecorder()
		api.publishDestinations(reply, req)
		if reply.Code != expected {
			t.Fatalf("HTTP %d, expected %d: %s", reply.Code, expected, reply.Body)
		}
	}
	sign := func() []byte {
		t.Helper()
		token, err := destinationfeed.Sign(snapshot, signer)
		if err != nil {
			t.Fatal(err)
		}
		return token
	}
	send([]byte("unsigned"), http.StatusForbidden)
	send(sign(), http.StatusNoContent)
	binding := leases.Binding{Node: config.Node, Profile: "game-in"}
	if err := api.feed.pin(t.Context(), &binding, false, now); err != nil || binding.PinnedDestinations == "" {
		t.Fatalf("fresh pin: %v %v", binding, err)
	}
	if err := api.feed.pin(t.Context(), &binding, false, now.Add(2*time.Hour)); !errors.Is(err, leases.ErrDestinationFeed) {
		t.Fatalf("expired feed admitted a new session: %v", err)
	}
	other := leases.Binding{Node: "in-replacement", Profile: "game-in"}
	if err := api.feed.pin(t.Context(), &other, false, now); err != nil || other.PinnedDestinations != "" {
		t.Fatalf("relay received shared destinations without a signed opt-in: %v", err)
	}
	if err := api.feed.pin(t.Context(), &other, true, now); err != nil || other.PinnedDestinations != binding.PinnedDestinations {
		t.Fatalf("replacement did not get the same authorized snapshot: %v", err)
	}
	other.Profile = "unknown"
	if err := api.feed.pin(t.Context(), &other, true, now); !errors.Is(err, leases.ErrDestinationFeed) {
		t.Fatalf("an unconfigured shared profile was admitted: %v", err)
	}
	snapshot.Profiles["game-in"].Targets[0].Address = netip.MustParseAddr("1.1.1.1")
	send(sign(), http.StatusForbidden)
}
