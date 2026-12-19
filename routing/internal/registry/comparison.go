package registry

import (
	"bytes"
	"context"
	"crypto/sha256"
	"errors"
	"slices"
	"strings"
	"time"

	"flagg.app/routing/internal/comparison"
	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
	"github.com/jackc/pgx/v5"
)

func lockRoutingAccount(ctx context.Context, tx pgx.Tx, account string) error {
	_, err := tx.Exec(ctx, `SELECT pg_advisory_xact_lock(hashtextextended($1,77261))`, account)
	return err
}

func (r *Registry) SaveComparison(ctx context.Context, requestID string, hash [sha256.Size]byte, plan comparison.Plan) (comparison.Plan, error) {
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return plan, err
	}
	defer tx.Rollback(ctx)
	if err := lockRoutingAccount(ctx, tx, plan.AccountID); err != nil {
		return plan, err
	}

	var existing comparison.Plan
	var previous []byte
	err = tx.QueryRow(ctx, `
		SELECT request_hash,plan FROM route_attempt_plans WHERE account_id=$1 AND device_id=$2 AND request_id=$3
	`, plan.AccountID, plan.DeviceID, requestID).Scan(&previous, &existing)
	if err == nil {
		if !bytes.Equal(previous, hash[:]) || existing.Device != plan.Device {
			return plan, leases.ErrConflict
		}
		if !existing.ValidUntil.After(time.Now()) {
			return plan, leases.ErrReplan
		}
		return existing, nil
	}
	if !errors.Is(err, pgx.ErrNoRows) {
		return plan, err
	}
	// Keep retry tombstones past their operational deadline and reclaim them in
	// bounded batches. The unique key also bounds replays across replicas.
	if _, err := tx.Exec(ctx, `
		DELETE FROM route_attempt_plans WHERE attempt_id IN (
			SELECT attempt_id FROM route_attempt_plans WHERE valid_until<clock_timestamp()-interval '1 hour'
			ORDER BY valid_until LIMIT 32 FOR UPDATE SKIP LOCKED)
	`); err != nil {
		return plan, err
	}
	var busy bool
	if err := tx.QueryRow(ctx, `
		SELECT EXISTS (SELECT 1 FROM route_sessions WHERE account_id=$1 AND until_at>clock_timestamp())
			OR EXISTS (SELECT 1 FROM route_attempt_plans WHERE account_id=$1 AND valid_until>clock_timestamp() AND resolved IS NULL
				AND jsonb_array_length(COALESCE(plan->'paths','[]'::jsonb))>0)
			OR (SELECT count(*)>=6 FROM route_attempt_plans
				WHERE account_id=$1 AND valid_until>clock_timestamp()-interval '1 minute')
	`, plan.AccountID).Scan(&busy); err != nil {
		return plan, err
	}
	if busy {
		return plan, leases.ErrComparisonBusy
	}

	if err := tx.QueryRow(ctx, `SELECT clock_timestamp()`).Scan(&plan.CreatedAt); err != nil {
		return plan, err
	}
	plan.CreatedAt = plan.CreatedAt.UTC()
	plan.ValidUntil = plan.CreatedAt.Add(comparison.AttemptTTL)
	plan.ReadyAt = plan.CreatedAt.Add(comparison.InitialSetup)
	plan.Round, plan.AttemptID = 1, newSessionID()
	if err := prepareComparisonPaths(ctx, tx, &plan, plan.CreatedAt); err != nil {
		return plan, err
	}
	if _, err := tx.Exec(ctx, `
		INSERT INTO route_attempt_plans (attempt_id,account_id,device_id,request_id,request_hash,plan,valid_until)
		VALUES ($1,$2,$3,$4,$5,$6,$7)
	`, plan.AttemptID, plan.AccountID, plan.DeviceID, requestID, hash[:], plan, plan.ValidUntil); err != nil {
		return plan, err
	}
	if err := insertComparisonCommands(ctx, tx, plan); err != nil {
		return plan, err
	}
	return plan, tx.Commit(ctx)
}

