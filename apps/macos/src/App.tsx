import React, { useState } from "react";
import {
  MacClientSessionState,
  MacControllerSummary,
  MacOsPermissionState,
  resolveMacDefaultMode,
  validateMacTargetHostIp,
} from "./utils/macClientState";

export function App(): React.ReactElement {
  const [darkMode, setDarkMode] = useState(true);
  const [hostIp, setHostIp] = useState("");
  const [statusNote, setStatusNote] = useState("Disconnected — enter Windows Host LAN IP to pair.");
  const [sessionState, setSessionState] = useState<MacClientSessionState>("DISCONNECTED");
  const [manualOverride, setManualOverride] = useState<"desktop" | "gaming" | null>(null);
  const [fullScreenRequested, setFullScreenRequested] = useState(false);

  const perms: MacOsPermissionState = {
    screenRecordingGranted: false,
    accessibilityGranted: false,
    bluetoothAllowed: false,
    appleHardwareVerified: false,
  };
  const controllers: MacControllerSummary[] = [];
  const effectiveMode = resolveMacDefaultMode(manualOverride, null, controllers.length > 0, true);

  const handleValidate = () => {
    const res = validateMacTargetHostIp(hostIp);
    if (!res.valid) {
      setStatusNote(res.reason ?? "Invalid host");
      return;
    }
    setSessionState("DISCOVERING");
    setStatusNote(`Validated LAN/VPN endpoint ${hostIp}. Native Apple run remains BLOCKED without Mac hardware.`);
  };

  return (
    <main className={darkMode ? "app dark" : "app light"}>
      <header className="bar">
        <div>
          <h1>NexaDesk macOS Client</h1>
          <small>
            Mode: {effectiveMode.toUpperCase()} | State: {sessionState} | Apple Hardware Validation: BLOCKED (Unavailable)
          </small>
        </div>
        <button type="button" onClick={() => setDarkMode(!darkMode)}>
          {darkMode ? "Light Theme" : "Dark Theme"}
        </button>
      </header>

      <section className="card">
        <h2>Host Discovery & Pairing</h2>
        <div className="row">
          <input
            value={hostIp}
            onChange={(e) => setHostIp(e.target.value)}
            placeholder="Windows Host IP (e.g. 10.227.248.12)"
          />
          <button type="button" onClick={handleValidate}>
            Validate Host
          </button>
          <button type="button" onClick={() => setSessionState("DISCONNECTED")}>
            Disconnect
          </button>
        </div>
        <p>{statusNote}</p>
      </section>

      <section className="card">
        <h2>Desktop-First Mode & Permissions</h2>
        <div className="row">
          <button type="button" onClick={() => setManualOverride("desktop")}>
            Prefer Desktop
          </button>
          <button type="button" onClick={() => setManualOverride("gaming")}>
            Prefer Gaming
          </button>
          <button type="button" onClick={() => setFullScreenRequested(!fullScreenRequested)}>
            {fullScreenRequested ? "Exit Full-Screen" : "Full-Screen Surface"}
          </button>
        </div>
        <p>
          macOS Permissions — ScreenCaptureKit: {String(perms.screenRecordingGranted)} | Accessibility Input:{" "}
          {String(perms.accessibilityGranted)} | Apple Verified: {String(perms.appleHardwareVerified)}
        </p>
      </section>
    </main>
  );
}

export default App;
