import React from "react";
import { Cpu, Gamepad2, HardDrive, Radio, Volume2 } from "lucide-react";
import type {
  DesktopAudioAuditReport,
  VirtualGamepadMatrix,
  WindowsCapabilityReport,
} from "../types/host";
import { StatusBadge } from "./StatusBadge";

interface HardwarePageProps {
  capabilities: WindowsCapabilityReport | null;
  audioAudit: DesktopAudioAuditReport | null;
  gamepadMatrix: VirtualGamepadMatrix | null;
  onRefresh: () => void;
  busy: boolean;
}

const LEGEND: Array<{ label: string; desc: string }> = [
  { label: "SUPPORTED", desc: "Verified encoder or driver path usable for production flow" },
  { label: "AVAILABLE", desc: "Binary or virtual device found on host" },
  { label: "DETECTED", desc: "Present for reference only (e.g., EOL ViGEmBus) — not production-ready" },
  { label: "UNSUPPORTED", desc: "Cannot enforce or unsupported on current platform" },
  { label: "NOT_TESTED", desc: "Hardware or feature not tested in this probe cycle" },
  { label: "UNAVAILABLE", desc: "Not active or missing on host" },
  { label: "ERROR", desc: "Probe execution failed" },
];

export const HardwarePage: React.FC<HardwarePageProps> = ({
  capabilities,
  audioAudit,
  gamepadMatrix,
  onRefresh,
  busy,
}) => {
  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Read-Only IPC Probe (`--capabilities`)</span>
            <h2>Hardware & Driver Capabilities</h2>
          </div>
          <button className="btn btn-secondary btn-sm" disabled={busy} onClick={onRefresh}>
            {busy ? "Probing..." : "Re-run Probe"}
          </button>
        </div>
        <div className="legend-row">
          {LEGEND.map((item) => (
            <div key={item.label} className="legend-item">
              <StatusBadge label={item.label} />
              <span>{item.desc}</span>
            </div>
          ))}
        </div>
      </section>

      {!capabilities ? (
        <section className="card">
          <p className="empty-state">
            No live capability snapshot loaded yet. Start the Host Manager and click Refresh.
          </p>
        </section>
      ) : (
        <>
          <div className="kpi-grid">
            <section className="card">
              <div className="card-header">
                <h3>
                  <Cpu size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                  Compute & Memory
                </h3>
                <StatusBadge label="SUPPORTED" />
              </div>
              <dl className="kv-list">
                <div>
                  <dt>OS Version</dt>
                  <dd>{capabilities.os_version}</dd>
                </div>
                <div>
                  <dt>Architecture</dt>
                  <dd>{capabilities.architecture}</dd>
                </div>
                <div>
                  <dt>Logical CPU Cores</dt>
                  <dd>{capabilities.cpu_logical_cores}</dd>
                </div>
                <div>
                  <dt>Memory (Available / Total)</dt>
                  <dd>
                    {capabilities.available_memory_mb} MB / {capabilities.total_memory_mb} MB
                  </dd>
                </div>
              </dl>
            </section>

            <section className="card">
              <div className="card-header">
                <h3>
                  <HardDrive size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                  GPU, NVENC & Display HDR
                </h3>
                <StatusBadge label={capabilities.nvenc_status} />
              </div>
              <dl className="kv-list">
                <div>
                  <dt>GPU</dt>
                  <dd>
                    {capabilities.gpu_name ?? "Unknown"} ({capabilities.gpu_vram_mb ?? 0} MB VRAM)
                  </dd>
                </div>
                <div>
                  <dt>Driver Version</dt>
                  <dd>{capabilities.gpu_driver ?? "Unknown"}</dd>
                </div>
                <div>
                  <dt>DXGI HDR Support</dt>
                  <dd>
                    <StatusBadge label={capabilities.dxgi_hdr_support} />
                  </dd>
                </div>
                <div>
                  <dt>Active Display HDR / Count</dt>
                  <dd>
                    <StatusBadge label={capabilities.display_hdr_active} /> · Displays:{" "}
                    {capabilities.display_count ?? "Unknown"}
                  </dd>
                </div>
              </dl>
            </section>

            <section className="card">
              <div className="card-header">
                <h3>
                  <Radio size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                  Network & Firewall
                </h3>
                <StatusBadge
                  label={
                    capabilities.firewall_public_exposure_warning
                      ? "CONNECTION_NEEDS_ATTENTION"
                      : "CONNECTION_READY"
                  }
                />
              </div>
              <dl className="kv-list">
                <div>
                  <dt>Adapter / IP</dt>
                  <dd>
                    {capabilities.active_lan_adapter ?? "None"} ·{" "}
                    {capabilities.active_lan_ip ?? "No private LAN IP"}
                  </dd>
                </div>
                <div>
                  <dt>Wi-Fi PHY</dt>
                  <dd>
                    {capabilities.wifi_band ?? "—"} ({capabilities.wifi_link_mbps ?? "—"} Mbps)
                  </dd>
                </div>
                <div>
                  <dt>Network Profile</dt>
                  <dd>
                    <StatusBadge
                      label={capabilities.firewall_profile ?? "Unknown"}
                      tone={capabilities.firewall_profile === "Public" ? "warn" : "ok"}
                    />
                  </dd>
                </div>
                <div>
                  <dt>Private Firewall Rules</dt>
                  <dd>
                    <StatusBadge label={capabilities.firewall_private_rules_status} />
                  </dd>
                </div>
              </dl>
            </section>

            <section className="card">
              <div className="card-header">
                <h3>
                  <Volume2 size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                  Audio & Controllers
                </h3>
                <StatusBadge label={capabilities.controller_backend_status} />
              </div>
              <dl className="kv-list">
                <div>
                  <dt>VB-CABLE Virtual Audio</dt>
                  <dd>
                    <StatusBadge label={capabilities.vb_cable_status} />
                  </dd>
                </div>
                <div>
                  <dt>Audio Endpoints</dt>
                  <dd>{capabilities.audio_capture_endpoints.join(", ") || "None detected"}</dd>
                </div>
                <div>
                  <dt>Controller Backend</dt>
                  <dd>{capabilities.controller_backend_name ?? "None"}</dd>
                </div>
                <div>
                  <dt>Production Target</dt>
                  <dd>{capabilities.controller_production_target}</dd>
                </div>
              </dl>
            </section>
          </div>

          <section className="card">
            <h3>Registered Host Engines</h3>
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Engine ID</th>
                    <th>Mode</th>
                    <th>Version</th>
                    <th>Available</th>
                    <th>Encoders</th>
                    <th>Audio</th>
                    <th>License / Notes</th>
                  </tr>
                </thead>
                <tbody>
                  {capabilities.engines.map((eng) => (
                    <tr key={eng.engine_id}>
                      <td>
                        <code>{eng.engine_id}</code>
                      </td>
                      <td>{eng.mode}</td>
                      <td>{eng.version}</td>
                      <td>
                        <StatusBadge label={eng.available ? "AVAILABLE" : "UNAVAILABLE"} />
                      </td>
                      <td>{eng.encoder_backends.join(", ") || "—"}</td>
                      <td>{eng.audio.join(", ") || "None"}</td>
                      <td>{eng.virtual_gamepad_license_status ?? "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>

          {gamepadMatrix && (
            <section className="card">
              <div className="card-header">
                <h3>
                  <Gamepad2 size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
                  Virtual Gamepad Backend Matrix
                </h3>
                <StatusBadge
                  label={gamepadMatrix.production_backend_ready ? "SUPPORTED" : "DETECTED"}
                />
              </div>
              <p className="small-help">{gamepadMatrix.active_policy_note}</p>
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Backend</th>
                      <th>Status</th>
                      <th>XInput / DualSense</th>
                      <th>Ownership / Install Boundary</th>
                    </tr>
                  </thead>
                  <tbody>
                    {gamepadMatrix.backends.map((b) => (
                      <tr key={b.kind}>
                        <td>{b.display_name}</td>
                        <td>
                          <StatusBadge label={b.capability_status} />
                        </td>
                        <td>
                          {b.capabilities.xinput_emulation ? "XInput" : "—"} /{" "}
                          {b.capabilities.dualsense_emulation ? "DualSense" : "No DualSense"}
                        </td>
                        <td>{b.ownership.install_boundary}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          )}

          {audioAudit && (
            <section className="card">
              <div className="card-header">
                <h3>Desktop Mode Audio Pipeline Audit (Read-Only)</h3>
                <StatusBadge label={audioAudit.native_wasapi_status} />
              </div>
              <dl className="kv-list">
                <div>
                  <dt>Native WASAPI Loopback</dt>
                  <dd>
                    <code>{audioAudit.native_wasapi_status}</code> · VB-CABLE:{" "}
                    {String(audioAudit.vb_cable_present)} · Physical Render:{" "}
                    {String(audioAudit.physical_render_present)}
                  </dd>
                </div>
                <div>
                  <dt>Browser Viewer Status</dt>
                  <dd>
                    <code>{audioAudit.browser_viewer_status}</code> (physical verified:{" "}
                    {String(audioAudit.physical_audio_playback_verified)})
                  </dd>
                </div>
              </dl>
              {audioAudit.recommendations.length > 0 && (
                <ul className="warning-list">
                  {audioAudit.recommendations.map((rec, idx) => (
                    <li key={idx}>{rec}</li>
                  ))}
                </ul>
              )}
            </section>
          )}
        </>
      )}
    </div>
  );
};
