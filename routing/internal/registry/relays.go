package registry

import (
	"cmp"
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
	"flagg.app/routing/internal/relays"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

var (
	ErrRelayConflict = errors.New("relay identity, credentials, or revision conflict")
	ErrRelayState    = errors.New("relay cannot enter the requested state")
	ErrRelayUnknown  = errors.New("relay identity is unknown")
)

const relaySelect = `
	SELECT n.metadata, n.state, n.revision, n.drain_until, a.digest, p.digest,
		CASE WHEN n.metadata ? 'maxSessions' THEN (
			SELECT count(*) FROM route_sessions s WHERE s.relay_id=n.node_id AND s.until_at>clock_timestamp()
		) ELSE 0 END
	FROM relay_inventory n
	LEFT JOIN relay_credentials a ON a.node_id=n.node_id AND a.role='agent'
	LEFT JOIN relay_credentials p ON p.node_id=n.node_id AND p.role='probe'`

func scanRelay(row pgx.Row) (relays.Node, error) {
	var node relays.Node
	var metadata, agent, probe []byte
	var state relays.State
	var revision int64
	var activeSessions int
	var deadline *time.Time
	if err := row.Scan(&metadata, &state, &revision, &deadline, &agent, &probe, &activeSessions); err != nil {
		return node, err
	}
	if err := json.Unmarshal(metadata, &node); err != nil {
		return node, err
	}
	if node.StableID == "" {
		node.StableID = node.ID
	}
	if node.Generation == 0 {
		node.Generation = 1
	}
	node.State, node.Revision, node.DrainUntil = state, revision, deadline
	node.ActiveSessions = activeSessions
	copy(node.AgentDigest[:], agent)
	copy(node.ProbeDigest[:], probe)
	return node, nil
}

func (r *Registry) Relays(ctx context.Context) ([]relays.Node, error) {
	rows, err := r.db.Query(ctx, relaySelect+` ORDER BY n.node_id`)
	if err != nil {
		return nil, err
	}
	return pgx.CollectRows(rows, func(row pgx.CollectableRow) (relays.Node, error) {
		return scanRelay(row)
	})
}

func (r *Registry) Relay(ctx context.Context, id string) (relays.Node, bool, error) {
	node, err := scanRelay(r.db.QueryRow(ctx, relaySelect+` WHERE n.node_id=$1`, id))
	if errors.Is(err, pgx.ErrNoRows) {
		return node, false, nil
	}
	return node, err == nil, err
}

// RegisterRelays imports an immutable set of instances atomically. Reimporting
// the same file preserves lifecycle state and never reactivates a retired ID.
func (r *Registry) RegisterRelays(ctx context.Context, nodes []relays.Node, actor string) error {
	return r.registerRelays(ctx, nodes, nil, actor)
}

func (r *Registry) StageRelays(ctx context.Context, nodes []relays.Node, expiry time.Time, actor string) error {
	return r.registerRelays(ctx, nodes, &expiry, actor)
}

func (r *Registry) registerRelays(ctx context.Context, nodes []relays.Node, expiry *time.Time, actor string) error {
	nodes = slices.Clone(nodes)
	for i := range nodes {
		if nodes[i].StableID == "" {
			nodes[i].StableID = nodes[i].ID
		}
		if nodes[i].Generation == 0 {
			nodes[i].Generation = 1
		}
	}
	slices.SortFunc(nodes, func(a, b relays.Node) int {
		if a.StableID == b.StableID {
			return cmp.Compare(a.Generation, b.Generation)
		}
		return strings.Compare(a.StableID, b.StableID)
	})
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	if expiry != nil {
		var valid bool
		if err := tx.QueryRow(ctx, `
			SELECT $1>clock_timestamp() AND $1<=clock_timestamp()+interval '15 minutes'
		`, *expiry).Scan(&valid); err != nil {
			return err
		}
		if !valid {
			return ErrRelayState
		}
	}
	for _, node := range nodes {
		if _, err := tx.Exec(ctx, `SELECT pg_advisory_xact_lock(hashtextextended($1,63271))`, node.StableID); err != nil {
			return err
		}
		node.State, node.Revision, node.DrainUntil = relays.Registered, 1, nil
		metadata, err := json.Marshal(node)
		if err != nil {
			return err
		}
		result, err := tx.Exec(ctx, `
			INSERT INTO relay_inventory (node_id,metadata) VALUES ($1,$2)
			ON CONFLICT (node_id) DO NOTHING`, node.ID, metadata)
		if err != nil {
			return relayCredentialError(err)
		}
		if result.RowsAffected() == 0 {
			existing, err := scanRelay(tx.QueryRow(ctx, relaySelect+` WHERE n.node_id=$1`, node.ID))
			if err != nil {
				return err
			}
			existing.State, existing.Revision, existing.DrainUntil = relays.Registered, 1, nil
			existing.ActiveSessions = 0
			if expiry != nil {
				var same bool
				err := tx.QueryRow(ctx, `
					SELECT EXISTS (SELECT 1 FROM relay_enrollment WHERE node_id=$1 AND digest=$2 AND expires_at=$3)
				`, node.ID, node.AgentDigest[:], *expiry).Scan(&same)
				if err != nil {
					return err
				}
				if !same {
					return ErrRelayConflict
				}
				existing.AgentDigest = node.AgentDigest
			}
			if existing != node {
				return fmt.Errorf("%w for %s", ErrRelayConflict, node.ID)
			}
			continue
		}
		var previous int64
		if err := tx.QueryRow(ctx, `
			SELECT COALESCE(max(COALESCE(NULLIF(metadata->>'generation',''),'1')::bigint),0)
			FROM relay_inventory WHERE COALESCE(NULLIF(metadata->>'stableId',''),node_id)=$1 AND node_id<>$2
		`, node.StableID, node.ID).Scan(&previous); err != nil {
			return err
		}
		if node.Generation != previous+1 {
			return fmt.Errorf("%w: generation for %s must follow %d", ErrRelayState, node.ID, previous)
		}
		if expiry != nil {
			if _, err := tx.Exec(ctx, `
				INSERT INTO relay_enrollment (node_id,digest,expires_at)
				VALUES ($1,$2,$3)`, node.ID, node.AgentDigest[:], *expiry); err != nil {
				return relayCredentialError(err)
			}
		} else if _, err := tx.Exec(ctx, `
			INSERT INTO relay_credentials (node_id,role,digest)
			VALUES ($1,'agent',$2)`, node.ID, node.AgentDigest[:]); err != nil {
			return relayCredentialError(err)
		}
		if node.ProbeDigest != [sha256.Size]byte{} {
			if _, err := tx.Exec(ctx, `
				INSERT INTO relay_credentials (node_id,role,digest)
				VALUES ($1,'probe',$2)`, node.ID, node.ProbeDigest[:]); err != nil {
				return relayCredentialError(err)
			}
		}
		// Observations may belong to an older configuration-only instance.
		if _, err := tx.Exec(ctx, `
			WITH heartbeat AS (DELETE FROM relay_presence WHERE node_id=$1),
			     forwarding AS (DELETE FROM relay_forwarding WHERE node_id=$1)
			DELETE FROM relay_policy_presence WHERE node_id=$1`, node.ID); err != nil {
			return err
		}
		if _, err := tx.Exec(ctx, `
			INSERT INTO relay_lifecycle_events (node_id,revision,state,actor)
			VALUES ($1,1,'registered',$2)`, node.ID, actor); err != nil {
			return err
		}
	}
	return tx.Commit(ctx)
}

// EnrollRelay consumes one bootstrap credential and binds a pre-generated
// workload credential. Runtime credentials can never be used for enrollment.
func (r *Registry) EnrollRelay(ctx context.Context, id string, bootstrap, workload [sha256.Size]byte) (bool, error) {
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return false, err
	}
	defer tx.Rollback(ctx)
	var state relays.State
	if err := tx.QueryRow(ctx, `SELECT state FROM relay_inventory WHERE node_id=$1 FOR UPDATE`, id).Scan(&state); err != nil {
		return false, ignoreNoRows(err)
	}
	if state != relays.Registered || bootstrap == workload || workload == [sha256.Size]byte{} {
		return false, nil
	}
	used, err := tx.Exec(ctx, `
		UPDATE relay_enrollment SET consumed_at=clock_timestamp()
		WHERE node_id=$1 AND digest=$2 AND consumed_at IS NULL AND expires_at>clock_timestamp()
			AND NOT EXISTS (SELECT 1 FROM relay_enrollment WHERE digest=$3)
	`, id, bootstrap[:], workload[:])
	if err != nil || used.RowsAffected() == 0 {
		return false, err
	}
	result, err := tx.Exec(ctx, `
		INSERT INTO relay_credentials (node_id,role,digest)
		VALUES ($1,'agent',$2) ON CONFLICT DO NOTHING
	`, id, workload[:])
	if err != nil || result.RowsAffected() == 0 {
		return false, err
	}
	return true, tx.Commit(ctx)
}

