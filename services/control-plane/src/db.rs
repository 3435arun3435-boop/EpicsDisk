use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use crate::telemetry::{now_epoch_secs, redact_control_plane_secrets};
use nexadesk_client_core::connectivity::{ExtendedSessionPermissions, PowerActionKind};
use rusqlite::{
    params, Connection, ErrorCode as SqliteErrorCode, OptionalExtension, TransactionBehavior,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MIGRATION_0001: &str = include_str!("../migrations/0001_initial_control_plane.sql");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub device_id: String,
    pub host_id: String,
    pub device_name: String,
    pub device_type: String,
    pub public_identity_sha256: String,
    pub registered_at_secs: u64,
    pub last_seen_secs: u64,
    pub expires_at_secs: Option<u64>,
    pub trust_status: String,
    pub revoked: bool,
    pub permissions: ExtendedSessionPermissions,
    pub allowed_folders: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct RegisterDeviceParams {
    pub device_id: String,
    pub host_id: String,
    pub device_name: String,
    pub device_type: String,
    pub public_identity_sha256: String,
    pub now_secs: u64,
    pub expires_at_secs: Option<u64>,
    pub permissions: ExtendedSessionPermissions,
    pub allowed_folders: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingChallengeRow {
    pub challenge_id: String,
    pub host_id: String,
    pub host_name: String,
    pub lan_ip: String,
    pub host_fingerprint_sha256: String,
    pub nonce_hex: String,
    pub pin_commitment_sha256: String,
    pub issued_at_secs: u64,
    pub expires_at_secs: u64,
    pub consumed: bool,
    pub cancelled: bool,
    pub created_by_request_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRow {
    pub session_id: String,
    pub device_id: String,
    pub engine_mode: String,
    pub protocol_version: String,
    pub created_at_secs: u64,
    pub last_activity_secs: u64,
    pub expires_at_secs: u64,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTransferRow {
    pub transfer_id: String,
    pub device_id: String,
    pub session_id: String,
    pub target_path: PathBuf,
    pub staging_path: PathBuf,
    pub expected_sha256_hex: String,
    pub max_bytes: u64,
    pub received_bytes: u64,
    pub status: String,
    pub created_at_secs: u64,
    pub updated_at_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerTokenRow {
    pub token_hash_hex: String,
    pub device_id: String,
    pub session_id: String,
    pub action: PowerActionKind,
    pub issued_at_secs: u64,
    pub expires_at_secs: u64,
    pub consumed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEventRow {
    pub id: i64,
    pub timestamp_secs: u64,
    pub request_id: String,
    pub correlation_id: String,
    pub actor_device_id: Option<String>,
    pub event_type: String,
    pub outcome: String,
    pub detail: String,
}

pub struct ControlPlaneDb {
    conn: Mutex<Connection>,
}

impl ControlPlaneDb {
    /// Opens or creates the SQLite database with strict WAL/foreign-key pragmas, runs pending
    /// migrations atomically, and invalidates stale unconsumed ephemeral challenges on startup.
    pub fn open(path: &Path) -> Result<Self, ControlPlaneError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                ControlPlaneError::new(
                    ControlPlaneErrorCode::DatabaseError,
                    format!("Failed to create database directory: {e}"),
                )
            })?;
        }

        let mut conn = Connection::open(path).map_err(map_sqlite_err)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(map_sqlite_err)?;

        Self::run_migrations(&mut conn)?;
        // Any in-flight ephemeral PIN challenges from a prior process cannot be verified safely
        // after restart because raw PINs are never persisted to disk.
        conn.execute(
            "UPDATE pairing_challenges SET cancelled = 1 WHERE consumed = 0 AND cancelled = 0",
            [],
        )
        .map_err(map_sqlite_err)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn run_migrations(conn: &mut Connection) -> Result<(), ControlPlaneError> {
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                applied_at_secs INTEGER NOT NULL
            );",
        )
        .map_err(map_sqlite_err)?;

        let applied: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )
            .map_err(map_sqlite_err)?;
        if applied == 0 {
            tx.execute_batch(MIGRATION_0001).map_err(map_sqlite_err)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, applied_at_secs) VALUES (1, '0001_initial_control_plane', ?1)",
                params![now_epoch_secs() as i64],
            )
            .map_err(map_sqlite_err)?;
        }
        tx.commit().map_err(map_sqlite_err)?;
        Ok(())
    }

    pub fn schema_version(&self) -> Result<u32, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let v: Option<i64> = guard
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })
            .map_err(map_sqlite_err)?;
        Ok(v.unwrap_or(0) as u32)
    }

    pub fn register_device(
        &self,
        params_in: RegisterDeviceParams,
    ) -> Result<DeviceRecord, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        let record = insert_device_tx(&tx, &params_in)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(record)
    }

    pub fn get_device(&self, device_id: &str) -> Result<Option<DeviceRecord>, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        guard
            .query_row(
                "SELECT device_id, host_id, device_name, device_type, public_identity_sha256,
                        registered_at_secs, last_seen_secs, expires_at_secs, trust_status, revoked,
                        perm_view, perm_input, perm_audio, perm_files, perm_clipboard,
                        perm_gamepad, perm_system_actions, allowed_folders_json
                 FROM devices WHERE device_id = ?1",
                params![device_id],
                row_to_device,
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    pub fn list_devices(&self) -> Result<Vec<DeviceRecord>, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let mut stmt = guard
            .prepare(
                "SELECT device_id, host_id, device_name, device_type, public_identity_sha256,
                        registered_at_secs, last_seen_secs, expires_at_secs, trust_status, revoked,
                        perm_view, perm_input, perm_audio, perm_files, perm_clipboard,
                        perm_gamepad, perm_system_actions, allowed_folders_json
                 FROM devices ORDER BY registered_at_secs ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt.query_map([], row_to_device).map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }

    pub fn update_device_permissions(
        &self,
        device_id: &str,
        perms: &ExtendedSessionPermissions,
        allowed_folders: &[PathBuf],
    ) -> Result<DeviceRecord, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        let folders_json = serde_json::to_string(allowed_folders).map_err(|e| {
            ControlPlaneError::new(ControlPlaneErrorCode::BadRequest, e.to_string())
        })?;
        let changed = tx
            .execute(
                "UPDATE devices
                 SET perm_view = ?2, perm_input = ?3, perm_audio = ?4, perm_files = ?5,
                     perm_clipboard = ?6, perm_gamepad = ?7, perm_system_actions = ?8,
                     allowed_folders_json = ?9
                 WHERE device_id = ?1 AND revoked = 0",
                params![
                    device_id,
                    perms.view as i64,
                    perms.input as i64,
                    perms.audio as i64,
                    perms.files as i64,
                    perms.clipboard as i64,
                    perms.gamepad as i64,
                    perms.system_actions as i64,
                    folders_json,
                ],
            )
            .map_err(map_sqlite_err)?;
        if changed == 0 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::NotFound,
                "Device not found or already revoked",
            ));
        }
        let updated = tx
            .query_row(
                "SELECT device_id, host_id, device_name, device_type, public_identity_sha256,
                        registered_at_secs, last_seen_secs, expires_at_secs, trust_status, revoked,
                        perm_view, perm_input, perm_audio, perm_files, perm_clipboard,
                        perm_gamepad, perm_system_actions, allowed_folders_json
                 FROM devices WHERE device_id = ?1",
                params![device_id],
                row_to_device,
            )
            .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(updated)
    }

    /// Atomically revokes a device, clears granted folders, and revokes all active sessions.
    pub fn revoke_device(&self, device_id: &str) -> Result<bool, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        let changed = tx
            .execute(
                "UPDATE devices
                 SET revoked = 1, trust_status = 'revoked', allowed_folders_json = '[]',
                     perm_files = 0, perm_clipboard = 0, perm_system_actions = 0
                 WHERE device_id = ?1",
                params![device_id],
            )
            .map_err(map_sqlite_err)?;
        if changed > 0 {
            tx.execute(
                "UPDATE sessions SET state = 'revoked' WHERE device_id = ?1 AND state = 'active'",
                params![device_id],
            )
            .map_err(map_sqlite_err)?;
            tx.execute(
                "UPDATE file_transfers SET status = 'cancelled' WHERE device_id = ?1 AND status = 'authorized'",
                params![device_id],
            )
            .map_err(map_sqlite_err)?;
        }
        tx.commit().map_err(map_sqlite_err)?;
        Ok(changed > 0)
    }

    pub fn create_pairing_challenge(
        &self,
        row: &PairingChallengeRow,
    ) -> Result<(), ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        tx.execute(
            "INSERT INTO pairing_challenges (
                challenge_id, host_id, host_name, lan_ip, host_fingerprint_sha256,
                nonce_hex, pin_commitment_sha256, issued_at_secs, expires_at_secs,
                consumed, cancelled, created_by_request_id
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, 0, ?10)",
            params![
                row.challenge_id,
                row.host_id,
                row.host_name,
                row.lan_ip,
                row.host_fingerprint_sha256,
                row.nonce_hex,
                row.pin_commitment_sha256,
                row.issued_at_secs as i64,
                row.expires_at_secs as i64,
                row.created_by_request_id,
            ],
        )
        .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(())
    }

    pub fn get_pairing_challenge(
        &self,
        challenge_id: &str,
    ) -> Result<Option<PairingChallengeRow>, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        guard
            .query_row(
                "SELECT challenge_id, host_id, host_name, lan_ip, host_fingerprint_sha256,
                        nonce_hex, pin_commitment_sha256, issued_at_secs, expires_at_secs,
                        consumed, cancelled, created_by_request_id
                 FROM pairing_challenges WHERE challenge_id = ?1",
                params![challenge_id],
                |r| {
                    Ok(PairingChallengeRow {
                        challenge_id: r.get(0)?,
                        host_id: r.get(1)?,
                        host_name: r.get(2)?,
                        lan_ip: r.get(3)?,
                        host_fingerprint_sha256: r.get(4)?,
                        nonce_hex: r.get(5)?,
                        pin_commitment_sha256: r.get(6)?,
                        issued_at_secs: r.get::<_, i64>(7)? as u64,
                        expires_at_secs: r.get::<_, i64>(8)? as u64,
                        consumed: r.get::<_, i64>(9)? != 0,
                        cancelled: r.get::<_, i64>(10)? != 0,
                        created_by_request_id: r.get(11)?,
                    })
                },
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    pub fn cancel_pairing_challenge(&self, challenge_id: &str) -> Result<bool, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let changed = guard
            .execute(
                "UPDATE pairing_challenges SET cancelled = 1 WHERE challenge_id = ?1 AND consumed = 0",
                params![challenge_id],
            )
            .map_err(map_sqlite_err)?;
        Ok(changed > 0)
    }

    /// Atomically consumes a challenge, registers a trusted device, and opens its initial session.
    pub fn consume_challenge_register_and_open_session(
        &self,
        challenge_id: &str,
        now_secs: u64,
        device: RegisterDeviceParams,
        session: &SessionRow,
        token_hash_hex: &str,
    ) -> Result<DeviceRecord, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;

        let updated = tx
            .execute(
                "UPDATE pairing_challenges
                 SET consumed = 1
                 WHERE challenge_id = ?1 AND consumed = 0 AND cancelled = 0 AND expires_at_secs >= ?2",
                params![challenge_id, now_secs as i64],
            )
            .map_err(map_sqlite_err)?;
        if updated == 0 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Conflict,
                "Pairing challenge expired, cancelled, or already consumed",
            ));
        }

        let dev = insert_device_tx(&tx, &device)?;
        insert_session_tx(&tx, session, token_hash_hex)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(dev)
    }

    pub fn create_session(
        &self,
        session: &SessionRow,
        token_hash_hex: &str,
    ) -> Result<(), ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        insert_session_tx(&tx, session, token_hash_hex)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Validates bearer token hash against active non-expired session AND active non-revoked device.
    pub fn authenticate_session_token(
        &self,
        token_hash_hex: &str,
        now_secs: u64,
    ) -> Result<(DeviceRecord, SessionRow), ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;

        let found: Option<(DeviceRecord, SessionRow)> = tx
            .query_row(
                "SELECT d.device_id, d.host_id, d.device_name, d.device_type, d.public_identity_sha256,
                        d.registered_at_secs, d.last_seen_secs, d.expires_at_secs, d.trust_status, d.revoked,
                        d.perm_view, d.perm_input, d.perm_audio, d.perm_files, d.perm_clipboard,
                        d.perm_gamepad, d.perm_system_actions, d.allowed_folders_json,
                        s.session_id, s.device_id, s.engine_mode, s.protocol_version,
                        s.created_at_secs, s.last_activity_secs, s.expires_at_secs, s.state
                 FROM sessions s
                 INNER JOIN devices d ON d.device_id = s.device_id
                 WHERE s.token_hash_hex = ?1",
                params![token_hash_hex],
                |r| {
                    let dev = DeviceRecord {
                        device_id: r.get(0)?,
                        host_id: r.get(1)?,
                        device_name: r.get(2)?,
                        device_type: r.get(3)?,
                        public_identity_sha256: r.get(4)?,
                        registered_at_secs: r.get::<_, i64>(5)? as u64,
                        last_seen_secs: r.get::<_, i64>(6)? as u64,
                        expires_at_secs: r.get::<_, Option<i64>>(7)?.map(|v| v as u64),
                        trust_status: r.get(8)?,
                        revoked: r.get::<_, i64>(9)? != 0,
                        permissions: ExtendedSessionPermissions {
                            view: r.get::<_, i64>(10)? != 0,
                            input: r.get::<_, i64>(11)? != 0,
                            audio: r.get::<_, i64>(12)? != 0,
                            files: r.get::<_, i64>(13)? != 0,
                            clipboard: r.get::<_, i64>(14)? != 0,
                            gamepad: r.get::<_, i64>(15)? != 0,
                            system_actions: r.get::<_, i64>(16)? != 0,
                        },
                        allowed_folders: serde_json::from_str(&r.get::<_, String>(17)?)
                            .unwrap_or_default(),
                    };
                    let sess = SessionRow {
                        session_id: r.get(18)?,
                        device_id: r.get(19)?,
                        engine_mode: r.get(20)?,
                        protocol_version: r.get(21)?,
                        created_at_secs: r.get::<_, i64>(22)? as u64,
                        last_activity_secs: r.get::<_, i64>(23)? as u64,
                        expires_at_secs: r.get::<_, i64>(24)? as u64,
                        state: r.get(25)?,
                    };
                    Ok((dev, sess))
                },
            )
            .optional()
            .map_err(map_sqlite_err)?;

        let (dev, mut sess) = found.ok_or_else(|| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                "Invalid or unknown session token",
            )
        })?;

        if dev.revoked || dev.expires_at_secs.is_some_and(|exp| now_secs > exp) {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Device trust revoked or expired",
            ));
        }

        if sess.state != "active" {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                format!("Session is not active (state={})", sess.state),
            ));
        }

        if now_secs > sess.expires_at_secs {
            tx.execute(
                "UPDATE sessions SET state = 'expired' WHERE session_id = ?1",
                params![sess.session_id],
            )
            .map_err(map_sqlite_err)?;
            tx.commit().map_err(map_sqlite_err)?;
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Expired,
                "Session expired; authenticate or reconnect",
            ));
        }

        tx.execute(
            "UPDATE sessions SET last_activity_secs = ?2 WHERE session_id = ?1",
            params![sess.session_id, now_secs as i64],
        )
        .map_err(map_sqlite_err)?;
        tx.execute(
            "UPDATE devices SET last_seen_secs = ?2 WHERE device_id = ?1",
            params![dev.device_id, now_secs as i64],
        )
        .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        sess.last_activity_secs = now_secs;
        Ok((dev, sess))
    }

    pub fn disconnect_session(
        &self,
        session_id: &str,
        device_id: &str,
    ) -> Result<bool, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let changed = guard
            .execute(
                "UPDATE sessions SET state = 'disconnected' WHERE session_id = ?1 AND device_id = ?2 AND state = 'active'",
                params![session_id, device_id],
            )
            .map_err(map_sqlite_err)?;
        Ok(changed > 0)
    }

    pub fn reconnect_session(
        &self,
        session_id: &str,
        device_id: &str,
        new_token_hash_hex: &str,
        now_secs: u64,
        new_expires_at_secs: u64,
    ) -> Result<SessionRow, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;
        let changed = tx
            .execute(
                "UPDATE sessions
                 SET state = 'active', token_hash_hex = ?3, last_activity_secs = ?4, expires_at_secs = ?5
                 WHERE session_id = ?1 AND device_id = ?2 AND state IN ('active', 'disconnected')
                   AND EXISTS (SELECT 1 FROM devices d WHERE d.device_id = ?2 AND d.revoked = 0)",
                params![
                    session_id,
                    device_id,
                    new_token_hash_hex,
                    now_secs as i64,
                    new_expires_at_secs as i64
                ],
            )
            .map_err(map_sqlite_err)?;
        if changed == 0 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Cannot reconnect revoked, expired, or unknown session",
            ));
        }
        let row = tx
            .query_row(
                "SELECT session_id, device_id, engine_mode, protocol_version, created_at_secs, last_activity_secs, expires_at_secs, state
                 FROM sessions WHERE session_id = ?1",
                params![session_id],
                |r| {
                    Ok(SessionRow {
                        session_id: r.get(0)?,
                        device_id: r.get(1)?,
                        engine_mode: r.get(2)?,
                        protocol_version: r.get(3)?,
                        created_at_secs: r.get::<_, i64>(4)? as u64,
                        last_activity_secs: r.get::<_, i64>(5)? as u64,
                        expires_at_secs: r.get::<_, i64>(6)? as u64,
                        state: r.get(7)?,
                    })
                },
            )
            .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(row)
    }

    pub fn insert_file_transfer(&self, row: &FileTransferRow) -> Result<(), ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        guard
            .execute(
                "INSERT INTO file_transfers (
                    transfer_id, device_id, session_id, target_path, staging_path,
                    expected_sha256_hex, max_bytes, received_bytes, status, created_at_secs, updated_at_secs
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, 'authorized', ?8, ?9)",
                params![
                    row.transfer_id,
                    row.device_id,
                    row.session_id,
                    row.target_path.to_string_lossy().to_string(),
                    row.staging_path.to_string_lossy().to_string(),
                    row.expected_sha256_hex,
                    row.max_bytes as i64,
                    row.created_at_secs as i64,
                    row.updated_at_secs as i64,
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    pub fn get_file_transfer(
        &self,
        transfer_id: &str,
    ) -> Result<Option<FileTransferRow>, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        guard
            .query_row(
                "SELECT transfer_id, device_id, session_id, target_path, staging_path,
                        expected_sha256_hex, max_bytes, received_bytes, status, created_at_secs, updated_at_secs
                 FROM file_transfers WHERE transfer_id = ?1",
                params![transfer_id],
                |r| {
                    Ok(FileTransferRow {
                        transfer_id: r.get(0)?,
                        device_id: r.get(1)?,
                        session_id: r.get(2)?,
                        target_path: PathBuf::from(r.get::<_, String>(3)?),
                        staging_path: PathBuf::from(r.get::<_, String>(4)?),
                        expected_sha256_hex: r.get(5)?,
                        max_bytes: r.get::<_, i64>(6)? as u64,
                        received_bytes: r.get::<_, i64>(7)? as u64,
                        status: r.get(8)?,
                        created_at_secs: r.get::<_, i64>(9)? as u64,
                        updated_at_secs: r.get::<_, i64>(10)? as u64,
                    })
                },
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    pub fn update_file_transfer_status(
        &self,
        transfer_id: &str,
        status: &str,
        received_bytes: u64,
        updated_at_secs: u64,
    ) -> Result<bool, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let changed = guard
            .execute(
                "UPDATE file_transfers
                 SET status = ?2, received_bytes = ?3, updated_at_secs = ?4
                 WHERE transfer_id = ?1 AND status = 'authorized'",
                params![
                    transfer_id,
                    status,
                    received_bytes as i64,
                    updated_at_secs as i64
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(changed > 0)
    }

    pub fn issue_power_token(&self, row: &PowerTokenRow) -> Result<(), ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let action_str = power_kind_str(row.action);
        guard
            .execute(
                "INSERT INTO power_action_tokens (
                    token_hash_hex, device_id, session_id, action_kind, issued_at_secs, expires_at_secs, consumed
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                params![
                    row.token_hash_hex,
                    row.device_id,
                    row.session_id,
                    action_str,
                    row.issued_at_secs as i64,
                    row.expires_at_secs as i64,
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Atomically consumes a single-use, unexpired power confirmation token scoped to `device_id`.
    pub fn consume_power_token(
        &self,
        token_hash_hex: &str,
        device_id: &str,
        now_secs: u64,
    ) -> Result<PowerActionKind, ControlPlaneError> {
        let mut guard = self.conn.lock().expect("db lock");
        let tx = guard
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite_err)?;

        let row: Option<(String, String, i64, i64)> = tx
            .query_row(
                "SELECT device_id, action_kind, expires_at_secs, consumed
                 FROM power_action_tokens WHERE token_hash_hex = ?1",
                params![token_hash_hex],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(map_sqlite_err)?;

        let (owner_device, action_raw, exp, consumed) = row.ok_or_else(|| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Invalid or unknown power confirmation token",
            )
        })?;

        if owner_device != device_id || consumed != 0 || now_secs > exp as u64 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Power confirmation token expired, already used, or belongs to another device",
            ));
        }

        let updated = tx
            .execute(
                "UPDATE power_action_tokens SET consumed = 1 WHERE token_hash_hex = ?1 AND consumed = 0",
                params![token_hash_hex],
            )
            .map_err(map_sqlite_err)?;
        if updated == 0 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Conflict,
                "Power confirmation token already consumed",
            ));
        }
        tx.commit().map_err(map_sqlite_err)?;

        match action_raw.as_str() {
            "Sleep" => Ok(PowerActionKind::Sleep),
            "RestartHost" => Ok(PowerActionKind::RestartHost),
            "ShutdownHost" => Ok(PowerActionKind::ShutdownHost),
            _ => Err(ControlPlaneError::new(
                ControlPlaneErrorCode::DatabaseError,
                "Corrupt power action kind in DB",
            )),
        }
    }

    pub fn append_audit_event(
        &self,
        request_id: &str,
        correlation_id: &str,
        actor_device_id: Option<&str>,
        event_type: &str,
        outcome: &str,
        detail: &str,
    ) -> Result<(), ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        guard
            .execute(
                "INSERT INTO audit_log (timestamp_secs, request_id, correlation_id, actor_device_id, event_type, outcome, detail)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    now_epoch_secs() as i64,
                    request_id,
                    correlation_id,
                    actor_device_id,
                    event_type,
                    outcome,
                    redact_control_plane_secrets(detail),
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    pub fn list_audit_events(&self, limit: usize) -> Result<Vec<AuditEventRow>, ControlPlaneError> {
        let guard = self.conn.lock().expect("db lock");
        let mut stmt = guard
            .prepare(
                "SELECT id, timestamp_secs, request_id, correlation_id, actor_device_id, event_type, outcome, detail
                 FROM audit_log ORDER BY id DESC LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![limit.min(500) as i64], |r| {
                Ok(AuditEventRow {
                    id: r.get(0)?,
                    timestamp_secs: r.get::<_, i64>(1)? as u64,
                    request_id: r.get(2)?,
                    correlation_id: r.get(3)?,
                    actor_device_id: r.get(4)?,
                    event_type: r.get(5)?,
                    outcome: r.get(6)?,
                    detail: r.get(7)?,
                })
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }
}

fn insert_device_tx(
    tx: &rusqlite::Transaction<'_>,
    p: &RegisterDeviceParams,
) -> Result<DeviceRecord, ControlPlaneError> {
    let folders_json = serde_json::to_string(&p.allowed_folders)
        .map_err(|e| ControlPlaneError::new(ControlPlaneErrorCode::BadRequest, e.to_string()))?;
    tx.execute(
        "INSERT INTO devices (
            device_id, host_id, device_name, device_type, public_identity_sha256,
            registered_at_secs, last_seen_secs, expires_at_secs, trust_status, revoked,
            perm_view, perm_input, perm_audio, perm_files, perm_clipboard,
            perm_gamepad, perm_system_actions, allowed_folders_json
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'trusted', 0, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            p.device_id,
            p.host_id,
            p.device_name,
            p.device_type,
            p.public_identity_sha256,
            p.now_secs as i64,
            p.now_secs as i64,
            p.expires_at_secs.map(|v| v as i64),
            p.permissions.view as i64,
            p.permissions.input as i64,
            p.permissions.audio as i64,
            p.permissions.files as i64,
            p.permissions.clipboard as i64,
            p.permissions.gamepad as i64,
            p.permissions.system_actions as i64,
            folders_json,
        ],
    )
    .map_err(map_sqlite_err)?;

    Ok(DeviceRecord {
        device_id: p.device_id.clone(),
        host_id: p.host_id.clone(),
        device_name: p.device_name.clone(),
        device_type: p.device_type.clone(),
        public_identity_sha256: p.public_identity_sha256.clone(),
        registered_at_secs: p.now_secs,
        last_seen_secs: p.now_secs,
        expires_at_secs: p.expires_at_secs,
        trust_status: "trusted".to_string(),
        revoked: false,
        permissions: p.permissions.clone(),
        allowed_folders: p.allowed_folders.clone(),
    })
}

fn insert_session_tx(
    tx: &rusqlite::Transaction<'_>,
    s: &SessionRow,
    token_hash_hex: &str,
) -> Result<(), ControlPlaneError> {
    tx.execute(
        "INSERT INTO sessions (
            session_id, device_id, token_hash_hex, engine_mode, protocol_version,
            created_at_secs, last_activity_secs, expires_at_secs, state
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            s.session_id,
            s.device_id,
            token_hash_hex,
            s.engine_mode,
            s.protocol_version,
            s.created_at_secs as i64,
            s.last_activity_secs as i64,
            s.expires_at_secs as i64,
            s.state,
        ],
    )
    .map_err(map_sqlite_err)?;
    Ok(())
}

