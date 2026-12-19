package registry

import (
	"context"
	"crypto/rand"
	"encoding/json"
	"errors"
	"fmt"
	"net/netip"
	"time"

	"flagg.app/routing/internal/dataplane"
	"flagg.app/routing/internal/leases"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

type session struct {
	device  string
	binding leases.Binding
	until   time.Time
	stopped bool
}

// IssueLease serializes changes for the account and the relay address. The
// reservation, ownership, fencing sequence and retry receipt commit together.
func (r *Registry) IssueLease(ctx context.Context, request leases.Request, binding leases.Binding,
	notBefore, profileExpiry time.Time) (leases.Result, error) {
	if !request.Valid() {
		return leases.Result{}, leases.ErrConflict
	}
	tx, err := r.db.Begin(ctx)
	if err != nil {
		return leases.Result{}, err
	}
	defer tx.Rollback(ctx)
	if err := lockRoutingAccount(ctx, tx, request.AccountID); err != nil {
		return leases.Result{}, err
	}
	if _, err = tx.Exec(ctx, `INSERT INTO lease_accounts (account_id) VALUES ($1) ON CONFLICT DO NOTHING`, request.AccountID); err != nil {
		return leases.Result{}, err
	}
	var remaining int
	if err = tx.QueryRow(ctx, `SELECT free_remaining FROM lease_accounts WHERE account_id=$1 FOR NO KEY UPDATE`,
		request.AccountID).Scan(&remaining); err != nil {
		return leases.Result{}, err
	}

	hash := request.Fingerprint()
	if cached, exists, err := existingLease(ctx, tx, request, hash); err != nil || exists {
		return cached, err
	}
	if request.DecisionToken != "" {
		if err := consumeDecision(ctx, tx, request, binding); err != nil {
			return leases.Result{}, err
		}
	}
	if request.Action == "start" && request.DecisionToken == "" {
		blocked, err := comparisonBlocksSession(ctx, tx, request)
		if err != nil {
			return leases.Result{}, err
		}
		if blocked {
			return leases.Result{}, leases.ErrConflict
		}
	}
	if request.Action != "stop" && binding.Pool.IsValid() {
		binding.Address, err = allocatePeer(ctx, tx, binding)
		if err != nil {
			return leases.Result{}, err
		}
	}

	var current session
	id := request.SessionID
	if request.Action == "start" {
		id = newSessionID()
		current = session{device: request.DeviceID, binding: binding}
	} else {
		current, err = readSession(ctx, tx, request)
		if err != nil {
			return leases.Result{}, err
		}
		if request.Action == "renew" && !binding.SameRoute(current.binding) {
			return leases.Result{}, leases.ErrConflict
		}
	}
	if err := lockPeer(ctx, tx, current.binding); err != nil {
		return leases.Result{}, err
	}
	var now time.Time
	if err := tx.QueryRow(ctx, `SELECT clock_timestamp()`).Scan(&now); err != nil {
		return leases.Result{}, err
	}
	now = now.UTC()

	if request.Action != "start" && (current.stopped || !current.until.After(now)) {
		return leases.Result{}, leases.ErrExpired
	}
	if request.Action != "stop" {
		if err := lockApprovalEdition(ctx, tx, binding.ApprovalEdition); err != nil {
			return leases.Result{}, err
		}
		deadline, err := checkRelayAdmission(ctx, tx, binding, request.Action == "renew", now)
		if err != nil {
			return leases.Result{}, err
		}
		if deadline != nil && deadline.Before(profileExpiry) {
			profileExpiry = *deadline
		}
	}
	if request.Action == "start" {
		if err := prepareSession(ctx, tx, request, binding, now); err != nil {
			return leases.Result{}, err
		}
	}

	var result leases.Result
	result.ClientTunnel = current.binding.ClientTunnel
	if request.Action != "stop" && !result.ClientTunnel.Endpoint.IsValid() {
		result.ClientTunnel = binding.ClientTunnel
	}
	result.FreeRemaining = remaining
	result.Command = dataplane.Permit{
		Version: 1, Action: "grant", SessionID: id, Node: current.binding.Node,
		PolicyRevision: current.binding.PolicyRevision, PolicySHA256: current.binding.PolicySHA256,
		PeerKey: current.binding.PeerKey, Address: current.binding.Address, Profile: current.binding.Profile,
		NotBefore: now.Truncate(time.Second),
	}
	if request.Action == "stop" {
		result.Command.Action = "revoke"
		result.Command.Expires = current.until
		if _, err := tx.Exec(ctx, `UPDATE route_sessions SET stopped_at=$2 WHERE session_id=$1`, id, now); err != nil {
			return leases.Result{}, err
		}
	} else {
		if current.binding.PinnedDestinations != "" {
			if err := json.Unmarshal([]byte(current.binding.PinnedDestinations), &result.Command.Destinations); err != nil {
				return leases.Result{}, err
			}
			if current.binding.PinnedUntil.Before(profileExpiry) {
				profileExpiry = current.binding.PinnedUntil
			}
		}
		if now.Before(notBefore) || !now.Before(profileExpiry) {
			return leases.Result{}, leases.ErrProfile
		}
		end, debit, basis, err := leases.Window(now, current.until, profileExpiry, request.EffectivePaidUntil(), remaining)
		if err != nil {
			return leases.Result{}, err
		}
		result.BillingBasis = basis
		result.FreeRemaining -= debit
		result.Command.Expires = end
		if err := saveWindow(ctx, tx, request, current.binding, id, end, result.FreeRemaining); err != nil {
			return leases.Result{}, err
		}
	}

	if err := queueLeaseCommand(ctx, tx, request.AccountID, request.RequestID, hash, &result); err != nil {
		return leases.Result{}, err
	}
	if err := tx.Commit(ctx); err != nil {
		return leases.Result{}, err
	}
	return result, nil
}

func lockApprovalEdition(ctx context.Context, tx pgx.Tx, expected int64) error {
	if expected == 0 {
		return nil
	}
	var edition int64
	err := tx.QueryRow(ctx, `SELECT edition FROM relay_approval_release WHERE singleton FOR SHARE`).Scan(&edition)
	if err != nil && !errors.Is(err, pgx.ErrNoRows) {
		return err
	}
	if edition != expected {
		return leases.ErrProfile
	}
	return nil
}

func queueLeaseCommand(ctx context.Context, tx pgx.Tx, accountID, requestID, hash string, result *leases.Result) error {
	command := &result.Command
	if err := tx.QueryRow(ctx, `SELECT nextval('relay_permit_sequence')`).Scan(&command.Sequence); err != nil {
		return err
	}
	_, err := tx.Exec(ctx, `
		INSERT INTO lease_attempts (account_id, request_id, session_id, request_hash,
			command_sequence, command_action, command_expires, result)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
	`, accountID, requestID, command.SessionID, hash, command.Sequence, command.Action, command.Expires, result)
	return err
}

func allocatePeer(ctx context.Context, tx pgx.Tx, binding leases.Binding) (netip.Addr, error) {
	var address netip.Addr
	read := func() error {
		return tx.QueryRow(ctx, "SELECT peer_address FROM relay_peer_allocations WHERE relay_id=$1 AND peer_key=$2",
			binding.Node, binding.PeerKey).Scan(&address)
	}
	if err := read(); !errors.Is(err, pgx.ErrNoRows) {
		if err == nil && !binding.Pool.Contains(address) {
			err = leases.ErrProfile
		}
		return address, err
	}
	if _, err := tx.Exec(ctx, "SELECT pg_advisory_xact_lock(hashtextextended($1, 48659))", binding.Node); err != nil {
		return netip.Addr{}, err
	}
	if err := read(); !errors.Is(err, pgx.ErrNoRows) {
		if err == nil && !binding.Pool.Contains(address) {
			err = leases.ErrProfile
		}
		return address, err
	}
	err := tx.QueryRow(ctx, `
        WITH pool AS (
            SELECT set_masklen($3::cidr::inet,32) AS first_address,
                broadcast($3::cidr) - network($3::cidr) - 1 AS last_offset
        )
        INSERT INTO relay_peer_allocations (relay_id,peer_key,peer_address)
        SELECT $1,$2,pool.first_address + candidate FROM pool, generate_series(2::bigint, pool.last_offset) AS candidate
        WHERE NOT EXISTS (
            SELECT 1 FROM relay_peer_allocations a WHERE a.relay_id=$1 AND a.peer_address=pool.first_address + candidate
        )
        ORDER BY candidate LIMIT 1 RETURNING peer_address
    `, binding.Node, binding.PeerKey, binding.Pool).Scan(&address)
	if errors.Is(err, pgx.ErrNoRows) {
		err = leases.ErrRelayFull
	}
	return address, err
}

type rowQueryer interface {
	QueryRow(context.Context, string, ...any) pgx.Row
}

func existingLease(ctx context.Context, tx rowQueryer, request leases.Request, hash string) (leases.Result, bool, error) {
	var seenHash string
	var receipt leases.Result
	var now time.Time
	var stopped bool
	err := tx.QueryRow(ctx, `
		SELECT a.request_hash, a.result, clock_timestamp(), s.stopped_at IS NOT NULL
		FROM lease_attempts a JOIN route_sessions s USING (session_id)
		WHERE a.account_id=$1 AND a.request_id=$2
	`, request.AccountID, request.RequestID).Scan(&seenHash, &receipt, &now, &stopped)
	if errors.Is(err, pgx.ErrNoRows) {
		return leases.Result{}, false, nil
	}
	if err != nil {
		return leases.Result{}, false, err
	}
	if seenHash != hash {
		return leases.Result{}, false, leases.ErrConflict
	}
	if !receipt.Command.Expires.After(now) || (stopped && receipt.Command.Action != "revoke") {
		return leases.Result{}, false, leases.ErrExpired
	}
	return receipt, true, nil
}

func lockPeer(ctx context.Context, tx pgx.Tx, binding leases.Binding) error {
	_, err := tx.Exec(ctx, `INSERT INTO lease_peer_locks (relay_id, peer_address) VALUES ($1, $2) ON CONFLICT DO NOTHING`,
		binding.Node, binding.Address)
	if err != nil {
		return err
	}
	_, err = tx.Exec(ctx, `SELECT relay_id FROM lease_peer_locks WHERE relay_id=$1 AND peer_address=$2 FOR UPDATE`,
		binding.Node, binding.Address)
	return err
}

func readSession(ctx context.Context, tx rowQueryer, request leases.Request) (session, error) {
	var result session
	err := tx.QueryRow(ctx, `
		SELECT device_id::text, binding, until_at, stopped_at IS NOT NULL FROM route_sessions
		WHERE account_id=$1 AND session_id=$2
	`, request.AccountID, request.SessionID).Scan(&result.device, &result.binding, &result.until, &result.stopped)
	if errors.Is(err, pgx.ErrNoRows) || (err == nil && result.device != request.DeviceID) {
		return session{}, leases.ErrConflict
	}
	return result, err
}

func prepareSession(ctx context.Context, tx pgx.Tx, request leases.Request, binding leases.Binding, now time.Time) error {
	var busy bool
	if err := tx.QueryRow(ctx, `
		SELECT EXISTS (
			SELECT 1 FROM route_sessions WHERE until_at>$1 AND
			(account_id=$2 OR (relay_id=$3 AND peer_address=$4))
		)
	`, now, request.AccountID, binding.Node, binding.Address).Scan(&busy); err != nil {
		return err
	}
	if busy {
		return leases.ErrConflict
	}
	var peerKey string
	err := tx.QueryRow(ctx, `SELECT peer_key FROM lease_devices WHERE account_id=$1 AND device_id=$2`,
		request.AccountID, request.DeviceID).Scan(&peerKey)
	if err == nil {
		if peerKey == request.PeerKey {
			return nil
		}
		// Django may replace a desktop installation's key after a fresh sign-in.
		// The account lock and reservation check above fence still-active leases.
		_, err = tx.Exec(ctx, `UPDATE lease_devices SET peer_key=$3 WHERE account_id=$1 AND device_id=$2`,
			request.AccountID, request.DeviceID, request.PeerKey)
		if err != nil {
			return deviceKeyError(err)
		}
		return retainDeviceKey(ctx, tx, request)
	}
	if !errors.Is(err, pgx.ErrNoRows) {
		return err
	}
	var deviceCount int
	if err := tx.QueryRow(ctx, `SELECT count(*) FROM lease_devices WHERE account_id=$1`, request.AccountID).
		Scan(&deviceCount); err != nil {
		return err
	}
	if deviceCount >= leases.MaxDevices {
		return leases.ErrDeviceLimit
	}
	_, err = tx.Exec(ctx, `INSERT INTO lease_devices (account_id, device_id, peer_key) VALUES ($1, $2, $3)`,
		request.AccountID, request.DeviceID, request.PeerKey)
	if err != nil {
		return deviceKeyError(err)
	}
	return retainDeviceKey(ctx, tx, request)
}

// A retired key remains owned by its original account and device.
func retainDeviceKey(ctx context.Context, tx pgx.Tx, request leases.Request) error {
	result, err := tx.Exec(ctx, `
		INSERT INTO lease_device_keys (peer_key, account_id, device_id) VALUES ($1,$2,$3)
		ON CONFLICT (peer_key) DO UPDATE SET peer_key=excluded.peer_key
		WHERE lease_device_keys.account_id=excluded.account_id AND lease_device_keys.device_id=excluded.device_id
	`, request.PeerKey, request.AccountID, request.DeviceID)
	if err == nil && result.RowsAffected() != 1 {
		return leases.ErrConflict
	}
	return err
}

func deviceKeyError(err error) error {
	var duplicate *pgconn.PgError
	if errors.As(err, &duplicate) && duplicate.Code == "23505" {
		return leases.ErrConflict
	}
	return err
}

func saveWindow(ctx context.Context, tx pgx.Tx, request leases.Request, binding leases.Binding,
	id string, end time.Time, remaining int) error {
	if request.Action == "start" {
		if _, err := tx.Exec(ctx, `
			INSERT INTO route_sessions (session_id, account_id, device_id, relay_id, peer_address, binding, until_at)
			VALUES ($1, $2, $3, $4, $5, $6, $7)
		`, id, request.AccountID, request.DeviceID, binding.Node, binding.Address, binding, end); err != nil {
			return err
		}
	} else if _, err := tx.Exec(ctx, `UPDATE route_sessions SET until_at=$2 WHERE session_id=$1`, id, end); err != nil {
		return err
	}
	_, err := tx.Exec(ctx, `UPDATE lease_accounts SET free_remaining=$2 WHERE account_id=$1`, request.AccountID, remaining)
	return err
}

func newSessionID() string {
	var value [16]byte
	rand.Read(value[:])
	value[6] = (value[6] & 0x0f) | 0x40
	value[8] = (value[8] & 0x3f) | 0x80
	return fmt.Sprintf("%x-%x-%x-%x-%x", value[:4], value[4:6], value[6:8], value[8:10], value[10:])
}

func (r *Registry) RecordLeaseReceipt(ctx context.Context, relayID string, receipt leases.Receipt) error {
	if !receipt.Valid() {
		return leases.ErrConflict
	}
	var updated bool
	err := r.db.QueryRow(ctx, `
		WITH accepted AS (
			UPDATE lease_attempts AS a SET applied_at=COALESCE(a.applied_at, clock_timestamp())
			FROM route_sessions AS s
			WHERE a.session_id=s.session_id AND s.relay_id=$1 AND s.session_id=$2
				AND a.command_sequence=$3 AND s.binding->>'policySha256'=$4
				AND a.command_action=$5
				AND (a.applied_at IS NOT NULL OR a.command_expires>clock_timestamp())
				AND ((s.stopped_at IS NULL AND $5='grant') OR (s.stopped_at IS NOT NULL AND $5='revoke'))
			RETURNING a.session_id, a.command_action, a.applied_at
		), released AS (
			UPDATE route_sessions AS s SET until_at=LEAST(s.until_at, accepted.applied_at)
			FROM accepted
			WHERE s.session_id=accepted.session_id AND accepted.command_action='revoke'
		)
		SELECT EXISTS (SELECT 1 FROM accepted)
	`, relayID, receipt.SessionID, receipt.Sequence, receipt.PolicySHA256, receipt.Action).Scan(&updated)
	if err == nil && !updated {
		return leases.ErrConflict
	}
	return err
}

func (r *Registry) LeaseStatus(ctx context.Context, id leases.Identity) (leases.Status, error) {
	var status leases.Status
	var latest *time.Time
	var stopped bool
	var now time.Time
	err := r.db.QueryRow(ctx, `
		SELECT s.session_id::text, s.until_at, s.stopped_at IS NOT NULL, clock_timestamp(),
			(SELECT max(a.command_expires) FROM lease_attempts a
			 WHERE a.session_id=s.session_id AND a.command_action='grant' AND a.applied_at IS NOT NULL)
		FROM route_sessions s WHERE s.account_id=$1 AND s.device_id=$2 AND s.session_id=$3
	`, id.AccountID, id.DeviceID, id.SessionID).Scan(&status.SessionID, &status.ReservedUntil, &stopped, &now, &latest)
	if errors.Is(err, pgx.ErrNoRows) {
		return leases.Status{}, leases.ErrConflict
	}
	if err != nil {
		return leases.Status{}, err
	}
	switch {
	case stopped && status.ReservedUntil.After(now):
		status.State = "stop_prepared"
	case stopped:
		status.State = "stopped"
	case !status.ReservedUntil.After(now):
		status.State = "expired"
	case latest != nil && latest.Add(-dataplane.DeadlineGuard).After(now):
		status.State = "ready"
		end := latest.Add(-dataplane.DeadlineGuard)
		status.ForwardingUntil = &end
	default:
		status.State = "prepared"
	}
	return status, nil
}

func (r *Registry) PendingLeaseCommands(ctx context.Context, relayID string) ([]leases.QueuedCommand, error) {
	rows, err := r.db.Query(ctx, `
		SELECT s.binding, command.result
		FROM route_sessions s
		LEFT JOIN relay_inventory n ON n.node_id=s.relay_id
		CROSS JOIN LATERAL (
			SELECT a.result, a.applied_at, a.command_expires, a.command_action, a.command_sequence
			FROM lease_attempts a WHERE a.session_id=s.session_id
			ORDER BY a.command_sequence DESC LIMIT 1
		) AS command
		WHERE s.relay_id=$1 AND s.until_at>clock_timestamp() AND command.applied_at IS NULL
			AND command.command_expires>clock_timestamp()
			AND ((s.stopped_at IS NULL AND command.command_action='grant' AND
				(n.state IS NULL OR n.state='serving' OR
				 (n.state='draining' AND command.command_expires<=n.drain_until AND n.drain_until>clock_timestamp()))) OR
				(s.stopped_at IS NOT NULL AND command.command_action='revoke'))
		ORDER BY (command.command_action='revoke') DESC, command.command_sequence LIMIT 16
	`, relayID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var commands []leases.QueuedCommand
	for rows.Next() {
		var binding leases.Binding
		var result leases.Result
		if err := rows.Scan(&binding, &result); err != nil {
			return nil, err
		}
		commands = append(commands, leases.QueuedCommand{Binding: binding, Command: result.Command})
	}
	return commands, rows.Err()
}
