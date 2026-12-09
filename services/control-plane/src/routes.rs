use crate::config::{
    generate_pairing_pin_6, generate_random_hex, is_sha256_hex, ControlPlaneConfig,
    PROTOCOL_VERSION,
};
use crate::db::{
    ControlPlaneDb, DeviceRecord, FileTransferRow, PairingChallengeRow, PowerTokenRow,
    RegisterDeviceParams, SessionRow,
};
use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use crate::telemetry::{log_structured_event, now_epoch_secs, RateLimiter};
use axum::body::{Body, Bytes};
use axum::extract::{Extension, Path as AxumPath, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nexadesk_client_core::connectivity::{
    ClipboardSyncGate, ConnectivityError, ExtendedSessionPermissions, FileTransferAuthorizer,
    PowerActionKind, QrPairingPayload, TrustedDeviceRecord, TrustedDeviceRegistry,
};
use nexadesk_client_core::wan::validate_wan_overlay_ip;
use nexadesk_client_core::{
    compute_pairing_proof, constant_time_eq_bytes, sha256_hex, DeviceIdentity, PairingChallenge,
};
use nexadesk_host_manager::wan::{
    is_valid_overlay_public_key, probe_host_wan_diagnostics, StreamingMode, WanHostPolicy,
    WanProfilePreset, WanStreamProfile,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct EphemeralPinEntry {
    pub pin: String,
    pub failed_attempts: u32,
}

pub struct ControlPlaneState {
    pub config: Mutex<ControlPlaneConfig>,
    pub db: ControlPlaneDb,
    pub rate_limiter: RateLimiter,
    /// Ephemeral challenge PINs held strictly in memory (never written plaintext to SQLite).
    pub ephemeral_pins: Mutex<HashMap<String, EphemeralPinEntry>>,
    /// Clock hook (defaults to wall-clock `now_epoch_secs` unless overridden in unit tests).
    pub clock_override: Mutex<Option<u64>>,
    pub ready: AtomicBool,
    pub wan_policy: Mutex<WanHostPolicy>,
}

impl ControlPlaneState {
    pub fn initialize(config: ControlPlaneConfig) -> Result<Self, ControlPlaneError> {
        config.validate()?;
        std::fs::create_dir_all(&config.file_staging_dir).map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                format!("Failed to initialize file staging directory: {e}"),
            )
        })?;
        let db = ControlPlaneDb::open(&config.db_path)?;
        Ok(Self {
            rate_limiter: RateLimiter::new(
                config.rate_limit_max_per_window,
                config.rate_limit_window_secs,
            ),
            config: Mutex::new(config),
            db,
            ephemeral_pins: Mutex::new(HashMap::new()),
            clock_override: Mutex::new(None),
            ready: AtomicBool::new(true),
            wan_policy: Mutex::new(WanHostPolicy::default()),
        })
    }

    pub fn now_secs(&self) -> u64 {
        self.clock_override
            .lock()
            .expect("clock lock")
            .unwrap_or_else(now_epoch_secs)
    }

    pub fn set_clock_for_tests(&self, secs: Option<u64>) {
        *self.clock_override.lock().expect("clock lock") = secs;
    }

    pub fn require_admin_auth(
        &self,
        headers: &HeaderMap,
        req_id: &str,
        corr_id: &str,
    ) -> Result<(), ControlPlaneError> {
        let token = extract_bearer_token(headers).ok_or_else(|| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                "Missing Bearer admin authorization token",
            )
            .with_ids(req_id.to_string(), corr_id.to_string())
        })?;
        let presented_hash = sha256_hex(token.as_bytes());
        let expected_hash = self
            .config
            .lock()
            .expect("cfg lock")
            .admin_token_sha256_hex
            .clone();
        if !constant_time_eq_bytes(presented_hash.as_bytes(), expected_hash.as_bytes()) {
            let _ = self.db.append_audit_event(
                req_id,
                corr_id,
                None,
                "admin_auth",
                "rejected",
                "Invalid host admin token presented",
            );
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                "Invalid host admin token",
            )
            .with_ids(req_id.to_string(), corr_id.to_string()));
        }
        Ok(())
    }

    pub fn require_device_session(
        &self,
        headers: &HeaderMap,
        req_id: &str,
        corr_id: &str,
    ) -> Result<(DeviceRecord, SessionRow), ControlPlaneError> {
        let token = extract_bearer_token(headers).ok_or_else(|| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                "Missing Bearer session token",
            )
            .with_ids(req_id.to_string(), corr_id.to_string())
        })?;
        let token_hash = sha256_hex(token.as_bytes());
        let now = self.now_secs();
        self.db
            .authenticate_session_token(&token_hash, now)
            .map_err(|e| {
                let _ = self.db.append_audit_event(
                    req_id,
                    corr_id,
                    None,
                    "session_auth",
                    "rejected",
                    &e.message,
                );
                e.with_ids(req_id.to_string(), corr_id.to_string())
            })
    }
}

pub fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let raw = headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let trimmed = raw.trim();
    trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

#[derive(Clone)]
pub struct RequestMeta {
    pub request_id: String,
    pub correlation_id: String,
}

