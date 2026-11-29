import React from "react";

type Tone = "ok" | "info" | "warn" | "danger" | "muted";

const TONE_MATCH: Record<string, Tone> = {
  RUNNING: "ok",
  HEALTHY: "ok",
  READY: "ok",
  SUPPORTED: "ok",
  MANAGED_BY_NATIVE: "ok",
  CONNECTION_READY: "ok",
  AVAILABLE: "info",
  STARTING: "info",
  DETECTED: "warn",
  CONNECTION_NEEDS_ATTENTION: "warn",
  CONDITIONAL_NOT_IMPLEMENTED: "warn",
  POWERSHELL_LAUNCHER: "warn",
  EXTERNAL_UNMANAGED: "warn",
  NOT_TESTED: "muted",
  STOPPED: "muted",
  NOT_RUNNING: "muted",
  UNAVAILABLE: "muted",
  STOPPING: "warn",
  ERROR: "danger",
  FAILED: "danger",
  UNSUPPORTED: "danger",
  UNMANAGED_PROCESS_REFUSED: "danger",
};

interface StatusBadgeProps {
  label: string;
  tone?: Tone;
  title?: string;
}

export const StatusBadge: React.FC<StatusBadgeProps> = ({
  label,
  tone,
  title,
}) => {
  const resolved = tone ?? TONE_MATCH[label.toUpperCase()] ?? "muted";
  return (
    <span className={`badge badge-${resolved}`} title={title}>
      <span className="badge-dot" aria-hidden="true" />
      {label}
    </span>
  );
};