fn row_to_device(r: &rusqlite::Row<'_>) -> rusqlite::Result<DeviceRecord> {
    Ok(DeviceRecord {
        device_id: r.get(0)?,
        host_id: r.get(1)?,
        device_name: r.get(2)?,
        device_type: r.get(3)?,
        public_identity_sha256: r.get(4)?,
        registered_at_secs: r.get::<_, i64>(5)? as u64,
        last_seen_secs: r.get::<_, i64>(6)? as u64,
        expires_at_secs: r.get::<_, Option<i64>>(7)?.map(|v| v as u64),
        trust_status: r.get(8)?,
        revoked: r.get::<_, i64>(9)? != 0,
        permissions: ExtendedSessionPermissions {
            view: r.get::<_, i64>(10)? != 0,
            input: r.get::<_, i64>(11)? != 0,
            audio: r.get::<_, i64>(12)? != 0,
            files: r.get::<_, i64>(13)? != 0,
            clipboard: r.get::<_, i64>(14)? != 0,
            gamepad: r.get::<_, i64>(15)? != 0,
            system_actions: r.get::<_, i64>(16)? != 0,
        },
        allowed_folders: serde_json::from_str(&r.get::<_, String>(17)?).unwrap_or_default(),
    })
}

fn power_kind_str(kind: PowerActionKind) -> &'static str {
    match kind {
        PowerActionKind::Sleep => "Sleep",
        PowerActionKind::RestartHost => "RestartHost",
        PowerActionKind::ShutdownHost => "ShutdownHost",
    }
}

fn map_sqlite_err(err: rusqlite::Error) -> ControlPlaneError {
    if let rusqlite::Error::SqliteFailure(sqlite_err, _) = &err {
        if matches!(
            sqlite_err.code,
            SqliteErrorCode::ConstraintViolation | SqliteErrorCode::TypeMismatch
        ) {
            return ControlPlaneError::new(
                ControlPlaneErrorCode::Conflict,
                format!("Database constraint violation: {err}"),
            );
        }
    }
    ControlPlaneError::new(
        ControlPlaneErrorCode::DatabaseError,
        format!("SQLite persistence error: {err}"),
    )
}
