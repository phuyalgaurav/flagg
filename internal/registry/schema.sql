CREATE TABLE IF NOT EXISTS relay_presence (
    node_id text PRIMARY KEY,
    last_seen timestamptz NOT NULL
);
