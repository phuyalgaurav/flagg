package registry

import (
	"context"
	"errors"
	"time"

	"flagg.app/routing/internal/analytics"
	"flagg.app/routing/internal/dataplane"
)

const maxAnalyticsIntervals = 4096

func (r *Registry) ForwardingIntervals(ctx context.Context, accountID, sessionID string, start, end time.Time) ([]analytics.Interval, error) {
	query := `
		WITH acknowledged AS (
			SELECT s.session_id,
				GREATEST(a.applied_at, $2) AS start_at,
				LEAST(a.command_expires - $4::bigint * interval '1 microsecond', s.until_at, s.stopped_at, $3) AS end_at
			FROM route_sessions s JOIN lease_attempts a USING (session_id)
			WHERE s.account_id=$1 AND a.account_id=$1 AND s.until_at>$2
				AND s.binding->>'canary' IS DISTINCT FROM 'true'
				AND a.command_action='grant' AND a.applied_at IS NOT NULL
				AND a.applied_at<$3 AND a.command_expires>$2
	`
	args := []any{accountID, start.UTC(), end.UTC(), dataplane.DeadlineGuard.Microseconds(), maxAnalyticsIntervals + 1}
	if sessionID != "" {
		query += " AND s.session_id=$6"
		args = append(args, sessionID)
	}
	query += `
		), coverage AS (
			SELECT session_id, range_agg(tstzrange(start_at, end_at, '[)')) AS ranges
			FROM acknowledged WHERE start_at<end_at GROUP BY session_id
		)
		SELECT s.session_id::text, s.relay_id, s.binding->>'gameId', s.binding->>'platform',
			s.binding->>'gameRegion', lower(span), upper(span)
		FROM coverage c JOIN route_sessions s USING (session_id)
		CROSS JOIN LATERAL unnest(c.ranges) AS span
		LIMIT $5
	`

	rows, err := r.db.Query(ctx, query, args...)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var intervals []analytics.Interval
	for rows.Next() {
		var entry analytics.Interval
		if err := rows.Scan(&entry.ID, &entry.RelayID, &entry.GameID, &entry.Platform,
			&entry.GameRegion, &entry.Start, &entry.End); err != nil {
			return nil, err
		}
		if len(intervals) == maxAnalyticsIntervals {
			return nil, errors.New("analytics interval limit exceeded")
		}
		intervals = append(intervals, entry)
	}
	return intervals, rows.Err()
}
