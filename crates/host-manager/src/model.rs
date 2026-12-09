//! Core domain models aligned with NexaDesk Phase 3 Host Contracts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Runtime state of the persistent Native Host Manager daemon/server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ManagerRuntimeState {
    NotRunning,
    Starting,
    Ready,
    Degraded,
    Stopping,
    Stopped,
    Error,
}

/// Ownership classification of a running host engine process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OwnershipKind {
    #[default]
    ManagedByNative,
    PowershellLauncher,
    ExternalUnmanaged,
}

/// Explicit Gaming lifecycle outcome codes returned over IPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GamingActionOutcome {
    HostReady,
    HostAlreadyRunning,
    UnmanagedProcessRefused,
    ConnectionNeedsAttention,
    Stopped,
}

/// Host Manager lifecycle state per `docs/phase-3/HOST_LIFECYCLE_AND_IPC.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostState {
    Stopped,
    Starting,
    AwaitingPermission,
    Ready,
    SessionActive,
    Stopping,
    Failed,
    Unsupported,
}

/// Streaming mode owned by an engine adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMode {
    Gaming,
    Desktop,
}

/// Supported upstream and NexaDesk engine identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineId {
    Sunshine,
    NexadeskDesktop,
    NexadeskNative,
    Rustdesk,
}

/// Explicit capability verification state required by Phase 3 Stage 3.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    Available,
    Unavailable,
    Detected,
    NotTested,
    Error,
}

/// Runtime health of an engine process (kept separate from hardware capability).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineHealth {
    Unknown,
    Healthy,
    Unhealthy,
    NotRunning,
}

/// How reliably a host-manager permission flag is enforced by the backing engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PermissionEnforcement {
    Enforced,
    Partial,
    Unsupported,
}

/// Session permission state controlled by the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionPermissions {
    pub view: bool,
    pub input: bool,
    pub audio: bool,
}

impl Default for SessionPermissions {
    fn default() -> Self {
        Self {
            view: true,
            input: true,
            audio: true,
        }
    }
}

/// Honest per-engine capability & permission enforcement matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionSupport {
    pub view_toggle: PermissionEnforcement,
    pub input_toggle: PermissionEnforcement,
    pub audio_toggle: PermissionEnforcement,
    pub host_consent_prompt: PermissionEnforcement,
    pub notes: Vec<String>,
}

/// Verified Phase 2/3 Gaming profile defaults preserved cleanly without auto-escalation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamingProfileConfig {
    pub resolution: String,
    pub fps: u32,
    pub bitrate_kbps: u32,
    pub frame_pacing: String,
    pub audio_fx_on: bool,
    pub hdr_enabled: bool,
}

impl Default for GamingProfileConfig {
    fn default() -> Self {
        Self {
            resolution: "1920x1080".to_string(),
            fps: 60,
            bitrate_kbps: 10_000,
            frame_pacing: "balanced".to_string(),
            audio_fx_on: true,
            hdr_enabled: false,
        }
    }
}

/// Session state visible to both local UI and Host Manager.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStatus {
    pub host_state: HostState,
    pub active_mode: Option<EngineMode>,
    pub active_engine: Option<EngineId>,
    pub visible_indicator_active: bool,
    pub awaiting_host_consent: bool,
    pub remote_peer_hint: Option<String>,
    pub permissions: SessionPermissions,
    pub permission_enforcement: Option<PermissionSupport>,
    pub local_lan_ip: Option<String>,
    pub network_profile: Option<String>,
}

/// Live runtime telemetry for the backing streaming engine (sanitized).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RuntimeEngineDetails {
    pub executable_path: Option<String>,
    pub config_path: Option<String>,
    pub version: Option<String>,
    pub binding_mode: Option<String>,
    pub tcp_ports: Vec<u16>,
    pub udp_ports: Vec<u16>,
    pub ownership: Option<OwnershipKind>,
}

