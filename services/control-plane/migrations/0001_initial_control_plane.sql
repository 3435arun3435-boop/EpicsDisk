CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    applied_at_secs INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS devices (
    device_id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(device_id)) > 0),
    host_id TEXT NOT NULL CHECK (length(trim(host_id)) > 0),
    device_name TEXT NOT NULL CHECK (length(trim(device_name)) > 0),
    device_type TEXT NOT NULL CHECK (length(trim(device_type)) > 0),
    public_identity_sha256 TEXT NOT NULL CHECK (length(public_identity_sha256) = 64),
    registered_at_secs INTEGER NOT NULL CHECK (registered_at_secs >= 0),
    last_seen_secs INTEGER NOT NULL CHECK (last_seen_secs >= 0),
    expires_at_secs INTEGER,
    trust_status TEXT NOT NULL CHECK (trust_status IN ('trusted', 'revoked')),
    revoked INTEGER NOT NULL DEFAULT 0 CHECK (revoked IN (0, 1)),
    perm_view INTEGER NOT NULL DEFAULT 1 CHECK (perm_view IN (0, 1)),
    perm_input INTEGER NOT NULL DEFAULT 0 CHECK (perm_input IN (0, 1)),
    perm_audio INTEGER NOT NULL DEFAULT 1 CHECK (perm_audio IN (0, 1)),
    perm_files INTEGER NOT NULL DEFAULT 0 CHECK (perm_files IN (0, 1)),
    perm_clipboard INTEGER NOT NULL DEFAULT 0 CHECK (perm_clipboard IN (0, 1)),
    perm_gamepad INTEGER NOT NULL DEFAULT 0 CHECK (perm_gamepad IN (0, 1)),
    perm_system_actions INTEGER NOT NULL DEFAULT 0 CHECK (perm_system_actions IN (0, 1)),
    allowed_folders_json TEXT NOT NULL DEFAULT '[]',
    UNIQUE (host_id, public_identity_sha256)
);

CREATE TABLE IF NOT EXISTS pairing_challenges (
    challenge_id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(challenge_id)) > 0),
    host_id TEXT NOT NULL CHECK (length(trim(host_id)) > 0),
    host_name TEXT NOT NULL CHECK (length(trim(host_name)) > 0),
    lan_ip TEXT NOT NULL CHECK (length(trim(lan_ip)) > 0),
    host_fingerprint_sha256 TEXT NOT NULL CHECK (length(host_fingerprint_sha256) = 64),
    nonce_hex TEXT NOT NULL CHECK (length(nonce_hex) >= 16),
    pin_commitment_sha256 TEXT NOT NULL CHECK (length(pin_commitment_sha256) = 64),
    issued_at_secs INTEGER NOT NULL CHECK (issued_at_secs >= 0),
    expires_at_secs INTEGER NOT NULL CHECK (expires_at_secs >= issued_at_secs),
    consumed INTEGER NOT NULL DEFAULT 0 CHECK (consumed IN (0, 1)),
    cancelled INTEGER NOT NULL DEFAULT 0 CHECK (cancelled IN (0, 1)),
    created_by_request_id TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    session_id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(session_id)) > 0),
    device_id TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    token_hash_hex TEXT NOT NULL UNIQUE CHECK (length(token_hash_hex) = 64),
    engine_mode TEXT NOT NULL CHECK (engine_mode IN ('gaming', 'desktop')),
    protocol_version TEXT NOT NULL CHECK (length(trim(protocol_version)) > 0),
    created_at_secs INTEGER NOT NULL CHECK (created_at_secs >= 0),
    last_activity_secs INTEGER NOT NULL CHECK (last_activity_secs >= created_at_secs),
    expires_at_secs INTEGER NOT NULL CHECK (expires_at_secs >= created_at_secs),
    state TEXT NOT NULL CHECK (state IN ('active', 'disconnected', 'revoked', 'expired'))
);

CREATE INDEX IF NOT EXISTS idx_sessions_device_state ON sessions(device_id, state);

CREATE TABLE IF NOT EXISTS file_transfers (
    transfer_id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(transfer_id)) > 0),
    device_id TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    session_id TEXT NOT NULL REFERENCES sessions(session_id) ON DELETE CASCADE,
    target_path TEXT NOT NULL,
    staging_path TEXT NOT NULL,
    expected_sha256_hex TEXT NOT NULL CHECK (length(expected_sha256_hex) = 64),
    max_bytes INTEGER NOT NULL CHECK (max_bytes > 0),
    received_bytes INTEGER NOT NULL DEFAULT 0 CHECK (received_bytes >= 0),
    status TEXT NOT NULL CHECK (status IN ('authorized', 'completed', 'cancelled', 'failed')),
    created_at_secs INTEGER NOT NULL,
    updated_at_secs INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS power_action_tokens (
    token_hash_hex TEXT PRIMARY KEY NOT NULL CHECK (length(token_hash_hex) = 64),
    device_id TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    session_id TEXT NOT NULL REFERENCES sessions(session_id) ON DELETE CASCADE,
    action_kind TEXT NOT NULL CHECK (action_kind IN ('Sleep', 'RestartHost', 'ShutdownHost')),
    issued_at_secs INTEGER NOT NULL,
    expires_at_secs INTEGER NOT NULL CHECK (expires_at_secs >= issued_at_secs),
    consumed INTEGER NOT NULL DEFAULT 0 CHECK (consumed IN (0, 1))
);

CREATE TABLE IF NOT EXISTS audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp_secs INTEGER NOT NULL,
    request_id TEXT NOT NULL,
    correlation_id TEXT NOT NULL,
    actor_device_id TEXT,
    event_type TEXT NOT NULL,
    outcome TEXT NOT NULL,
    detail TEXT NOT NULL
);