pub fn build_router(state: Arc<ControlPlaneState>) -> Router {
    Router::new()
        .route("/healthz", get(healthz_handler))
        .route("/readyz", get(readyz_handler))
        .route("/api/v1/capabilities", get(capabilities_handler))
        .route(
            "/api/v1/pairing/challenges",
            post(create_pairing_challenge_handler),
        )
        .route("/api/v1/pairing/confirm", post(confirm_pairing_handler))
        .route(
            "/api/v1/pairing/cancel/{challenge_id}",
            post(cancel_pairing_handler),
        )
        .route("/api/v1/devices", get(list_devices_handler))
        .route(
            "/api/v1/devices/{device_id}/revoke",
            post(revoke_device_handler),
        )
        .route(
            "/api/v1/devices/{device_id}/permissions",
            post(update_permissions_handler),
        )
        .route("/api/v1/sessions/current", get(current_session_handler))
        .route(
            "/api/v1/sessions/{session_id}/disconnect",
            post(disconnect_session_handler),
        )
        .route(
            "/api/v1/sessions/{session_id}/reconnect",
            post(reconnect_session_handler),
        )
        .route(
            "/api/v1/files/authorize",
            post(authorize_file_transfer_handler),
        )
        .route(
            "/api/v1/files/{transfer_id}/upload",
            post(upload_file_transfer_handler),
        )
        .route(
            "/api/v1/files/{transfer_id}/cancel",
            post(cancel_file_transfer_handler),
        )
        .route(
            "/api/v1/host/clipboard-policy",
            post(set_clipboard_policy_handler),
        )
        .route(
            "/api/v1/clipboard/authorize",
            post(authorize_clipboard_handler),
        )
        .route("/api/v1/power/request", post(request_power_action_handler))
        .route("/api/v1/power/confirm", post(confirm_power_action_handler))
        .route("/api/v1/wan/status", get(wan_status_handler))
        .route("/api/v1/wan/config", post(wan_config_handler))
        .route(
            "/api/v1/wan/authorize-session",
            post(wan_authorize_session_handler),
        )
        .route("/api/v1/wan/disconnect", post(wan_disconnect_handler))
        .route("/api/v1/audit", get(list_audit_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            request_guard_middleware,
        ))
        .with_state(state)
}

fn attach_meta_headers(resp: &mut Response, req_id: &str, corr_id: &str) {
    if let Ok(val) = HeaderValue::from_str(req_id) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }
    if let Ok(val) = HeaderValue::from_str(corr_id) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-correlation-id"), val);
    }
    if let Ok(val) = HeaderValue::from_str(PROTOCOL_VERSION) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-nexadesk-protocol"), val);
    }
}

async fn request_guard_middleware(
    State(state): State<Arc<ControlPlaneState>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 64)
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let corr_id = req
        .headers()
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 64)
        .map(str::to_string)
        .unwrap_or_else(|| req_id.clone());

    let rate_key = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|s| sha256_hex(s.as_bytes()))
        .unwrap_or_else(|| "anonymous".to_string());

    if !state
        .rate_limiter
        .check_and_record(&rate_key, state.now_secs())
    {
        log_structured_event(
            "rate_limit",
            &req_id,
            &corr_id,
            "rejected",
            "Control-plane request rate limit exceeded",
        );
        let mut resp = ControlPlaneError::new(
            ControlPlaneErrorCode::RateLimited,
            "Rate limit exceeded; retry after cooldown window",
        )
        .with_ids(req_id.clone(), corr_id.clone())
        .into_response();
        attach_meta_headers(&mut resp, &req_id, &corr_id);
        return resp;
    }

    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let (max_body, max_transfer, timeout_ms) = {
        let cfg = state.config.lock().expect("cfg lock");
        (
            cfg.max_request_bytes,
            cfg.max_transfer_bytes,
            cfg.request_timeout_ms,
        )
    };
    let effective_limit = if path.starts_with("/api/v1/files/") && path.ends_with("/upload") {
        (max_transfer as usize).min(16 * 1024 * 1024)
    } else {
        max_body
    };

    if let Some(cl_val) = req
        .headers()
        .get(axum::http::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<usize>().ok())
    {
        if cl_val > effective_limit {
            let mut resp = ControlPlaneError::new(
                ControlPlaneErrorCode::PayloadTooLarge,
                format!("Payload exceeds limit of {effective_limit} bytes"),
            )
            .with_ids(req_id.clone(), corr_id.clone())
            .into_response();
            attach_meta_headers(&mut resp, &req_id, &corr_id);
            return resp;
        }
    }

    let (parts, body) = req.into_parts();
    let body_bytes = match axum::body::to_bytes(body, effective_limit).await {
        Ok(b) => b,
        Err(_) => {
            let mut resp = ControlPlaneError::new(
                ControlPlaneErrorCode::PayloadTooLarge,
                format!("Request body exceeds limit of {effective_limit} bytes"),
            )
            .with_ids(req_id.clone(), corr_id.clone())
            .into_response();
            attach_meta_headers(&mut resp, &req_id, &corr_id);
            return resp;
        }
    };
    let mut req = Request::from_parts(parts, Body::from(body_bytes));
    req.extensions_mut().insert(RequestMeta {
        request_id: req_id.clone(),
        correlation_id: corr_id.clone(),
    });

    let mut resp =
        match tokio::time::timeout(Duration::from_millis(timeout_ms), next.run(req)).await {
            Ok(r) => r,
            Err(_) => ControlPlaneError::new(
                ControlPlaneErrorCode::Expired,
                format!("Request timed out after {timeout_ms} ms"),
            )
            .with_ids(req_id.clone(), corr_id.clone())
            .into_response(),
        };
    attach_meta_headers(&mut resp, &req_id, &corr_id);
    log_structured_event(
        "http_request",
        &req_id,
        &corr_id,
        &format!("{}", resp.status().as_u16()),
        &format!("{method} {path}"),
    );
    resp
}

