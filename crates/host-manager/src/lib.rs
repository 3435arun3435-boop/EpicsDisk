//! NexaDesk Phase 3 Common Rust Host Manager library crate.

pub mod adapters;
pub mod capabilities;
pub mod error;
pub mod ipc;
pub mod manager;
pub mod model;
pub mod process;

pub use adapters::{DesktopNexaAdapter, EngineAdapter, GamingSunshineAdapter, StartOutcome};
pub use capabilities::{probe_windows_capabilities, CapabilityProbe, WindowsCapabilityProbe};
pub use error::{ErrorCode, HostError};
pub use ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, IpcResponse, MAX_IPC_MESSAGE_BYTES,
    PROTOCOL_VERSION, WINDOWS_PIPE_NAME, WINDOWS_RUNTIME_MUTEX_NAME,
};
pub use manager::HostManager;
pub use model::{
    CapabilityStatus, DesktopStatusSnapshot, DiagnosticEvent, EngineCapabilitySummary,
    EngineHealth, EngineId, EngineMode, GamingActionOutcome, GamingActionResult,
    GamingProfileConfig, HostState, HostStatusSnapshot, ManagerRuntimeState, OwnershipKind,
    PermissionEnforcement, PermissionSupport, RestartPolicy, RuntimeEngineDetails,
    SessionPermissions, SessionStatus, WindowsCapabilityReport,
};
pub use process::{
    redact_home_path, redact_sensitive_text, AtomicStateStore, ManagedProcessRecord,
    OsProcessController, OwnershipRegistry, PersistedHostState, ProcessController, ProcessIdentity,
};
