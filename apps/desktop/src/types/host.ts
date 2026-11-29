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