#[derive(Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub status: String,
    pub protocol_version: String,
    pub host_id: String,
    pub streaming_proxy_enabled: bool,
}

async fn healthz_handler(State(state): State<Arc<ControlPlaneState>>) -> Json<HealthResponse> {
    let host_id = state.config.lock().expect("cfg lock").host_id.clone();
    Json(HealthResponse {
        ok: true,
        status: "healthy".to_string(),
        protocol_version: PROTOCOL_VERSION.to_string(),
        host_id,
        streaming_proxy_enabled: false,
    })
}

async fn readyz_handler(
    State(state): State<Arc<ControlPlaneState>>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    if !state.ready.load(Ordering::SeqCst) {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::InternalError,
            "Control plane shutting down",
        ));
    }
    let schema = state.db.schema_version()?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "ready": true,
        "schema_version": schema,
        "protocol_version": PROTOCOL_VERSION,
        "streaming_proxy_enabled": false,
    })))
}

async fn capabilities_handler(
    State(state): State<Arc<ControlPlaneState>>,
) -> Json<serde_json::Value> {
    let cfg = state.config.lock().expect("cfg lock");
    let wan_enabled = state
        .wan_policy
        .lock()
        .expect("wan lock")
        .remote_access_enabled;
    Json(serde_json::json!({
        "ok": true,
        "protocol_version": PROTOCOL_VERSION,
        "host_id": cfg.host_id,
        "host_name": cfg.host_name,
        "tls_configured": cfg.tls.is_some(),
        "clipboard_opt_in_enabled": cfg.clipboard_opt_in_enabled,
        "streaming_engine_control_only": true,
        "sunshine_moonlight_proxied": false,
        "public_wan_relay_active": false,
        "wan_remote_access_enabled": wan_enabled,
    }))
}

#[derive(Deserialize, Default)]
pub struct CreateChallengeRequest {
    pub ttl_secs: Option<u64>,
}

async fn create_pairing_challenge_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    payload: Option<Json<CreateChallengeRequest>>,
) -> Result<(StatusCode, Json<serde_json::Value>), ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let (host_id, host_name, lan_ip, host_fp, default_ttl) = {
        let cfg = state.config.lock().expect("cfg lock");
        (
            cfg.host_id.clone(),
            cfg.host_name.clone(),
            cfg.lan_advertise_ip.clone(),
            cfg.host_fingerprint_sha256.clone(),
            cfg.pairing_challenge_ttl_secs,
        )
    };
    let ttl = payload
        .and_then(|p| p.0.ttl_secs)
        .unwrap_or(default_ttl)
        .clamp(15, 600);
    let now = state.now_secs();
    let expires_at = now + ttl;
    let challenge_id = format!("chg-{}", Uuid::new_v4());
    let nonce_hex = generate_random_hex(16)?;
    let pin = generate_pairing_pin_6()?;
    let pin_commitment = sha256_hex(format!("nexadesk-pin|{challenge_id}|{pin}").as_bytes());

    let qr = QrPairingPayload {
        host_id: host_id.clone(),
        host_name: host_name.clone(),
        lan_ip: lan_ip.clone(),
        host_fingerprint_sha256: host_fp.clone(),
        challenge_id: challenge_id.clone(),
        nonce_hex: nonce_hex.clone(),
        expires_at_secs: expires_at,
    };
    let pairing_uri = qr.to_pairing_uri().map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::BadRequest,
            format!("Invalid QR pairing parameters: {e:?}"),
        )
        .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
    })?;

    let row = PairingChallengeRow {
        challenge_id: challenge_id.clone(),
        host_id,
        host_name,
        lan_ip,
        host_fingerprint_sha256: host_fp,
        nonce_hex,
        pin_commitment_sha256: pin_commitment,
        issued_at_secs: now,
        expires_at_secs: expires_at,
        consumed: false,
        cancelled: false,
        created_by_request_id: meta.request_id.clone(),
    };
    state.db.create_pairing_challenge(&row)?;
    state.ephemeral_pins.lock().expect("pin lock").insert(
        challenge_id.clone(),
        EphemeralPinEntry {
            pin: pin.clone(),
            failed_attempts: 0,
        },
    );
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        None,
        "pairing_challenge_created",
        "ok",
        &format!("Issued challenge {challenge_id} exp={expires_at}"),
    );

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "challenge_id": challenge_id,
            "pairing_uri": pairing_uri,
            "pairing_pin": pin,
            "expires_at_secs": expires_at,
        })),
    ))
}

#[derive(Deserialize)]
pub struct ConfirmPairingRequest {
    pub challenge_id: String,
    pub host_fingerprint_sha256: String,
    pub device_id: String,
    pub device_name: String,
    pub device_type: String,
    pub public_identity_sha256: String,
    pub proof_hmac_hex: String,
    pub engine_mode: Option<String>,
}