func relayCredentialError(err error) error {
	var pgErr *pgconn.PgError
	if errors.As(err, &pgErr) && pgErr.Code == "23505" {
		return ErrRelayConflict
	}
	return err
}

func (r *Registry) SetRelayState(ctx context.Context, id string, revision int64, state relays.State,
	deadline *time.Time, actor string) error {
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	node, err := scanRelay(tx.QueryRow(ctx, relaySelect+` WHERE n.node_id=$1 FOR UPDATE OF n`, id))
	if errors.Is(err, pgx.ErrNoRows) {
		return ErrRelayUnknown
	}
	if err != nil {
		return err
	}
	if node.Revision != revision {
		return ErrRelayConflict
	}
	var now time.Time
	if err := tx.QueryRow(ctx, `SELECT clock_timestamp()`).Scan(&now); err != nil {
		return err
	}
	if state == relays.Draining {
		if node.State != relays.Serving || deadline == nil || !deadline.After(now) {
			return ErrRelayState
		}
	} else if deadline != nil {
		return ErrRelayState
	}
	switch state {
	case relays.Serving:
		if (node.State != relays.Registered && node.State != relays.Draining && node.State != relays.Quarantined) ||
			node.AgentDigest == [sha256.Size]byte{} {
			return ErrRelayState
		}
		ready, err := relayReady(ctx, tx, node.ID, node.GamePolicySHA256, node.TunnelEndpoint != "")
		if err != nil {
			return err
		}
		if !ready {
			return ErrRelayState
		}
	case relays.Quarantined:
		if node.State == relays.Retired || node.State == relays.Quarantined {
			return ErrRelayState
		}
		// Recovery needs a fresh independent forwarding report.
		if _, err := tx.Exec(ctx, `DELETE FROM relay_forwarding WHERE node_id=$1`, id); err != nil {
			return err
		}
		if err := queueQuarantineRevocations(ctx, tx, id, now); err != nil {
			return err
		}
	case relays.Retired:
		if node.State != relays.Registered && node.State != relays.Draining && node.State != relays.Quarantined {
			return ErrRelayState
		}
	case relays.Draining:
		// A successful transition serializes with new admissions.
	default:
		return ErrRelayState
	}
	if state == relays.Retired || state == relays.Draining {
		cutoff := now
		if deadline != nil {
			cutoff = *deadline
		}
		var reserved bool
		if err := tx.QueryRow(ctx, `
			SELECT EXISTS (SELECT 1 FROM route_sessions WHERE relay_id=$1 AND until_at>$2)
		`, id, cutoff).Scan(&reserved); err != nil {
			return err
		}
		if reserved {
			return ErrRelayState
		}
	}
	if _, err := tx.Exec(ctx, `
		UPDATE relay_inventory SET state=$2, revision=revision+1, drain_until=$3 WHERE node_id=$1
	`, id, state, deadline); err != nil {
		return err
	}
	if _, err := tx.Exec(ctx, `
		INSERT INTO relay_lifecycle_events (node_id,revision,state,drain_until,actor)
		VALUES ($1,$2+1,$3,$4,$5)
	`, id, revision, state, deadline, actor); err != nil {
		return err
	}
	return tx.Commit(ctx)
}

