//! NexaDesk Phase 3 Common Rust Host Manager library crate.

pub mod adapters;
pub mod capabilities;
pub mod error;
pub mod gaming_profiles;
pub mod ipc;
pub mod manager;
pub mod model;
pub mod network_failover;
pub mod process;
pub mod stutter;
pub mod telemetry;

pub use adapters::{DesktopNexaAdapter, EngineAdapter, GamingSunshineAdapter, StartOutcome};
pub use capabilities::{probe_windows_capabilities, CapabilityProbe, WindowsCapabilityProbe};
pub use error::{ErrorCode, HostError};
pub use gaming_profiles::{
    recommend_gaming_profile, AdaptiveProfileRecommendation, GamingQualityPreset,
};
pub use ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, IpcResponse, MAX_IPC_MESSAGE_BYTES,
    PROTOCOL_VERSION, WINDOWS_PIPE_NAME, WINDOWS_RUNTIME_MUTEX_NAME,
};
pub use manager::{GamingTelemetryReport, HostManager};
pub use model::{
    CapabilityStatus, DesktopStatusSnapshot, DiagnosticEvent, EngineCapabilitySummary,
    EngineHealth, EngineId, EngineMode, GamingActionOutcome, GamingActionResult,
    GamingProfileConfig, HostState, HostStatusSnapshot, ManagerRuntimeState, OwnershipKind,
    PermissionEnforcement, PermissionSupport, RestartPolicy, RuntimeEngineDetails,
    SessionPermissions, SessionStatus, WindowsCapabilityReport,
};
pub use network_failover::{
    discover_windows_network_paths, score_network_path, ConnectionState, FailoverDecision,
    FailoverPolicy, NetworkFailoverController, NetworkPathCandidate, PathKind, PathQualityMetrics,
    ScoredPath,
};
pub use process::{
    redact_home_path, redact_sensitive_text, AtomicStateStore, ManagedProcessRecord,
    OsProcessController, OwnershipRegistry, PersistedHostState, ProcessController, ProcessIdentity,
};
pub use stutter::{
    classify_stutter_events, ConfidenceLevel, StutterCause, StutterEvent, StutterHistory,
};
pub use telemetry::{
    collect_live_telemetry, parse_nvidia_smi_telemetry_line, ClientOverlayMetrics,
    HostTelemetrySample, NetworkProbeSample, NvSmiTelemetry, CLIENT_TELEMETRY_UNAVAILABLE,
};
