import React, { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Activity,
  Cpu,
  Gamepad2,
  Globe,
  Info,
  LayoutDashboard,
  Monitor,
  Play,
  RefreshCw,
  Settings,
  ShieldAlert,
  ShieldCheck,
} from "lucide-react";
import {
  emergencyDisconnect,
  getCapabilities,
  getControlPlaneStatus,
  getDesktopAudioAudit,
  getDesktopStatus,
  getGamingStatus,
  getGamingTelemetry,
  getHostStatus,
  getNetworkPaths,
  getSessionStatus,
  getVirtualGamepadStatus,
  markIncident,
  recommendGamingProfile,
  restartGaming,
  setSessionPermissions,
  shutdownHostManager,
  startGaming,
  startHostManager,
  stopGaming,
} from "./api/nexadeskIpc";
import { DesktopPage } from "./components/DesktopPage";
import { ControlPlanePage } from "./components/ControlPlanePage";
import { WanRemotePage } from "./components/WanRemotePage";
import { DiagnosticsPage } from "./components/DiagnosticsPage";
import { GamingPage } from "./components/GamingPage";
import { HardwarePage } from "./components/HardwarePage";
import { OverviewPage } from "./components/OverviewPage";
import { AboutPage, SettingsPage } from "./components/SettingsAboutPage";
import { StatusBadge } from "./components/StatusBadge";
import type {
  AdaptiveProfileRecommendation,
  BridgeError,
  ControlPlaneStatusSnapshot,
  DesktopAudioAuditReport,
  DesktopStatusSnapshot,
  FailoverDecision,
  GamingActionResult,
  GamingQualityPreset,
  GamingTelemetryReport,
  HostStatusSnapshot,
  IncidentMarker,
  NavTab,
  SessionPermissions,
  SessionStatus,
  TrayActionNotification,
  VirtualGamepadMatrix,
  WindowsCapabilityReport,
} from "./types/host";
import {
  deriveGamingStatus,
  deriveHostManagerStatus,
  extractBridgeError,
} from "./utils/statusHelpers";

const NAV_ITEMS: Array<{ id: NavTab; label: string; icon: React.ReactNode }> = [
  { id: "overview", label: "Overview", icon: <LayoutDashboard size={17} /> },
  { id: "gaming", label: "Gaming", icon: <Gamepad2 size={17} /> },
  { id: "desktop", label: "Desktop", icon: <Monitor size={17} /> },
  { id: "wan_remote", label: "Remote Internet", icon: <Globe size={17} /> },
  { id: "control_plane", label: "Control Plane", icon: <ShieldCheck size={17} /> },
  { id: "hardware", label: "Hardware", icon: <Cpu size={17} /> },
  { id: "diagnostics", label: "Diagnostics", icon: <Activity size={17} /> },
  { id: "settings", label: "Settings", icon: <Settings size={17} /> },
  { id: "about", label: "About", icon: <Info size={17} /> },
];

