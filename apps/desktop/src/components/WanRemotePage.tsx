import React, { useState } from "react";
import { Globe, Lock, RefreshCw, ShieldAlert, Unplug, Usb, Wifi } from "lucide-react";
import {
  disconnectWanSession,
  getControlPlaneWanStatus,
  getWanDiagnostics,
  getWanPolicy,
  setWanRemoteAccess,
} from "../api/nexadeskIpc";
import type { WanDiagnosticReport, WanHostPolicy } from "../types/host";
import {
  estimateGbPerHour,
  formatWanRouteMessage,
  WAN_PROFILES,
} from "../utils/wanHelpers";
import { extractBridgeError } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface WanRemotePageProps {
  hostManagerRunning: boolean;
}

export const WanRemotePage: React.FC<WanRemotePageProps> = ({ hostManagerRunning }) => {
  const [wanPolicy, setWanPolicy] = useState<WanHostPolicy | null>(null);
  const [diag, setDiag] = useState<WanDiagnosticReport | null>(null);
  const [cpNote, setCpNote] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [previewMbps, setPreviewMbps] = useState<number>(5);

  const runOp = async (name: string, fn: () => Promise<void>) => {
    setBusy(name);
    setErrorMsg(null);
    try {
      await fn();
    } catch (err) {
      const be = extractBridgeError(err);
      setErrorMsg(`[${be.code}] ${be.message}`);
    } finally {
      setBusy(null);
    }
  };

  const handleRefresh = () =>
    void runOp("refresh", async () => {
      const [p, d] = await Promise.all([getWanPolicy(), getWanDiagnostics()]);
      setWanPolicy(p);
      setDiag(d);
      try {
        const cp = await getControlPlaneWanStatus();
        setCpNote(
          `Control Plane WAN authorized=${String(cp.authorized_for_wan)} (max=${cp.wan_policy.max_mobile_bitrate_kbps} kbps)`
        );
      } catch {
        setCpNote("Control Plane TLS session not paired yet (local diagnostics only).");
      }
    });

  const handleToggleWan = (enabled: boolean) =>
    void runOp("toggle", async () => {
      const updated = await setWanRemoteAccess(enabled);
      setWanPolicy(updated);
      const d = await getWanDiagnostics();
      setDiag(d);
    });

  const handleDisconnect = () =>
    void runOp("disconnect", async () => {
      const updated = await disconnectWanSession();
      setWanPolicy(updated);
      setCpNote("Streaming stopped safely (local USB & Wi-Fi modes unaffected).");
    });

  const enabled = wanPolicy?.remote_access_enabled ?? false;
  const routeMsg = diag
    ? formatWanRouteMessage(diag.route_type, diag.overlay_ip !== null && enabled)
    : "Run read-only diagnostics to inspect private WireGuard/Tailscale overlay and NAT posture.";

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Three Independent Streaming Modes</span>
            <h2>Remote Internet Access (Phase 8 Secure WAN)</h2>
          </div>
          <StatusBadge label={enabled ? "OPTED_IN" : "DISABLED_BY_DEFAULT"} tone={enabled ? "info" : "muted"} />
        </div>

        <p className="section-note">
          Local USB Wired and Local Wi-Fi (including offline LAN without Internet) continue operating independently.
          Remote Internet access requires an authenticated private WireGuard/Tailscale overlay (<code>100.64.0.0/10</code>)
          and never exposes Sunshine Web UI or public inbound firewall ports.
        </p>

        <div className="kpi-grid" style={{ marginBottom: 12 }}>
          <article className="card">
            <div className="card-header">
              <strong><Usb size={15} /> Local USB Streaming</strong>
              <StatusBadge label="PRESERVED" tone="ok" />
            </div>
            <p className="meta-line">USB-RNDIS tethered LAN; works without Internet.</p>
          </article>
          <article className="card">
            <div className="card-header">
              <strong><Wifi size={15} /> Local Wi-Fi Streaming</strong>
              <StatusBadge label="PRESERVED" tone="ok" />
            </div>
            <p className="meta-line">Same-subnet LAN/Ethernet; works offline with zero Internet.</p>
          </article>
          <article className="card">
            <div className="card-header">
              <strong><Globe size={15} /> Remote Internet Streaming</strong>
              <StatusBadge label={enabled ? "ENABLED" : "OFF"} tone={enabled ? "info" : "muted"} />
            </div>
            <p className="meta-line">{routeMsg}</p>
          </article>
        </div>

        {errorMsg && (
          <div className="banner banner-warn">
            <strong>WAN Error:</strong> {errorMsg}
          </div>
        )}
        {cpNote && (
          <div className="banner banner-info">
            <Lock size={15} /> {cpNote}
          </div>
        )}

        <div className="action-bar">
          <button
            className="btn btn-primary"
            disabled={!hostManagerRunning || busy !== null}
            onClick={handleRefresh}
          >
            <RefreshCw size={15} />
            {busy === "refresh" ? "Probing..." : "Run Read-Only WAN Diagnostics"}
          </button>
          <button
            className="btn btn-secondary"
            disabled={!hostManagerRunning || busy !== null}
            onClick={() => handleToggleWan(!enabled)}
          >
            {enabled ? "Disable Remote Internet Access" : "Enable Remote Access (Opt-In)"}
          </button>
          <button
            className="btn btn-danger"
            disabled={!hostManagerRunning || busy !== null}
            onClick={handleDisconnect}
          >
            <Unplug size={15} />
            Disconnect WAN Session
          </button>
        </div>
      </section>

      <div className="split-grid">
        <section className="card">
          <h3>Read-Only Overlay &amp; NAT Posture</h3>
          <dl className="kv-list">
            <div><dt>Overlay Provider</dt><dd>{diag?.overlay_provider ?? "None active"}</dd></div>
            <div><dt>Overlay Status</dt><dd><code>{diag?.overlay_status ?? "NOT_PROBED"}</code></dd></div>
            <div><dt>Route Mode</dt><dd><code>{diag?.route_type ?? "unreachable"}</code></dd></div>
            <div><dt>Overlay CGNAT IP</dt><dd><code>{diag?.overlay_ip ?? "Unavailable"}</code></dd></div>
            <div><dt>NAT Indicator</dt><dd><code>{diag?.nat_classification ?? "unknown"}</code></dd></div>
            <div><dt>Sunshine Web UI Guard</dt><dd>{diag?.sunshine_web_ui_locked_localhost ? "Locked Localhost (Safe)" : "Check Config"}</dd></div>
            <div><dt>Latency / Jitter / Loss</dt><dd>{diag?.latency.avg_ms ?? "N/A"} ms / {diag?.latency.jitter_ms ?? "N/A"} ms / {diag?.latency.packet_loss_pct ?? "N/A"}%</dd></div>
          </dl>
          {diag && diag.warnings.length > 0 && (
            <ul className="warning-list">
              {diag.warnings.map((w, idx) => (
                <li key={idx}><ShieldAlert size={13} /> {w}</li>
              ))}
            </ul>
          )}
        </section>

        <section className="card">
          <h3>Mobile-Data Adaptive Profiles (Mbps × 0.45)</h3>
          <ul className="warning-list">
            {WAN_PROFILES.map((p) => (
              <li key={p.key}>
                <strong>{p.label}</strong> — <code>~{p.estimatedGbPerHour} GB/hour</code>
              </li>
            ))}
          </ul>
          <label style={{ display: "block", marginTop: 10 }}>
            Custom Bitrate Cap: <strong>{previewMbps} Mbps</strong> (~<code>{estimateGbPerHour(previewMbps)} GB/hour</code>)
            <input
              type="range"
              min={2}
              max={15}
              step={1}
              value={previewMbps}
              onChange={(e) => setPreviewMbps(Number(e.target.value))}
              style={{ width: "100%" }}
            />
          </label>
        </section>
      </div>
    </div>
  );
};
