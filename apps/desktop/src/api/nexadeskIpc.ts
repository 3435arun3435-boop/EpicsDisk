import { invoke } from "@tauri-apps/api/core";
import type {
  AdaptiveProfileRecommendation,
  ControlPlaneAuditEventView,
  ControlPlaneConfigInput,
  ControlPlaneCurrentSessionView,
  ControlPlaneDeviceView,
  ControlPlanePairingChallengeView,
  ControlPlanePairingOutcome,
  ControlPlaneSessionView,
  ControlPlaneStatusSnapshot,
  ControlPlaneWanAuthOutcomeView,
  ControlPlaneWanStatusView,
  DesktopAudioAuditReport,
  DesktopConfirmPairingInput,
  DesktopStatusSnapshot,
  FailoverDecision,
  GamingActionResult,
  GamingQualityPreset,
  GamingTelemetryReport,
  HostStatusSnapshot,
  IncidentMarker,
  SessionPermissions,
  SessionStatus,
  ShutdownAck,
  UpdateDevicePermissionsInput,
  VirtualGamepadMatrix,
  WanDiagnosticReport,
  WanHostPolicy,
  WanProfilePreset,
  WindowsCapabilityReport,
} from "../types/host";

export function getHostStatus(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("get_host_status");
}

export function getCapabilities(): Promise<WindowsCapabilityReport> {
  return invoke<WindowsCapabilityReport>("get_capabilities");
}

export function getGamingStatus(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("get_gaming_status");
}

export function startGaming(): Promise<GamingActionResult> {
  return invoke<GamingActionResult>("start_gaming");
}

export function stopGaming(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("stop_gaming");
}

export function restartGaming(): Promise<GamingActionResult> {
  return invoke<GamingActionResult>("restart_gaming");
}

export function getDesktopStatus(): Promise<DesktopStatusSnapshot> {
  return invoke<DesktopStatusSnapshot>("get_desktop_status");
}

export function startDesktop(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("start_desktop");
}

export function stopDesktop(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("stop_desktop");
}

export function getSessionStatus(): Promise<SessionStatus> {
  return invoke<SessionStatus>("get_session_status");
}

export function emergencyDisconnect(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("emergency_disconnect");
}

export function startHostManager(): Promise<HostStatusSnapshot> {
  return invoke<HostStatusSnapshot>("start_host_manager");
}

export function shutdownHostManager(): Promise<ShutdownAck> {
  return invoke<ShutdownAck>("shutdown_host_manager");
}

export function getGamingTelemetry(): Promise<GamingTelemetryReport> {
  return invoke<GamingTelemetryReport>("get_gaming_telemetry");
}

export function markIncident(note?: string): Promise<IncidentMarker> {
  return invoke<IncidentMarker>("mark_incident", { note: note ?? null });
}

export function getNetworkPaths(): Promise<FailoverDecision> {
  return invoke<FailoverDecision>("get_network_paths");
}

export function recommendGamingProfile(
  preset: GamingQualityPreset
): Promise<AdaptiveProfileRecommendation> {
  return invoke<AdaptiveProfileRecommendation>("recommend_gaming_profile", {
    preset,
  });
}

export function getDesktopAudioAudit(): Promise<DesktopAudioAuditReport> {
  return invoke<DesktopAudioAuditReport>("get_desktop_audio_audit");
}

export function getVirtualGamepadStatus(): Promise<VirtualGamepadMatrix> {
  return invoke<VirtualGamepadMatrix>("get_virtual_gamepad_status");
}

export function setSessionPermissions(
  permissions: SessionPermissions
): Promise<SessionStatus> {
  return invoke<SessionStatus>("set_session_permissions", { permissions });
}

export function configureControlPlane(
  config: ControlPlaneConfigInput
): Promise<ControlPlaneStatusSnapshot> {
  return invoke<ControlPlaneStatusSnapshot>("configure_control_plane", { config });
}

export function getControlPlaneStatus(
  probeHealth = false
): Promise<ControlPlaneStatusSnapshot> {
  return invoke<ControlPlaneStatusSnapshot>("get_control_plane_status", {
    probeHealth,
  });
}

export function createControlPlanePairing(
  adminToken?: string,
  ttlSecs?: number
): Promise<ControlPlanePairingChallengeView> {
  return invoke<ControlPlanePairingChallengeView>("create_control_plane_pairing", {
    adminToken: adminToken ?? null,
    ttlSecs: ttlSecs ?? null,
  });
}

