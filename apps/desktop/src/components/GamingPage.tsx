import React, { useState } from "react";
import { Activity, AlertTriangle, Gamepad2, Play, RotateCcw, ShieldCheck, Square } from "lucide-react";
import type {
  AdaptiveProfileRecommendation,
  BridgeError,
  GamingActionResult,
  GamingQualityPreset,
  GamingTelemetryReport,
  HostStatusSnapshot,
  IncidentMarker,
  UiGamingStatus,
  UiHostManagerStatus,
  WindowsCapabilityReport,
} from "../types/host";
import { formatOwnershipLabel, validateIncidentNote } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface GamingPageProps {
  hostManagerStatus: UiHostManagerStatus;
  gamingStatus: UiGamingStatus;
  hostStatus: HostStatusSnapshot | null;
  capabilities: WindowsCapabilityReport | null;
  gamingTelemetry: GamingTelemetryReport | null;
  profileRec: AdaptiveProfileRecommendation | null;
  selectedPreset: GamingQualityPreset;
  lastIncident: IncidentMarker | null;
  lastActionResult: GamingActionResult | null;
  lastError: BridgeError | null;
  busyAction: string | null;
  onStartGaming: () => void;
  onStopGaming: () => void;
  onRestartGaming: () => void;
  onCheckHealth: () => void;
  onSelectPreset: (preset: GamingQualityPreset) => void;
  onMarkIncident: (note: string) => Promise<boolean>;
}

const EXPECTED_TCP_PORTS = [47984, 47989, 47990, 48010];
const PRESETS: Array<{ id: GamingQualityPreset; label: string }> = [
  { id: "quality", label: "Quality" },
  { id: "balanced", label: "Balanced" },
  { id: "smooth_gameplay", label: "Smooth Gameplay" },
  { id: "low_latency", label: "Low Latency" },
];