async fn confirm_pairing_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    Json(req): Json<ConfirmPairingRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), ControlPlaneError> {
    if req.device_id.trim().is_empty()
        || req.device_name.trim().is_empty()
        || req.device_type.trim().is_empty()
        || !is_sha256_hex(&req.public_identity_sha256)
        || !is_sha256_hex(&req.host_fingerprint_sha256)
    {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::BadRequest,
            "Invalid device registration or fingerprint fields",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let engine_mode = match req.engine_mode.as_deref().unwrap_or("gaming") {
        "gaming" => "gaming".to_string(),
        "desktop" => "desktop".to_string(),
        _ => {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::BadRequest,
                "engine_mode must be 'gaming' or 'desktop'",
            )
            .with_ids(meta.request_id, meta.correlation_id))
        }
    };

    let ch = state
        .db
        .get_pairing_challenge(&req.challenge_id)?
        .ok_or_else(|| {
            ControlPlaneError::new(ControlPlaneErrorCode::NotFound, "Unknown pairing challenge")
                .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
        })?;

    if ch.consumed || ch.cancelled {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Conflict,
            "Pairing challenge already consumed or cancelled",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let now = state.now_secs();
    if now > ch.expires_at_secs {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Expired,
            "Pairing challenge expired",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    if !constant_time_eq_bytes(
        req.host_fingerprint_sha256.to_ascii_lowercase().as_bytes(),
        ch.host_fingerprint_sha256.to_ascii_lowercase().as_bytes(),
    ) {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Unauthorized,
            "Host certificate fingerprint mismatch",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    // Retrieve ephemeral PIN cleanly and enforce bounded attempt limit against brute forcing.
    let verified_ok = {
        let mut pins = state.ephemeral_pins.lock().expect("pin lock");
        let entry = pins.get_mut(&req.challenge_id).ok_or_else(|| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Expired,
                "Challenge ephemeral secret unavailable (restart or expired)",
            )
            .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
        })?;

        let commit =
            sha256_hex(format!("nexadesk-pin|{}|{}", ch.challenge_id, entry.pin).as_bytes());
        if !constant_time_eq_bytes(commit.as_bytes(), ch.pin_commitment_sha256.as_bytes()) {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InternalError,
                "Challenge integrity check failed",
            ));
        }

        let challenge_model = PairingChallenge {
            challenge_id: ch.challenge_id.clone(),
            host_id: ch.host_id.clone(),
            host_fingerprint_sha256: ch.host_fingerprint_sha256.clone(),
            nonce_hex: ch.nonce_hex.clone(),
            issued_at_secs: ch.issued_at_secs,
            expires_at_secs: ch.expires_at_secs,
            consumed: false,
        };
        let identity = DeviceIdentity {
            device_id: req.device_id.clone(),
            device_name: req.device_name.clone(),
            platform: req.device_type.clone(),
        };
        let expected_proof = compute_pairing_proof(&entry.pin, &challenge_model, &identity);
        let match_ok = constant_time_eq_bytes(
            expected_proof.as_bytes(),
            req.proof_hmac_hex.trim().to_ascii_lowercase().as_bytes(),
        );
        if !match_ok {
            entry.failed_attempts += 1;
            if entry.failed_attempts >= 5 {
                pins.remove(&req.challenge_id);
                let _ = state.db.cancel_pairing_challenge(&req.challenge_id);
            }
        }
        match_ok
    };

    if !verified_ok {
        let _ = state.db.append_audit_event(
            &meta.request_id,
            &meta.correlation_id,
            Some(&req.device_id),
            "pairing_confirm",
            "rejected",
            "Invalid pairing HMAC proof",
        );
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Unauthorized,
            "Invalid pairing PIN proof",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let raw_token = generate_random_hex(32)?;
    let token_hash = sha256_hex(raw_token.as_bytes());
    let session_ttl = state.config.lock().expect("cfg lock").session_ttl_secs;
    let session = SessionRow {
        session_id: format!("sess-{}", Uuid::new_v4()),
        device_id: req.device_id.clone(),
        engine_mode,
        protocol_version: PROTOCOL_VERSION.to_string(),
        created_at_secs: now,
        last_activity_secs: now,
        expires_at_secs: now + session_ttl,
        state: "active".to_string(),
    };

    let dev = state
        .db
        .consume_challenge_register_and_open_session(
            &req.challenge_id,
            now,
            RegisterDeviceParams {
                device_id: req.device_id.clone(),
                host_id: ch.host_id,
                device_name: req.device_name,
                device_type: req.device_type,
                public_identity_sha256: req.public_identity_sha256.to_ascii_lowercase(),
                now_secs: now,
                expires_at_secs: None,
                permissions: ExtendedSessionPermissions::default(),
                allowed_folders: Vec::new(),
            },
            &session,
            &token_hash,
        )
        .map_err(|e| e.with_ids(meta.request_id.clone(), meta.correlation_id.clone()))?;

    state
        .ephemeral_pins
        .lock()
        .expect("pin lock")
        .remove(&req.challenge_id);

    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "pairing_confirm",
        "ok",
        &format!(
            "Paired device {} session {}",
            dev.device_id, session.session_id
        ),
    );

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "device": dev,
            "session": session,
            "session_token": raw_token,
            "streaming_engine_proxied": false,
        })),
    ))
}