export function confirmControlPlanePairing(
  input: DesktopConfirmPairingInput
): Promise<ControlPlanePairingOutcome> {
  return invoke<ControlPlanePairingOutcome>("confirm_control_plane_pairing", {
    input,
  });
}

export function cancelControlPlanePairing(
  challengeId: string,
  adminToken?: string
): Promise<boolean> {
  return invoke<boolean>("cancel_control_plane_pairing", {
    adminToken: adminToken ?? null,
    challengeId,
  });
}

export function listControlPlaneDevices(
  adminToken?: string
): Promise<ControlPlaneDeviceView[]> {
  return invoke<ControlPlaneDeviceView[]>("list_control_plane_devices", {
    adminToken: adminToken ?? null,
  });
}

export function updateControlPlaneDevicePermissions(
  input: UpdateDevicePermissionsInput
): Promise<ControlPlaneDeviceView> {
  return invoke<ControlPlaneDeviceView>(
    "update_control_plane_device_permissions",
    { input }
  );
}

export function revokeControlPlaneDevice(
  deviceId: string,
  adminToken?: string
): Promise<boolean> {
  return invoke<boolean>("revoke_control_plane_device", {
    adminToken: adminToken ?? null,
    deviceId,
  });
}

export function getControlPlaneSession(): Promise<ControlPlaneCurrentSessionView> {
  return invoke<ControlPlaneCurrentSessionView>("get_control_plane_session");
}

export function reconnectControlPlaneSession(
  sessionId: string,
  deviceId: string,
  adminToken?: string
): Promise<ControlPlaneSessionView> {
  return invoke<ControlPlaneSessionView>("reconnect_control_plane_session", {
    adminToken: adminToken ?? null,
    sessionId,
    deviceId,
  });
}

export function disconnectControlPlaneSession(
  sessionId?: string
): Promise<boolean> {
  return invoke<boolean>("disconnect_control_plane_session", {
    sessionId: sessionId ?? null,
  });
}

export function listControlPlaneAudit(
  adminToken?: string
): Promise<ControlPlaneAuditEventView[]> {
  return invoke<ControlPlaneAuditEventView[]>("list_control_plane_audit", {
    adminToken: adminToken ?? null,
  });
}

export function getWanDiagnostics(): Promise<WanDiagnosticReport> {
  return invoke<WanDiagnosticReport>("get_wan_diagnostics");
}

export function getWanPolicy(): Promise<WanHostPolicy> {
  return invoke<WanHostPolicy>("get_wan_policy");
}

export function setWanRemoteAccess(enabled: boolean): Promise<WanHostPolicy> {
  return invoke<WanHostPolicy>("set_wan_remote_access", { enabled });
}

export function disconnectWanSession(): Promise<WanHostPolicy> {
  return invoke<WanHostPolicy>("disconnect_wan_session");
}

export function getControlPlaneWanStatus(): Promise<ControlPlaneWanStatusView> {
  return invoke<ControlPlaneWanStatusView>("get_control_plane_wan_status");
}

export function updateControlPlaneWanConfig(
  remoteAccessEnabled: boolean,
  defaultProfile?: WanProfilePreset,
  maxMobileBitrateKbps?: number,
  adminToken?: string
): Promise<WanHostPolicy> {
  return invoke<WanHostPolicy>("update_control_plane_wan_config", {
    adminToken: adminToken ?? null,
    remoteAccessEnabled,
    defaultProfile: defaultProfile ?? null,
    maxMobileBitrateKbps: maxMobileBitrateKbps ?? null,
  });
}

export function authorizeControlPlaneWanSession(
  overlayIp: string,
  profilePreset?: WanProfilePreset,
  peerPublicKey?: string
): Promise<ControlPlaneWanAuthOutcomeView> {
  return invoke<ControlPlaneWanAuthOutcomeView>(
    "authorize_control_plane_wan_session",
    {
      overlayIp,
      profilePreset: profilePreset ?? null,
      peerPublicKey: peerPublicKey ?? null,
    }
  );
}

export function disconnectControlPlaneWanSession(
  adminToken?: string
): Promise<WanHostPolicy> {
  return invoke<WanHostPolicy>("disconnect_control_plane_wan_session", {
    adminToken: adminToken ?? null,
  });
}
