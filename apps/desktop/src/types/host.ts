export type CapabilityStatus =
  | "SUPPORTED"
  | "UNSUPPORTED"
  | "AVAILABLE"
  | "UNAVAILABLE"
  | "DETECTED"
  | "NOT_TESTED"
  | "ERROR";

export type ManagerRuntimeState =
  | "NOT_RUNNING"
  | "STARTING"
  | "READY"
  | "DEGRADED"
  | "STOPPING"
  | "STOPPED"
  | "ERROR";

export type HostState =
  | "stopped"
  | "starting"
  | "awaiting_permission"
  | "ready"
  | "session_active"
  | "stopping"
  | "failed"
  | "unsupported";

export type EngineHealth = "unknown" | "healthy" | "unhealthy" | "not_running";
export type EngineMode = "gaming" | "desktop";
export type OwnershipKind =
  | "MANAGED_BY_NATIVE"
  | "POWERSHELL_LAUNCHER"
  | "EXTERNAL_UNMANAGED";

export interface GamingProfileConfig {
  resolution: string;
  fps: number;
  bitrate_kbps: number;
  frame_pacing: string;
  audio_fx_on: boolean;
  hdr_enabled: boolean;
}

export interface RuntimeEngineDetails {
  executable_path: string | null;
  config_path: string | null;
  version: string | null;
  binding_mode: string | null;
  tcp_ports: number[];
  udp_ports: number[];
  ownership: OwnershipKind | null;
}

export interface HostStatusSnapshot {
  protocol_version: string;
  runtime_state: ManagerRuntimeState;
  host_state: HostState;
  active_mode: EngineMode | null;
  gaming_health: EngineHealth;
  gaming_pid: number | null;
  gaming_managed_by_nexadesk: boolean;
  gaming_ownership: OwnershipKind | null;
  gaming_details: RuntimeEngineDetails;
  desktop_health: EngineHealth;
  desktop_pid: number | null;
  desktop_managed_by_nexadesk: boolean;
  desktop_live_launch_supported: boolean;
  local_lan_ip: string | null;
  network_profile: string | null;
  connection_status: string;
  visible_session_indicator: boolean;
  gaming_baseline: GamingProfileConfig;
  warnings: string[];
}

export interface DesktopStatusSnapshot {
  engine_id: string;
  health: EngineHealth;
  available: boolean;
  live_launch_supported: boolean;
  pid: number | null;
  status_code: string;
  message: string;
  limits: string[];
}

export interface SessionStatus {
  host_state: HostState;
  active_mode: EngineMode | null;
  active_engine: string | null;
  visible_indicator_active: boolean;
  awaiting_host_consent: boolean;
  remote_peer_hint: string | null;
  permissions: {
    view: boolean;
    input: boolean;
    audio: boolean;
  };
  local_lan_ip: string | null;
  network_profile: string | null;
}

export interface GamingActionResult {
  outcome:
    | "HOST_READY"
    | "HOST_ALREADY_RUNNING"
    | "UNMANAGED_PROCESS_REFUSED"
    | "CONNECTION_NEEDS_ATTENTION"
    | "STOPPED";
  message: string;
  session: SessionStatus;
  details: RuntimeEngineDetails;
  warnings: string[];
}

export interface EngineCapabilitySummary {
  engine_id: string;
  version: string;
  upstream_commit: string;
  mode: EngineMode;
  available: boolean;
  health: EngineHealth;
  capture: string[];
  audio: string[];
  encoder_backends: string[];
  input: string[];
  virtual_gamepad_backend: string | null;
  virtual_gamepad_license_status: string | null;
}

export interface WindowsCapabilityReport {
  schema_version: string;
  platform: string;
  os_version: string;
  architecture: string;
  host_state: HostState;
  cpu_logical_cores: number;
  total_memory_mb: number;
  available_memory_mb: number;
  gpu_name: string | null;
  gpu_driver: string | null;
  gpu_vram_mb: number | null;
  nvenc_status: CapabilityStatus;
  dxgi_hdr_support: CapabilityStatus;
  display_hdr_active: CapabilityStatus;
  display_count: number | null;
  active_lan_adapter: string | null;
  active_lan_ip: string | null;
  wifi_band: string | null;
  wifi_link_mbps: string | null;
  firewall_profile: string | null;
  firewall_private_rules_status: CapabilityStatus;
  firewall_public_exposure_warning: boolean;
  sunshine_install_status: CapabilityStatus;
  sunshine_running: boolean;
  vb_cable_status: CapabilityStatus;
  audio_capture_endpoints: string[];
  controller_backend_name: string | null;
  controller_backend_status: CapabilityStatus;
  controller_production_target: string;
  engines: EngineCapabilitySummary[];
  permissions: Record<string, string>;
  limitations: string[];
}

export interface BridgeError {
  code: string;
  message: string;
  manager_not_running: boolean;
}

export interface ShutdownAck {
  runtime_state: string;
  message: string;
}

export interface TrayActionNotification {
  kind: string;
  ok: boolean;
  message: string;
}

export type NavTab =
  | "overview"
  | "gaming"
  | "desktop"
  | "hardware"
  | "diagnostics"
  | "settings"
  | "about";