async fn cancel_pairing_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(challenge_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    state
        .ephemeral_pins
        .lock()
        .expect("pin lock")
        .remove(&challenge_id);
    let cancelled = state.db.cancel_pairing_challenge(&challenge_id)?;
    if !cancelled {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::NotFound,
            "Challenge not found or already consumed",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        None,
        "pairing_cancelled",
        "ok",
        &format!("Cancelled challenge {challenge_id}"),
    );
    Ok(Json(serde_json::json!({ "ok": true, "cancelled": true })))
}

async fn list_devices_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let devices = state.db.list_devices()?;
    Ok(Json(serde_json::json!({ "ok": true, "devices": devices })))
}

async fn revoke_device_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(device_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let revoked = state.db.revoke_device(&device_id)?;
    if !revoked {
        return Err(
            ControlPlaneError::new(ControlPlaneErrorCode::NotFound, "Device not found")
                .with_ids(meta.request_id, meta.correlation_id),
        );
    }
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&device_id),
        "device_revoked",
        "ok",
        &format!("Revoked device {device_id} and terminated active control sessions"),
    );
    Ok(Json(
        serde_json::json!({ "ok": true, "revoked": true, "device_id": device_id }),
    ))
}

#[derive(Deserialize)]
pub struct UpdatePermissionsRequest {
    pub permissions: ExtendedSessionPermissions,
    #[serde(default)]
    pub allowed_folders: Vec<PathBuf>,
}

async fn update_permissions_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(device_id): AxumPath<String>,
    Json(req): Json<UpdatePermissionsRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    for folder in &req.allowed_folders {
        if folder
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
            || !folder.is_absolute()
        {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::BadRequest,
                "Allowed folders must be canonical absolute paths without '..'",
            )
            .with_ids(meta.request_id, meta.correlation_id));
        }
    }
    let updated = state
        .db
        .update_device_permissions(&device_id, &req.permissions, &req.allowed_folders)
        .map_err(|e| e.with_ids(meta.request_id.clone(), meta.correlation_id.clone()))?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&device_id),
        "permissions_updated",
        "ok",
        &format!(
            "files={} clipboard={} system_actions={}",
            updated.permissions.files,
            updated.permissions.clipboard,
            updated.permissions.system_actions
        ),
    );
    Ok(Json(serde_json::json!({ "ok": true, "device": updated })))
}

async fn current_session_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (device, session) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "device": device,
        "session": session,
    })))
}

async fn disconnect_session_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(session_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (device, session) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    if session.session_id != session_id {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Session token cannot disconnect another session",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    state
        .db
        .disconnect_session(&session_id, &device.device_id)?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&device.device_id),
        "session_disconnected",
        "ok",
        &format!("Disconnected session {session_id}"),
    );
    Ok(Json(
        serde_json::json!({ "ok": true, "state": "disconnected" }),
    ))
}

#[derive(Deserialize)]
pub struct ReconnectRequest {
    pub device_id: String,
}

async fn reconnect_session_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(session_id): AxumPath<String>,
    Json(req): Json<ReconnectRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let now = state.now_secs();
    let ttl = state.config.lock().expect("cfg lock").session_ttl_secs;
    let new_token = generate_random_hex(32)?;
    let new_hash = sha256_hex(new_token.as_bytes());
    let session = state
        .db
        .reconnect_session(&session_id, &req.device_id, &new_hash, now, now + ttl)
        .map_err(|e| e.with_ids(meta.request_id.clone(), meta.correlation_id.clone()))?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&req.device_id),
        "session_reconnected",
        "ok",
        &format!("Rotated session token for {session_id}"),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "session": session,
        "session_token": new_token,
    })))
}

async fn list_audit_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let events = state.db.list_audit_events(100)?;
    Ok(Json(serde_json::json!({ "ok": true, "events": events })))
}

fn registry_for_device(dev: &DeviceRecord) -> TrustedDeviceRegistry {
    let mut reg = TrustedDeviceRegistry::default();
    reg.register(TrustedDeviceRecord {
        device_id: dev.device_id.clone(),
        device_name: dev.device_name.clone(),
        platform: dev.device_type.clone(),
        host_id: dev.host_id.clone(),
        paired_at_secs: dev.registered_at_secs,
        last_seen_secs: dev.last_seen_secs,
        expires_at_secs: dev.expires_at_secs,
        revoked: dev.revoked,
        permissions: dev.permissions.clone(),
        allowed_folders: dev.allowed_folders.clone(),
    });
    reg
}

fn map_connectivity_err(err: ConnectivityError) -> ControlPlaneError {
    match err {
        ConnectivityError::PayloadTooLarge => ControlPlaneError::new(
            ControlPlaneErrorCode::PayloadTooLarge,
            "Payload exceeds limit",
        ),
        ConnectivityError::IntegrityMismatch => ControlPlaneError::new(
            ControlPlaneErrorCode::IntegrityMismatch,
            "SHA-256 integrity mismatch",
        ),
        ConnectivityError::PathOutsideGrantedFolders => ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Requested path is outside granted folders or uses traversal",
        ),
        ConnectivityError::PermissionDenied | ConnectivityError::DeviceRevokedOrExpired => {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Device lacks required permission or trust is revoked",
            )
        }
        ConnectivityError::InvalidOrUsedConfirmation => ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Confirmation token expired or already used",
        ),
        other => ControlPlaneError::new(ControlPlaneErrorCode::BadRequest, format!("{other:?}")),
    }
}

