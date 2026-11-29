import React from "react";
import { Activity, Gamepad2, Play, RotateCcw, ShieldCheck, Square } from "lucide-react";
import type {
  BridgeError,
  GamingActionResult,
  HostStatusSnapshot,
  UiGamingStatus,
  UiHostManagerStatus,
  WindowsCapabilityReport,
} from "../types/host";
import { formatOwnershipLabel } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface GamingPageProps {
  hostManagerStatus: UiHostManagerStatus;
  gamingStatus: UiGamingStatus;
  hostStatus: HostStatusSnapshot | null;
  capabilities: WindowsCapabilityReport | null;
  lastActionResult: GamingActionResult | null;
  lastError: BridgeError | null;
  busyAction: string | null;
  onStartGaming: () => void;
  onStopGaming: () => void;
  onRestartGaming: () => void;
  onCheckHealth: () => void;
}

const EXPECTED_TCP_PORTS = [47984, 47989, 47990, 48010];

export const GamingPage: React.FC<GamingPageProps> = ({
  hostManagerStatus,
  gamingStatus,
  hostStatus,
  capabilities,
  lastActionResult,
  lastError,
  busyAction,
  onStartGaming,
  onStopGaming,
  onRestartGaming,
  onCheckHealth,
}) => {
  const managerRunning = hostManagerStatus === "RUNNING";
  const sunshineEngine = capabilities?.engines.find((e) => e.engine_id === "sunshine");
  const isExternal =
    hostStatus?.gaming_pid !== null &&
    hostStatus?.gaming_pid !== undefined &&
    !hostStatus.gaming_managed_by_nexadesk;

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Stage 3.4 Production Gaming Engine</span>
            <h2>
              <Gamepad2 size={20} style={{ verticalAlign: "text-bottom", marginRight: 8 }} />
              Sunshine Gaming Host Control
            </h2>
          </div>
          <StatusBadge label={gamingStatus} />
        </div>

        <p className="section-note">
          All Gaming actions traverse the authenticated Named Pipe IPC boundary (
          <code>\\.\pipe\nexadesk-host-manager</code>). Duplicate starts are prevented, and external
          / PowerShell-launched processes are strictly protected from accidental termination.
        </p>

        {isExternal && (
          <div className="inline-alert inline-alert-warn">
            <strong>{hostStatus?.gaming_ownership ?? "EXTERNAL_UNMANAGED"}:</strong> Sunshine PID{" "}
            {hostStatus?.gaming_pid} was not started by the Native Host Manager. Stop Gaming and
            Restart/Recover will safely refuse termination to protect your live session.
          </div>
        )}

        {lastActionResult && (
          <div className="inline-alert inline-alert-info">
            <strong>{lastActionResult.outcome}:</strong> {lastActionResult.message}
          </div>
        )}

        {lastError && (
          <div className="inline-alert inline-alert-danger">
            <strong>[{lastError.code}]</strong> {lastError.message}
          </div>
        )}

        <div className="action-bar">
          <button
            className="btn btn-primary"
            disabled={!managerRunning || busyAction !== null}
            onClick={onStartGaming}
          >
            <Play size={16} />
            {busyAction === "start_gaming" ? "Starting..." : "START GAMING"}
          </button>

          <button
            className="btn btn-danger-outline"
            disabled={!managerRunning || busyAction !== null}
            onClick={onStopGaming}
            title={
              isExternal
                ? "Protected: external Sunshine will not be killed by Native UI"
                : "Stop Native-managed Sunshine process"
            }
          >
            <Square size={15} />
            {busyAction === "stop_gaming" ? "Stopping..." : "STOP GAMING"}
          </button>

          <button
            className="btn btn-secondary"
            disabled={!managerRunning || busyAction !== null}
            onClick={onRestartGaming}
          >
            <RotateCcw size={15} />
            {busyAction === "restart_gaming" ? "Restarting..." : "RESTART / RECOVER"}
          </button>

          <button
            className="btn btn-ghost"
            disabled={!managerRunning || busyAction !== null}
            onClick={onCheckHealth}
          >
            <Activity size={15} />
            {busyAction === "refresh" ? "Checking..." : "CHECK HEALTH"}
          </button>
        </div>
      </section>

      <div className="split-grid">
        <section className="card">
          <div className="card-header">
            <h3>Runtime & Port Readiness</h3>
            <StatusBadge
              label={hostStatus?.gaming_health.toUpperCase() ?? "NOT_RUNNING"}
              tone={hostStatus?.gaming_health === "healthy" ? "ok" : "muted"}
            />
          </div>
          <dl className="kv-list">
            <div>
              <dt>Sunshine Install Status</dt>
              <dd>
                <StatusBadge label={capabilities?.sunshine_install_status ?? "NOT_TESTED"} />
              </dd>
            </div>
            <div>
              <dt>Sunshine Version</dt>
              <dd>{hostStatus?.gaming_details.version ?? sunshineEngine?.version ?? "—"}</dd>
            </div>
            <div>
              <dt>Process ID</dt>
              <dd>{hostStatus?.gaming_pid ?? "Not running"}</dd>
            </div>
            <div>
              <dt>Managed Ownership</dt>
              <dd>
                <StatusBadge
                  label={
                    hostStatus?.gaming_ownership ??
                    (hostStatus?.gaming_pid ? "EXTERNAL_UNMANAGED" : "NONE")
                  }
                />
                <div className="small-help">{formatOwnershipLabel(hostStatus)}</div>
              </dd>
            </div>
            <div>
              <dt>TCP Port Readiness</dt>
              <dd className="port-pills">
                {EXPECTED_TCP_PORTS.map((port) => {
                  const open = hostStatus?.gaming_details.tcp_ports.includes(port) ?? false;
                  return (
                    <span key={port} className={`port-pill ${open ? "port-open" : "port-closed"}`}>
                      {port} {open ? "OPEN" : "—"}
                    </span>
                  );
                })}
              </dd>
            </div>
            <div>
              <dt>Active UDP Stream Ports</dt>
              <dd>
                {hostStatus?.gaming_details.udp_ports.length
                  ? hostStatus.gaming_details.udp_ports.join(", ")
                  : "Idle (binds during active Moonlight stream)"}
              </dd>
            </div>
          </dl>
        </section>

        <section className="card">
          <div className="card-header">
            <h3>Pipeline Hardware & Baseline</h3>
            <ShieldCheck size={18} />
          </div>
          <dl className="kv-list">
            <div>
              <dt>Video Encoders</dt>
              <dd>
                {sunshineEngine?.encoder_backends.join(", ") ?? "Awaiting capability probe"} (
                {capabilities?.nvenc_status ?? "NOT_TESTED"})
              </dd>
            </div>
            <div>
              <dt>Network & Profile</dt>
              <dd>
                {capabilities?.active_lan_adapter ?? "LAN"} · {hostStatus?.local_lan_ip ?? "—"} ·{" "}
                <StatusBadge label={hostStatus?.network_profile ?? "Unknown"} />
              </dd>
            </div>
            <div>
              <dt>Audio Endpoints</dt>
              <dd>
                {capabilities?.audio_capture_endpoints.length
                  ? capabilities.audio_capture_endpoints.join(", ")
                  : "Awaiting capability probe"}{" "}
                ({capabilities?.vb_cable_status ?? "NOT_TESTED"})
              </dd>
            </div>
            <div>
              <dt>Controller Backend</dt>
              <dd>
                {capabilities?.controller_backend_name ?? "None"}{" "}
                <StatusBadge label={capabilities?.controller_backend_status ?? "NOT_TESTED"} />
                <div className="small-help">
                  Target: {capabilities?.controller_production_target ?? "Alia5/VIIPER v0.9.0"}
                </div>
              </dd>
            </div>
            <div>
              <dt>Verified LAN Baseline</dt>
              <dd>
                {hostStatus
                  ? `${hostStatus.gaming_baseline.resolution} @ ${hostStatus.gaming_baseline.fps} fps · ${(
                      hostStatus.gaming_baseline.bitrate_kbps / 1000
                    ).toFixed(0)} Mbps · ${hostStatus.gaming_baseline.frame_pacing} · Audio FX ${
                      hostStatus.gaming_baseline.audio_fx_on ? "ON" : "OFF"
                    } · HDR ${hostStatus.gaming_baseline.hdr_enabled ? "ON" : "OFF"}`
                  : "1920x1080 @ 60 fps · 10 Mbps · Audio FX ON · HDR OFF"}
              </dd>
            </div>
          </dl>
        </section>
      </div>
    </div>
  );
};