export type UiHostManagerStatus =
  | "RUNNING"
  | "NOT_RUNNING"
  | "STARTING"
  | "STOPPING"
  | "FAILED";

export type UiGamingStatus =
  | "STOPPED"
  | "STARTING"
  | "RUNNING"
  | "HEALTHY"
  | "CONNECTION_NEEDS_ATTENTION"
  | "ERROR";

export type GamingQualityPreset =
  | "quality"
  | "balanced"
  | "smooth_gameplay"
  | "low_latency";

export interface SessionPermissions {
  view: boolean;
  input: boolean;
  audio: boolean;
}

export interface HostTelemetrySample {
  timestamp_epoch_ms: number;
  cpu_total_pct: number | null;
  ram_used_mb: number;
  ram_total_mb: number;
  gpu_name: string | null;
  gpu_temp_c: number | null;
  gpu_util_pct: number | null;
  vram_util_pct: number | null;
  nvenc_encoder_util_pct: number | null;
  vram_used_mb: number | null;
  vram_total_mb: number | null;
  vram_pressure_pct: number | null;
  gpu_clock_mhz: number | null;
  gpu_power_w: number | null;
  game_rendered_fps: number | null;
  stream_target_fps: number | null;
  stream_codec: string | null;
  stream_bitrate_kbps: number | null;
  stream_active_udp: boolean;
  sunshine_pid: number | null;
  sunshine_running: boolean;
  vb_cable_available: boolean;
  audio_fx_recommended: boolean;
  controller_backend: string | null;
  controller_connected: boolean | null;
  client_telemetry_status: string;
  notes: string[];
}

export interface StutterEvent {
  timestamp_epoch_ms: number;
  cause: string;
  confidence: string;
  observed_metric: string;
  recommended_correction: string;
  correction_applied: boolean;
  before_after: string | null;
}

export interface AdaptiveProfileRecommendation {
  preset: GamingQualityPreset;
  resolution: string;
  stream_fps_target: number;
  expected_game_fps_note: string;
  bitrate_kbps: number;
  codec: string;
  frame_pacing: string;
  audio_fx_on: boolean;
  hdr_enabled: boolean;
  sunshine_conf_mutated: boolean;
  requires_user_approval: boolean;
  warnings: string[];
  rationale: string;
}

export interface SunshineStreamDiagnostics {
  nvenc_encode_timeout_count: number;
  encoder_recreate_count: number;
  wsasend_enobufs_count: number;
  wsasend_einval_count: number;
  max_concurrent_sessions: number;
  dual_controller_warning_count: number;
  hdr_capture_format_detected: boolean;
  last_event_timestamp: string | null;
}

export interface GamingTelemetryReport {
  sample: HostTelemetrySample;
  detected_stutters: StutterEvent[];
  recent_stutter_history: StutterEvent[];
  recommended_profile: AdaptiveProfileRecommendation;
  sunshine_diagnostics: SunshineStreamDiagnostics | null;
}

export interface IncidentMarker {
  timestamp_epoch_ms: number;
  note: string;
  active_soak_report_dir: string | null;
}

export interface NetworkPathCandidate {
  id: string;
  adapter_name: string;
  kind: string;
  ip_address: string;
  network_profile: string;
  vpn_provider: string | null;
  nominal_link_mbps: number | null;
  is_wifi_24ghz: boolean;
  sunshine_reachable: boolean;
}

export interface ScoredPath {
  candidate: NetworkPathCandidate;
  score: number;
  healthy: boolean;
  reason: string;
}

export interface FailoverDecision {
  state: string;
  active_path_id: string | null;
  recommended_path_id: string | null;
  recommended_endpoint: string | null;
  moonlight_reconnect_required: boolean;
  transparent_roaming_supported: boolean;
  notifications: string[];
  scored_paths: ScoredPath[];
}

export interface DesktopAudioAuditReport {
  detected_endpoints: string[];
  vb_cable_present: boolean;
  physical_render_present: boolean;
  native_wasapi_status: string;
  browser_viewer_status: string;
  physical_audio_playback_verified: boolean;
  browser_blockers: string[];
  recommendations: string[];
}

export interface GamepadCapabilities {
  xinput_emulation: boolean;
  ds4_emulation: boolean;
  dualsense_emulation: boolean;
  dual_rumble: boolean;
  trigger_rumble: boolean;
  motion_gyro: boolean;
  loopback_only_transport: boolean;
  requires_kernel_driver: boolean;
  requires_admin_install: boolean;
  eol_driver: boolean;
  production_approved: boolean;
}

export interface GamepadOwnership {
  driver_service_name: string | null;
  binary_name: string | null;
  managed_by_nexadesk: boolean;
  license: string;
  install_boundary: string;
}

export interface GamepadProbeOutcome {
  status: string;
  summary: string;
  blockers: string[];
}

export interface VirtualGamepadBackendSummary {
  kind: string;
  display_name: string;
  status: string;
  capability_status: CapabilityStatus;
  capabilities: GamepadCapabilities;
  ownership: GamepadOwnership;
  probe: GamepadProbeOutcome;
}

export interface VirtualGamepadMatrix {
  selected_test_reference: string | null;
  production_backend_ready: boolean;
  live_viiper_verified: boolean;
  active_policy_note: string;
  backends: VirtualGamepadBackendSummary[];
}