func queueQuarantineRevocations(ctx context.Context, tx pgx.Tx, relayID string, now time.Time) error {
	type activeSession struct {
		id, accountID string
		binding       leases.Binding
		expires       time.Time
	}
	rows, err := tx.Query(ctx, `
		UPDATE route_sessions SET stopped_at=$2
		WHERE relay_id=$1 AND stopped_at IS NULL AND until_at>$2
		RETURNING session_id::text,account_id::text,binding,until_at
	`, relayID, now)
	if err != nil {
		return err
	}
	active, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (activeSession, error) {
		var session activeSession
		err := row.Scan(&session.id, &session.accountID, &session.binding, &session.expires)
		return session, err
	})
	if err != nil {
		return err
	}
	for _, session := range active {
		binding := session.binding
		result := leases.Result{Command: dataplane.Permit{
			Version: 1, Action: "revoke", SessionID: session.id, Node: binding.Node,
			PolicyRevision: binding.PolicyRevision, PolicySHA256: binding.PolicySHA256,
			PeerKey: binding.PeerKey, Address: binding.Address, Profile: binding.Profile,
			NotBefore: now.UTC().Truncate(time.Second), Expires: session.expires,
		}}
		if err := queueLeaseCommand(ctx, tx, session.accountID, newSessionID(), "operator-quarantine", &result); err != nil {
			return err
		}
	}
	return nil
}