func prepareComparisonPaths(ctx context.Context, tx pgx.Tx, plan *comparison.Plan, issuedAt time.Time) error {
	if len(plan.Paths) > 1 {
		if err := lockApprovalEdition(ctx, tx, plan.ApprovalEdition); err != nil {
			return err
		}
	}
	// The stable instance order also orders per-relay locks across accounts.
	slices.SortFunc(plan.Paths, func(a, b comparison.Path) int { return strings.Compare(a.RelayID, b.RelayID) })
	for i := range plan.Paths {
		path := &plan.Paths[i]
		path.ID = newSessionID()
		if path.RelayID == "" {
			continue
		}
		binding := path.Binding
		address, err := allocatePeer(ctx, tx, binding)
		if err != nil {
			return err
		}
		binding.Address = address
		if err := lockPeer(ctx, tx, binding); err != nil {
			return err
		}
		if _, err := checkRelayAdmission(ctx, tx, binding, false, issuedAt); err != nil {
			return err
		}
		path.Binding = binding
		path.Tunnel = dataplane.Permit{
			Version: 1, Action: "grant", SessionID: path.ID, Node: binding.Node,
			PolicyRevision: binding.PolicyRevision, PolicySHA256: binding.PolicySHA256,
			PeerKey: binding.PeerKey, Address: binding.Address, Profile: binding.Profile,
			NotBefore:    issuedAt.UTC().Truncate(time.Second),
			Expires:      plan.ValidUntil.Add(dataplane.DeadlineGuard),
			Destinations: []dataplane.Target{{Address: plan.Target.Addr(), Protocol: "udp", Port: plan.Target.Port()}},
		}
		if err := tx.QueryRow(ctx, `SELECT nextval('relay_permit_sequence')`).Scan(&path.Tunnel.Sequence); err != nil {
			return err
		}
	}
	return nil
}

func insertComparisonCommands(ctx context.Context, tx pgx.Tx, plan comparison.Plan) error {
	for _, path := range plan.Paths {
		if path.RelayID == "" {
			continue
		}
		if _, err := tx.Exec(ctx, `
			INSERT INTO relay_comparison_commands (probe_id,attempt_id,relay_id,binding,permit,command_sequence,expires_at,round)
			VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
		`, path.ID, plan.AttemptID, path.RelayID, path.Binding, path.Tunnel, path.Tunnel.Sequence, path.Tunnel.Expires, plan.Round); err != nil {
			return err
		}
	}
	return nil
}

func (r *Registry) ReadComparison(ctx context.Context, device leases.Device, attempt string) (comparison.Attempt, error) {
	var result comparison.Attempt
	err := r.db.QueryRow(ctx, `
		SELECT plan,followup,resolved FROM route_attempt_plans
		WHERE attempt_id=$1 AND account_id=$2 AND device_id=$3 AND valid_until>clock_timestamp()
	`, attempt, device.AccountID, device.DeviceID).Scan(&result.Initial, &result.Followup, &result.Resolution)
	if errors.Is(err, pgx.ErrNoRows) || (err == nil && result.Initial.Device != device) {
		return comparison.Attempt{}, leases.ErrReplan
	}
	return result, err
}

func (r *Registry) SaveComparisonFollowup(ctx context.Context, next comparison.Followup) (comparison.Plan, error) {
	plan := next.Plan
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return plan, err
	}
	defer tx.Rollback(ctx)
	var existing *comparison.Followup
	var resolved bool
	var now time.Time
	err = tx.QueryRow(ctx, `
		SELECT followup,resolved IS NOT NULL,clock_timestamp() FROM route_attempt_plans
		WHERE attempt_id=$1 FOR UPDATE
	`, plan.AttemptID).Scan(&existing, &resolved, &now)
	if err != nil {
		return plan, err
	}
	if existing != nil {
		if existing.FirstProof != next.FirstProof {
			return plan, leases.ErrReplan
		}
		return existing.Plan, nil
	}
	if resolved {
		return plan, leases.ErrReplan
	}
	plan.Round = 2
	plan.ReadyAt = now.UTC().Add(comparison.FollowupSetup)
	if !plan.ReadyAt.Add(comparison.Window + 400*time.Millisecond).Before(plan.ValidUntil) {
		return plan, comparison.ErrFollowupWindow
	}
	if err := prepareComparisonPaths(ctx, tx, &plan, now); err != nil {
		return plan, err
	}
	next.Plan = plan
	if _, err := tx.Exec(ctx, `UPDATE route_attempt_plans SET followup=$2 WHERE attempt_id=$1`, plan.AttemptID, next); err != nil {
		return plan, err
	}
	if err := insertComparisonCommands(ctx, tx, plan); err != nil {
		return plan, err
	}
	return plan, tx.Commit(ctx)
}

