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