#[derive(Deserialize)]
pub struct AuthorizeFileTransferRequest {
    pub target_path: PathBuf,
    pub expected_sha256_hex: String,
    pub size_bytes: u64,
}

async fn authorize_file_transfer_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<AuthorizeFileTransferRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), ControlPlaneError> {
    let (dev, sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    if !is_sha256_hex(&req.expected_sha256_hex) || req.size_bytes == 0 {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::BadRequest,
            "File transfer requires valid SHA-256 digest and non-zero size",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let (max_transfer, staging_dir) = {
        let cfg = state.config.lock().expect("cfg lock");
        (cfg.max_transfer_bytes, cfg.file_staging_dir.clone())
    };
    if req.size_bytes > max_transfer {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::PayloadTooLarge,
            format!(
                "File size {} exceeds cap {max_transfer} bytes",
                req.size_bytes
            ),
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let now = state.now_secs();
    let reg = registry_for_device(&dev);
    let safe_target =
        FileTransferAuthorizer::authorize_path(&reg, &dev.device_id, &req.target_path, now)
            .map_err(|e| {
                let _ = state.db.append_audit_event(
                    &meta.request_id,
                    &meta.correlation_id,
                    Some(&dev.device_id),
                    "file_authorize",
                    "rejected",
                    &format!("{e:?}"),
                );
                map_connectivity_err(e)
                    .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
            })?;

    let transfer_id = format!("xfer-{}", Uuid::new_v4());
    let staging_path = staging_dir.join(format!("{transfer_id}.part"));
    let row = FileTransferRow {
        transfer_id: transfer_id.clone(),
        device_id: dev.device_id.clone(),
        session_id: sess.session_id,
        target_path: safe_target,
        staging_path,
        expected_sha256_hex: req.expected_sha256_hex.to_ascii_lowercase(),
        max_bytes: req.size_bytes,
        received_bytes: 0,
        status: "authorized".to_string(),
        created_at_secs: now,
        updated_at_secs: now,
    };
    state.db.insert_file_transfer(&row)?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "file_authorize",
        "ok",
        &format!("Authorized transfer {transfer_id}"),
    );

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "transfer_id": transfer_id,
            "max_bytes": req.size_bytes,
        })),
    ))
}

async fn upload_file_transfer_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(transfer_id): AxumPath<String>,
    body: Bytes,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, _sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    let xfer = state.db.get_file_transfer(&transfer_id)?.ok_or_else(|| {
        ControlPlaneError::new(ControlPlaneErrorCode::NotFound, "Transfer not found")
            .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
    })?;
    if xfer.device_id != dev.device_id {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Transfer belongs to another device",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    if xfer.status != "authorized" {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Conflict,
            format!("Transfer cannot accept upload (status={})", xfer.status),
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    if body.len() as u64 > xfer.max_bytes {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::PayloadTooLarge,
            "Uploaded bytes exceed authorized transfer size",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let now = state.now_secs();
    let reg = registry_for_device(&dev);
    let safe_target =
        FileTransferAuthorizer::authorize_path(&reg, &dev.device_id, &xfer.target_path, now)
            .map_err(|e| {
                map_connectivity_err(e)
                    .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
            })?;

    // Write partial payload to staging file first, then validate SHA-256 before moving to target.
    if let Some(parent) = xfer.staging_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&xfer.staging_path, &body).map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InternalError,
            format!("Failed to write staging file: {e}"),
        )
    })?;

    if let Err(err) = FileTransferAuthorizer::verify_file_sha256(&body, &xfer.expected_sha256_hex) {
        let _ = std::fs::remove_file(&xfer.staging_path);
        let _ =
            state
                .db
                .update_file_transfer_status(&transfer_id, "failed", body.len() as u64, now);
        let _ = state.db.append_audit_event(
            &meta.request_id,
            &meta.correlation_id,
            Some(&dev.device_id),
            "file_upload",
            "rejected_integrity",
            &format!("SHA-256 mismatch for {transfer_id}"),
        );
        return Err(map_connectivity_err(err).with_ids(meta.request_id, meta.correlation_id));
    }

    if let Some(parent) = safe_target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string())
        })?;
    }
    if std::fs::rename(&xfer.staging_path, &safe_target).is_err() {
        std::fs::copy(&xfer.staging_path, &safe_target).map_err(|e| {
            let _ = std::fs::remove_file(&xfer.staging_path);
            ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string())
        })?;
        let _ = std::fs::remove_file(&xfer.staging_path);
    }
    let _ = state
        .db
        .update_file_transfer_status(&transfer_id, "completed", body.len() as u64, now);
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "file_upload",
        "ok",
        &format!(
            "Completed verified transfer {transfer_id} bytes={}",
            body.len()
        ),
    );

    Ok(Json(serde_json::json!({
        "ok": true,
        "transfer_id": transfer_id,
        "status": "completed",
        "bytes_written": body.len(),
    })))
}

