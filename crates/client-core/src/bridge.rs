//! Authenticated Host Manager contract adapter (`Phase 4.4`) reusing Phase 3 IPC allowlist.
//! Explicitly distinguishes real transports from `MockHostTransport` test doubles.

use crate::pairing::{CredentialStore, PairingError};
use nexadesk_host_manager::{
    ErrorCode, HostError, IpcCommand, IpcRequest, IpcResponse, SessionPermissions, PROTOCOL_VERSION,
};
use serde_json::json;

/// Abstraction over transport to the Windows Host Manager IPC endpoint or authenticated gateway.
pub trait HostTransport {
    fn is_simulated(&self) -> bool;
    fn send(&mut self, request: IpcRequest) -> Result<IpcResponse, HostError>;
}

/// Connection lifecycle state for real host transport instances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Failed,
}

/// Bounded retry/backoff settings for `LocalPipeHostTransport`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportConfig {
    pub max_retries: u32,
    pub retry_backoff_ms: u64,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            max_retries: 2,
            retry_backoff_ms: 80,
        }
    }
}

/// Real local IPC transport connecting to `nexadesk-host-manager`'s authenticated Windows Named Pipe.
/// On non-Windows hosts returns honest `ErrorCode::NotImplemented` (never fakes connectivity).
#[derive(Debug, Clone)]
pub struct LocalPipeHostTransport {
    pipe_name: String,
    config: TransportConfig,
    state: TransportConnectionState,
}

impl LocalPipeHostTransport {
    pub fn new(pipe_name: impl Into<String>, config: TransportConfig) -> Self {
        Self {
            pipe_name: pipe_name.into(),
            config,
            state: TransportConnectionState::Disconnected,
        }
    }

    pub fn state(&self) -> TransportConnectionState {
        self.state
    }
}

impl HostTransport for LocalPipeHostTransport {
    fn is_simulated(&self) -> bool {
        false
    }

    fn send(&mut self, request: IpcRequest) -> Result<IpcResponse, HostError> {
        #[cfg(windows)]
        {
            self.state = if matches!(self.state, TransportConnectionState::Connected) {
                TransportConnectionState::Reconnecting
            } else {
                TransportConnectionState::Connecting
            };
            let attempts = self.config.max_retries.saturating_add(1);
            let mut last_err = None;
            for attempt in 0..attempts {
                match nexadesk_host_manager::ipc::send_ipc_request(&self.pipe_name, &request) {
                    Ok(resp) => {
                        self.state = TransportConnectionState::Connected;
                        return Ok(resp);
                    }
                    Err(err) => {
                        let retryable = matches!(err.code, ErrorCode::Timeout | ErrorCode::IoError);
                        last_err = Some(err);
                        if !retryable || attempt + 1 >= attempts {
                            break;
                        }
                        self.state = TransportConnectionState::Reconnecting;
                        std::thread::sleep(std::time::Duration::from_millis(
                            self.config.retry_backoff_ms,
                        ));
                    }
                }
            }
            self.state = TransportConnectionState::Failed;
            Err(last_err.unwrap_or_else(|| {
                HostError::new(
                    ErrorCode::IoError,
                    "Named pipe transport failed without error",
                )
            }))
        }
        #[cfg(not(windows))]
        {
            let _ = (&self.pipe_name, &self.config, request);
            self.state = TransportConnectionState::Failed;
            Err(HostError::new(
                ErrorCode::NotImplemented,
                "LocalPipeHostTransport is only supported on Windows; non-Windows remote TCP/TLS gateway remains pending Phase 6",
            ))
        }
    }
}

/// Deterministic test double strictly labeled `is_simulated() == true`.
#[derive(Debug, Default)]
pub struct MockHostTransport {
    pub recorded_commands: Vec<IpcCommand>,
    pub reject_next_command: Option<HostError>,
    pub gaming_running: bool,
}

impl HostTransport for MockHostTransport {
    fn is_simulated(&self) -> bool {
        true
    }

    fn send(&mut self, request: IpcRequest) -> Result<IpcResponse, HostError> {
        if let Some(err) = self.reject_next_command.take() {
            return Ok(IpcResponse {
                protocol_version: PROTOCOL_VERSION.to_string(),
                request_id: request.request_id,
                ok: false,
                result: None,
                error: Some(err),
            });
        }

        self.recorded_commands.push(request.action.clone());
        let payload = match &request.action {
            IpcCommand::GetHostStatus => {
                json!({ "runtime_state": "READY", "gaming_health": if self.gaming_running { "healthy" } else { "not_running" } })
            }
            IpcCommand::StartGaming => {
                self.gaming_running = true;
                json!({ "outcome": "HOST_READY", "simulated_transport": true })
            }
            IpcCommand::StopGaming | IpcCommand::EmergencyDisconnect => {
                self.gaming_running = false;
                json!({ "outcome": "STOPPED", "simulated_transport": true })
            }
            IpcCommand::StartDesktop => {
                return Ok(IpcResponse {
                    protocol_version: PROTOCOL_VERSION.to_string(),
                    request_id: request.request_id,
                    ok: false,
                    result: None,
                    error: Some(HostError::new(
                        ErrorCode::NotImplemented,
                        "Desktop Mode live launch remains CONDITIONAL_NOT_IMPLEMENTED",
                    )),
                });
            }
            IpcCommand::SetSessionPermissions(perms) => {
                json!({ "updated_permissions": perms })
            }
            _ => json!({ "ok": true, "simulated_transport": true }),
        };

        Ok(IpcResponse {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: request.request_id,
            ok: true,
            result: Some(payload),
            error: None,
        })
    }
}

/// Verifies stored credentials before forwarding strict allowlisted `IpcCommand`s.
pub struct AuthenticatedHostClient<T: HostTransport> {
    pub transport: T,
    seq: u64,
}

impl<T: HostTransport> AuthenticatedHostClient<T> {
    pub fn new(transport: T) -> Self {
        Self { transport, seq: 0 }
    }

    pub fn dispatch_authenticated(
        &mut self,
        store: &CredentialStore,
        host_id: &str,
        host_fingerprint_sha256: &str,
        presented_token_secret: &str,
        command: IpcCommand,
    ) -> Result<IpcResponse, HostError> {
        store
            .verify_host_session(host_id, host_fingerprint_sha256, presented_token_secret)
            .map_err(|e| {
                let code = match e {
                    PairingError::CredentialRevoked => ErrorCode::UnauthorizedCaller,
                    PairingError::FingerprintMismatch => ErrorCode::UnauthorizedCaller,
                    _ => ErrorCode::UnauthorizedCaller,
                };
                HostError::new(code, format!("Client authentication failed: {e:?}"))
            })?;

        self.seq = self.seq.saturating_add(1);
        let req = IpcRequest {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: format!("cli-{}", self.seq),
            action: command,
        };
        self.transport.send(req)
    }

    pub fn update_permissions(
        &mut self,
        store: &CredentialStore,
        host_id: &str,
        host_fingerprint_sha256: &str,
        presented_token_secret: &str,
        perms: SessionPermissions,
    ) -> Result<IpcResponse, HostError> {
        self.dispatch_authenticated(
            store,
            host_id,
            host_fingerprint_sha256,
            presented_token_secret,
            IpcCommand::SetSessionPermissions(perms),
        )
    }
}
