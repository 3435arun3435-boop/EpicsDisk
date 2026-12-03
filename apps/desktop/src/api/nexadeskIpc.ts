import { invoke } from "@tauri-apps/api/core";
import type {
  AdaptiveProfileRecommendation,
  DesktopAudioAuditReport,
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
  VirtualGamepadMatrix,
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
