//! Typed, hardened Named Pipe IPC bridge connecting the Tauri 2 desktop UI
//! exclusively to the persistent `nexadesk-host-manager` runtime.
//! Never manages Sunshine directly and never exposes shell execution.

use nexadesk_host_manager::ipc::send_ipc_command;
use nexadesk_host_manager::{
    redact_home_path, redact_sensitive_text, AdaptiveProfileRecommendation,
    DesktopAudioAuditReport, DesktopStatusSnapshot, ErrorCode, FailoverDecision,
    GamingActionResult, GamingQualityPreset, GamingTelemetryReport, HostError, HostStatusSnapshot,
    IncidentMarker, IpcCommand, IpcResponse, SessionPermissions, SessionStatus,
    VirtualGamepadMatrix, WanDiagnosticReport, WanHostPolicy, WindowsCapabilityReport,
    WINDOWS_PIPE_NAME,
};
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const EXPECTED_MANAGER_EXE: &str = "nexadesk-host-manager.exe";
const STARTUP_WAIT_TIMEOUT: Duration = Duration::from_secs(6);
const STARTUP_POLL_INTERVAL: Duration = Duration::from_millis(120);

/// Sanitized, structured error returned cleanly across the Tauri command boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BridgeError {
    pub code: String,
    pub message: String,
    pub manager_not_running: bool,
}

impl BridgeError {
    pub fn from_host_error(err: HostError) -> Self {
        let code = serde_json::to_value(err.code)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "io_error".to_string());
        let not_running = err.code == ErrorCode::Timeout && err.message.contains("NOT_RUNNING");
        Self {
            code,
            message: redact_sensitive_text(&err.message),
            manager_not_running: not_running,
        }
    }

    pub fn custom(code: &str, message: impl AsRef<str>, manager_not_running: bool) -> Self {
        Self {
            code: code.to_string(),
            message: redact_sensitive_text(message.as_ref()),
            manager_not_running,
        }
    }
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

/// Sanitized response returned by `ShutdownManager`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutdownAck {
    pub runtime_state: String,
    pub message: String,
}

/// Abstract IPC + bounded `--serve` launcher trait for deterministic bridge unit tests.
pub trait ManagerTransport: Send + Sync {
    fn send_command(&self, pipe_name: &str, cmd: IpcCommand) -> Result<IpcResponse, HostError>;
    fn spawn_serve(&self, exe_path: &Path) -> Result<u32, HostError>;
}

/// Production Windows transport using `\\.\pipe\nexadesk-host-manager`.
#[derive(Debug, Default)]
pub struct WindowsPipeTransport;

static LOCAL_PIPE_SERIALIZER: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl ManagerTransport for WindowsPipeTransport {
    fn send_command(&self, pipe_name: &str, cmd: IpcCommand) -> Result<IpcResponse, HostError> {
        #[cfg(windows)]
        {
            let _guard = LOCAL_PIPE_SERIALIZER.lock();
            send_ipc_command(pipe_name, cmd)
        }
        #[cfg(not(windows))]
        {
            let _ = (pipe_name, cmd);
            Err(HostError::new(
                ErrorCode::NotImplemented,
                "Windows Named Pipe IPC is only supported on Windows",
            ))
        }
    }

    fn spawn_serve(&self, exe_path: &Path) -> Result<u32, HostError> {
        if !exe_path.is_file() {
            return Err(HostError::new(
                ErrorCode::EngineNotFound,
                format!(
                    "Host Manager binary not found: {}",
                    redact_home_path(exe_path)
                ),
            ));
        }

        let mut cmd = Command::new(exe_path);
        cmd.arg("--serve")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd.spawn().map_err(|e| {
            HostError::new(
                ErrorCode::ProcessStartFailed,
                format!(
                    "Failed to start Host Manager ({}): {e}",
                    redact_home_path(exe_path)
                ),
            )
        })?;
        Ok(child.id())
    }
}

/// Shared Host Manager IPC bridge used by both Tauri commands and System Tray handlers.
#[derive(Clone)]
pub struct HostManagerBridge {
    pipe_name: String,
    manager_exe_override: Option<PathBuf>,
    transport: Arc<dyn ManagerTransport>,
}

impl Default for HostManagerBridge {
    fn default() -> Self {
        Self {
            pipe_name: WINDOWS_PIPE_NAME.to_string(),
            manager_exe_override: None,
            transport: Arc::new(WindowsPipeTransport),
        }
    }
}

impl HostManagerBridge {
    /// Constructs a bridge with explicit pipe name, binary override, and transport (for tests).
    pub fn with_transport(
        pipe_name: impl Into<String>,
        manager_exe_override: Option<PathBuf>,
        transport: Arc<dyn ManagerTransport>,
    ) -> Self {
        Self {
            pipe_name: pipe_name.into(),
            manager_exe_override,
            transport,
        }
    }