async fn cancel_file_transfer_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    AxumPath(transfer_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, _sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    let xfer = state.db.get_file_transfer(&transfer_id)?.ok_or_else(|| {
        ControlPlaneError::new(ControlPlaneErrorCode::NotFound, "Transfer not found")
            .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
    })?;
    if xfer.device_id != dev.device_id {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Transfer belongs to another device",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    let _ = std::fs::remove_file(&xfer.staging_path);
    let now = state.now_secs();
    let updated = state
        .db
        .update_file_transfer_status(&transfer_id, "cancelled", 0, now)?;
    if !updated {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Conflict,
            "Transfer cannot be cancelled",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "file_cancel",
        "ok",
        &format!("Cancelled transfer {transfer_id} and cleaned partial staging"),
    );
    Ok(Json(
        serde_json::json!({ "ok": true, "status": "cancelled" }),
    ))
}

#[derive(Deserialize)]
pub struct ClipboardPolicyRequest {
    pub opt_in_enabled: bool,
}

async fn set_clipboard_policy_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<ClipboardPolicyRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    state
        .config
        .lock()
        .expect("cfg lock")
        .clipboard_opt_in_enabled = req.opt_in_enabled;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        None,
        "clipboard_policy",
        "ok",
        &format!("clipboard_opt_in_enabled={}", req.opt_in_enabled),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "clipboard_opt_in_enabled": req.opt_in_enabled,
    })))
}

#[derive(Deserialize)]
pub struct ClipboardAuthorizeRequest {
    pub text: String,
}

async fn authorize_clipboard_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<ClipboardAuthorizeRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, _sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    let opt_in = state
        .config
        .lock()
        .expect("cfg lock")
        .clipboard_opt_in_enabled;
    let gate = ClipboardSyncGate {
        opt_in_enabled: opt_in,
    };
    let reg = registry_for_device(&dev);
    let now = state.now_secs();
    gate.authorize_sync(&reg, &dev.device_id, &req.text, now)
        .map_err(|e| {
            let _ = state.db.append_audit_event(
                &meta.request_id,
                &meta.correlation_id,
                Some(&dev.device_id),
                "clipboard_sync",
                "rejected",
                &format!("{e:?}"),
            );
            map_connectivity_err(e).with_ids(meta.request_id.clone(), meta.correlation_id.clone())
        })?;

    // Store ONLY content hash/length in audit log, NEVER raw clipboard text.
    let digest = sha256_hex(req.text.as_bytes());
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "clipboard_sync",
        "ok",
        &format!(
            "Authorized clipboard sync bytes={} sha256={digest}",
            req.text.len()
        ),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "authorized": true,
        "bytes": req.text.len(),
        "sha256": digest,
    })))
}

#[derive(Deserialize)]
pub struct RequestPowerRequest {
    pub action: PowerActionKind,
}

async fn request_power_action_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<RequestPowerRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), ControlPlaneError> {
    let (dev, sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    if !dev.permissions.system_actions {
        let _ = state.db.append_audit_event(
            &meta.request_id,
            &meta.correlation_id,
            Some(&dev.device_id),
            "power_request",
            "rejected",
            "Device lacks system_actions permission",
        );
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Device lacks system_actions permission",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }

    let raw_token = format!("pwr-{}", generate_random_hex(24)?);
    let token_hash = sha256_hex(raw_token.as_bytes());
    let now = state.now_secs();
    let ttl = state
        .config
        .lock()
        .expect("cfg lock")
        .power_confirm_ttl_secs;
    state.db.issue_power_token(&PowerTokenRow {
        token_hash_hex: token_hash,
        device_id: dev.device_id.clone(),
        session_id: sess.session_id,
        action: req.action,
        issued_at_secs: now,
        expires_at_secs: now + ttl,
        consumed: false,
    })?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "power_request",
        "ok",
        &format!("Issued single-use power confirm token for {:?}", req.action),
    );
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "action": req.action,
            "power_confirm_token": raw_token,
            "expires_at_secs": now + ttl,
        })),
    ))
}

#[derive(Deserialize)]
pub struct ConfirmPowerRequest {
    pub power_confirm_token: String,
}

async fn confirm_power_action_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<ConfirmPowerRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, _sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    if !dev.permissions.system_actions {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Device lacks system_actions permission",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    let token_hash = sha256_hex(req.power_confirm_token.trim().as_bytes());
    let now = state.now_secs();
    let action = state
        .db
        .consume_power_token(&token_hash, &dev.device_id, now)
        .map_err(|e| {
            let _ = state.db.append_audit_event(
                &meta.request_id,
                &meta.correlation_id,
                Some(&dev.device_id),
                "power_confirm",
                "rejected",
                &e.message,
            );
            e.with_ids(meta.request_id.clone(), meta.correlation_id.clone())
        })?;
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "power_confirm",
        "ok",
        &format!("Authorized {:?} via explicit 2-step token", action),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "authorized_action": action,
        "executed_os_power_command": false,
    })))
}

async fn wan_status_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    let policy = state.wan_policy.lock().expect("wan lock").clone();
    let policy_for_probe = policy.clone();
    let diagnostics =
        tokio::task::spawn_blocking(move || probe_host_wan_diagnostics(&policy_for_probe, &[], 0))
            .await
            .map_err(|e| {
                ControlPlaneError::new(
                    ControlPlaneErrorCode::InternalError,
                    format!("WAN diagnostic probe task failed: {e}"),
                )
                .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
            })?;
    let authorized = !dev.revoked && policy.remote_access_enabled && dev.permissions.view;
    Ok(Json(serde_json::json!({
        "ok": true,
        "device_id": dev.device_id,
        "session_id": sess.session_id,
        "remote_access_enabled": policy.remote_access_enabled,
        "authorized_for_wan": authorized,
        "wan_policy": policy,
        "diagnostics": diagnostics,
    })))
}

