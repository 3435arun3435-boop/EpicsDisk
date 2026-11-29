//! Structured error types and stable error codes for the NexaDesk Host Manager.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Stable machine-readable error codes exposed over local IPC and diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    EngineNotFound,
    EngineAlreadyRunning,
    UnmanagedProcessProtected,
    NetworkUnavailable,
    PermissionDenied,
    UnsupportedEngineCapability,
    NotImplemented,
    DuplicateServer,
    InvalidIpcRequest,
    UnauthorizedCaller,
    ProcessStartFailed,
    ProcessStopFailed,
    Timeout,
    InvalidConfiguration,
    IoError,
}

/// Typed Host Manager error with stable code and user-safe message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostError {
    pub code: ErrorCode,
    pub message: String,
}

impl HostError {
    /// Creates a new `HostError` with a stable code and descriptive message.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{:?}] {}", self.code, self.message)
    }
}

impl std::error::Error for HostError {}

impl From<std::io::Error> for HostError {
    fn from(err: std::io::Error) -> Self {
        Self::new(ErrorCode::IoError, err.to_string())
    }
}
