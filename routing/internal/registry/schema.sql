CREATE TABLE IF NOT EXISTS relay_presence (
    node_id text PRIMARY KEY,
    last_seen timestamptz NOT NULL
);

CREATE TABLE IF NOT EXISTS relay_forwarding (
    node_id text PRIMARY KEY,
    is_ready boolean NOT NULL,
    reported_at timestamptz NOT NULL
);

CREATE TABLE IF NOT EXISTS relay_policy_presence (
    node_id text PRIMARY KEY,
    policy_hash text NOT NULL,
    reported_at timestamptz NOT NULL
);

CREATE TABLE IF NOT EXISTS relay_destination_snapshots (
    node_id text PRIMARY KEY,
    observed_at timestamptz NOT NULL,
    envelope bytea NOT NULL
);

CREATE SEQUENCE IF NOT EXISTS relay_permit_sequence AS bigint;

CREATE TABLE IF NOT EXISTS lease_accounts (
    account_id uuid PRIMARY KEY,
    free_remaining integer NOT NULL DEFAULT 3600 CHECK (free_remaining BETWEEN 0 AND 3600)
);

CREATE TABLE IF NOT EXISTS lease_devices (
    account_id uuid NOT NULL REFERENCES lease_accounts(account_id),
    device_id uuid NOT NULL,
    peer_key text NOT NULL UNIQUE,
    PRIMARY KEY (account_id, device_id)
);

CREATE TABLE IF NOT EXISTS lease_device_keys (
    peer_key text PRIMARY KEY,
    account_id uuid NOT NULL,
    device_id uuid NOT NULL,
    FOREIGN KEY (account_id, device_id) REFERENCES lease_devices(account_id, device_id)
);

INSERT INTO lease_device_keys (peer_key, account_id, device_id)
SELECT peer_key, account_id, device_id FROM lease_devices
ON CONFLICT (peer_key) DO NOTHING;

CREATE TABLE IF NOT EXISTS lease_peer_locks (
    relay_id text NOT NULL,
    peer_address inet NOT NULL,
    PRIMARY KEY (relay_id, peer_address)
);

CREATE TABLE IF NOT EXISTS relay_peer_allocations (
    relay_id text NOT NULL,
    peer_key text NOT NULL,
    peer_address inet NOT NULL,
    PRIMARY KEY (relay_id, peer_key),
    UNIQUE (relay_id, peer_address)
);

CREATE TABLE IF NOT EXISTS route_sessions (
    session_id uuid PRIMARY KEY,
    account_id uuid NOT NULL,
    device_id uuid NOT NULL,
    relay_id text NOT NULL,
    peer_address inet NOT NULL,
    binding jsonb NOT NULL,
    until_at timestamptz NOT NULL,
    stopped_at timestamptz,
    FOREIGN KEY (account_id, device_id) REFERENCES lease_devices(account_id, device_id)
);

CREATE INDEX IF NOT EXISTS route_sessions_by_account ON route_sessions (account_id, until_at);
CREATE INDEX IF NOT EXISTS route_sessions_by_peer ON route_sessions (relay_id, peer_address, until_at);

CREATE TABLE IF NOT EXISTS lease_attempts (
    account_id uuid NOT NULL REFERENCES lease_accounts(account_id),
    request_id uuid NOT NULL,
    session_id uuid NOT NULL REFERENCES route_sessions(session_id),
    request_hash text NOT NULL,
    command_sequence bigint NOT NULL UNIQUE,
    command_action text NOT NULL CHECK (command_action IN ('grant','revoke')),
    command_expires timestamptz NOT NULL,
    applied_at timestamptz,
    result jsonb NOT NULL,
    PRIMARY KEY (account_id, request_id)
);

CREATE INDEX IF NOT EXISTS lease_attempts_by_session ON lease_attempts (session_id, command_sequence DESC);

CREATE TABLE IF NOT EXISTS relay_inventory (
    node_id text PRIMARY KEY CHECK (node_id ~ '^[a-z][a-z0-9-]{0,31}$'),
    metadata jsonb NOT NULL,
    state text NOT NULL DEFAULT 'registered' CHECK (state IN ('registered','serving','draining','quarantined','retired')),
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0),
    drain_until timestamptz,
    CHECK ((state = 'draining') = (drain_until IS NOT NULL))
);

