import React, { useState } from "react";
import { KeyRound, RefreshCw, ShieldCheck, Trash2, Unplug } from "lucide-react";
import {
  cancelControlPlanePairing,
  configureControlPlane,
  confirmControlPlanePairing,
  createControlPlanePairing,
  disconnectControlPlaneSession,
  getControlPlaneSession,
  getControlPlaneStatus,
  listControlPlaneAudit,
  listControlPlaneDevices,
  reconnectControlPlaneSession,
  revokeControlPlaneDevice,
  updateControlPlaneDevicePermissions,
} from "../api/nexadeskIpc";
import type {
  BridgeError,
  ControlPlaneAuditEventView,
  ControlPlaneCurrentSessionView,
  ControlPlaneDeviceView,
  ControlPlanePairingChallengeView,
  ControlPlaneStatusSnapshot,
} from "../types/host";
import {
  isValidControlPlaneAddr,
  isValidSha256Pin,
  parsePairingUriPreview,
  sanitizeControlPlaneError,
} from "../utils/controlPlaneHelpers";
import { extractBridgeError } from "../utils/statusHelpers";
import { StatusBadge } from "./StatusBadge";

interface ControlPlanePageProps {
  status: ControlPlaneStatusSnapshot | null;
  onStatusUpdated: (next: ControlPlaneStatusSnapshot) => void;
}

