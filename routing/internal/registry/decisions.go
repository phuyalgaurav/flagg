package registry

import (
	"context"
	"errors"

	"flagg.app/routing/internal/leases"
	"github.com/jackc/pgx/v5"
)

// ResolveDecision provides the route for admission or an exact idempotent retry.
// IssueLease consumes it under the same transaction as the reservation.
func (r *Registry) ResolveDecision(ctx context.Context, device leases.Device, requestID, token string) (leases.RouteDecision, error) {
	digest, valid := leases.DecisionDigest(token)
	if !valid || !device.Valid() || !leases.ValidRequestID(requestID) {
		return leases.RouteDecision{}, leases.ErrReplan
	}
	var decision leases.RouteDecision
	err := r.db.QueryRow(ctx, `
		SELECT decision FROM route_decisions WHERE token_digest=$1
		AND (consumed_by=$2 OR (consumed_by IS NULL AND valid_until>clock_timestamp()))
	`, digest[:], requestID).Scan(&decision)
	if errors.Is(err, pgx.ErrNoRows) || (err == nil && decision.Device != device) {
		return leases.RouteDecision{}, leases.ErrReplan
	}
	return decision, err
}

func consumeDecision(ctx context.Context, tx pgx.Tx, request leases.Request, binding leases.Binding) error {
	digest, _ := leases.DecisionDigest(request.DecisionToken)
	var decision leases.RouteDecision
	err := tx.QueryRow(ctx, `
		UPDATE route_decisions SET consumed_by=$2
		WHERE token_digest=$1 AND consumed_by IS NULL AND valid_until>clock_timestamp()
		RETURNING decision
	`, digest[:], request.RequestID).Scan(&decision)
	if errors.Is(err, pgx.ErrNoRows) || (err == nil && !decision.Matches(request, binding)) {
		return leases.ErrReplan
	}
	return err
}

func (r *Registry) CachedDecisionLease(ctx context.Context, request leases.Request) (leases.Result, bool, error) {
	return existingLease(ctx, r.db, request, request.Fingerprint())
}

func (r *Registry) RenewalRequest(ctx context.Context, device leases.Device, requestID, sessionID string) (leases.Request, error) {
	request := device.Request("renew", requestID)
	request.SessionID = sessionID
	if !device.Valid() || !leases.ValidRequestID(requestID) || !leases.ValidRequestID(sessionID) {
		return leases.Request{}, leases.ErrConflict
	}
	current, err := readSession(ctx, r.db, request)
	if err != nil {
		return leases.Request{}, err
	}
	binding := current.binding
	if binding.PeerKey != device.PeerKey || binding.Platform != device.Platform {
		return leases.Request{}, leases.ErrConflict
	}
	request.GameID, request.GameRegion, request.RelayID = binding.GameID, binding.GameRegion, binding.Node
	return request, nil
}
