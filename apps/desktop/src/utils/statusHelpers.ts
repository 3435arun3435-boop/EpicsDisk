import type {
  BridgeError,
  HostStatusSnapshot,
  UiGamingStatus,
  UiHostManagerStatus,
} from "../types/host.ts";

export function deriveHostManagerStatus(
  status: HostStatusSnapshot | null,
  ipcError: BridgeError | null,
  startingInFlight: boolean,
  stoppingInFlight: boolean
): UiHostManagerStatus {
  if (startingInFlight) {
    return "STARTING";
  }
  if (stoppingInFlight) {
    return "STOPPING";
  }
  if (ipcError) {
    return ipcError.manager_not_running ? "NOT_RUNNING" : "FAILED";
  }
  if (!status) {
    return "NOT_RUNNING";
  }
  switch (status.runtime_state) {
    case "READY":
    case "DEGRADED":
      return "RUNNING";
    case "STARTING":
      return "STARTING";
    case "STOPPING":
      return "STOPPING";
    case "ERROR":
      return "FAILED";
    case "NOT_RUNNING":
    case "STOPPED":
    default:
      return "NOT_RUNNING";
  }
}

export function deriveGamingStatus(
  status: HostStatusSnapshot | null,
  gamingActionInFlight: boolean,
  lastGamingError: BridgeError | null
): UiGamingStatus {
  if (gamingActionInFlight) {
    return "STARTING";
  }
  if (lastGamingError && lastGamingError.code !== "unmanaged_process_protected") {
    return "ERROR";
  }
  if (!status) {
    return "STOPPED";
  }
  if (status.host_state === "failed") {
    return "ERROR";
  }
  if (status.gaming_pid === null) {
    if (status.connection_status === "CONNECTION_NEEDS_ATTENTION") {
      return "CONNECTION_NEEDS_ATTENTION";
    }
    return "STOPPED";
  }
  if (status.connection_status === "CONNECTION_NEEDS_ATTENTION") {
    return "CONNECTION_NEEDS_ATTENTION";
  }
  if (status.gaming_health === "healthy") {
    return "HEALTHY";
  }
  return "RUNNING";
}

export function extractBridgeError(err: unknown): BridgeError {
  if (typeof err === "object" && err !== null) {
    const candidate = err as Partial<BridgeError>;
    if (typeof candidate.code === "string" && typeof candidate.message === "string") {
      return {
        code: candidate.code,
        message: redactDisplayText(candidate.message),
        manager_not_running: Boolean(candidate.manager_not_running),
      };
    }
  }
  const raw = err instanceof Error ? err.message : String(err);
  const notRunning = raw.includes("NOT_RUNNING");
  return {
    code: notRunning ? "timeout" : "io_error",
    message: redactDisplayText(raw),
    manager_not_running: notRunning,
  };
}

export function redactDisplayText(text: string): string {
  return text.replace(/(pin=|PIN=|password=|token=)[^\s,;]+/g, "$1<REDACTED>");
}

export function formatOwnershipLabel(
  status: HostStatusSnapshot | null
): string {
  if (!status || status.gaming_pid === null) {
    return "NONE (Not Running)";
  }
  if (status.gaming_ownership === "MANAGED_BY_NATIVE") {
    return "MANAGED_BY_NATIVE (Safe Stop Allowed)";
  }
  if (status.gaming_ownership === "POWERSHELL_LAUNCHER") {
    return "POWERSHELL_LAUNCHER (Protected / Unmanaged by UI)";
  }
  return "EXTERNAL_UNMANAGED (Protected from Termination)";
}

export type ValidPreset = "quality" | "balanced" | "smooth_gameplay" | "low_latency";

export function normalizeQualityPreset(preset: string): ValidPreset | null {
  const normalized = preset.trim().toLowerCase();
  if (
    normalized === "quality" ||
    normalized === "balanced" ||
    normalized === "smooth_gameplay" ||
    normalized === "low_latency"
  ) {
    return normalized;
  }
  return null;
}

export function validateIncidentNote(raw: string): {
  ok: boolean;
  sanitized?: string;
  error?: string;
} {
  const stripped = [...raw]
    .filter((ch) => {
      const code = ch.charCodeAt(0);
      return code >= 32 && code !== 127;
    })
    .join("")
    .trim();
  if (!stripped) {
    return { ok: false, error: "Enter a short note describing the stutter or lag." };
  }
  if ([...stripped].length > 280) {
    return { ok: false, error: "Incident note must be 280 characters or fewer." };
  }
  return { ok: true, sanitized: redactDisplayText(stripped) };
}
