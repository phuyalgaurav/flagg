package main

import (
	"context"
	"crypto/ed25519"
	"errors"
	"sync/atomic"

	"flagg.app/routing/internal/games"
	"flagg.app/routing/internal/registry"
)

func liveApprovals(store *registry.Registry, base *games.Catalog, key ed25519.PublicKey) func(context.Context) (*games.Catalog, error) {
	var cached atomic.Pointer[games.Catalog]
	return func(ctx context.Context) (*games.Catalog, error) {
		current := cached.Load()
		var known int64
		if current != nil {
			known = current.ApprovalEdition()
		}
		edition, envelope, err := store.ApprovalRelease(ctx, known)
		if err != nil {
			return nil, err
		}
		if edition < known {
			return nil, errors.New("routing approval edition regressed")
		}
		if edition == 0 {
			return base, nil
		}
		if edition == known {
			return current, nil
		}
		next, err := base.WithApprovals(envelope, key, edition)
		if err != nil {
			return nil, err
		}
		for {
			current = cached.Load()
			if current != nil && current.ApprovalEdition() >= edition {
				return current, nil
			}
			if cached.CompareAndSwap(current, next) {
				return next, nil
			}
		}
	}
}
