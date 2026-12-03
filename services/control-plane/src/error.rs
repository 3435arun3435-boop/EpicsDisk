use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Structured API error codes mapped deterministically to HTTP status codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlPlaneErrorCode {
    InvalidConfig,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    Expired,
    PayloadTooLarge,
    RateLimited,
    BadRequest,
    IntegrityMismatch,
    DatabaseError,
    InternalError,
}

impl ControlPlaneErrorCode {
    pub fn http_status(self) -> StatusCode {
        match self {
            Self::InvalidConfig | Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Expired => StatusCode::GONE,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::IntegrityMismatch => StatusCode::UNPROCESSABLE_ENTITY,
            Self::DatabaseError | Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ControlPlaneError {
    pub code: ControlPlaneErrorCode,
    pub message: String,
    pub request_id: Option<String>,
    pub correlation_id: Option<String>,
}

impl ControlPlaneError {
    pub fn new(code: ControlPlaneErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            request_id: None,
            correlation_id: None,
        }
    }

    pub fn with_ids(mut self, request_id: String, correlation_id: String) -> Self {
        self.request_id = Some(request_id);
        self.correlation_id = Some(correlation_id);
        self
    }

    pub fn is_conflict_or_constraint(&self) -> bool {
        self.code == ControlPlaneErrorCode::Conflict
    }
}

impl fmt::Display for ControlPlaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for ControlPlaneError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub ok: bool,
    pub code: ControlPlaneErrorCode,
    pub message: String,
    pub request_id: Option<String>,
    pub correlation_id: Option<String>,
}

impl IntoResponse for ControlPlaneError {
    fn into_response(self) -> Response {
        let status = self.code.http_status();
        let body = ApiErrorBody {
            ok: false,
            code: self.code,
            message: crate::telemetry::redact_control_plane_secrets(&self.message),
            request_id: self.request_id,
            correlation_id: self.correlation_id,
        };
        (status, Json(body)).into_response()
    }
}