func (r *Registry) ResolveComparison(ctx context.Context, plan comparison.Plan, resolution comparison.Resolution,
	decision *leases.RouteDecision, digest [sha256.Size]byte) error {
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)

	result, err := tx.Exec(ctx, `
		UPDATE route_attempt_plans SET resolved=$2
		WHERE attempt_id=$1 AND resolved IS NULL AND valid_until>clock_timestamp()
			AND ((followup IS NULL AND $3=1) OR (followup IS NOT NULL AND $3=2))
	`, plan.AttemptID, resolution, plan.Round)
	if err != nil {
		return err
	}
	if result.RowsAffected() == 0 {
		// A client retry is allowed only for the exact resolved decision.
		var existing bool
		if err := tx.QueryRow(ctx, `
			SELECT EXISTS (SELECT 1 FROM route_attempt_plans
				WHERE attempt_id=$1 AND resolved=$2 AND valid_until>clock_timestamp()
				AND ($3 OR EXISTS (SELECT 1 FROM route_decisions WHERE token_digest=$4 AND attempt_id=$1)))
		`, plan.AttemptID, resolution, decision == nil, digest[:]).Scan(&existing); err != nil {
			return err
		}
		if !existing {
			return leases.ErrReplan
		}
		return nil
	}
	if decision != nil {
		if _, err := tx.Exec(ctx, `
			INSERT INTO route_decisions (token_digest,attempt_id,decision,valid_until) VALUES ($1,$2,$3,$4)
		`, digest[:], plan.AttemptID, *decision, decision.ValidUntil); err != nil {
			return err
		}
	}
	return tx.Commit(ctx)
}

func (r *Registry) ComparisonReceipt(ctx context.Context, relayID string, receipt leases.Receipt) error {
	result, err := r.db.Exec(ctx, `
		UPDATE relay_comparison_commands SET applied_at=COALESCE(applied_at,clock_timestamp())
		WHERE relay_id=$1 AND probe_id=$2 AND command_sequence=$3 AND binding->>'policySha256'=$4
			AND (applied_at IS NOT NULL OR expires_at>clock_timestamp())
	`, relayID, receipt.SessionID, receipt.Sequence, receipt.PolicySHA256)
	if err == nil && result.RowsAffected() == 0 {
		return leases.ErrConflict
	}
	return err
}

func (r *Registry) PendingComparisonCommands(ctx context.Context, relayID string, limit int) ([]leases.QueuedCommand, error) {
	rows, err := r.db.Query(ctx, `
		SELECT c.binding,c.permit,(a.plan->>'approvalEdition')::bigint FROM relay_comparison_commands c
		JOIN relay_inventory n ON n.node_id=c.relay_id AND n.state='serving'
		JOIN route_attempt_plans a ON a.attempt_id=c.attempt_id AND a.resolved IS NULL
		WHERE c.relay_id=$1 AND c.expires_at>clock_timestamp() AND c.applied_at IS NULL
			AND ((a.followup IS NULL AND c.round=1) OR (a.followup IS NOT NULL AND c.round=2))
		ORDER BY c.command_sequence LIMIT $2
	`, relayID, limit)
	if err != nil {
		return nil, err
	}
	return pgx.CollectRows(rows, func(row pgx.CollectableRow) (leases.QueuedCommand, error) {
		var item leases.QueuedCommand
		err := row.Scan(&item.Binding, &item.Command, &item.Binding.ApprovalEdition)
		return item, err
	})
}

func comparisonBlocksSession(ctx context.Context, tx pgx.Tx, request leases.Request) (bool, error) {
	var blocked bool
	err := tx.QueryRow(ctx, `
		SELECT EXISTS (SELECT 1 FROM route_attempt_plans a JOIN relay_comparison_commands c ON a.attempt_id=c.attempt_id
			WHERE a.account_id=$1 AND c.expires_at>clock_timestamp())
	`, request.AccountID).Scan(&blocked)
	return blocked, err
}