    /// Locates the verified `nexadesk-host-manager.exe` binary cleanly.
    pub fn discover_manager_executable(&self) -> Result<PathBuf, HostError> {
        if let Some(custom) = &self.manager_exe_override {
            if custom.is_file() {
                return Ok(custom.clone());
            }
            return Err(HostError::new(
                ErrorCode::EngineNotFound,
                format!(
                    "Configured Host Manager binary does not exist: {}",
                    redact_home_path(custom)
                ),
            ));
        }

        let mut candidates = Vec::new();
        if let Ok(curr) = std::env::current_exe() {
            if let Some(dir) = curr.parent() {
                candidates.push(dir.join(EXPECTED_MANAGER_EXE));
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("target").join("debug").join(EXPECTED_MANAGER_EXE));
            candidates.push(
                cwd.join("target")
                    .join("release")
                    .join(EXPECTED_MANAGER_EXE),
            );
            candidates.push(
                cwd.join("NexaDesk")
                    .join("target")
                    .join("debug")
                    .join(EXPECTED_MANAGER_EXE),
            );
            candidates.push(
                cwd.join("NexaDesk")
                    .join("target")
                    .join("release")
                    .join(EXPECTED_MANAGER_EXE),
            );
        }
        // Check workspace root relative to crate manifest at compile time for `cargo tauri dev`.
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        if let Some(repo_root) = manifest_dir
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            candidates.push(
                repo_root
                    .join("target")
                    .join("debug")
                    .join(EXPECTED_MANAGER_EXE),
            );
            candidates.push(
                repo_root
                    .join("target")
                    .join("release")
                    .join(EXPECTED_MANAGER_EXE),
            );
        }

