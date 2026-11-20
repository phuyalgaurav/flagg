CREATE TABLE IF NOT EXISTS relay_presence (
    node_id text PRIMARY KEY,
    last_seen timestamptz NOT NULL
);

CREATE TABLE IF NOT EXISTS relay_forwarding (
    node_id text PRIMARY KEY,
    is_ready boolean NOT NULL,
    reported_at timestamptz NOT NULL
);