#[derive(Deserialize)]
pub struct UpdateWanConfigRequest {
    pub remote_access_enabled: bool,
    pub default_profile: Option<WanProfilePreset>,
    pub max_mobile_bitrate_kbps: Option<u32>,
}

async fn wan_config_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<UpdateWanConfigRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id)?;
    let updated = {
        let mut policy = state.wan_policy.lock().expect("wan lock");
        policy.remote_access_enabled = req.remote_access_enabled;
        if let Some(p) = req.default_profile {
            policy.default_profile = p;
        }
        if let Some(cap) = req.max_mobile_bitrate_kbps {
            policy.max_mobile_bitrate_kbps = cap.clamp(1_000, 30_000);
        }
        if !policy.remote_access_enabled {
            policy.active_wan_session_id = None;
            policy.active_remote_device_id = None;
        }
        policy.clone()
    };
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        None,
        "wan_config_updated",
        "ok",
        &format!(
            "remote_access_enabled={} max_kbps={}",
            updated.remote_access_enabled, updated.max_mobile_bitrate_kbps
        ),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "wan_policy": updated,
    })))
}

#[derive(Deserialize)]
pub struct AuthorizeWanSessionRequest {
    pub overlay_ip: String,
    pub streaming_mode: StreamingMode,
    pub profile_preset: Option<WanProfilePreset>,
    pub peer_public_key: Option<String>,
}

async fn wan_authorize_session_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
    Json(req): Json<AuthorizeWanSessionRequest>,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let (dev, sess) =
        state.require_device_session(&headers, &meta.request_id, &meta.correlation_id)?;
    if !dev.permissions.view {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::Forbidden,
            "Device lacks view permission for WAN remote access",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    if req.streaming_mode != StreamingMode::SecureWan {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::BadRequest,
            "WAN authorization requires streaming_mode=secure_wan",
        )
        .with_ids(meta.request_id, meta.correlation_id));
    }
    if let Some(ref pk) = req.peer_public_key {
        if !is_valid_overlay_public_key(pk) {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::BadRequest,
                "Invalid overlay peer_public_key format",
            )
            .with_ids(meta.request_id, meta.correlation_id));
        }
    }
    let validated_addr = validate_wan_overlay_ip(&req.overlay_ip).map_err(|_| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::BadRequest,
            "WAN endpoint must be an encrypted WireGuard/Tailscale overlay address (100.64.0.0/10 or fd00::/8 ULA)",
        )
        .with_ids(meta.request_id.clone(), meta.correlation_id.clone())
    })?;
    let policy_snap = {
        let mut policy = state.wan_policy.lock().expect("wan lock");
        if !policy.remote_access_enabled {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::Forbidden,
                "Remote WAN access is disabled by default; enable it on the Windows host first",
            )
            .with_ids(meta.request_id, meta.correlation_id));
        }
        policy.active_wan_session_id = Some(sess.session_id.clone());
        policy.active_remote_device_id = Some(dev.device_id.clone());
        policy.clone()
    };

    let mut profile =
        WanStreamProfile::from_preset(req.profile_preset.unwrap_or(policy_snap.default_profile));
    profile.max_bitrate_kbps = policy_snap.max_mobile_bitrate_kbps;
    if profile.target_bitrate_kbps > profile.max_bitrate_kbps {
        profile.target_bitrate_kbps = profile.max_bitrate_kbps;
    }

    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        Some(&dev.device_id),
        "wan_session_authorized",
        "ok",
        &format!(
            "Authorized WAN Desktop stream on overlay {} profile={:?}",
            validated_addr, profile.preset
        ),
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "authorized": true,
        "device_id": dev.device_id,
        "session_id": sess.session_id,
        "overlay_ip": validated_addr.to_string(),
        "peer_identity_verified": req.peer_public_key.is_some(),
        "desktop_target_app": "Desktop",
        "profile": profile,
        "estimated_gb_per_hour": profile.estimated_gb_per_hour(),
        "sunshine_web_ui_locked_localhost": true,
    })))
}

async fn wan_disconnect_handler(
    State(state): State<Arc<ControlPlaneState>>,
    Extension(meta): Extension<RequestMeta>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ControlPlaneError> {
    let device_id_opt =
        match state.require_admin_auth(&headers, &meta.request_id, &meta.correlation_id) {
            Ok(()) => None,
            Err(_) => {
                let (dev, _sess) = state.require_device_session(
                    &headers,
                    &meta.request_id,
                    &meta.correlation_id,
                )?;
                Some(dev.device_id)
            }
        };
    let updated = {
        let mut policy = state.wan_policy.lock().expect("wan lock");
        policy.active_wan_session_id = None;
        policy.active_remote_device_id = None;
        policy.clone()
    };
    let _ = state.db.append_audit_event(
        &meta.request_id,
        &meta.correlation_id,
        device_id_opt.as_deref(),
        "wan_session_disconnected",
        "ok",
        "Cleared active WAN streaming session cleanly",
    );
    Ok(Json(serde_json::json!({
        "ok": true,
        "wan_policy": updated,
    })))
}