export const GamingPage: React.FC<GamingPageProps> = ({
  hostManagerStatus,
  gamingStatus,
  hostStatus,
  capabilities,
  gamingTelemetry,
  profileRec,
  selectedPreset,
  lastIncident,
  lastActionResult,
  lastError,
  busyAction,
  onStartGaming,
  onStopGaming,
  onRestartGaming,
  onCheckHealth,
  onSelectPreset,
  onMarkIncident,
}) => {
  const [incidentDraft, setIncidentDraft] = useState("");
  const [incidentValidationError, setIncidentValidationError] = useState<string | null>(null);
  const managerRunning = hostManagerStatus === "RUNNING";
  const sunshineEngine = capabilities?.engines.find((e) => e.engine_id === "sunshine");
  const isExternal =
    hostStatus?.gaming_pid !== null &&
    hostStatus?.gaming_pid !== undefined &&
    !hostStatus.gaming_managed_by_nexadesk;

  const activeProfile = profileRec ?? gamingTelemetry?.recommended_profile ?? null;
  const sample = gamingTelemetry?.sample ?? null;

  const handlePinIncident = async (e: React.FormEvent) => {
    e.preventDefault();
    const check = validateIncidentNote(incidentDraft);
    if (!check.ok || !check.sanitized) {
      setIncidentValidationError(check.error ?? "Invalid incident note.");
      return;
    }
    setIncidentValidationError(null);
    const saved = await onMarkIncident(check.sanitized);
    if (saved) {
      setIncidentDraft("");
    }
  };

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

      <div className="split-grid">
        <section className="card">
          <div className="card-header">
            <h3>Live Host Telemetry & Stutter Events</h3>
            <StatusBadge label={sample?.stream_active_udp ? "STREAM_ACTIVE" : "IDLE"} />
          </div>
          {!sample ? (
            <p className="empty-state">Start Host Manager and Refresh to inspect live GPU/CPU telemetry.</p>
          ) : (
            <>
              <dl className="kv-list">
                <div>
                  <dt>CPU / RAM</dt>
                  <dd>
                    {sample.cpu_total_pct !== null ? `${sample.cpu_total_pct.toFixed(1)}%` : "N/A"} ·{" "}
                    {sample.ram_used_mb} / {sample.ram_total_mb} MB
                  </dd>
                </div>
                <div>
                  <dt>GPU Temp / Load / NVENC</dt>
                  <dd>
                    {sample.gpu_temp_c !== null ? `${sample.gpu_temp_c.toFixed(0)}°C` : "—"} · GPU{" "}
                    {sample.gpu_util_pct !== null ? `${sample.gpu_util_pct}%` : "—"} · NVENC{" "}
                    {sample.nvenc_encoder_util_pct !== null
                      ? `${sample.nvenc_encoder_util_pct}%`
                      : "—"}
                  </dd>
                </div>
                <div>
                  <dt>VRAM Usage</dt>
                  <dd>
                    {sample.vram_used_mb !== null && sample.vram_total_mb !== null
                      ? `${sample.vram_used_mb} / ${sample.vram_total_mb} MB (${
                          sample.vram_pressure_pct?.toFixed(1) ?? "—"
                        }%)`
                      : "Not reported"}
                  </dd>
                </div>
                <div>
                  <dt>Game FPS vs Stream FPS</dt>
                  <dd>
                    Game: {sample.game_rendered_fps ?? "NOT_MEASURED"} · Stream target:{" "}
                    {sample.stream_target_fps ?? "—"} fps · Client:{" "}
                    <code>{sample.client_telemetry_status}</code>
                  </dd>
                </div>
              </dl>
              {gamingTelemetry?.detected_stutters.length ? (
                <ul className="warning-list">
                  {gamingTelemetry.detected_stutters.map((s, idx) => (
                    <li key={idx}>
                      <strong>{s.cause}</strong> ({s.confidence}): {s.observed_metric} —{" "}
                      {s.recommended_correction}
                    </li>
                  ))}
                </ul>
              ) : (
                <p className="small-help">No active host stutter triggers detected in current sample.</p>
              )}
            </>
          )}
        </section>

        <section className="card">
          <div className="card-header">
            <h3>Adaptive Profile Advice & Incident Marker</h3>
            <AlertTriangle size={18} />
          </div>
          <div className="action-bar" style={{ marginBottom: 12 }}>
            {PRESETS.map((p) => (
              <button
                key={p.id}
                type="button"
                className={`btn btn-sm ${selectedPreset === p.id ? "btn-primary" : "btn-secondary"}`}
                disabled={!managerRunning || busyAction !== null}
                onClick={() => onSelectPreset(p.id)}
              >
                {busyAction === "recommend_profile" && selectedPreset === p.id
                  ? "Evaluating..."
                  : p.label}
              </button>
            ))}
          </div>
          {activeProfile && (
            <dl className="kv-list" style={{ marginBottom: 12 }}>
              <div>
                <dt>Recommended Target</dt>
                <dd>
                  {activeProfile.resolution} @ {activeProfile.stream_fps_target} fps ·{" "}
                  {(activeProfile.bitrate_kbps / 1000).toFixed(1)} Mbps ({activeProfile.codec}) · Audio
                  FX {activeProfile.audio_fx_on ? "ON" : "OFF"}
                </dd>
              </div>
              <div>
                <dt>Read-Only Guard</dt>
                <dd>
                  sunshine.conf mutated: <code>{String(activeProfile.sunshine_conf_mutated)}</code> ·{" "}
                  {activeProfile.rationale}
                </dd>
              </div>
            </dl>
          )}
          <form onSubmit={(e) => void handlePinIncident(e)} className="action-bar">
            <input
              type="text"
              value={incidentDraft}
              maxLength={280}
              placeholder="Note stutter / lag symptom (max 280 chars)..."
              disabled={!managerRunning || busyAction !== null}
              onChange={(e) => setIncidentDraft(e.target.value)}
              style={{ flex: 1, minWidth: 180, padding: "6px 10px" }}
            />
            <button
              type="submit"
              className="btn btn-secondary btn-sm"
              disabled={!managerRunning || busyAction !== null}
            >
              {busyAction === "mark_incident" ? "Marking..." : "Mark Incident"}
            </button>
          </form>
          {incidentValidationError && (
            <p className="text-danger small-help">{incidentValidationError}</p>
          )}
          {lastIncident && (
            <p className="small-help">
              Last marker @ {new Date(lastIncident.timestamp_epoch_ms).toLocaleTimeString()}:{" "}
              {lastIncident.note}
            </p>
          )}
        </section>
      </div>
    </div>
  );
};
