package control

import (
	"context"
	"crypto/ed25519"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"time"

	"flagg.app/routing/internal/destinationfeed"
	"flagg.app/routing/internal/leases"
)

type destinationStore interface {
	PublishDestinations(context.Context, string, time.Time, []byte) error
	DestinationSnapshot(context.Context, string) ([]byte, error)
}

type destinationEndpoint struct {
	config destinationfeed.Config
	key    ed25519.PublicKey
	store  destinationStore
}

func (a *API) ConfigureDestinationFeed(ctx context.Context, path, keyPath string, store destinationStore) error {
	if a.leases == nil {
		return errors.New("destination updates require the routing lease authority")
	}
	config, err := destinationfeed.Load(path)
	if err != nil {
		return err
	}
	key, err := destinationfeed.ReadKey(keyPath)
	if err != nil {
		return err
	}
	if a.inventory == nil {
		node, found, err := a.relayNode(ctx, config.Node)
		if err != nil {
			return err
		}
		if !found || node.TunnelEndpoint == "" {
			return errors.New("the legacy destination feed needs an enrolled managed relay")
		}
	}

	a.feed = &destinationEndpoint{config: config, key: key, store: store}
	return nil
}

// The collector uses a separate signing key and never receives the node lease
// credential. The gateway restricts this path to the registered relay host.
func (a *API) publishDestinations(w http.ResponseWriter, r *http.Request) {
	feed := a.feed
	if r.PathValue("id") != feed.config.Node || r.Header.Get("Content-Type") != "application/vnd.flagg.destinations" {
		gameError(w, http.StatusNotFound, "DESTINATION_FEED_UNKNOWN")
		return
	}
	raw, err := io.ReadAll(http.MaxBytesReader(w, r.Body, destinationfeed.MaxDocumentSize))
	if err != nil {
		gameError(w, http.StatusBadRequest, "INVALID_DESTINATION_SNAPSHOT")
		return
	}
	now := time.Now().UTC()
	snapshot, err := destinationfeed.Verify(raw, feed.key, feed.config, now)
	if err != nil || now.Sub(snapshot.ObservedAt) > 2*time.Minute {
		gameError(w, http.StatusForbidden, "DESTINATION_SIGNATURE_REQUIRED")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
	defer cancel()
	if err := feed.store.PublishDestinations(ctx, snapshot.Node, snapshot.ObservedAt, raw); err != nil {
		gameError(w, http.StatusServiceUnavailable, "REGISTRY_UNAVAILABLE")
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (endpoint *destinationEndpoint) pin(ctx context.Context, binding *leases.Binding, shared bool, now time.Time) error {
	if binding.Canary || (!shared && !endpoint.manages(binding.Node, binding.Profile)) {
		return nil
	}
	entry, err := endpoint.available(ctx, binding.Profile, now)
	if err != nil {
		return err
	}
	targets, err := json.Marshal(entry.Targets)
	if err != nil {
		return err
	}
	binding.PinnedDestinations = string(targets)
	binding.PinnedUntil = now.Add(destinationfeed.LeasePinTime).Truncate(time.Second)
	return nil
}

func (endpoint *destinationEndpoint) manages(node, profile string) bool {
	if endpoint == nil || node != endpoint.config.Node {
		return false
	}
	_, enabled := endpoint.config.Rules[profile]
	return enabled
}

func (endpoint *destinationEndpoint) available(ctx context.Context, profile string, now time.Time) (destinationfeed.Entry, error) {
	if endpoint == nil {
		return destinationfeed.Entry{}, leases.ErrDestinationFeed
	}
	if _, exists := endpoint.config.Rules[profile]; !exists {
		return destinationfeed.Entry{}, leases.ErrDestinationFeed
	}
	raw, err := endpoint.store.DestinationSnapshot(ctx, endpoint.config.Node)
	if err != nil {
		return destinationfeed.Entry{}, err
	}
	snapshot, err := destinationfeed.Verify(raw, endpoint.key, endpoint.config, now)
	entry := snapshot.Profiles[profile]
	if err != nil || !entry.FreshUntil.After(now) {
		return destinationfeed.Entry{}, leases.ErrDestinationFeed
	}
	return entry, nil
}