        candidates
            .into_iter()
            .find(|p| p.is_file() && p.file_name() == Some(OsStr::new(EXPECTED_MANAGER_EXE)))
            .ok_or_else(|| {
                HostError::new(
                    ErrorCode::EngineNotFound,
                    "Unable to locate nexadesk-host-manager.exe; build crates/host-manager first",
                )
            })
    }

    fn call_typed<T: for<'de> Deserialize<'de>>(&self, cmd: IpcCommand) -> Result<T, BridgeError> {
        let resp = self
            .transport
            .send_command(&self.pipe_name, cmd)
            .map_err(BridgeError::from_host_error)?;

        if !resp.ok {
            let host_err = resp.error.unwrap_or_else(|| {
                HostError::new(ErrorCode::IoError, "Host Manager returned an empty error")
            });
            return Err(BridgeError::from_host_error(host_err));
        }

        let val = resp.result.ok_or_else(|| {
            BridgeError::custom(
                "invalid_ipc_request",
                "Host Manager IPC response omitted result payload",
                false,
            )
        })?;

        serde_json::from_value::<T>(val).map_err(|e| {
            BridgeError::custom(
                "invalid_ipc_request",
                format!("Invalid IPC payload schema from Host Manager: {e}"),
                false,
            )
        })
    }

    pub fn get_host_status(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::GetHostStatus)
    }

    pub fn get_capabilities(&self) -> Result<WindowsCapabilityReport, BridgeError> {
        self.call_typed(IpcCommand::GetCapabilities)
    }

    pub fn get_gaming_status(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.get_host_status()
    }

    pub fn start_gaming(&self) -> Result<GamingActionResult, BridgeError> {
        self.call_typed(IpcCommand::StartGaming)
    }

    pub fn stop_gaming(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::StopGaming)
    }

    /// Safely restarts ONLY a Native-managed Gaming session via IPC; refuses unmanaged processes.
    pub fn restart_gaming(&self) -> Result<GamingActionResult, BridgeError> {
        let current = self.get_host_status()?;
        if current.gaming_pid.is_some() {
            if !current.gaming_managed_by_nexadesk {
                return Err(BridgeError::custom(
                    "unmanaged_process_protected",
                    "UNMANAGED_PROCESS_REFUSED: Running Sunshine is external or owned by PowerShell; Restart/Recover refuses to stop unmanaged processes.",
                    false,
                ));
            }
            let _ = self.stop_gaming()?;
            std::thread::sleep(Duration::from_millis(350));
        }
        self.start_gaming()
    }

    pub fn get_desktop_status(&self) -> Result<DesktopStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::GetDesktopStatus)
    }

    pub fn start_desktop(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::StartDesktop)
    }

    pub fn stop_desktop(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::StopDesktop)
    }

    pub fn get_session_status(&self) -> Result<SessionStatus, BridgeError> {
        self.call_typed(IpcCommand::GetSessionStatus)
    }

    pub fn emergency_disconnect(&self) -> Result<HostStatusSnapshot, BridgeError> {
        self.call_typed(IpcCommand::EmergencyDisconnect)
    }

    pub fn shutdown_host_manager(&self) -> Result<ShutdownAck, BridgeError> {
        self.call_typed(IpcCommand::ShutdownManager)
    }

    pub fn get_gaming_telemetry(&self) -> Result<GamingTelemetryReport, BridgeError> {
        self.call_typed(IpcCommand::GetGamingTelemetry)
    }

    pub fn mark_incident(&self, note: Option<String>) -> Result<IncidentMarker, BridgeError> {
        let cleaned = match note {
            Some(raw) => {
                let sanitized: String = raw
                    .chars()
                    .filter(|c| !c.is_control() || *c == ' ')
                    .collect();
                let trimmed = sanitized.trim().to_string();
                if trimmed.is_empty() {
                    return Err(BridgeError::custom(
                        "invalid_ipc_request",
                        "Incident note cannot consist only of whitespace or control characters",
                        false,
                    ));
                }
                if trimmed.chars().count() > 280 {
                    return Err(BridgeError::custom(
                        "invalid_ipc_request",
                        "Incident note must be 280 characters or fewer",
                        false,
                    ));
                }
                Some(trimmed)
            }
            None => None,
        };
        self.call_typed(IpcCommand::MarkIncident(cleaned))
    }

    pub fn get_network_paths(&self) -> Result<FailoverDecision, BridgeError> {
        self.call_typed(IpcCommand::GetNetworkPaths)
    }

    pub fn recommend_gaming_profile(
        &self,
        preset: &str,
    ) -> Result<AdaptiveProfileRecommendation, BridgeError> {
        let parsed = match preset.trim().to_ascii_lowercase().as_str() {
            "quality" => GamingQualityPreset::Quality,
            "balanced" | "" => GamingQualityPreset::Balanced,
            "smooth_gameplay" => GamingQualityPreset::SmoothGameplay,
            "low_latency" => GamingQualityPreset::LowLatency,
            other => {
                return Err(BridgeError::custom(
                    "invalid_ipc_request",
                    format!(
                        "Unsupported gaming quality preset '{other}'. Use quality, balanced, smooth_gameplay, or low_latency."
                    ),
                    false,
                ));
            }
        };
        self.call_typed(IpcCommand::RecommendGamingProfile(parsed))
    }

    pub fn get_desktop_audio_audit(&self) -> Result<DesktopAudioAuditReport, BridgeError> {
        self.call_typed(IpcCommand::GetDesktopAudioAudit)
    }

    pub fn get_virtual_gamepad_status(&self) -> Result<VirtualGamepadMatrix, BridgeError> {
        self.call_typed(IpcCommand::GetVirtualGamepadStatus)
    }

    pub fn set_session_permissions(
        &self,
        permissions: SessionPermissions,
    ) -> Result<SessionStatus, BridgeError> {
        self.call_typed(IpcCommand::SetSessionPermissions(permissions))
    }

    pub fn get_wan_diagnostics(&self) -> Result<WanDiagnosticReport, BridgeError> {
        self.call_typed(IpcCommand::GetWanDiagnostics)
    }

    pub fn get_wan_policy(&self) -> Result<WanHostPolicy, BridgeError> {
        self.call_typed(IpcCommand::GetWanPolicy)
    }

    pub fn set_wan_remote_access(&self, enabled: bool) -> Result<WanHostPolicy, BridgeError> {
        self.call_typed(IpcCommand::SetWanRemoteAccess(enabled))
    }

    pub fn disconnect_wan_session(&self) -> Result<WanHostPolicy, BridgeError> {
        self.call_typed(IpcCommand::DisconnectWanSession)
    }

    /// Detects an active Host Manager or spawns `nexadesk-host-manager.exe --serve`
    /// and waits within a bounded timeout until Named Pipe IPC verifies `READY`.
    pub fn start_host_manager(&self) -> Result<HostStatusSnapshot, BridgeError> {
        if let Ok(existing) = self.get_host_status() {
            return Ok(existing);
        }

        let exe = self
            .discover_manager_executable()
            .map_err(BridgeError::from_host_error)?;
        let _spawned_pid = self
            .transport
            .spawn_serve(&exe)
            .map_err(BridgeError::from_host_error)?;

        let deadline = Instant::now() + STARTUP_WAIT_TIMEOUT;
        while Instant::now() < deadline {
            if let Ok(snap) = self.get_host_status() {
                return Ok(snap);
            }
            std::thread::sleep(STARTUP_POLL_INTERVAL);
        }

        Err(BridgeError::custom(
            "timeout",
            "Timed out waiting for NexaDesk Host Manager Named Pipe server to become ready",
            true,
        ))
    }
}
