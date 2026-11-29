import React from "react";
import { Info, Moon, Power, PowerOff, Shield, Sun } from "lucide-react";
import type { HostStatusSnapshot, UiHostManagerStatus } from "../types/host";
import { StatusBadge } from "./StatusBadge";

interface SettingsPageProps {
  theme: "dark" | "light";
  hostManagerStatus: UiHostManagerStatus;
  hostStatus: HostStatusSnapshot | null;
  busyAction: string | null;
  onToggleTheme: () => void;
  onStartManager: () => void;
  onShutdownManager: () => void;
  onEmergencyDisconnect: () => void;
}

export const SettingsPage: React.FC<SettingsPageProps> = ({
  theme,
  hostManagerStatus,
  hostStatus,
  busyAction,
  onToggleTheme,
  onStartManager,
  onShutdownManager,
  onEmergencyDisconnect,
}) => {
  const managerRunning = hostManagerStatus === "RUNNING";

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Host Lifecycle & Appearance</span>
            <h2>Settings & Runtime Control</h2>
          </div>
          <button className="btn btn-secondary btn-sm" onClick={onToggleTheme}>
            {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
            Switch to {theme === "dark" ? "Light" : "Dark"} Theme
          </button>
        </div>

        <div className="action-bar">
          <button
            className="btn btn-primary"
            disabled={managerRunning || busyAction !== null}
            onClick={onStartManager}
          >
            <Power size={15} />
            {busyAction === "start_manager" ? "Starting..." : "Start Host Manager (--serve)"}
          </button>

          <button
            className="btn btn-secondary"
            disabled={!managerRunning || busyAction !== null}
            onClick={onShutdownManager}
          >
            <PowerOff size={15} />
            {busyAction === "shutdown_manager" ? "Stopping..." : "Shutdown Host Manager"}
          </button>

          <button
            className="btn btn-danger"
            disabled={!managerRunning || busyAction !== null}
            onClick={onEmergencyDisconnect}
          >
            Emergency Disconnect
          </button>
        </div>
      </section>

      <div className="split-grid">
        <section className="card">
          <h3>Lifecycle Semantics (Clear Separation)</h3>
          <dl className="kv-list">
            <div>
              <dt>Close Window (X)</dt>
              <dd>Minimizes dashboard to Windows System Tray. Active Host Manager & Sunshine keep running.</dd>
            </div>
            <div>
              <dt>Tray → Exit UI</dt>
              <dd>Exits Tauri UI & tray process only. Leaves Host Manager daemon and active games untouched.</dd>
            </div>
            <div>
              <dt>Shutdown Host Manager</dt>
              <dd>
                Sends <code>ShutdownManager</code> IPC to stop <code>nexadesk-host-manager --serve</code>;
                active streaming processes continue untouched.
              </dd>
            </div>
            <div>
              <dt>Stop Gaming / Emergency Disconnect</dt>
              <dd>
                Stops ONLY Native-managed Sunshine processes (`MANAGED_BY_NATIVE`); never kills external or
                PowerShell-owned instances.
              </dd>
            </div>
          </dl>
        </section>

        <section className="card">
          <div className="card-header">
            <h3>
              <Shield size={17} style={{ verticalAlign: "text-bottom", marginRight: 6 }} />
              Enforced Security Boundaries
            </h3>
            <StatusBadge label="ENFORCED" tone="ok" />
          </div>
          <ul className="warning-list">
            <li>Named Pipe ACL locked to current Windows user SID (<code>D:(A;;GA;;;&lt;SID&gt;)</code>).</li>
            <li><code>PIPE_REJECT_REMOTE_CLIENTS</code> enabled; no HTTP or TCP management port opened.</li>
            <li>Single-instance daemon guarded by <code>Local\NexaDeskHostManagerRuntimeMutex</code>.</li>
            <li>Win32 <code>GetProcessTimes</code> kernel creation-time verification prevents PID-reuse kills.</li>
            <li>Atomic state persistence isolated at <code>%LOCALAPPDATA%\NexaDesk\native-host-state.json</code>.</li>
            <li>
              Zero automatic UAC bypass, zero silent firewall changes, zero Public→Private Wi-Fi mutations,
              and zero Windows Startup/Service auto-install ({hostStatus?.network_profile ?? "Unknown"} profile preserved).
            </li>
          </ul>
        </section>
      </div>
    </div>
  );
};

export const AboutPage: React.FC = () => {
  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Phase 3 — Milestone 3</span>
            <h2>
              <Info size={19} style={{ verticalAlign: "text-bottom", marginRight: 8 }} />
              About NexaDesk Native Host Control
            </h2>
          </div>
          <StatusBadge label="v0.1.0" tone="info" />
        </div>
        <p className="section-note">
          NexaDesk separates Gaming Mode and Desktop Mode orchestration inside a local Rust Host Manager
          controlled by this Tauri 2 + React + TypeScript shell exclusively over an authenticated Windows Named Pipe.
        </p>
        <dl className="kv-list">
          <div>
            <dt>Gaming Engine</dt>
            <dd>Sunshine Host + Moonlight Android Client (LAN-Direct HEVC NVENC + VB-CABLE audio).</dd>
          </div>
          <div>
            <dt>Desktop Engine</dt>
            <dd>
              Conditional (<code>nexa-agent</code>) — live launch disabled in UI/Manager pending HDR{" "}
              <code>R16G16B16A16_FLOAT</code> tone-mapping and audio routing resolution.
            </dd>
          </div>
          <div>
            <dt>macOS Scope</dt>
            <dd>Formally Deferred (Apple hardware unavailable).</dd>
          </div>
          <div>
            <dt>PowerShell One-Click Scripts</dt>
            <dd>Preserved intact under <code>scripts/windows/</code> alongside Desktop shortcuts.</dd>
          </div>
          <div>
            <dt>License Compliance</dt>
            <dd>
              GPL-3.0-or-later workspace; respects upstream Sunshine (GPL-3.0), Moonlight (GPL-3.0),
              and conditional AGPL-3.0 / VIIPER target attribution notices.
            </dd>
          </div>
        </dl>
      </section>
    </div>
  );
};
