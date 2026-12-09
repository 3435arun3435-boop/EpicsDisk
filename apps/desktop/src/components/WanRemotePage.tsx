import React, { useState } from "react";
import {
  Globe,
  Lock,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Unplug,
  Usb,
  Wifi,
} from "lucide-react";
import {
  authorizeControlPlaneWanSession,
  disconnectControlPlaneWanSession,
  disconnectWanSession,
  getControlPlaneStatus,
  getControlPlaneWanStatus,
  getWanDiagnostics,
  getWanPolicy,
  listControlPlaneDevices,
  reconnectControlPlaneSession,
  revokeControlPlaneDevice,
  setWanRemoteAccess,
  updateControlPlaneWanConfig,
} from "../api/nexadeskIpc";
import type {
  ControlPlaneDeviceView,
  ControlPlaneStatusSnapshot,
  ControlPlaneWanStatusView,
  WanDiagnosticReport,
  WanHostPolicy,
  WanProfilePreset,
} from "../types/host";
import {
  estimateGbPerHour,
  formatWanRouteMessage,
  isValidOverlayEndpoint,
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
  const [cpSnap, setCpSnap] = useState<ControlPlaneStatusSnapshot | null>(null);
  const [cpWan, setCpWan] = useState<ControlPlaneWanStatusView | null>(null);
  const [devices, setDevices] = useState<ControlPlaneDeviceView[]>([]);
  const [cpNote, setCpNote] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  const [selectedPreset, setSelectedPreset] = useState<WanProfilePreset>("balanced");
  const [previewMbps, setPreviewMbps] = useState<number>(5);
  const [overlayIpInput, setOverlayIpInput] = useState<string>("");
  const [peerKeyInput, setPeerKeyInput] = useState<string>("");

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

  const refreshAll = async () => {
    const [p, d, status] = await Promise.all([
      getWanPolicy(),
      getWanDiagnostics(),
      getControlPlaneStatus(),
    ]);
    setWanPolicy(p);
    setDiag(d);
    setCpSnap(status);
    if (d.overlay_ip && !overlayIpInput) {
      setOverlayIpInput(d.overlay_ip);
    }

    if (status.configured) {
      if (status.has_session_token) {
        try {
          const cp = await getControlPlaneWanStatus();
          setCpWan(cp);
          setCpNote(
            `Control Plane TLS ${status.connection_state} | authorized=${String(cp.authorized_for_wan)} | max=${cp.wan_policy.max_mobile_bitrate_kbps} kbps`
          );
        } catch (err) {
          const be = extractBridgeError(err);
          setCpNote(`Control Plane WAN check failed [${be.code}]: ${be.message}`);
        }
      } else {
        setCpNote(`Control Plane configured (${status.connection_state}), pair session in Control Plane tab.`);
      }
      if (status.has_admin_token) {
        try {
          const devs = await listControlPlaneDevices();
          setDevices(devs);
        } catch {
          // Leave existing device list untouched on transient read failure
        }
      }
    } else {
      setCpWan(null);
      setDevices([]);
      setCpNote("Control Plane TLS bridge not configured yet (host-local read-only diagnostics shown).");
    }
  };

  const handleRefresh = () => void runOp("refresh", refreshAll);

  const handleToggleWan = (enabled: boolean) =>
    void runOp("toggle", async () => {
      const updated = await setWanRemoteAccess(enabled);
      setWanPolicy(updated);
      const maxKbps = Math.max(1500, Math.min(30000, Math.round(previewMbps * 1000)));
      const snap = await getControlPlaneStatus();
      setCpSnap(snap);
      if (snap.configured && snap.has_admin_token) {
        await updateControlPlaneWanConfig(enabled, selectedPreset, maxKbps);
      } else if (snap.configured) {
        setCpNote("Host Manager updated; configure Control Plane admin token to sync WAN policy over TLS.");
      }
      await refreshAll();
    });

  const handleAuthorizeSession = () =>
    void runOp("authorize", async () => {
      const check = isValidOverlayEndpoint(overlayIpInput);
      if (!check.ok) {
        setErrorMsg(`[bad_request] ${check.error}`);
        return;
      }
      const res = await authorizeControlPlaneWanSession(
        check.normalized,
        selectedPreset,
        peerKeyInput.trim() || undefined
      );
      setCpNote(
        `Authorized WAN Desktop ('${res.desktop_target_app}') on ${res.overlay_ip} | peerKeyVerified=${String(res.peer_identity_verified)} | ~${res.estimated_gb_per_hour} GB/hr`
      );
      await refreshAll();
    });

  const handleReconnectCp = () =>
    void runOp("reconnect", async () => {
      const snap = await getControlPlaneStatus();
      if (!snap.active_session_id || !snap.active_device_id) {
        setErrorMsg("[bad_request] No active Control Plane session_id/device_id to reconnect.");
        return;
      }
      const renewed = await reconnectControlPlaneSession(
        snap.active_session_id,
        snap.active_device_id
      );
      setCpNote(`Control Plane session '${renewed.session_id}' reconnected cleanly.`);
      await refreshAll();
    });

  const handleDisconnect = () =>
    void runOp("disconnect", async () => {
      const updated = await disconnectWanSession();
      setWanPolicy(updated);
      const snap = await getControlPlaneStatus();
      if (snap.configured && (snap.has_session_token || snap.has_admin_token)) {
        await disconnectControlPlaneWanSession();
      }
      setCpNote("Streaming stopped safely (local USB & Wi-Fi modes unaffected).");
      await refreshAll();
    });

  const handleRevokeDevice = (deviceId: string) =>
    void runOp(`revoke-${deviceId}`, async () => {
      await revokeControlPlaneDevice(deviceId);
      setCpNote(`Revoked device '${deviceId}' and blocked further WAN access.`);
      await refreshAll();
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
          <StatusBadge
            label={cpWan?.authorized_for_wan ? "AUTHORIZED_WAN" : enabled ? "OPTED_IN" : "DISABLED_BY_DEFAULT"}
            tone={cpWan?.authorized_for_wan ? "ok" : enabled ? "info" : "muted"}
          />
        </div>

        <p className="section-note">
          Local USB Wired and Local Wi-Fi (including offline LAN without Internet) continue operating independently.
          Remote Internet access requires an authenticated private WireGuard/Tailscale overlay (<code>100.64.0.0/10</code> or <code>fd00::/8</code>),
          peer identity verification, and pinned Control Plane TLS — never exposing Sunshine Web UI or public inbound firewall ports.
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

        {(errorMsg || cpSnap?.last_error) && (
          <div className="banner banner-warn">
            <strong>WAN / TLS Error:</strong> {errorMsg ?? cpSnap?.last_error}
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
            {busy === "refresh" ? "Probing..." : "Refresh Diagnostics & WAN Devices"}
          </button>
          <button
            className="btn btn-secondary"
            disabled={!hostManagerRunning || busy !== null}
            onClick={() => handleToggleWan(!enabled)}
          >
            {enabled ? "Disable Remote Internet Access" : "Enable Remote Access (Opt-In)"}
          </button>
          <button
            className="btn btn-secondary"
            disabled={!cpSnap?.configured || busy !== null}
            onClick={handleReconnectCp}
          >
            <RotateCcw size={15} />
            Reconnect CP Session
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
          <h3>Read-Only Overlay, IPv4/IPv6 &amp; NAT Posture</h3>
          <dl className="kv-list">
            <div><dt>Overlay Provider</dt><dd>{diag?.overlay_provider ?? "None active"}</dd></div>
            <div><dt>Overlay Status</dt><dd><code>{diag?.overlay_status ?? "NOT_PROBED"}</code></dd></div>
            <div><dt>Route Mode</dt><dd><code>{diag?.route_type ?? "unreachable"}</code></dd></div>
            <div><dt>Overlay Address</dt><dd><code>{diag?.overlay_ip ?? "Unavailable"}</code></dd></div>
            <div><dt>IPv4 / IPv6 Ready</dt><dd>{diag ? `${diag.ipv4_available ? "IPv4" : "No v4"} / ${diag.ipv6_available ? "IPv6" : "No v6"}` : "N/A"}</dd></div>
            <div><dt>NAT Indicator</dt><dd><code>{diag?.nat_classification ?? "unknown"}</code></dd></div>
            <div><dt>Control Plane TLS</dt><dd><code>{cpSnap?.connection_state ?? "UNCONFIGURED"}</code></dd></div>
            <div><dt>Sunshine Web UI Guard</dt><dd>{diag?.sunshine_web_ui_locked_localhost ? "Locked Localhost (Safe)" : "Check Config"}</dd></div>
            <div><dt>RTT / Jitter / Loss</dt><dd>{diag?.latency.avg_ms ?? "N/A"} ms / {diag?.latency.jitter_ms ?? "N/A"} ms / {diag?.latency.packet_loss_pct ?? "N/A"}%</dd></div>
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
          <h3>Authorize WAN Session &amp; Mobile-Data Profile (Mbps × 0.45)</h3>
          <div style={{ display: "flex", flexDirection: "column", gap: 8, marginBottom: 10 }}>
            <input
              type="text"
              placeholder="Overlay IPv4 (100.64.x.x) or IPv6 ULA (fd7a:...)"
              value={overlayIpInput}
              onChange={(e) => setOverlayIpInput(e.target.value)}
            />
            <input
              type="text"
              placeholder="Expected Peer PublicKey (e.g. nodekey:...)"
              value={peerKeyInput}
              onChange={(e) => setPeerKeyInput(e.target.value)}
            />
            <select
              value={selectedPreset}
              onChange={(e) => {
                const key = e.target.value as WanProfilePreset;
                setSelectedPreset(key);
                const found = WAN_PROFILES.find((p) => p.key === key);
                if (found) setPreviewMbps(found.bitrateMbps);
              }}
            >
              {WAN_PROFILES.map((p) => (
                <option key={p.key} value={p.key}>
                  {p.label} (~{p.estimatedGbPerHour} GB/hr)
                </option>
              ))}
              <option value="custom">Custom Cap</option>
            </select>
            <button
              className="btn btn-primary"
              disabled={!cpSnap?.configured || !cpSnap?.has_session_token || busy !== null}
              onClick={handleAuthorizeSession}
            >
              <ShieldCheck size={15} />
              Authorize WAN Desktop Session
            </button>
          </div>
          <label style={{ display: "block", marginTop: 10 }}>
            Mobile Bitrate Cap: <strong>{previewMbps} Mbps</strong> (~<code>{estimateGbPerHour(previewMbps)} GB/hour</code>)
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

      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Device Trust &amp; Revocation</span>
            <h3>Authorized Control Plane Devices</h3>
          </div>
          <StatusBadge label={`${devices.length} devices`} tone="muted" />
        </div>
        {devices.length === 0 ? (
          <p className="meta-line">
            No Control Plane devices loaded (configure Control Plane TLS &amp; admin token, then click Refresh Diagnostics).
          </p>
        ) : (
          <div style={{ overflowX: "auto" }}>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Device</th>
                  <th>Type</th>
                  <th>Status</th>
                  <th>Permissions</th>
                  <th>Action</th>
                </tr>
              </thead>
              <tbody>
                {devices.map((dev) => (
                  <tr key={dev.device_id}>
                    <td><strong>{dev.device_name}</strong><br /><code>{dev.device_id}</code></td>
                    <td>{dev.device_type}</td>
                    <td>
                      <StatusBadge
                        label={dev.revoked ? "REVOKED" : "TRUSTED"}
                        tone={dev.revoked ? "warn" : "ok"}
                      />
                    </td>
                    <td>
                      <code>
                        view={String(dev.permissions.view)} input={String(dev.permissions.input)} audio={String(dev.permissions.audio)}
                      </code>
                    </td>
                    <td>
                      <button
                        className="btn btn-danger"
                        disabled={dev.revoked || busy !== null}
                        onClick={() => handleRevokeDevice(dev.device_id)}
                      >
                        Revoke
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
};
