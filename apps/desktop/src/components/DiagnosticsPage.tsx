import React from "react";
import { RefreshCw, Terminal } from "lucide-react";
import type {
  BridgeError,
  FailoverDecision,
  GamingTelemetryReport,
  HostStatusSnapshot,
  IncidentMarker,
  UiHostManagerStatus,
  WindowsCapabilityReport,
} from "../types/host";
import { redactDisplayText } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface DiagnosticsPageProps {
  hostManagerStatus: UiHostManagerStatus;
  hostStatus: HostStatusSnapshot | null;
  capabilities: WindowsCapabilityReport | null;
  networkPaths: FailoverDecision | null;
  gamingTelemetry: GamingTelemetryReport | null;
  lastIncident: IncidentMarker | null;
  lastError: BridgeError | null;
  lastActionMessage: string | null;
  lastCheckedAt: string | null;
  busy: boolean;
  onSafeRefresh: () => void;
}

export const DiagnosticsPage: React.FC<DiagnosticsPageProps> = ({
  hostManagerStatus,
  hostStatus,
  capabilities,
  networkPaths,
  gamingTelemetry,
  lastIncident,
  lastError,
  lastActionMessage,
  lastCheckedAt,
  busy,
  onSafeRefresh,
}) => {
  const sanitizedCaps = capabilities
    ? redactDisplayText(JSON.stringify(capabilities, null, 2))
    : "No capability snapshot retrieved yet.";

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Sanitized Local Diagnostics</span>
            <h2>
              <Terminal size={19} style={{ verticalAlign: "text-bottom", marginRight: 8 }} />
              Runtime, IPC & Port Health Diagnostics
            </h2>
          </div>
          <button className="btn btn-primary btn-sm" disabled={busy} onClick={onSafeRefresh}>
            <RefreshCw size={14} /> {busy ? "Refreshing..." : "Safe Refresh"}
          </button>
        </div>

        <dl className="kv-list">
          <div>
            <dt>Host Manager State</dt>
            <dd>
              <StatusBadge label={hostManagerStatus} /> (raw:{" "}
              <code>{hostStatus?.runtime_state ?? "NOT_RUNNING"}</code>)
            </dd>
          </div>
          <div>
            <dt>IPC Connectivity</dt>
            <dd>
              <code>\\.\pipe\nexadesk-host-manager</code> —{" "}
              {hostManagerStatus === "RUNNING"
                ? "Authenticated Local Current-User Pipe Connected"
                : "Pipe Not Connected"}
            </dd>
          </div>
          <div>
            <dt>Sunshine Process Health</dt>
            <dd>
              <StatusBadge label={hostStatus?.gaming_health.toUpperCase() ?? "NOT_RUNNING"} /> · PID:{" "}
              {hostStatus?.gaming_pid ?? "—"} ·{" "}
              {hostStatus?.gaming_details.binding_mode ?? "sunshine.conf preserved"}
            </dd>
          </div>
          <div>
            <dt>TCP Port Health</dt>
            <dd>
              {hostStatus?.gaming_details.tcp_ports.length
                ? hostStatus.gaming_details.tcp_ports.join(", ")
                : "No open Sunshine TCP ports detected"}
            </dd>
          </div>
          <div>
            <dt>Last IPC Action / Startup Result</dt>
            <dd>{lastActionMessage ? redactDisplayText(lastActionMessage) : "—"}</dd>
          </div>
          <div>
            <dt>Last Engine / Startup Error</dt>
            <dd>
              {lastError ? (
                <span className="text-danger">
                  [{lastError.code}] {redactDisplayText(lastError.message)}
                </span>
              ) : (
                "No errors recorded"
              )}
            </dd>
          </div>
          <div>
            <dt>Last Safe Check</dt>
            <dd>{lastCheckedAt ?? "Not checked yet"}</dd>
          </div>
        </dl>
      </section>

      <div className="split-grid">
        <section className="card">
          <h3>Network Failover Paths & Policy</h3>
          {networkPaths ? (
            <>
              <dl className="kv-list" style={{ marginBottom: 12 }}>
                <div>
                  <dt>Connection State</dt>
                  <dd>
                    <StatusBadge label={networkPaths.state} /> · Recommended:{" "}
                    <code>{networkPaths.recommended_endpoint ?? "None"}</code>
                  </dd>
                </div>
                <div>
                  <dt>Roaming / Moonlight Reconnect</dt>
                  <dd>
                    Transparent roaming:{" "}
                    <code>{String(networkPaths.transparent_roaming_supported)}</code> · Reconnect
                    required: <code>{String(networkPaths.moonlight_reconnect_required)}</code>
                  </dd>
                </div>
              </dl>
              {networkPaths.scored_paths.length > 0 && (
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Adapter</th>
                        <th>Kind</th>
                        <th>IP</th>
                        <th>Score</th>
                        <th>Reason</th>
                      </tr>
                    </thead>
                    <tbody>
                      {networkPaths.scored_paths.map((sp) => (
                        <tr key={sp.candidate.id}>
                          <td>{sp.candidate.adapter_name}</td>
                          <td>{sp.candidate.kind}</td>
                          <td>{sp.candidate.ip_address}</td>
                          <td>{sp.score.toFixed(1)}</td>
                          <td>{sp.reason}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
              {lastIncident && (
                <p className="small-help" style={{ marginTop: 8 }}>
                  Pinned incident: {lastIncident.note} (
                  {new Date(lastIncident.timestamp_epoch_ms).toLocaleTimeString()})
                </p>
              )}
              {gamingTelemetry?.sunshine_diagnostics && (
                <p className="small-help">
                  Sunshine timeouts: {gamingTelemetry.sunshine_diagnostics.nvenc_encode_timeout_count}{" "}
                  · WSASend 10055: {gamingTelemetry.sunshine_diagnostics.wsasend_enobufs_count}
                </p>
              )}
            </>
          ) : hostStatus?.warnings.length ? (
            <ul className="warning-list">
              {hostStatus.warnings.map((w, idx) => (
                <li key={idx}>{redactDisplayText(w)}</li>
              ))}
            </ul>
          ) : (
            <p className="empty-state">No active network path decision or warnings loaded yet.</p>
          )}
        </section>

        <section className="card">
          <h3>Sanitized Capabilities JSON (Read-Only)</h3>
          <pre className="code-box">{sanitizedCaps}</pre>
        </section>
      </div>
    </div>
  );
};
