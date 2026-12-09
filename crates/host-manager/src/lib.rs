//! NexaDesk Phase 3 Common Rust Host Manager library crate.

pub mod adapters;
pub mod capabilities;
pub mod contracts;
pub mod desktop_audio;
pub mod desktop_hdr;
pub mod error;
pub mod gaming_profiles;
pub mod ipc;
pub mod manager;
pub mod model;
pub mod network_failover;
pub mod process;
pub mod stutter;
pub mod telemetry;
pub mod virtual_gamepad;
pub mod wan;

pub use adapters::{
    DesktopNexaAdapter, EngineAdapter, GamingSunshineAdapter, NativeStreamingEngineBoundary,
    StartOutcome,
};
pub use capabilities::{probe_windows_capabilities, CapabilityProbe, WindowsCapabilityProbe};
pub use contracts::{
    negotiate_protocol_compatibility, nexadesk_component_catalog, CompatibilityDecision,
    ComponentDistributionBoundary, ComponentInventoryEntry, EncoderBackendKind, EngineCapabilities,
    EngineError, EngineErrorCode, EngineLifecycle, InputCapability, ProtocolCompatibilityRange,
    ProtocolVersion, SessionState, TransportCapability, VideoCodec,
};
pub use desktop_audio::{
    audit_desktop_audio_pipeline, classify_audio_endpoint, evaluate_desktop_audio_state,
    AudioEndpointKind, DesktopAudioAuditReport, DesktopAudioPlaybackProbe,
    DesktopAudioPlaybackState, DesktopAudioStateDiagnostics, DesktopAudioTransportStatus,
};
pub use desktop_hdr::{
    convert_frame_to_bgra8_sdr, f16_bits_to_f32, linear_to_srgb_u8, requires_surface_recreate,
    tone_map_scrgb_pixel, validate_copy_resource_compatibility, DxgiColorSpace, DxgiPixelFormat,
    HdrPipelineDefect, HdrToneMapConfig, HdrToneMapOperator, SurfaceCacheKey,
};
pub use error::{ErrorCode, HostError};
pub use gaming_profiles::{
    recommend_gaming_profile, recommend_gaming_profile_with_diagnostics,
    AdaptiveProfileRecommendation, GamingQualityPreset,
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
    classify_session_stutter_events, classify_stutter_events, detect_gradual_degradation,
    ConfidenceLevel, StutterCause, StutterEvent, StutterHistory,
};
pub use telemetry::{
    collect_live_telemetry, parse_nvidia_smi_telemetry_line, parse_sunshine_log_diagnostics,
    read_live_sunshine_log_diagnostics, record_incident_marker, ClientOverlayMetrics,
    HostTelemetrySample, IncidentMarker, NetworkProbeSample, NvSmiTelemetry,
    SunshineStreamDiagnostics, CLIENT_TELEMETRY_UNAVAILABLE,
};
pub use virtual_gamepad::{
    detect_legacy_vigem_summary, FutureWindowsGamepadBackend, GamepadBackendKind,
    GamepadBackendStatus, GamepadCapabilities, GamepadOwnership, GamepadProbeOutcome,
    LegacyVigemBackend, MockGamepadBackend, ViiperPrototypeBackend, VirtualGamepadBackend,
    VirtualGamepadBackendSummary, VirtualGamepadMatrix, VirtualGamepadRegistry,
};
pub use wan::{
    adapt_wan_profile, classify_ip_scope, classify_nat_indicator, compute_latency_summary,
    estimated_gb_for_duration, estimated_gb_per_hour, mask_ipv4_for_logs,
    parse_tailscale_status_json, probe_host_wan_diagnostics, AdaptiveWanDecision, DataCapStatus,
    LatencySummary, NatClassification, NetworkScope, StreamingMode, TailscalePeerSummary,
    TailscaleStatusSummary, TunnelRouteType, WanConnectionState, WanDiagnosticReport,
    WanHostPolicy, WanProfilePreset, WanStreamProfile,
};
