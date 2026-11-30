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
