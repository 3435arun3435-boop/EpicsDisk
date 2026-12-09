//! Typed, certificate-pinned TLS Control Plane client bridge for the NexaDesk desktop shell.
//! Connects to `nexadesk-control-plane` over HTTPS with leaf SHA-256 fingerprint pinning,
//! managing pairing challenges, trusted device registry, scoped permissions, session lifecycle,
//! and audit events while keeping raw bearer credentials redacted from logs and UI error messages.

use crate::bridge::BridgeError;
use nexadesk_client_core::connectivity::QrPairingPayload;
use nexadesk_client_core::{compute_pairing_proof, sha256_hex, DeviceIdentity, PairingChallenge};
use nexadesk_control_plane::error::{ControlPlaneError, ControlPlaneErrorCode};
use nexadesk_control_plane::transport::{ControlPlaneConnectionState, ControlPlaneTlsClient};
use nexadesk_host_manager::redact_sensitive_text;
use nexadesk_host_manager::wan::{WanDiagnosticReport, WanHostPolicy, WanProfilePreset};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_TIMEOUT_MS: u64 = 5_000;
const DEFAULT_MAX_RETRIES: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneConfigInput {
    pub server_addr: String,
    pub expected_cert_sha256: String,
    pub admin_token: Option<String>,
    pub timeout_ms: Option<u64>,
    pub max_retries: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneStatusSnapshot {
    pub configured: bool,
    pub server_addr: Option<String>,
    pub cert_pin_prefix: Option<String>,
    pub connection_state: String,
    pub protocol_version: Option<String>,
    pub host_id: Option<String>,
    pub tls_configured: bool,
    pub streaming_engine_control_only: bool,
    pub public_wan_relay_active: bool,
    pub active_device_id: Option<String>,
    pub active_session_id: Option<String>,
    pub has_session_token: bool,
    pub has_admin_token: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlanePairingChallengeView {
    pub challenge_id: String,
    pub pairing_uri: String,
    pub pairing_pin: String,
    pub expires_at_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopConfirmPairingInput {
    pub pairing_uri: Option<String>,
    pub challenge_id: Option<String>,
    pub nonce_hex: Option<String>,
    pub host_id: Option<String>,
    pub host_fingerprint_sha256: Option<String>,
    pub expires_at_secs: Option<u64>,
    pub pairing_pin: String,
    pub device_id: String,
    pub device_name: String,
    pub device_type: Option<String>,
    pub engine_mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneDevicePermissionsView {
    #[serde(default)]
    pub view: bool,
    #[serde(default)]
    pub input: bool,
    #[serde(default)]
    pub audio: bool,
    #[serde(default)]
    pub files: bool,
    #[serde(default)]
    pub clipboard: bool,
    #[serde(default)]
    pub gamepad: bool,
    #[serde(default)]
    pub system_actions: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDevicePermissionsInput {
    pub admin_token: Option<String>,
    pub device_id: String,
    pub files: bool,
    pub clipboard: bool,
    pub gamepad: bool,
    pub system_actions: bool,
    #[serde(default)]
    pub allowed_folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneDeviceView {
    pub device_id: String,
    pub device_name: String,
    pub device_type: String,
    pub host_id: String,
    pub revoked: bool,
    pub registered_at_secs: u64,
    pub last_seen_secs: u64,
    pub permissions: ControlPlaneDevicePermissionsView,
    #[serde(default)]
    pub allowed_folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneSessionView {
    pub session_id: String,
    pub device_id: String,
    pub engine_mode: String,
    pub protocol_version: String,
    pub created_at_secs: u64,
    pub last_activity_secs: u64,
    pub expires_at_secs: u64,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlanePairingOutcome {
    pub device: ControlPlaneDeviceView,
    pub session: ControlPlaneSessionView,
    pub has_session_token: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneCurrentSessionView {
    pub device: ControlPlaneDeviceView,
    pub session: ControlPlaneSessionView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlPlaneAuditEventView {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub timestamp_secs: u64,
    #[serde(default)]
    pub request_id: String,
    #[serde(default)]
    pub correlation_id: String,
    #[serde(default)]
    pub actor_device_id: Option<String>,
    #[serde(default)]
    pub event_type: String,
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Debug, Clone)]
struct EndpointConfig {
    addr: SocketAddr,
    expected_cert_sha256: String,
    timeout_ms: u64,
    max_retries: u32,
}

#[derive(Default)]
struct InnerState {
    endpoint: Option<EndpointConfig>,
    admin_token: Option<String>,
    session_token: Option<String>,
    active_device_id: Option<String>,
    active_session_id: Option<String>,
    connection_state: Option<ControlPlaneConnectionState>,
    protocol_version: Option<String>,
    host_id: Option<String>,
    tls_configured: bool,
    streaming_engine_control_only: bool,
    public_wan_relay_active: bool,
    last_error: Option<String>,
}

#[derive(Clone, Default)]
pub struct DesktopControlPlaneBridge {
    inner: Arc<Mutex<InnerState>>,
}

impl std::fmt::Debug for DesktopControlPlaneBridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopControlPlaneBridge")
            .field("configured", &self.status_snapshot().configured)
            .finish()
    }
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sanitize_error_text(raw: &str, secrets: &[Option<&str>]) -> String {
    let mut sanitized = redact_sensitive_text(raw);
    for secret in secrets.iter().flatten() {
        let s = secret.trim();
        if !s.is_empty() {
            sanitized = sanitized.replace(s, "[REDACTED_SECRET]");
        }
    }
    sanitized
}

fn map_cp_error(err: ControlPlaneError, secrets: &[Option<&str>]) -> BridgeError {
    let code = match err.code {
        ControlPlaneErrorCode::Unauthorized => {
            if err.message.to_ascii_lowercase().contains("fingerprint")
                || err.message.to_ascii_lowercase().contains("certificate pin")
            {
                "certificate_pin_error"
            } else {
                "unauthorized"
            }
        }
        ControlPlaneErrorCode::Forbidden => "forbidden",
        ControlPlaneErrorCode::NotFound => "not_found",
        ControlPlaneErrorCode::BadRequest | ControlPlaneErrorCode::InvalidConfig => "bad_request",
        ControlPlaneErrorCode::Conflict => "conflict",
        ControlPlaneErrorCode::Expired => "expired",
        ControlPlaneErrorCode::RateLimited => "rate_limited",
        ControlPlaneErrorCode::PayloadTooLarge => "payload_too_large",
        ControlPlaneErrorCode::IntegrityMismatch => "integrity_mismatch",
        ControlPlaneErrorCode::DatabaseError | ControlPlaneErrorCode::InternalError => {
            if err.message.to_ascii_lowercase().contains("tcp connect") {
                "network_error"
            } else {
                "control_plane_error"
            }
        }
    };
    BridgeError::custom(code, sanitize_error_text(&err.message, secrets), false)
}

fn connection_state_label(state: Option<ControlPlaneConnectionState>) -> String {
    match state.unwrap_or(ControlPlaneConnectionState::Disconnected) {
        ControlPlaneConnectionState::Disconnected => "DISCONNECTED",
        ControlPlaneConnectionState::Connecting => "CONNECTING",
        ControlPlaneConnectionState::Connected => "CONNECTED",
        ControlPlaneConnectionState::Reconnecting => "RECONNECTING",
        ControlPlaneConnectionState::Failed => "FAILED",
    }
    .to_string()
}

fn is_valid_sha256_hex(s: &str) -> bool {
    let t = s.trim();
    t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit())
}

impl DesktopControlPlaneBridge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status_snapshot(&self) -> ControlPlaneStatusSnapshot {
        let guard = self.inner.lock().expect("cp bridge lock");
        ControlPlaneStatusSnapshot {
            configured: guard.endpoint.is_some(),
            server_addr: guard.endpoint.as_ref().map(|e| e.addr.to_string()),
            cert_pin_prefix: guard.endpoint.as_ref().map(|e| {
                format!(
                    "{}...",
                    &e.expected_cert_sha256[..12.min(e.expected_cert_sha256.len())]
                )
            }),
            connection_state: connection_state_label(guard.connection_state),
            protocol_version: guard.protocol_version.clone(),
            host_id: guard.host_id.clone(),
            tls_configured: guard.tls_configured,
            streaming_engine_control_only: guard.streaming_engine_control_only,
            public_wan_relay_active: guard.public_wan_relay_active,
            active_device_id: guard.active_device_id.clone(),
            active_session_id: guard.active_session_id.clone(),
            has_session_token: guard.session_token.is_some(),
            has_admin_token: guard.admin_token.is_some(),
            last_error: guard.last_error.clone(),
        }
    }

    pub fn configure(
        &self,
        input: ControlPlaneConfigInput,
    ) -> Result<ControlPlaneStatusSnapshot, BridgeError> {
        let addr_str = input.server_addr.trim();
        let addr: SocketAddr = addr_str.parse().map_err(|_| {
            BridgeError::custom(
                "bad_request",
                "server_addr must be a valid host:port socket address (e.g. 127.0.0.1:47995)",
                false,
            )
        })?;
        if addr.ip().is_unspecified() {
            return Err(BridgeError::custom(
                "bad_request",
                "Wildcard 0.0.0.0 / :: address cannot be used as a pinned Control Plane target",
                false,
            ));
        }

        let fp = input.expected_cert_sha256.trim().to_ascii_lowercase();
        if !is_valid_sha256_hex(&fp) {
            return Err(BridgeError::custom(
                "bad_request",
                "expected_cert_sha256 must be a 64-character SHA-256 hex certificate pin",
                false,
            ));
        }

        let timeout_ms = input
            .timeout_ms
            .unwrap_or(DEFAULT_TIMEOUT_MS)
            .clamp(200, 30_000);
        let max_retries = input.max_retries.unwrap_or(DEFAULT_MAX_RETRIES).clamp(1, 5);

        let mut guard = self.inner.lock().expect("cp bridge lock");
        guard.endpoint = Some(EndpointConfig {
            addr,
            expected_cert_sha256: fp,
            timeout_ms,
            max_retries,
        });
        if let Some(tok) = input.admin_token {
            let trimmed = tok.trim().to_string();
            guard.admin_token = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
        }
        guard.connection_state = Some(ControlPlaneConnectionState::Disconnected);
        guard.last_error = None;
        drop(guard);

        Ok(self.status_snapshot())
    }

    fn build_client(
        &self,
    ) -> Result<(ControlPlaneTlsClient, Option<String>, Option<String>), BridgeError> {
        let guard = self.inner.lock().expect("cp bridge lock");
        let ep = guard.endpoint.as_ref().ok_or_else(|| {
            BridgeError::custom(
                "not_configured",
                "Control Plane endpoint and SHA-256 certificate pin are not configured yet",
                false,
            )
        })?;
        let client = ControlPlaneTlsClient::new(
            ep.addr,
            ep.expected_cert_sha256.clone(),
            ep.max_retries,
            ep.timeout_ms,
        );
        Ok((
            client,
            guard.admin_token.clone(),
            guard.session_token.clone(),
        ))
    }

    fn record_client_outcome(&self, client: &ControlPlaneTlsClient, err: Option<&BridgeError>) {
        let mut guard = self.inner.lock().expect("cp bridge lock");
        guard.connection_state = Some(client.state());
        guard.last_error = err.map(|e| e.message.clone());
    }

    fn resolve_admin_bearer(
        &self,
        explicit: Option<String>,
        saved: Option<String>,
    ) -> Result<String, BridgeError> {
        if let Some(t) = explicit {
            let trimmed = t.trim().to_string();
            if !trimmed.is_empty() {
                return Ok(trimmed);
            }
        }
        if let Some(t) = saved {
            if !t.trim().is_empty() {
                return Ok(t);
            }
        }
        Err(BridgeError::custom(
            "unauthorized",
            "Admin bearer token is required for this Control Plane operation",
            false,
        ))
    }

    pub async fn check_health(&self) -> Result<ControlPlaneStatusSnapshot, BridgeError> {
        let (mut client, admin, sess) = self.build_client()?;
        let health = match client.healthz().await {
            Ok(v) => v,
            Err(e) => {
                let be = map_cp_error(e, &[admin.as_deref(), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                return Err(be);
            }
        };
        let caps = match client.get_json("/api/v1/capabilities", None).await {
            Ok(v) => v,
            Err(e) => {
                let be = map_cp_error(e, &[admin.as_deref(), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                return Err(be);
            }
        };

        {
            let mut guard = self.inner.lock().expect("cp bridge lock");
            guard.connection_state = Some(client.state());
            guard.protocol_version = health
                .get("protocol_version")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            guard.host_id = health
                .get("host_id")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            guard.tls_configured = caps
                .get("tls_configured")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            guard.streaming_engine_control_only = caps
                .get("streaming_engine_control_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            guard.public_wan_relay_active = caps
                .get("public_wan_relay_active")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            guard.last_error = None;
        }
        Ok(self.status_snapshot())
    }

    pub async fn create_pairing_challenge(
        &self,
        admin_token: Option<String>,
        ttl_secs: Option<u64>,
    ) -> Result<ControlPlanePairingChallengeView, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let body = ttl_secs
            .map(|t| json!({ "ttl_secs": t }))
            .unwrap_or_else(|| json!({}));
        let val = client
            .post_json("/api/v1/pairing/challenges", Some(&bearer), Some(body))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);

        Ok(ControlPlanePairingChallengeView {
            challenge_id: val["challenge_id"].as_str().unwrap_or_default().to_string(),
            pairing_uri: val["pairing_uri"].as_str().unwrap_or_default().to_string(),
            pairing_pin: val["pairing_pin"].as_str().unwrap_or_default().to_string(),
            expires_at_secs: val["expires_at_secs"].as_u64().unwrap_or(0),
        })
    }

    pub async fn confirm_pairing(
        &self,
        input: DesktopConfirmPairingInput,
    ) -> Result<ControlPlanePairingOutcome, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let (challenge_id, nonce_hex, host_id, host_fp, expires_at) = if let Some(uri) = input
            .pairing_uri
            .as_deref()
            .filter(|u| !u.trim().is_empty())
        {
            let qr =
                QrPairingPayload::parse_pairing_uri(uri.trim(), now_unix_secs()).map_err(|e| {
                    BridgeError::custom("bad_request", format!("Invalid pairing URI: {e:?}"), false)
                })?;
            (
                qr.challenge_id,
                qr.nonce_hex,
                qr.host_id,
                qr.host_fingerprint_sha256,
                qr.expires_at_secs,
            )
        } else {
            let cid = input.challenge_id.clone().unwrap_or_default();
            let nonce = input.nonce_hex.clone().unwrap_or_default();
            let fp = input.host_fingerprint_sha256.clone().unwrap_or_default();
            if cid.trim().is_empty() || nonce.trim().is_empty() || !is_valid_sha256_hex(&fp) {
                return Err(BridgeError::custom(
                        "bad_request",
                        "Provide either pairing_uri or challenge_id, nonce_hex, and host_fingerprint_sha256",
                        false,
                    ));
            }
            (
                cid,
                nonce,
                input
                    .host_id
                    .clone()
                    .unwrap_or_else(|| "nexadesk-host".to_string()),
                fp.to_ascii_lowercase(),
                input
                    .expires_at_secs
                    .unwrap_or_else(|| now_unix_secs() + 120),
            )
        };

        let device_type = input.device_type.unwrap_or_else(|| "desktop".to_string());
        let engine_mode = input.engine_mode.unwrap_or_else(|| "gaming".to_string());
        let identity = DeviceIdentity {
            device_id: input.device_id.trim().to_string(),
            device_name: input.device_name.trim().to_string(),
            platform: device_type.clone(),
        };
        let challenge_model = PairingChallenge {
            challenge_id: challenge_id.clone(),
            host_id,
            host_fingerprint_sha256: host_fp.clone(),
            nonce_hex,
            issued_at_secs: now_unix_secs(),
            expires_at_secs: expires_at,
            consumed: false,
        };
        let proof_hmac = compute_pairing_proof(&input.pairing_pin, &challenge_model, &identity);
        let pub_fp = sha256_hex(identity.device_id.as_bytes());

        let payload = json!({
            "challenge_id": challenge_id,
            "host_fingerprint_sha256": host_fp,
            "device_id": identity.device_id,
            "device_name": identity.device_name,
            "device_type": identity.platform,
            "public_identity_sha256": pub_fp,
            "proof_hmac_hex": proof_hmac,
            "engine_mode": engine_mode,
        });

        let val = client
            .post_json("/api/v1/pairing/confirm", None, Some(payload))
            .await
            .map_err(|e| {
                let be = map_cp_error(
                    e,
                    &[
                        saved_admin.as_deref(),
                        sess.as_deref(),
                        Some(&input.pairing_pin),
                    ],
                );
                self.record_client_outcome(&client, Some(&be));
                be
            })?;

        let device: ControlPlaneDeviceView = serde_json::from_value(val["device"].clone())
            .map_err(|e| {
                BridgeError::custom(
                    "control_plane_error",
                    format!("Invalid device payload: {e}"),
                    false,
                )
            })?;
        let session: ControlPlaneSessionView = serde_json::from_value(val["session"].clone())
            .map_err(|e| {
                BridgeError::custom(
                    "control_plane_error",
                    format!("Invalid session payload: {e}"),
                    false,
                )
            })?;
        let raw_tok = val["session_token"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                BridgeError::custom(
                    "control_plane_error",
                    "Missing session_token in pairing response",
                    false,
                )
            })?
            .to_string();

        {
            let mut guard = self.inner.lock().expect("cp bridge lock");
            guard.connection_state = Some(client.state());
            guard.active_device_id = Some(device.device_id.clone());
            guard.active_session_id = Some(session.session_id.clone());
            guard.session_token = Some(raw_tok);
            guard.last_error = None;
        }

        Ok(ControlPlanePairingOutcome {
            device,
            session,
            has_session_token: true,
        })
    }

    pub async fn cancel_pairing_challenge(
        &self,
        admin_token: Option<String>,
        challenge_id: &str,
    ) -> Result<bool, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let val = client
            .post_json(
                &format!("/api/v1/pairing/cancel/{}", challenge_id.trim()),
                Some(&bearer),
                Some(json!({})),
            )
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        Ok(val["cancelled"].as_bool().unwrap_or(false))
    }

    pub async fn list_devices(
        &self,
        admin_token: Option<String>,
    ) -> Result<Vec<ControlPlaneDeviceView>, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let val = client
            .get_json("/api/v1/devices", Some(&bearer))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val["devices"].clone()).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid devices payload: {e}"),
                false,
            )
        })
    }

    pub async fn update_device_permissions(
        &self,
        input: UpdateDevicePermissionsInput,
    ) -> Result<ControlPlaneDeviceView, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(input.admin_token, saved_admin)?;
        let body = json!({
            "permissions": {
                "view": true,
                "input": true,
                "audio": true,
                "files": input.files,
                "clipboard": input.clipboard,
                "gamepad": input.gamepad,
                "system_actions": input.system_actions,
            },
            "allowed_folders": input.allowed_folders,
        });
        let val = client
            .post_json(
                &format!("/api/v1/devices/{}/permissions", input.device_id.trim()),
                Some(&bearer),
                Some(body),
            )
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val["device"].clone()).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid updated device payload: {e}"),
                false,
            )
        })
    }

    pub async fn revoke_device(
        &self,
        admin_token: Option<String>,
        device_id: &str,
    ) -> Result<bool, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let val = client
            .post_json(
                &format!("/api/v1/devices/{}/revoke", device_id.trim()),
                Some(&bearer),
                Some(json!({})),
            )
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;

        let mut guard = self.inner.lock().expect("cp bridge lock");
        guard.connection_state = Some(client.state());
        guard.last_error = None;
        if guard.active_device_id.as_deref() == Some(device_id.trim()) {
            guard.session_token = None;
            guard.active_session_id = None;
        }
        Ok(val["revoked"].as_bool().unwrap_or(false))
    }

    pub async fn get_current_session(&self) -> Result<ControlPlaneCurrentSessionView, BridgeError> {
        let (mut client, admin, sess_opt) = self.build_client()?;
        let sess_tok = sess_opt.ok_or_else(|| {
            BridgeError::custom(
                "unauthorized",
                "No paired session token stored in desktop bridge",
                false,
            )
        })?;
        let val = client
            .get_json("/api/v1/sessions/current", Some(&sess_tok))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[admin.as_deref(), Some(&sess_tok)]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);

        let device: ControlPlaneDeviceView = serde_json::from_value(val["device"].clone())
            .map_err(|e| {
                BridgeError::custom(
                    "control_plane_error",
                    format!("Invalid device payload: {e}"),
                    false,
                )
            })?;
        let session: ControlPlaneSessionView = serde_json::from_value(val["session"].clone())
            .map_err(|e| {
                BridgeError::custom(
                    "control_plane_error",
                    format!("Invalid session payload: {e}"),
                    false,
                )
            })?;
        Ok(ControlPlaneCurrentSessionView { device, session })
    }

    pub async fn reconnect_session(
        &self,
        admin_token: Option<String>,
        session_id: &str,
        device_id: &str,
    ) -> Result<ControlPlaneSessionView, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let val = client
            .post_json(
                &format!("/api/v1/sessions/{}/reconnect", session_id.trim()),
                Some(&bearer),
                Some(json!({ "device_id": device_id.trim() })),
            )
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;

        let session: ControlPlaneSessionView = serde_json::from_value(val["session"].clone())
            .map_err(|e| {
                BridgeError::custom(
                    "control_plane_error",
                    format!("Invalid reconnect session payload: {e}"),
                    false,
                )
            })?;
        let new_tok = val["session_token"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                BridgeError::custom(
                    "control_plane_error",
                    "Missing rotated session_token in reconnect response",
                    false,
                )
            })?
            .to_string();

        let mut guard = self.inner.lock().expect("cp bridge lock");
        guard.connection_state = Some(client.state());
        guard.active_device_id = Some(session.device_id.clone());
        guard.active_session_id = Some(session.session_id.clone());
        guard.session_token = Some(new_tok);
        guard.last_error = None;
        Ok(session)
    }

    pub async fn disconnect_session(
        &self,
        session_id: Option<String>,
    ) -> Result<bool, BridgeError> {
        let (mut client, admin, sess_opt) = self.build_client()?;
        let sess_tok = sess_opt.ok_or_else(|| {
            BridgeError::custom(
                "unauthorized",
                "No paired session token stored in desktop bridge",
                false,
            )
        })?;
        let target_id = match session_id {
            Some(s) if !s.trim().is_empty() => s.trim().to_string(),
            _ => self
                .inner
                .lock()
                .expect("cp bridge lock")
                .active_session_id
                .clone()
                .ok_or_else(|| {
                    BridgeError::custom("bad_request", "No active session_id to disconnect", false)
                })?,
        };
        let val = client
            .post_json(
                &format!("/api/v1/sessions/{target_id}/disconnect"),
                Some(&sess_tok),
                Some(json!({})),
            )
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[admin.as_deref(), Some(&sess_tok)]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;

        let mut guard = self.inner.lock().expect("cp bridge lock");
        guard.connection_state = Some(client.state());
        guard.session_token = None;
        guard.last_error = None;
        Ok(val["ok"].as_bool().unwrap_or(true))
    }

    pub async fn list_audit_events(
        &self,
        admin_token: Option<String>,
    ) -> Result<Vec<ControlPlaneAuditEventView>, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let val = client
            .get_json("/api/v1/audit", Some(&bearer))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val["events"].clone()).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid audit payload: {e}"),
                false,
            )
        })
    }

    /// Returns an exact, intentionally masked status debug summary containing zero tokens/secrets.
    pub fn has_stored_session_token(&self) -> bool {
        self.inner
            .lock()
            .expect("cp bridge lock")
            .session_token
            .is_some()
    }

    pub async fn get_wan_status(&self) -> Result<ControlPlaneWanStatusView, BridgeError> {
        let (mut client, admin, sess_opt) = self.build_client()?;
        let sess_tok = sess_opt.ok_or_else(|| {
            BridgeError::custom(
                "unauthorized",
                "No paired session token stored in desktop bridge",
                false,
            )
        })?;
        let val = client
            .get_json("/api/v1/wan/status", Some(&sess_tok))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[admin.as_deref(), Some(&sess_tok)]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid WAN status payload: {e}"),
                false,
            )
        })
    }

    pub async fn update_wan_config(
        &self,
        admin_token: Option<String>,
        remote_access_enabled: bool,
        default_profile: Option<WanProfilePreset>,
        max_mobile_bitrate_kbps: Option<u32>,
    ) -> Result<WanHostPolicy, BridgeError> {
        let (mut client, saved_admin, sess) = self.build_client()?;
        let bearer = self.resolve_admin_bearer(admin_token, saved_admin)?;
        let body = json!({
            "remote_access_enabled": remote_access_enabled,
            "default_profile": default_profile,
            "max_mobile_bitrate_kbps": max_mobile_bitrate_kbps,
        });
        let val = client
            .post_json("/api/v1/wan/config", Some(&bearer), Some(body))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[Some(&bearer), sess.as_deref()]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val["wan_policy"].clone()).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid WAN config payload: {e}"),
                false,
            )
        })
    }

    pub async fn authorize_wan_session(
        &self,
        overlay_ip: String,
        profile_preset: Option<WanProfilePreset>,
        peer_public_key: Option<String>,
    ) -> Result<ControlPlaneWanAuthOutcomeView, BridgeError> {
        let (mut client, admin, sess_opt) = self.build_client()?;
        let sess_tok = sess_opt.ok_or_else(|| {
            BridgeError::custom(
                "unauthorized",
                "No paired session token stored in desktop bridge",
                false,
            )
        })?;
        let trimmed_ip = overlay_ip.trim();
        if trimmed_ip.is_empty() {
            return Err(BridgeError::custom(
                "bad_request",
                "overlay_ip cannot be empty",
                false,
            ));
        }
        let body = json!({
            "overlay_ip": trimmed_ip,
            "streaming_mode": "secure_wan",
            "profile_preset": profile_preset,
            "peer_public_key": peer_public_key.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        });
        let val = client
            .post_json("/api/v1/wan/authorize-session", Some(&sess_tok), Some(body))
            .await
            .map_err(|e| {
                let be = map_cp_error(e, &[admin.as_deref(), Some(&sess_tok)]);
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid WAN authorize payload: {e}"),
                false,
            )
        })
    }

    pub async fn disconnect_wan_session(
        &self,
        admin_token: Option<String>,
    ) -> Result<WanHostPolicy, BridgeError> {
        let (mut client, saved_admin, sess_opt) = self.build_client()?;
        let bearer = sess_opt
            .clone()
            .or_else(|| admin_token.and_then(|t| (!t.trim().is_empty()).then_some(t)))
            .or(saved_admin.clone())
            .ok_or_else(|| {
                BridgeError::custom(
                    "unauthorized",
                    "Session or admin bearer required to disconnect WAN session",
                    false,
                )
            })?;
        let val = client
            .post_json("/api/v1/wan/disconnect", Some(&bearer), Some(json!({})))
            .await
            .map_err(|e| {
                let be = map_cp_error(
                    e,
                    &[Some(&bearer), sess_opt.as_deref(), saved_admin.as_deref()],
                );
                self.record_client_outcome(&client, Some(&be));
                be
            })?;
        self.record_client_outcome(&client, None);
        serde_json::from_value(val["wan_policy"].clone()).map_err(|e| {
            BridgeError::custom(
                "control_plane_error",
                format!("Invalid WAN disconnect payload: {e}"),
                false,
            )
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlPlaneWanStatusView {
    pub remote_access_enabled: bool,
    pub authorized_for_wan: bool,
    pub wan_policy: WanHostPolicy,
    pub diagnostics: WanDiagnosticReport,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlPlaneWanAuthOutcomeView {
    pub ok: bool,
    pub authorized: bool,
    pub device_id: String,
    pub session_id: String,
    pub overlay_ip: String,
    pub peer_identity_verified: bool,
    pub desktop_target_app: String,
    pub estimated_gb_per_hour: f64,
    pub sunshine_web_ui_locked_localhost: bool,
}