func relayReady(ctx context.Context, tx pgx.Tx, id, digest string, checkPolicy bool) (bool, error) {
	// Serialize admission with readiness reports. The activation path holds
	// the same inventory row as lease issuance.
	var agentOK, probeOK, policyOK bool
	for _, query := range []struct {
		sql string
		ok  *bool
	}{
		{`SELECT last_seen >= clock_timestamp()-interval '15 seconds' FROM relay_presence WHERE node_id=$1`,
			&agentOK},
		{`SELECT is_ready AND reported_at >= clock_timestamp()-interval '10 seconds' FROM relay_forwarding WHERE node_id=$1`,
			&probeOK},
	} {
		err := tx.QueryRow(ctx, query.sql+" FOR SHARE", id).Scan(query.ok)
		if err != nil {
			return false, ignoreNoRows(err)
		}
		if !*query.ok {
			return false, nil
		}
	}
	if !checkPolicy {
		return true, nil
	}
	err := tx.QueryRow(ctx, `
		SELECT policy_hash=$2 AND reported_at>=clock_timestamp()-interval '8 seconds'
		FROM relay_policy_presence WHERE node_id=$1 FOR SHARE`, id, digest).Scan(&policyOK)
	return policyOK, ignoreNoRows(err)
}

func ignoreNoRows(err error) error {
	if errors.Is(err, pgx.ErrNoRows) {
		return nil
	}
	return err
}

func checkRelayAdmission(ctx context.Context, tx pgx.Tx, binding leases.Binding, renew bool, now time.Time) (*time.Time, error) {
	node, err := scanRelay(tx.QueryRow(ctx, relaySelect+` WHERE n.node_id=$1 FOR UPDATE OF n`, binding.Node))
	if errors.Is(err, pgx.ErrNoRows) {
		if binding.RegistryManaged {
			return nil, leases.ErrRelayUnavailable
		}
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	if !node.AllowsGrant(renew, now) || node.GamePolicySHA256 != binding.PolicySHA256 ||
		(binding.Generation != 0 && binding.Generation != node.Generation) {
		return nil, leases.ErrRelayUnavailable
	}
	ready, err := relayReady(ctx, tx, node.ID, node.GamePolicySHA256, node.TunnelEndpoint != "")
	if err != nil {
		return nil, err
	}
	if !ready {
		return nil, leases.ErrRelayUnavailable
	}
	if !renew && node.MaxSessions > 0 {
		var available bool
		if err := tx.QueryRow(ctx, `
			SELECT count(*) < $2 FROM route_sessions WHERE relay_id=$1 AND until_at>clock_timestamp()
		`, node.ID, node.MaxSessions).Scan(&available); err != nil {
			return nil, err
		}
		if !available {
			return nil, leases.ErrRelayFull
		}
	}
	return node.DrainUntil, nil
}

// ApprovalRelease sends an envelope only when the caller's edition differs.
// Every caller still checks the durable edition against the database.
func (r *Registry) ApprovalRelease(ctx context.Context, known int64) (int64, []byte, error) {
	var edition int64
	var envelope []byte
	err := r.db.QueryRow(ctx, `
		SELECT edition, CASE WHEN edition<>$1 THEN envelope END FROM relay_approval_release
		WHERE singleton
	`, known).Scan(&edition, &envelope)
	return edition, envelope, ignoreNoRows(err)
}

func (r *Registry) PublishApprovalRelease(ctx context.Context, expected int64, envelope []byte, actor string) error {
	var edition int64
	var err error
	if expected == 0 {
		err = r.db.QueryRow(ctx, `
			INSERT INTO relay_approval_release (singleton,edition,envelope,actor)
			VALUES (true,1,$1,$2)
			ON CONFLICT (singleton) DO NOTHING RETURNING edition
		`, envelope, actor).Scan(&edition)
	} else {
		err = r.db.QueryRow(ctx, `
			UPDATE relay_approval_release SET edition=edition+1,envelope=$2,actor=$3,published_at=clock_timestamp()
			WHERE singleton AND edition=$1 RETURNING edition
		`, expected, envelope, actor).Scan(&edition)
	}
	if errors.Is(err, pgx.ErrNoRows) {
		return ErrRelayConflict
	}
	return err
}
