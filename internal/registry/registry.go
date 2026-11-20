package registry

import (
	"context"
	_ "embed"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
)

//go:embed schema.sql
var schema string

type Registry struct {
	db *pgxpool.Pool
}

func Open(ctx context.Context, databaseURL string) (*Registry, error) {
	config, err := pgxpool.ParseConfig(databaseURL)
	if err != nil {
		return nil, err
	}
	config.MaxConns = 8
	pool, err := pgxpool.NewWithConfig(ctx, config)
	if err != nil {
		return nil, err
	}
	return &Registry{db: pool}, nil
}

func (r *Registry) Ping(ctx context.Context) error {
	return r.db.Ping(ctx)
}

func (r *Registry) Close() {
	r.db.Close()
}

func (r *Registry) Migrate(ctx context.Context) error {
	_, err := r.db.Exec(ctx, schema)
	return err
}

func (r *Registry) Record(ctx context.Context, nodeID string) error {
	_, err := r.db.Exec(ctx, `
		INSERT INTO relay_presence (node_id, last_seen)
		VALUES ($1, clock_timestamp())
		ON CONFLICT (node_id) DO UPDATE SET last_seen = GREATEST(relay_presence.last_seen, EXCLUDED.last_seen)
	`, nodeID)
	return err
}

func (r *Registry) Fresh(ctx context.Context) (map[string]bool, error) {
	return r.recentNodes(ctx, `
		SELECT node_id FROM relay_presence WHERE last_seen >= clock_timestamp() - interval '15 seconds'
	`)
}

func (r *Registry) RecordForwarding(ctx context.Context, nodeID string, ready bool) error {
	_, err := r.db.Exec(ctx, `
		INSERT INTO relay_forwarding (node_id, is_ready, reported_at)
		VALUES ($1, $2, clock_timestamp())
		ON CONFLICT (node_id) DO UPDATE SET is_ready = EXCLUDED.is_ready, reported_at = EXCLUDED.reported_at
		WHERE relay_forwarding.reported_at <= EXCLUDED.reported_at
	`, nodeID, ready)
	return err
}

func (r *Registry) FreshForwarding(ctx context.Context) (map[string]bool, error) {
	return r.recentNodes(ctx, `
		SELECT node_id FROM relay_forwarding
		WHERE is_ready AND reported_at >= clock_timestamp() - interval '10 seconds'
	`)
}

func (r *Registry) RecordPolicy(ctx context.Context, id, digest string) error {
	_, err := r.db.Exec(ctx, `
		INSERT INTO relay_policy_presence (node_id,policy_hash,reported_at) VALUES ($1,$2,clock_timestamp())
		ON CONFLICT (node_id) DO UPDATE SET policy_hash=EXCLUDED.policy_hash, reported_at=EXCLUDED.reported_at
		WHERE relay_policy_presence.policy_hash<>EXCLUDED.policy_hash OR
			relay_policy_presence.reported_at<clock_timestamp()-interval '2 seconds'
	`, id, digest)
	return err
}

func (r *Registry) PolicyReady(ctx context.Context, id, digest string) (bool, error) {
	var ready bool
	err := r.db.QueryRow(ctx, `
		SELECT EXISTS (SELECT 1 FROM relay_policy_presence WHERE node_id=$1 AND policy_hash=$2
			AND reported_at>=clock_timestamp()-interval '8 seconds')
	`, id, digest).Scan(&ready)
	return ready, err
}

func (r *Registry) PublishDestinations(ctx context.Context, node string, observed time.Time, envelope []byte) error {
	_, err := r.db.Exec(ctx, `
		INSERT INTO relay_destination_snapshots (node_id, observed_at, envelope) VALUES ($1, $2, $3)
		ON CONFLICT (node_id) DO UPDATE SET observed_at=EXCLUDED.observed_at, envelope=EXCLUDED.envelope
		WHERE EXCLUDED.observed_at > relay_destination_snapshots.observed_at
	`, node, observed, envelope)
	return err
}

func (r *Registry) DestinationSnapshot(ctx context.Context, node string) ([]byte, error) {
	var envelope []byte
	err := r.db.QueryRow(ctx, `
		SELECT (SELECT envelope FROM relay_destination_snapshots WHERE node_id=$1)
	`, node).Scan(&envelope)
	return envelope, err
}

func (r *Registry) recentNodes(ctx context.Context, query string) (map[string]bool, error) {
	rows, err := r.db.Query(ctx, query)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	fresh := make(map[string]bool)
	for rows.Next() {
		var nodeID string
		if err := rows.Scan(&nodeID); err != nil {
			return nil, err
		}
		fresh[nodeID] = true
	}
	return fresh, rows.Err()
}
