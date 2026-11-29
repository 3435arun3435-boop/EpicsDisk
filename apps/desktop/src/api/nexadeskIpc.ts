import { invoke } from "@tauri-apps/api/core";
import type {
  DesktopStatusSnapshot,
  GamingActionResult,
  HostStatusSnapshot,
  SessionStatus,
  ShutdownAck,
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