export const ControlPlanePage: React.FC<ControlPlanePageProps> = ({
  status,
  onStatusUpdated,
}) => {
  const [serverAddr, setServerAddr] = useState(status?.server_addr ?? "127.0.0.1:47995");
  const [certPin, setCertPin] = useState("");
  const [adminToken, setAdminToken] = useState("");
  const [deviceId, setDeviceId] = useState("desktop-win11-primary");
  const [deviceName, setDeviceName] = useState("Windows Desktop Dashboard");
  const [pairingUri, setPairingUri] = useState("");
  const [pairingPin, setPairingPin] = useState("");

  const [challenge, setChallenge] = useState<ControlPlanePairingChallengeView | null>(null);
  const [devices, setDevices] = useState<ControlPlaneDeviceView[]>([]);
  const [currentSession, setCurrentSession] = useState<ControlPlaneCurrentSessionView | null>(null);
  const [auditEvents, setAuditEvents] = useState<ControlPlaneAuditEventView[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const runAction = async (label: string, fn: () => Promise<void>) => {
    setBusy(label);
    setErrorMsg(null);
    try {
      await fn();
    } catch (err) {
      const be: BridgeError = extractBridgeError(err);
      setErrorMsg(sanitizeControlPlaneError(`[${be.code}] ${be.message}`, [adminToken, pairingPin]));
    } finally {
      setBusy(null);
    }
  };

  const handleSaveAndProbe = () =>
    void runAction("connect", async () => {
      if (!isValidControlPlaneAddr(serverAddr)) {
        throw new Error("Enter a valid non-wildcard host:port address (for example 127.0.0.1:47995).");
      }
      if (!isValidSha256Pin(certPin)) {
        throw new Error("Enter the exact 64-character SHA-256 hex certificate pin.");
      }
      await configureControlPlane({
        server_addr: serverAddr.trim(),
        expected_cert_sha256: certPin.trim().toLowerCase(),
        admin_token: adminToken.trim() || null,
      });
      const probed = await getControlPlaneStatus(true);
      onStatusUpdated(probed);
      setNotice(`TLS pin verified cleanly against host ${probed.host_id ?? serverAddr}.`);
    });

  const handleCreateChallenge = () =>
    void runAction("challenge", async () => {
      const ch = await createControlPlanePairing(adminToken.trim() || undefined, 120);
      setChallenge(ch);
      setPairingUri(ch.pairing_uri);
      setNotice(`Pairing challenge ${ch.challenge_id} created (PIN is memory-only and expires cleanly).`);
    });

  const handleConfirmPairing = () =>
    void runAction("confirm", async () => {
      const res = await confirmControlPlanePairing({
        pairing_uri: pairingUri.trim() || null,
        pairing_pin: pairingPin.trim(),
        device_id: deviceId.trim(),
        device_name: deviceName.trim(),
        device_type: "desktop",
        engine_mode: "gaming",
      });
      const refreshed = await getControlPlaneStatus(false);
      onStatusUpdated(refreshed);
      setCurrentSession({ device: res.device, session: res.session });
      setPairingPin("");
      setNotice(`Device '${res.device.device_id}' paired cleanly with scoped TLS session '${res.session.session_id}'.`);
    });

  const handleCancelChallenge = () =>
    void runAction("cancel_challenge", async () => {
      if (!challenge) return;
      await cancelControlPlanePairing(challenge.challenge_id, adminToken.trim() || undefined);
      setChallenge(null);
      setNotice("Pairing challenge cancelled.");
    });

  const handleRefreshRegistry = () =>
    void runAction("refresh", async () => {
      const [devs, audits] = await Promise.all([
        listControlPlaneDevices(adminToken.trim() || undefined),
        listControlPlaneAudit(adminToken.trim() || undefined),
      ]);
      setDevices(devs);
      setAuditEvents(audits);
      const nextStatus = await getControlPlaneStatus(false);
      onStatusUpdated(nextStatus);
    });

  const handleTogglePermission = (
    dev: ControlPlaneDeviceView,
    field: "files" | "clipboard" | "gamepad" | "system_actions"
  ) =>
    void runAction(`perm_${dev.device_id}`, async () => {
      const updated = await updateControlPlaneDevicePermissions({
        admin_token: adminToken.trim() || undefined,
        device_id: dev.device_id,
        files: field === "files" ? !dev.permissions.files : dev.permissions.files,
        clipboard: field === "clipboard" ? !dev.permissions.clipboard : dev.permissions.clipboard,
        gamepad: field === "gamepad" ? !dev.permissions.gamepad : dev.permissions.gamepad,
        system_actions:
          field === "system_actions" ? !dev.permissions.system_actions : dev.permissions.system_actions,
        allowed_folders: dev.allowed_folders,
      });
      setDevices((prev) => prev.map((d) => (d.device_id === updated.device_id ? updated : d)));
    });

  const handleRevokeDevice = (targetId: string) =>
    void runAction(`revoke_${targetId}`, async () => {
      await revokeControlPlaneDevice(targetId, adminToken.trim() || undefined);
      const nextStatus = await getControlPlaneStatus(false);
      onStatusUpdated(nextStatus);
      const devs = await listControlPlaneDevices(adminToken.trim() || undefined);
      setDevices(devs);
      setNotice(`Device '${targetId}' revoked cleanly.`);
    });

  const handleQuerySession = () =>
    void runAction("query_session", async () => {
      const cur = await getControlPlaneSession();
      setCurrentSession(cur);
    });

  const handleReconnectSession = () =>
    void runAction("reconnect", async () => {
      const sessId = currentSession?.session.session_id ?? status?.active_session_id;
      const devId = currentSession?.device.device_id ?? status?.active_device_id;
      if (!sessId || !devId) {
        throw new Error("No active session/device ID available to reconnect.");
      }
      const nextSess = await reconnectControlPlaneSession(
        sessId,
        devId,
        adminToken.trim() || undefined
      );
      const cur = await getControlPlaneSession();
      setCurrentSession(cur);
      onStatusUpdated(await getControlPlaneStatus(false));
      setNotice(`Session '${nextSess.session_id}' rotated token cleanly.`);
    });

  const handleDisconnectSession = () =>
    void runAction("disconnect", async () => {
      await disconnectControlPlaneSession(currentSession?.session.session_id);
      setCurrentSession(null);
      onStatusUpdated(await getControlPlaneStatus(false));
      setNotice("Control Plane session disconnected cleanly.");
    });

  const uriPreview = pairingUri ? parsePairingUriPreview(pairingUri) : null;
  const connTone =
    status?.connection_state === "CONNECTED"
      ? "ok"
      : status?.connection_state === "FAILED"
      ? "danger"
      : "muted";

  return (
    <div className="page-grid">
      <section className="card">
        <div className="card-header">
          <div>
            <span className="card-eyebrow">Phase 6/7 Pinned TLS Control Plane</span>
            <h2>Control Plane Connection &amp; Trust</h2>
          </div>
          <StatusBadge label={status?.connection_state ?? "DISCONNECTED"} tone={connTone} />
        </div>

        <p className="section-note">
          Control Plane handles pairing, trusted devices, permission gates, and session metadata over
          SHA-256 certificate-pinned TLS. Sunshine/Moonlight low-latency streaming remains direct on LAN
          (<code>streaming_engine_control_only = true</code>).
        </p>

        {errorMsg && (
          <div className="banner banner-warn">
            <strong>Control Plane Error:</strong> {errorMsg}
          </div>
        )}
        {notice && (
          <div className="banner banner-info">
            <strong>Status:</strong> {notice}
          </div>
        )}

        <div className="kv-list">
          <label>
            <strong>Server Addr (host:port)</strong>
            <input
              type="text"
              value={serverAddr}
              onChange={(e) => setServerAddr(e.target.value)}
              placeholder="127.0.0.1:47995"
            />
          </label>
          <label>
            <strong>TLS Cert SHA-256 Pin (64 hex chars)</strong>
            <input
              type="text"
              value={certPin}
              onChange={(e) => setCertPin(e.target.value)}
              placeholder="64-hex SHA-256 fingerprint"
            />
          </label>
          <label>
            <strong>Host Admin Token (optional, kept in memory)</strong>
            <input
              type="password"
              value={adminToken}
              onChange={(e) => setAdminToken(e.target.value)}
              placeholder="Bearer admin secret"
            />
          </label>
        </div>

        <div className="action-bar" style={{ marginTop: 12 }}>
          <button className="btn btn-primary" disabled={busy !== null} onClick={handleSaveAndProbe}>
            <ShieldCheck size={15} />
            {busy === "connect" ? "Verifying TLS Pin..." : "Configure & Verify TLS"}
          </button>
          <button className="btn btn-secondary" disabled={busy !== null} onClick={handleRefreshRegistry}>
            <RefreshCw size={15} />
            Load Devices &amp; Audit
          </button>
        </div>
      </section>

      <div className="split-grid">
        <section className="card">
          <h3>QR / PIN Device Pairing</h3>
          <div className="action-bar">
            <button
              className="btn btn-secondary btn-sm"
              disabled={busy !== null}
              onClick={handleCreateChallenge}
            >
              <KeyRound size={14} />
              Issue Challenge
            </button>
            {challenge && (
              <button
                className="btn btn-secondary btn-sm"
                disabled={busy !== null}
                onClick={handleCancelChallenge}
              >
                Cancel Challenge
              </button>
            )}
          </div>

          {challenge && (
            <p className="meta-line">
              Issued PIN: <code>{challenge.pairing_pin}</code> (expires {challenge.expires_at_secs})
            </p>
          )}
          {uriPreview && (
            <p className="meta-line">
              Host: <code>{uriPreview.hostName}</code> | Pin Prefix:{" "}
              <code>{uriPreview.fingerprintPrefix}</code> | Challenge: <code>{uriPreview.challengeId}</code>
            </p>
          )}

          <div className="kv-list">
            <label>
              <span>Pairing URI</span>
              <input
                type="text"
                value={pairingUri}
                onChange={(e) => setPairingUri(e.target.value)}
                placeholder="nexadesk-pair://v1?..."
              />
            </label>
            <label>
              <span>Pairing PIN</span>
              <input
                type="password"
                value={pairingPin}
                onChange={(e) => setPairingPin(e.target.value)}
                placeholder="6-digit PIN"
              />
            </label>
            <label>
              <span>Device ID</span>
              <input
                type="text"
                value={deviceId}
                onChange={(e) => setDeviceId(e.target.value)}
              />
            </label>
            <label>
              <span>Device Name</span>
              <input
                type="text"
                value={deviceName}
                onChange={(e) => setDeviceName(e.target.value)}
              />
            </label>
          </div>
          <div className="action-bar" style={{ marginTop: 10 }}>
            <button className="btn btn-primary btn-sm" disabled={busy !== null} onClick={handleConfirmPairing}>
              Pair Desktop Client
            </button>
          </div>
        </section>

        <section className="card">
          <h3>Active Session Lifecycle</h3>
          <p className="meta-line">
            Device: <code>{currentSession?.device.device_id ?? status?.active_device_id ?? "None"}</code>
          </p>
          <p className="meta-line">
            Session: <code>{currentSession?.session.session_id ?? status?.active_session_id ?? "None"}</code>{" "}
            | Token Stored: <code>{status?.has_session_token ? "Yes" : "No"}</code>
          </p>
          <div className="action-bar">
            <button className="btn btn-secondary btn-sm" disabled={busy !== null} onClick={handleQuerySession}>
              Verify Session
            </button>
            <button className="btn btn-secondary btn-sm" disabled={busy !== null} onClick={handleReconnectSession}>
              Rotate / Reconnect
            </button>
            <button className="btn btn-danger btn-sm" disabled={busy !== null} onClick={handleDisconnectSession}>
              <Unplug size={14} />
              Disconnect
            </button>
          </div>
        </section>
      </div>

      <section className="card">
        <h3>Trusted Devices ({devices.length})</h3>
        {devices.length === 0 ? (
          <p className="meta-line">No devices loaded yet. Click &quot;Load Devices &amp; Audit&quot;.</p>
        ) : (
          <ul className="warning-list">
            {devices.map((dev) => (
              <li key={dev.device_id}>
                <strong>{dev.device_name}</strong> (<code>{dev.device_id}</code>, {dev.device_type}) —{" "}
                <StatusBadge label={dev.revoked ? "REVOKED" : "TRUSTED"} tone={dev.revoked ? "danger" : "ok"} />
                <div className="action-bar" style={{ marginTop: 6 }}>
                  <button
                    className="btn btn-secondary btn-sm"
                    disabled={dev.revoked || busy !== null}
                    onClick={() => handleTogglePermission(dev, "files")}
                  >
                    Files: {dev.permissions.files ? "ON" : "OFF"}
                  </button>
                  <button
                    className="btn btn-secondary btn-sm"
                    disabled={dev.revoked || busy !== null}
                    onClick={() => handleTogglePermission(dev, "clipboard")}
                  >
                    Clipboard: {dev.permissions.clipboard ? "ON" : "OFF"}
                  </button>
                  <button
                    className="btn btn-secondary btn-sm"
                    disabled={dev.revoked || busy !== null}
                    onClick={() => handleTogglePermission(dev, "gamepad")}
                  >
                    Gamepad: {dev.permissions.gamepad ? "ON" : "OFF"}
                  </button>
                  <button
                    className="btn btn-danger btn-sm"
                    disabled={dev.revoked || busy !== null}
                    onClick={() => handleRevokeDevice(dev.device_id)}
                  >
                    <Trash2 size={14} />
                    Revoke
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="card">
        <h3>Recent Control Plane Audit Events ({auditEvents.length})</h3>
        <ul className="warning-list">
          {auditEvents.slice(0, 12).map((ev) => (
            <li key={ev.id}>
              <code>{ev.event_type}</code> ({ev.outcome}) — {ev.detail}
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
};
