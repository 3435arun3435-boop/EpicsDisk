use crate::config::{ControlPlaneConfig, PROTOCOL_VERSION};
use crate::db::{ControlPlaneDb, DeviceRecord, SessionRow};
use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use crate::telemetry::{log_structured_event, now_epoch_secs, RateLimiter};
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use nexadesk_client_core::{constant_time_eq_bytes, sha256_hex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

pub struct ControlPlaneState {
    pub config: Mutex<ControlPlaneConfig>,
    pub db: ControlPlaneDb,
    pub rate_limiter: RateLimiter,
    /// Ephemeral challenge PINs held strictly in memory (never written plaintext to SQLite).
    pub ephemeral_pins: Mutex<HashMap<String, String>>,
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
    let max_body = state.config.lock().expect("cfg lock").max_request_bytes;

    Router::new()
        .route("/healthz", get(healthz_handler))
        .route("/readyz", get(readyz_handler))
        .route("/api/v1/capabilities", get(capabilities_handler))
        .route("/api/v1/pairing/confirm", post(placeholder_pairing_confirm))
        .layer(DefaultBodyLimit::max(max_body))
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

async fn placeholder_pairing_confirm() -> ControlPlaneError {
    ControlPlaneError::new(
        ControlPlaneErrorCode::BadRequest,
        "Pairing confirm route awaiting Slice 2 implementation",
    )
}
