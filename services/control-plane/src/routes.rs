use crate::config::{
    generate_pairing_pin_6, generate_random_hex, is_sha256_hex, ControlPlaneConfig,
    PROTOCOL_VERSION,
};
use crate::db::{
    ControlPlaneDb, DeviceRecord, PairingChallengeRow, RegisterDeviceParams, SessionRow,
};
use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use crate::telemetry::{log_structured_event, now_epoch_secs, RateLimiter};
use axum::body::Body;
use axum::extract::{Extension, Path as AxumPath, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nexadesk_client_core::connectivity::{ExtendedSessionPermissions, QrPairingPayload};
use nexadesk_client_core::{
    compute_pairing_proof, constant_time_eq_bytes, sha256_hex, DeviceIdentity, PairingChallenge,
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
        .route("/api/v1/audit", get(list_audit_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            request_guard_middleware,
        ))
        .with_state(state)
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
        return ControlPlaneError::new(
            ControlPlaneErrorCode::RateLimited,
            "Rate limit exceeded; retry after cooldown window",
        )
        .with_ids(req_id, corr_id)
        .into_response();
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
            return ControlPlaneError::new(
                ControlPlaneErrorCode::PayloadTooLarge,
                format!("Payload exceeds limit of {effective_limit} bytes"),
            )
            .with_ids(req_id, corr_id)
            .into_response();
        }
    }

    let (parts, body) = req.into_parts();
    let body_bytes = match axum::body::to_bytes(body, effective_limit).await {
        Ok(b) => b,
        Err(_) => {
            return ControlPlaneError::new(
                ControlPlaneErrorCode::PayloadTooLarge,
                format!("Request body exceeds limit of {effective_limit} bytes"),
            )
            .with_ids(req_id, corr_id)
            .into_response();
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
    if let Ok(val) = HeaderValue::from_str(&req_id) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }
    if let Ok(val) = HeaderValue::from_str(&corr_id) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-correlation-id"), val);
    }
    if let Ok(val) = HeaderValue::from_str(PROTOCOL_VERSION) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-nexadesk-protocol"), val);
    }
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