CREATE UNIQUE INDEX IF NOT EXISTS relay_inventory_logical_generation
    ON relay_inventory ((COALESCE(NULLIF(metadata->>'stableId',''),node_id)),
        ((COALESCE(NULLIF(metadata->>'generation',''),'1'))::bigint));

CREATE TABLE IF NOT EXISTS relay_credentials (
    digest bytea PRIMARY KEY CHECK (octet_length(digest) = 32),
    node_id text NOT NULL REFERENCES relay_inventory(node_id),
    role text NOT NULL CHECK (role IN ('agent','probe')),
    UNIQUE (node_id, role)
);

CREATE TABLE IF NOT EXISTS relay_enrollment (
    node_id text PRIMARY KEY REFERENCES relay_inventory(node_id),
    digest bytea NOT NULL UNIQUE CHECK (octet_length(digest) = 32),
    expires_at timestamptz NOT NULL,
    consumed_at timestamptz
);

CREATE TABLE IF NOT EXISTS relay_lifecycle_events (
    node_id text NOT NULL REFERENCES relay_inventory(node_id),
    revision bigint NOT NULL,
    state text NOT NULL,
    drain_until timestamptz,
    actor text NOT NULL,
    changed_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (node_id, revision)
);

CREATE TABLE IF NOT EXISTS relay_approval_release (
    singleton boolean PRIMARY KEY CHECK (singleton),
    edition bigint NOT NULL CHECK (edition > 0),
    envelope bytea NOT NULL CHECK (octet_length(envelope) BETWEEN 1 AND 1048576),
    actor text NOT NULL,
    published_at timestamptz NOT NULL DEFAULT clock_timestamp()
);

CREATE TABLE IF NOT EXISTS route_attempt_plans (
    attempt_id uuid PRIMARY KEY,
    account_id uuid NOT NULL,
    device_id uuid NOT NULL,
    request_id uuid NOT NULL,
    request_hash bytea NOT NULL,
    plan jsonb NOT NULL,
    resolved jsonb,
    valid_until timestamptz NOT NULL,
    UNIQUE (account_id, device_id, request_id)
);

ALTER TABLE route_attempt_plans ADD COLUMN IF NOT EXISTS resolved jsonb;
ALTER TABLE route_attempt_plans ADD COLUMN IF NOT EXISTS followup jsonb;
CREATE INDEX IF NOT EXISTS route_attempt_plans_account ON route_attempt_plans(account_id, valid_until);
CREATE INDEX IF NOT EXISTS route_attempt_plans_expiry ON route_attempt_plans(valid_until);

CREATE TABLE IF NOT EXISTS route_decisions (
    token_digest bytea PRIMARY KEY CHECK (octet_length(token_digest)=32),
    attempt_id uuid NOT NULL UNIQUE REFERENCES route_attempt_plans(attempt_id) ON DELETE CASCADE,
    decision jsonb NOT NULL,
    valid_until timestamptz NOT NULL,
    consumed_by uuid
);

CREATE TABLE IF NOT EXISTS relay_comparison_commands (
    probe_id uuid PRIMARY KEY,
    attempt_id uuid NOT NULL REFERENCES route_attempt_plans(attempt_id) ON DELETE CASCADE,
    relay_id text NOT NULL REFERENCES relay_inventory(node_id),
    binding jsonb NOT NULL,
    permit jsonb NOT NULL,
    command_sequence bigint UNIQUE NOT NULL,
    expires_at timestamptz NOT NULL,
    applied_at timestamptz
);

ALTER TABLE relay_comparison_commands ADD COLUMN IF NOT EXISTS round smallint NOT NULL DEFAULT 1 CHECK (round IN (1, 2));

CREATE INDEX IF NOT EXISTS relay_comparison_commands_pending
    ON relay_comparison_commands(relay_id, expires_at) WHERE applied_at IS NULL;
