import React from "react";
import { AlertTriangle, Monitor, Play, RefreshCw, ShieldAlert, Wifi } from "lucide-react";
import type {
  BridgeError,
  DesktopStatusSnapshot,
  HostStatusSnapshot,
  UiGamingStatus,
  UiHostManagerStatus,
} from "../types/host";
import { formatOwnershipLabel } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface OverviewPageProps {
  hostManagerStatus: UiHostManagerStatus;
  gamingStatus: UiGamingStatus;
  hostStatus: HostStatusSnapshot | null;
  desktopStatus: DesktopStatusSnapshot | null;
  lastCheckedAt: string | null;
  ipcError: BridgeError | null;
  busyAction: string | null;
  onStartManager: () => void;
  onRefresh: () => void;
  onStartGaming: () => void;
  onOpenTab: (tab: "gaming" | "desktop" | "hardware" | "diagnostics") => void;
}

export const OverviewPage: React.FC<OverviewPageProps> = ({
  hostManagerStatus,
  gamingStatus,
  hostStatus,
  desktopStatus,
  lastCheckedAt,
  ipcError,
  busyAction,
  onStartManager,
  onRefresh,
  onStartGaming,
  onOpenTab,
}) => {
  const managerRunning = hostManagerStatus === "RUNNING";
  const publicNet = hostStatus?.network_profile === "Public";

  return (
    <div className="page-grid">
      {!managerRunning && (
        <section className="banner banner-warn">
          <div className="banner-body">
            <AlertTriangle size={20} />
            <div>
              <strong>Native Host Manager is {hostManagerStatus}</strong>
              <p>
                {ipcError?.message ??
                  "The background Named Pipe service (\\\\.\\pipe\\nexadesk-host-manager) is not active."}
              </p>
            </div>
          </div>
          <div className="banner-actions">
            <button
              className="btn btn-primary"
              disabled={busyAction !== null}
              onClick={onStartManager}
            >
              <Play size={15} />
              {busyAction === "start_manager" ? "Starting..." : "Start Host Manager"}
            </button>
          </div>
        </section>
      )}

      {publicNet && (
        <section className="banner banner-warn">
          <div className="banner-body">
            <ShieldAlert size={20} />
            <div>
              <strong>CONNECTION_NEEDS_ATTENTION — Windows Network Profile is Public</strong>
              <p>
                NexaDesk will never silently change Windows Firewall or network profiles. Switch your
                active Wi-Fi network from Public to Private in Windows Settings before Moonlight
                LAN streaming.
              </p>
            </div>
          </div>
        </section>
      )}

      <div className="kpi-grid">
        <article className="card">
          <div className="card-header">
            <span className="card-eyebrow">Native Runtime</span>
            <StatusBadge label={hostManagerStatus} />
          </div>
          <h3>Host Manager</h3>
          <p className="meta-line">
            Pipe: <code>\\.\pipe\nexadesk-host-manager</code>
          </p>
          <p className="meta-line">
            Raw state: <code>{hostStatus?.runtime_state ?? "NOT_RUNNING"}</code>
          </p>
          <div className="card-footer">
            <button
              className="btn btn-secondary btn-sm"
              disabled={busyAction !== null}
              onClick={onRefresh}
            >
              <RefreshCw size={14} /> Refresh
            </button>
          </div>
        </article>

        <article className="card">
          <div className="card-header">
            <span className="card-eyebrow">Gaming Engine (Sunshine)</span>
            <StatusBadge label={gamingStatus} />
          </div>
          <h3>{hostStatus?.active_mode === "gaming" ? "Active Mode: Gaming" : "Gaming Idle"}</h3>
          <p className="meta-line">
            PID: <strong>{hostStatus?.gaming_pid ?? "Not running"}</strong>
          </p>
          <p className="meta-line">{formatOwnershipLabel(hostStatus)}</p>
          <div className="card-footer">
            <button
              className="btn btn-primary btn-sm"
              disabled={!managerRunning || busyAction !== null}
              onClick={onStartGaming}
            >
              <Play size={14} /> Start Gaming
            </button>
            <button className="btn btn-ghost btn-sm" onClick={() => onOpenTab("gaming")}>
              Controls
            </button>
          </div>
        </article>

        <article className="card">
          <div className="card-header">
            <span className="card-eyebrow">Desktop Engine</span>
            <StatusBadge label={desktopStatus?.status_code ?? "CONDITIONAL_NOT_IMPLEMENTED"} />
          </div>
          <h3>Conditional Desktop Mode</h3>
          <p className="meta-line">
            Live launch: <strong>Disabled (Safe Hold)</strong>
          </p>
          <p className="meta-line">Pending HDR tone-mapping and audio routing fixes.</p>
          <div className="card-footer">
            <button className="btn btn-ghost btn-sm" onClick={() => onOpenTab("desktop")}>
              <Monitor size={14} /> Inspect Limits
            </button>
          </div>
        </article>

        <article className="card">
          <div className="card-header">
            <span className="card-eyebrow">Network Endpoint</span>
            <StatusBadge label={hostStatus?.connection_status ?? "UNKNOWN"} />
          </div>
          <h3>
            <Wifi size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
            {hostStatus?.local_lan_ip ?? "No private LAN IP"}
          </h3>
          <p className="meta-line">
            Profile: <strong>{hostStatus?.network_profile ?? "Unknown"}</strong>
          </p>
          <p className="meta-line">
            Last health check: <strong>{lastCheckedAt ?? "Not checked yet"}</strong>
          </p>
        </article>
      </div>

      <div className="split-grid">
        <section className="card">
          <div className="card-header">
            <h3>Engine Process & Session Honesty</h3>
            <StatusBadge
              label={hostStatus?.gaming_pid ? "HOST_PROCESS_PRESENT" : "NO_ACTIVE_PROCESS"}
              tone={hostStatus?.gaming_pid ? "info" : "muted"}
            />
          </div>
          <dl className="kv-list">
            <div>
              <dt>Active Mode</dt>
              <dd>{hostStatus?.active_mode ?? "none"}</dd>
            </div>
            <div>
              <dt>Sunshine PID</dt>
              <dd>{hostStatus?.gaming_pid ?? "—"}</dd>
            </div>
            <div>
              <dt>Ownership Boundary</dt>
              <dd>{formatOwnershipLabel(hostStatus)}</dd>
            </div>
            <div>
              <dt>Executable Path</dt>
              <dd className="mono-wrap">{hostStatus?.gaming_details.executable_path ?? "—"}</dd>
            </div>
            <div>
              <dt>TCP Listening Ports</dt>
              <dd>
                {hostStatus?.gaming_details.tcp_ports.length
                  ? hostStatus.gaming_details.tcp_ports.join(", ")
                  : "None detected"}
              </dd>
            </div>
            <div>
              <dt>Remote Client Confirmation</dt>
              <dd>
                Host readiness does <strong>not</strong> fabricate or assume an active Moonlight peer
                session unless confirmed by stream transport.
              </dd>
            </div>
          </dl>
        </section>

        <section className="card">
          <div className="card-header">
            <h3>Runtime Warnings & Advisories</h3>
            <span className="muted-count">{hostStatus?.warnings.length ?? 0} active</span>
          </div>
          {hostStatus?.warnings.length ? (
            <ul className="warning-list">
              {hostStatus.warnings.map((w, idx) => (
                <li key={idx}>{w}</li>
              ))}
            </ul>
          ) : (
            <p className="empty-state">
              {managerRunning
                ? "No active warnings reported by Host Manager."
                : "Start Host Manager to receive live Windows runtime advisories."}
            </p>
          )}
        </section>
      </div>
    </div>
  );
};