export const App: React.FC = () => {
  const [activeTab, setActiveTab] = useState<NavTab>("overview");
  const [theme, setTheme] = useState<"dark" | "light">("dark");

  const [hostStatus, setHostStatus] = useState<HostStatusSnapshot | null>(null);
  const [capabilities, setCapabilities] = useState<WindowsCapabilityReport | null>(null);
  const [desktopStatus, setDesktopStatus] = useState<DesktopStatusSnapshot | null>(null);
  const [sessionStatus, setSessionStatus] = useState<SessionStatus | null>(null);
  const [gamingTelemetry, setGamingTelemetry] = useState<GamingTelemetryReport | null>(null);
  const [networkPaths, setNetworkPaths] = useState<FailoverDecision | null>(null);
  const [profileRec, setProfileRec] = useState<AdaptiveProfileRecommendation | null>(null);
  const [selectedPreset, setSelectedPreset] = useState<GamingQualityPreset>("balanced");
  const [lastIncident, setLastIncident] = useState<IncidentMarker | null>(null);
  const [audioAudit, setAudioAudit] = useState<DesktopAudioAuditReport | null>(null);
  const [gamepadMatrix, setGamepadMatrix] = useState<VirtualGamepadMatrix | null>(null);
  const [lastActionResult, setLastActionResult] = useState<GamingActionResult | null>(null);
  const [lastActionMessage, setLastActionMessage] = useState<string | null>(null);
  const [ipcError, setIpcError] = useState<BridgeError | null>(null);
  const [lastActionError, setLastActionError] = useState<BridgeError | null>(null);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [lastCheckedAt, setLastCheckedAt] = useState<string | null>(null);
  const [controlPlaneStatus, setControlPlaneStatus] =
    useState<ControlPlaneStatusSnapshot | null>(null);

  useEffect(() => {
    void getControlPlaneStatus(false)
      .then((s) => setControlPlaneStatus(s))
      .catch(() => {});
  }, []);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  const refreshExtendedDiagnostics = useCallback(
    async (includeHardwareAudits: boolean, preset: GamingQualityPreset) => {
      const [sessRes, telRes, netRes] = await Promise.allSettled([
        getSessionStatus(),
        getGamingTelemetry(),
        getNetworkPaths(),
      ]);
      if (sessRes.status === "fulfilled") setSessionStatus(sessRes.value);
      if (telRes.status === "fulfilled") setGamingTelemetry(telRes.value);
      if (netRes.status === "fulfilled") setNetworkPaths(netRes.value);

      if (includeHardwareAudits) {
        const [audioRes, padRes, profRes] = await Promise.allSettled([
          getDesktopAudioAudit(),
          getVirtualGamepadStatus(),
          recommendGamingProfile(preset),
        ]);
        if (audioRes.status === "fulfilled") setAudioAudit(audioRes.value);
        if (padRes.status === "fulfilled") setGamepadMatrix(padRes.value);
        if (profRes.status === "fulfilled") setProfileRec(profRes.value);
      }
    },
    []
  );

  const refreshAll = useCallback(
    async (includeCapabilities: boolean) => {
      try {
        const status = await getHostStatus();
        setHostStatus(status);
        setIpcError(null);
        setLastCheckedAt(new Date().toLocaleTimeString());

        const desk = await getDesktopStatus();
        setDesktopStatus(desk);

        if (includeCapabilities) {
          const caps = await getCapabilities();
          setCapabilities(caps);
        }
        await refreshExtendedDiagnostics(includeCapabilities, selectedPreset);
      } catch (err) {
        const parsed = extractBridgeError(err);
        setIpcError(parsed);
        if (parsed.manager_not_running) {
          setHostStatus(null);
        }
      }
    },
    [refreshExtendedDiagnostics, selectedPreset]
  );

  useEffect(() => {
    void refreshAll(true);
    const timer = window.setInterval(() => {
      void refreshAll(false);
    }, 5000);
    return () => window.clearInterval(timer);
  }, [refreshAll]);

  useEffect(() => {
    let unlistenNav: (() => void) | undefined;
    let unlistenTray: (() => void) | undefined;

    void listen<string>("nexadesk://navigate", (event) => {
      const target = event.payload as NavTab;
      if (NAV_ITEMS.some((i) => i.id === target)) {
        setActiveTab(target);
      }
    }).then((fn) => {
      unlistenNav = fn;
    });

    void listen<TrayActionNotification>("nexadesk://tray-action", (event) => {
      const note = event.payload;
      setLastActionMessage(note.message);
      if (!note.ok) {
        setLastActionError({
          code: note.kind,
          message: note.message,
          manager_not_running: note.message.includes("NOT_RUNNING"),
        });
      } else {
        setLastActionError(null);
      }
      void refreshAll(false);
    }).then((fn) => {
      unlistenTray = fn;
    });

    return () => {
      if (unlistenNav) unlistenNav();
      if (unlistenTray) unlistenTray();
    };
  }, [refreshAll]);

  const hostManagerStatus = useMemo(
    () =>
      deriveHostManagerStatus(
        hostStatus,
        ipcError,
        busyAction === "start_manager",
        busyAction === "shutdown_manager"
      ),
    [hostStatus, ipcError, busyAction]
  );

  const gamingStatus = useMemo(
    () =>
      deriveGamingStatus(
        hostStatus,
        busyAction === "start_gaming" || busyAction === "restart_gaming",
        lastActionError
      ),
    [hostStatus, busyAction, lastActionError]
  );

  const handleStartManager = async () => {
    setBusyAction("start_manager");
    setLastActionError(null);
    try {
      const snap = await startHostManager();
      setHostStatus(snap);
      setIpcError(null);
      setLastActionMessage("Host Manager started and verified over Named Pipe IPC.");
      await refreshAll(true);
    } catch (err) {
      const parsed = extractBridgeError(err);
      setIpcError(parsed);
      setLastActionError(parsed);
    } finally {
      setBusyAction(null);
    }
  };

  const handleShutdownManager = async () => {
    setBusyAction("shutdown_manager");
    setLastActionError(null);
    try {
      const ack = await shutdownHostManager();
      setLastActionMessage(ack.message);
      setHostStatus(null);
      setIpcError({
        code: "timeout",
        message: "NOT_RUNNING: Host Manager stopped gracefully by user.",
        manager_not_running: true,
      });
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleStartGaming = async () => {
    setBusyAction("start_gaming");
    setLastActionError(null);
    try {
      const res = await startGaming();
      setLastActionResult(res);
      setLastActionMessage(res.message);
      await refreshAll(false);
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleStopGaming = async () => {
    setBusyAction("stop_gaming");
    setLastActionError(null);
    try {
      const snap = await stopGaming();
      setHostStatus(snap);
      setLastActionResult(null);
      setLastActionMessage("Managed Sunshine host stopped cleanly.");
      await refreshAll(false);
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleRestartGaming = async () => {
    setBusyAction("restart_gaming");
    setLastActionError(null);
    try {
      const res = await restartGaming();
      setLastActionResult(res);
      setLastActionMessage(res.message);
      await refreshAll(false);
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleCheckHealth = async () => {
    setBusyAction("refresh");
    setLastActionError(null);
    try {
      const snap = await getGamingStatus();
      setHostStatus(snap);
      setLastCheckedAt(new Date().toLocaleTimeString());
      const caps = await getCapabilities();
      setCapabilities(caps);
      await refreshExtendedDiagnostics(true, selectedPreset);
      setLastActionMessage("Completed live health, telemetry & audit refresh over Named Pipe IPC.");
    } catch (err) {
      const parsed = extractBridgeError(err);
      setIpcError(parsed);
      setLastActionError(parsed);
    } finally {
      setBusyAction(null);
    }
  };

  const handleSelectPreset = async (preset: GamingQualityPreset) => {
    setSelectedPreset(preset);
    setBusyAction("recommend_profile");
    setLastActionError(null);
    try {
      const rec = await recommendGamingProfile(preset);
      setProfileRec(rec);
      setLastActionMessage(`Evaluated read-only adaptive profile preset '${preset}'.`);
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleMarkIncident = async (note: string): Promise<boolean> => {
    setBusyAction("mark_incident");
    setLastActionError(null);
    try {
      const marker = await markIncident(note);
      setLastIncident(marker);
      setLastActionMessage(`Incident marker pinned: ${marker.note}`);
      return true;
    } catch (err) {
      setLastActionError(extractBridgeError(err));
      return false;
    } finally {
      setBusyAction(null);
    }
  };

  const handleUpdatePermissions = async (perms: SessionPermissions) => {
    setBusyAction("set_permissions");
    setLastActionError(null);
    try {
      const updated = await setSessionPermissions(perms);
      setSessionStatus(updated);
      setLastActionMessage("Updated session permissions policy via Host Manager IPC.");
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  const handleEmergencyDisconnect = async () => {
    setBusyAction("emergency");
    setLastActionError(null);
    try {
      const snap = await emergencyDisconnect();
      setHostStatus(snap);
      setLastActionResult(null);
      setLastActionMessage("Emergency disconnect executed for NexaDesk-managed engines.");
      await refreshAll(false);
    } catch (err) {
      setLastActionError(extractBridgeError(err));
    } finally {
      setBusyAction(null);
    }
  };

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark" aria-hidden="true" />
          <div>
            <div className="brand-title">NexaDesk</div>
            <div className="brand-sub">Native Host Control</div>
          </div>
        </div>

        <nav className="nav-list" aria-label="Main navigation">
          {NAV_ITEMS.map((item) => (
            <button
              key={item.id}
              className={`nav-item ${activeTab === item.id ? "nav-active" : ""}`}
              onClick={() => setActiveTab(item.id)}
            >
              {item.icon}
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="sidebar-footer">
          <div className="sidebar-status-row">
            <span>Host Manager</span>
            <StatusBadge label={hostManagerStatus} />
          </div>
          <div className="sidebar-status-row">
            <span>Gaming</span>
            <StatusBadge label={gamingStatus} />
          </div>
          <p className="tray-hint">Closing window hides to System Tray cleanly.</p>
        </div>
      </aside>

      <div className="main-area">
        <header className="topbar">
          <div>
            <h1>{NAV_ITEMS.find((n) => n.id === activeTab)?.label ?? "Overview"}</h1>
            <span className="topbar-meta">
              Named Pipe IPC · {hostStatus?.local_lan_ip ?? "No active LAN"} · Checked{" "}
              {lastCheckedAt ?? "—"}
            </span>
          </div>

          <div className="topbar-actions">
            {hostManagerStatus === "NOT_RUNNING" ? (
              <button
                className="btn btn-primary btn-sm"
                disabled={busyAction !== null}
                onClick={() => void handleStartManager()}
              >
                <Play size={14} /> Start Host Manager
              </button>
            ) : (
              <button
                className="btn btn-danger btn-sm"
                disabled={busyAction === "emergency"}
                onClick={() => void handleEmergencyDisconnect()}
              >
                <ShieldAlert size={14} /> Emergency Disconnect
              </button>
            )}
            <button
              className="btn btn-secondary btn-sm"
              disabled={busyAction !== null}
              onClick={() => void handleCheckHealth()}
            >
              <RefreshCw size={14} /> Refresh
            </button>
          </div>
        </header>

        <main className="content-scroll">
          {activeTab === "overview" && (
            <OverviewPage
              hostManagerStatus={hostManagerStatus}
              gamingStatus={gamingStatus}
              hostStatus={hostStatus}
              desktopStatus={desktopStatus}
              lastCheckedAt={lastCheckedAt}
              ipcError={ipcError}
              busyAction={busyAction}
              onStartManager={() => void handleStartManager()}
              onRefresh={() => void handleCheckHealth()}
              onStartGaming={() => void handleStartGaming()}
              onOpenTab={(t) => setActiveTab(t)}
            />
          )}

          {activeTab === "gaming" && (
            <GamingPage
              hostManagerStatus={hostManagerStatus}
              gamingStatus={gamingStatus}
              hostStatus={hostStatus}
              capabilities={capabilities}
              gamingTelemetry={gamingTelemetry}
              profileRec={profileRec}
              selectedPreset={selectedPreset}
              lastIncident={lastIncident}
              lastActionResult={lastActionResult}
              lastError={lastActionError}
              busyAction={busyAction}
              onStartGaming={() => void handleStartGaming()}
              onStopGaming={() => void handleStopGaming()}
              onRestartGaming={() => void handleRestartGaming()}
              onCheckHealth={() => void handleCheckHealth()}
              onSelectPreset={(preset) => void handleSelectPreset(preset)}
              onMarkIncident={(note) => handleMarkIncident(note)}
            />
          )}

          {activeTab === "desktop" && (
            <DesktopPage
              desktopStatus={desktopStatus}
              capabilities={capabilities}
              sessionStatus={sessionStatus}
              audioAudit={audioAudit}
              busy={busyAction !== null}
              lastError={lastActionError}
              onUpdatePermissions={(perms) => void handleUpdatePermissions(perms)}
            />
          )}

          {activeTab === "control_plane" && (
            <ControlPlanePage
              status={controlPlaneStatus}
              onStatusUpdated={(next) => setControlPlaneStatus(next)}
            />
          )}

          {activeTab === "wan_remote" && (
            <WanRemotePage hostManagerRunning={hostManagerStatus === "RUNNING"} />
          )}

          {activeTab === "hardware" && (
            <HardwarePage
              capabilities={capabilities}
              audioAudit={audioAudit}
              gamepadMatrix={gamepadMatrix}
              busy={busyAction !== null}
              onRefresh={() => void handleCheckHealth()}
            />
          )}

          {activeTab === "diagnostics" && (
            <DiagnosticsPage
              hostManagerStatus={hostManagerStatus}
              hostStatus={hostStatus}
              capabilities={capabilities}
              networkPaths={networkPaths}
              gamingTelemetry={gamingTelemetry}
              lastIncident={lastIncident}
              lastError={lastActionError ?? ipcError}
              lastActionMessage={lastActionMessage}
              lastCheckedAt={lastCheckedAt}
              busy={busyAction !== null}
              onSafeRefresh={() => void handleCheckHealth()}
            />
          )}

          {activeTab === "settings" && (
            <SettingsPage
              theme={theme}
              hostManagerStatus={hostManagerStatus}
              hostStatus={hostStatus}
              busyAction={busyAction}
              onToggleTheme={() => setTheme((prev) => (prev === "dark" ? "light" : "dark"))}
              onStartManager={() => void handleStartManager()}
              onShutdownManager={() => void handleShutdownManager()}
              onEmergencyDisconnect={() => void handleEmergencyDisconnect()}
            />
          )}

          {activeTab === "about" && <AboutPage />}
        </main>
      </div>
    </div>
  );
};

export default App;
