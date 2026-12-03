import React from "react";
import { Lock, Monitor, ShieldCheck, ShieldOff } from "lucide-react";
import type {
  BridgeError,
  DesktopAudioAuditReport,
  DesktopStatusSnapshot,
  SessionPermissions,
  SessionStatus,
  WindowsCapabilityReport,
} from "../types/host";
import { StatusBadge } from "./StatusBadge";

interface DesktopPageProps {
  desktopStatus: DesktopStatusSnapshot | null;
  capabilities: WindowsCapabilityReport | null;
  sessionStatus: SessionStatus | null;
  audioAudit: DesktopAudioAuditReport | null;
  busy: boolean;
  lastError: BridgeError | null;
  onUpdatePermissions: (permissions: SessionPermissions) => void;
}

export const DesktopPage: React.FC<DesktopPageProps> = ({
  desktopStatus,
  capabilities,
  sessionStatus,
  audioAudit,
  busy,
  lastError,
  onUpdatePermissions,
}) => {
  const desktopEngine = capabilities?.engines.find((e) => e.mode === "desktop");
  const perms: SessionPermissions = sessionStatus?.permissions ?? {
    view: true,
    input: true,
    audio: true,
  };

  const togglePermission = (key: keyof SessionPermissions) => {
    onUpdatePermissions({
      ...perms,
      [key]: !perms[key],
    });
  };

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Stage 3.5 Conditional Desktop Mode</span>
            <h2>
              <Monitor size={20} style={{ verticalAlign: "text-bottom", marginRight: 8 }} />
              NexaDesk Browser/Agent Desktop Host
            </h2>
          </div>
          <StatusBadge label={desktopStatus?.status_code ?? "CONDITIONAL_NOT_IMPLEMENTED"} />
        </div>

        <div className="inline-alert inline-alert-warn">
          <Lock size={16} />
          <div>
            <strong>Explicitly Disabled in Milestone 3 (Honest Security & Quality Gate):</strong>{" "}
            {desktopStatus?.message ??
              "NOT_IMPLEMENTED: Desktop Mode live launch remains disabled until HDR R16G16B16A16_FLOAT tone-mapping and browser desktop audio fixes are verified."}
          </div>
        </div>

        <div className="action-bar">
          <button
            className="btn btn-secondary"
            disabled
            title="Disabled: Desktop launch requires approved HDR tone-mapping and audio fixes."
          >
            <ShieldOff size={15} /> Start Desktop (Disabled — NOT_IMPLEMENTED)
          </button>
          <button
            className="btn btn-secondary"
            disabled
            title="Disabled while Desktop live launch is unimplemented."
          >
            <ShieldOff size={15} /> Stop Desktop (Disabled — NOT_IMPLEMENTED)
          </button>
        </div>
      </section>

      <div className="split-grid">
        <section className="card">
          <h3>Compatibility & Binding Posture</h3>
          <dl className="kv-list">
            <div>
              <dt>Desktop Binary Detected</dt>
              <dd>
                <StatusBadge
                  label={
                    desktopStatus?.available || desktopEngine?.available ? "AVAILABLE" : "UNAVAILABLE"
                  }
                />{" "}
                {desktopEngine?.version ?? "v0.1.48-nexa-agent"}
              </dd>
            </div>
            <div>
              <dt>HDR Compatibility Status</dt>
              <dd>
                Host DXGI: <StatusBadge label={capabilities?.dxgi_hdr_support ?? "NOT_TESTED"} /> ·
                Active HDR: <StatusBadge label={capabilities?.display_hdr_active ?? "NOT_TESTED"} />
                <div className="small-help">
                  Upstream capture produces <code>R16G16B16A16_FLOAT</code> while encoder expects{" "}
                  <code>B8G8R8A8_UNORM</code> (causes black screen under Windows HDR).
                </div>
              </dd>
            </div>
            <div>
              <dt>Audio Compatibility Status</dt>
              <dd>
                <StatusBadge label="UNSUPPORTED" /> Upstream web viewer renders{" "}
                <code>&lt;video muted&gt;</code> with zero WASAPI/Opus audio track.
              </dd>
            </div>
            <div>
              <dt>Desktop Connection Status</dt>
              <dd>
                <code>{desktopStatus?.health ?? "not_running"}</code> (Enforces private LAN IP
                binding only; wildcard <code>0.0.0.0</code> bind rejected).
              </dd>
            </div>
          </dl>
        </section>

        <section className="card">
          <h3>Current Known Limitations & Session Permissions</h3>
          <div className="action-bar" style={{ marginBottom: 12 }}>
            <button
              type="button"
              className={`btn btn-sm ${perms.view ? "btn-primary" : "btn-secondary"}`}
              disabled={!sessionStatus || busy}
              onClick={() => togglePermission("view")}
            >
              <ShieldCheck size={14} /> View: {perms.view ? "ON" : "OFF"}
            </button>
            <button
              type="button"
              className={`btn btn-sm ${perms.input ? "btn-primary" : "btn-secondary"}`}
              disabled={!sessionStatus || busy}
              onClick={() => togglePermission("input")}
            >
              Input: {perms.input ? "ON" : "OFF"}
            </button>
            <button
              type="button"
              className={`btn btn-sm ${perms.audio ? "btn-primary" : "btn-secondary"}`}
              disabled={!sessionStatus || busy}
              onClick={() => togglePermission("audio")}
            >
              Audio: {perms.audio ? "ON" : "OFF"}
            </button>
          </div>
          {lastError && (
            <p className="text-danger small-help">
              [{lastError.code}] {lastError.message}
            </p>
          )}
          {audioAudit && (
            <p className="small-help">
              Audio audit: native=<code>{audioAudit.native_wasapi_status}</code> · browser=
              <code>{audioAudit.browser_viewer_status}</code>
            </p>
          )}
          <ul className="warning-list">
            {(
              desktopStatus?.limits ?? [
                "Browser viewer lacks HDR R16G16B16A16_FLOAT tone-mapping.",
                "Browser viewer renders <video muted> without desktop audio stream.",
                "Pointer/mouse ergonomics over browser viewer remain limited on Android.",
              ]
            ).map((item, idx) => (
              <li key={idx}>{item}</li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
};