/// Action outcome wrapper returned by StartGaming / StopGaming over IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamingActionResult {
    pub outcome: GamingActionOutcome,
    pub message: String,
    pub session: SessionStatus,
    pub details: RuntimeEngineDetails,
    pub warnings: Vec<String>,
}

/// Honest Desktop engine availability and limitation status returned by GetDesktopStatus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopStatusSnapshot {
    pub engine_id: EngineId,
    pub health: EngineHealth,
    pub available: bool,
    pub live_launch_supported: bool,
    pub pid: Option<u32>,
    pub status_code: String,
    pub message: String,
    pub limits: Vec<String>,
}

/// Summary status snapshot returned by `GetHostStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostStatusSnapshot {
    pub protocol_version: String,
    pub runtime_state: ManagerRuntimeState,
    pub host_state: HostState,
    pub active_mode: Option<EngineMode>,
    pub gaming_health: EngineHealth,
    pub gaming_pid: Option<u32>,
    pub gaming_managed_by_nexadesk: bool,
    pub gaming_ownership: Option<OwnershipKind>,
    pub gaming_details: RuntimeEngineDetails,
    pub desktop_health: EngineHealth,
    pub desktop_pid: Option<u32>,
    pub desktop_managed_by_nexadesk: bool,
    pub desktop_live_launch_supported: bool,
    pub local_lan_ip: Option<String>,
    pub network_profile: Option<String>,
    pub connection_status: String,
    pub visible_session_indicator: bool,
    pub gaming_baseline: GamingProfileConfig,
    pub warnings: Vec<String>,
}

/// Bounded crash restart policy per `HOST_LIFECYCLE_AND_IPC.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestartPolicy {
    pub max_consecutive_failures: u32,
    pub backoff_ms: u64,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        Self {
            max_consecutive_failures: 3,
            backoff_ms: 2_000,
        }
    }
}

/// Sanitized diagnostic event stored in the Host Manager ring buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticEvent {
    pub timestamp_epoch_ms: u64,
    pub severity: String,
    pub source: String,
    pub message: String,
}

/// Read-only capability entry matching `PHASE_3_HOST_CAPABILITY_SCHEMA.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineCapabilitySummary {
    pub engine_id: String,
    pub version: String,
    pub upstream_commit: String,
    pub mode: EngineMode,
    pub available: bool,
    pub health: EngineHealth,
    pub capture: Vec<String>,
    pub audio: Vec<String>,
    pub encoder_backends: Vec<String>,
    pub input: Vec<String>,
    pub virtual_gamepad_backend: Option<String>,
    pub virtual_gamepad_license_status: Option<String>,
}

/// Complete read-only capability manifest separating hardware/driver probe from runtime health.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsCapabilityReport {
    pub schema_version: String,
    pub platform: String,
    pub os_version: String,
    pub architecture: String,
    pub host_state: HostState,
    pub cpu_logical_cores: u32,
    pub total_memory_mb: u64,
    pub available_memory_mb: u64,
    pub gpu_name: Option<String>,
    pub gpu_driver: Option<String>,
    pub gpu_vram_mb: Option<u64>,
    pub nvenc_status: CapabilityStatus,
    pub dxgi_hdr_support: CapabilityStatus,
    pub display_hdr_active: CapabilityStatus,
    pub display_count: Option<u32>,
    pub active_lan_adapter: Option<String>,
    pub active_lan_ip: Option<String>,
    pub wifi_band: Option<String>,
    pub wifi_link_mbps: Option<String>,
    pub firewall_profile: Option<String>,
    pub firewall_private_rules_status: CapabilityStatus,
    pub firewall_public_exposure_warning: bool,
    pub sunshine_install_status: CapabilityStatus,
    pub sunshine_running: bool,
    pub vb_cable_status: CapabilityStatus,
    pub audio_capture_endpoints: Vec<String>,
    pub controller_backend_name: Option<String>,
    pub controller_backend_status: CapabilityStatus,
    pub controller_production_target: String,
    pub engines: Vec<EngineCapabilitySummary>,
    pub permissions: BTreeMap<String, String>,
    pub limitations: Vec<String>,
}
