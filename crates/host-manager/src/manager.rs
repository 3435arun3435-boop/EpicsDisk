//! Common Rust Host Manager supervising Gaming and Desktop engine adapters.

use crate::adapters::{DesktopNexaAdapter, EngineAdapter, GamingSunshineAdapter, StartOutcome};
use crate::capabilities::CapabilityProbe;
use crate::desktop_audio::{audit_desktop_audio_pipeline, DesktopAudioAuditReport};
use crate::error::{ErrorCode, HostError};
use crate::gaming_profiles::{
    recommend_gaming_profile_with_diagnostics, AdaptiveProfileRecommendation, GamingQualityPreset,
};
use crate::model::{
    CapabilityStatus, DesktopStatusSnapshot, DiagnosticEvent, EngineHealth, EngineId, EngineMode,
    GamingActionOutcome, GamingActionResult, HostState, HostStatusSnapshot, ManagerRuntimeState,
    OwnershipKind, PermissionSupport, RestartPolicy, RuntimeEngineDetails, SessionPermissions,
    SessionStatus, WindowsCapabilityReport,
};
use crate::network_failover::{
    discover_windows_network_paths, ConnectionState, FailoverDecision, NetworkFailoverController,
    NetworkPathCandidate, PathKind,
};
use crate::process::{
    read_powershell_launcher_state, redact_sensitive_text, AtomicStateStore, OwnershipRegistry,
    ProcessController,
};
use crate::stutter::{classify_session_stutter_events, StutterEvent, StutterHistory};
use crate::telemetry::{
    collect_live_telemetry, read_live_sunshine_log_diagnostics, record_incident_marker,
    HostTelemetrySample, IncidentMarker, SunshineStreamDiagnostics, CLIENT_TELEMETRY_UNAVAILABLE,
};
use crate::virtual_gamepad::{VirtualGamepadMatrix, VirtualGamepadRegistry};
use crate::wan::{probe_host_wan_diagnostics, WanDiagnosticReport, WanHostPolicy};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_DIAGNOSTIC_EVENTS: usize = 128;

/// Combined host telemetry, stutter events, Sunshine stream diagnostics, and active profile advice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GamingTelemetryReport {
    pub sample: HostTelemetrySample,
    pub detected_stutters: Vec<StutterEvent>,
    pub recent_stutter_history: Vec<StutterEvent>,
    pub recommended_profile: AdaptiveProfileRecommendation,
    #[serde(default)]
    pub sunshine_diagnostics: Option<SunshineStreamDiagnostics>,
}

/// Coordinates engine lifecycle, session visibility, permissions, diagnostics, and emergency stop.
pub struct HostManager {
    pub runtime_state: ManagerRuntimeState,
    pub state: HostState,
    pub active_mode: Option<EngineMode>,
    pub active_engine: Option<EngineId>,
    pub awaiting_host_consent: bool,
    pub permissions: SessionPermissions,
    pub restart_policy: RestartPolicy,
    consecutive_failures: u32,
    is_production_runtime: bool,
    registry: OwnershipRegistry,
    diagnostics: VecDeque<DiagnosticEvent>,
    stutter_history: StutterHistory,
    failover: NetworkFailoverController,
    process_ctrl: Box<dyn ProcessController>,
    capability_probe: Box<dyn CapabilityProbe>,
    pub gaming: GamingSunshineAdapter,
    pub desktop: DesktopNexaAdapter,
    wan_policy: WanHostPolicy,
}

impl HostManager {
    /// Initializes an in-memory Host Manager (used primarily in deterministic unit tests).
    pub fn new(
        process_ctrl: Box<dyn ProcessController>,
        capability_probe: Box<dyn CapabilityProbe>,
        gaming: GamingSunshineAdapter,
        desktop: DesktopNexaAdapter,
    ) -> Self {
        let mut mgr = Self {
            runtime_state: ManagerRuntimeState::Ready,
            state: HostState::Stopped,
            active_mode: None,
            active_engine: None,
            awaiting_host_consent: false,
            permissions: SessionPermissions::default(),
            restart_policy: RestartPolicy::default(),
            consecutive_failures: 0,
            is_production_runtime: false,
            registry: OwnershipRegistry::in_memory(),
            diagnostics: VecDeque::with_capacity(MAX_DIAGNOSTIC_EVENTS),
            stutter_history: StutterHistory::with_capacity(128),
            failover: NetworkFailoverController::default(),
            process_ctrl,
            capability_probe,
            gaming,
            desktop,
            wan_policy: WanHostPolicy::default(),
        };
        mgr.record_event("INFO", "host_manager", "NexaDesk Host Manager initialized");
        mgr
    }

    /// Initializes a persistent Host Manager backed by `%LOCALAPPDATA%\NexaDesk\native-host-state.json`.
    pub fn new_with_store(
        process_ctrl: Box<dyn ProcessController>,
        capability_probe: Box<dyn CapabilityProbe>,
        gaming: GamingSunshineAdapter,
        desktop: DesktopNexaAdapter,
        store: AtomicStateStore,
        is_production_runtime: bool,
    ) -> Self {
        let mut registry = OwnershipRegistry::load_with_store(store, process_ctrl.as_ref());
        let load_warnings = registry.take_load_warnings();
        let mut mgr = Self {
            runtime_state: ManagerRuntimeState::Ready,
            state: HostState::Stopped,
            active_mode: None,
            active_engine: None,
            awaiting_host_consent: false,
            permissions: SessionPermissions::default(),
            restart_policy: RestartPolicy::default(),
            consecutive_failures: 0,
            is_production_runtime,
            registry,
            diagnostics: VecDeque::with_capacity(MAX_DIAGNOSTIC_EVENTS),
            stutter_history: StutterHistory::with_capacity(128),
            failover: NetworkFailoverController::default(),
            process_ctrl,
            capability_probe,
            gaming,
            desktop,
            wan_policy: WanHostPolicy::default(),
        };
        for warn in load_warnings {
            mgr.record_event("WARN", "state_store", &warn);
        }
        mgr.record_event(
            "INFO",
            "host_manager",
            "NexaDesk Native Host Manager runtime initialized with atomic state store",
        );
        mgr
    }

    /// Runs the read-only capability probe without modifying host firewall, drivers, or HDR.
    pub fn get_capabilities(&self) -> WindowsCapabilityReport {
        self.capability_probe.probe(self.state)
    }

    /// Returns honest conditional Desktop availability and limitations without spawning Desktop agent.
    pub fn get_desktop_status(&self) -> DesktopStatusSnapshot {
        let net = self.capability_probe.probe_fast_network(self.state);
        self.desktop.desktop_status(
            self.process_ctrl.as_ref(),
            &self.registry,
            net.active_lan_ip.as_deref(),
        )
    }

    /// Returns a live status snapshot combining runtime engine health, ownership, ports, and network warnings.
    pub fn get_host_status(&mut self) -> HostStatusSnapshot {
        let caps = self.capability_probe.probe_fast_network(self.state);
        let lan_ip = caps.active_lan_ip.as_deref();
        let (gaming_health, gaming_pid, gaming_managed) =
            self.gaming
                .check_health(self.process_ctrl.as_ref(), &self.registry, lan_ip);
        let (desktop_health, desktop_pid, desktop_managed) =
            self.desktop
                .check_health(self.process_ctrl.as_ref(), &self.registry, lan_ip);

        let ps_state = if self.is_production_runtime {
            read_powershell_launcher_state()
        } else {
            None
        };
        let gaming_ownership = gaming_pid.map(|pid| {
            self.gaming
                .classify_ownership(pid, &self.registry, ps_state.as_ref())
        });
        let gaming_details: RuntimeEngineDetails = self.gaming.collect_details(
            gaming_pid,
            gaming_ownership,
            self.process_ctrl.as_ref(),
            lan_ip,
        );

        if gaming_pid.is_some() && matches!(self.state, HostState::Stopped | HostState::Failed) {
            self.state = HostState::Ready;
            self.active_mode = Some(EngineMode::Gaming);
            self.active_engine = Some(EngineId::Sunshine);
        } else if gaming_pid.is_none()
            && self.active_mode == Some(EngineMode::Gaming)
            && self.state == HostState::Ready
        {
            self.state = HostState::Stopped;
            self.active_mode = None;
            self.active_engine = None;
        }

        let connection_status = if caps.active_lan_ip.is_none() {
            "NETWORK_UNAVAILABLE".to_string()
        } else if caps.firewall_public_exposure_warning {
            "CONNECTION_NEEDS_ATTENTION".to_string()
        } else {
            "CONNECTION_READY".to_string()
        };

        let mut warnings = caps.limitations.clone();
        if caps.firewall_public_exposure_warning {
            warnings.push(
                "CONNECTION_NEEDS_ATTENTION: Active LAN network profile is Public; switch Windows network profile to Private manually when ready for LAN Moonlight streaming."
                    .to_string(),
            );
        }
        if let Some(pid) = gaming_pid {
            match gaming_ownership {
                Some(OwnershipKind::PowershellLauncher) => warnings.push(format!(
                    "Sunshine PID {} is active under PowerShell One-Click ownership; Native StopGaming will refuse termination to protect active session.",
                    pid
                )),
                Some(OwnershipKind::ExternalUnmanaged) => warnings.push(format!(
                    "Sunshine PID {} is running outside NexaDesk Native ownership; StopGaming will not terminate unmanaged processes.",
                    pid
                )),
                _ => {}
            }
        }

        HostStatusSnapshot {
            protocol_version: "1.0".to_string(),
            runtime_state: self.runtime_state,
            host_state: self.state,
            active_mode: self.active_mode,
            gaming_health,
            gaming_pid,
            gaming_managed_by_nexadesk: gaming_managed,
            gaming_ownership,
            gaming_details,
            desktop_health,
            desktop_pid,
            desktop_managed_by_nexadesk: desktop_managed,
            desktop_live_launch_supported: self
                .desktop
                .desktop_status(self.process_ctrl.as_ref(), &self.registry, lan_ip)
                .live_launch_supported,
            local_lan_ip: caps.active_lan_ip,
            network_profile: caps.firewall_profile,
            connection_status,
            visible_session_indicator: matches!(
                self.state,
                HostState::Ready | HostState::SessionActive | HostState::AwaitingPermission
            ),
            gaming_baseline: self.gaming.baseline.clone(),
            warnings,
        }
    }

    /// Starts or safely reuses the Gaming engine (`Sunshine`) without creating duplicates.
    pub fn start_gaming(&mut self) -> Result<HostStatusSnapshot, HostError> {
        let caps = self.capability_probe.probe_fast_network(self.state);
        let Some(lan_ip) = caps.active_lan_ip.as_deref() else {
            self.state = HostState::Failed;
            self.record_failure("No active private LAN IPv4 address for Gaming host");
            return Err(HostError::new(
                ErrorCode::NetworkUnavailable,
                "No active local private IPv4 Wi-Fi or Ethernet interface detected",
            ));
        };

        self.state = HostState::Starting;
        match self
            .gaming
            .start(self.process_ctrl.as_ref(), &mut self.registry, Some(lan_ip))
        {
            Ok(StartOutcome::StartedManaged(rec)) => {
                self.consecutive_failures = 0;
                self.active_mode = Some(EngineMode::Gaming);
                self.active_engine = Some(EngineId::Sunshine);
                self.awaiting_host_consent = false;
                self.state = HostState::Ready;
                self.record_event(
                    "INFO",
                    "gaming_adapter",
                    &format!("Started managed Sunshine PID={} on LAN {}", rec.pid, lan_ip),
                );
                Ok(self.get_host_status())
            }
            Ok(StartOutcome::ReusedExisting { pid, .. }) => {
                self.consecutive_failures = 0;
                self.active_mode = Some(EngineMode::Gaming);
                self.active_engine = Some(EngineId::Sunshine);
                self.state = HostState::Ready;
                self.record_event(
                    "INFO",
                    "gaming_adapter",
                    &format!(
                        "HOST_ALREADY_RUNNING: Reused existing Sunshine PID={} without duplication",
                        pid
                    ),
                );
                Ok(self.get_host_status())
            }
            Err(err) => {
                self.state = HostState::Failed;
                self.record_failure(&err.message);
                Err(err)
            }
        }
    }

    /// Starts or reuses Gaming host returning structured `GamingActionOutcome`.
    pub fn start_gaming_action(&mut self) -> Result<GamingActionResult, HostError> {
        let already_pid = self
            .process_ctrl
            .find_running_by_name("sunshine")
            .into_iter()
            .next();
        let snap = self.start_gaming()?;
        let outcome = if already_pid.is_some() {
            GamingActionOutcome::HostAlreadyRunning
        } else if snap.connection_status == "CONNECTION_NEEDS_ATTENTION" {
            GamingActionOutcome::ConnectionNeedsAttention
        } else {
            GamingActionOutcome::HostReady
        };
        let pid_label = snap
            .gaming_pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "none".to_string());
        let message = match outcome {
            GamingActionOutcome::HostAlreadyRunning => format!(
                "HOST_ALREADY_RUNNING: Existing Sunshine PID {} preserved ({})",
                pid_label, snap.connection_status
            ),
            GamingActionOutcome::ConnectionNeedsAttention => format!(
                "CONNECTION_NEEDS_ATTENTION: Managed Sunshine PID {} started on {}, network profile requires attention",
                pid_label,
                snap.local_lan_ip.as_deref().unwrap_or("unknown")
            ),
            _ => format!(
                "HOST_READY: Managed Sunshine PID {} ready on {}",
                pid_label,
                snap.local_lan_ip.as_deref().unwrap_or("unknown")
            ),
        };
        Ok(GamingActionResult {
            outcome,
            message,
            session: self.get_session_status(),
            details: snap.gaming_details,
            warnings: snap.warnings,
        })
    }

    /// Safely stops only a NexaDesk-managed Gaming engine instance.
    pub fn stop_gaming(&mut self) -> Result<HostStatusSnapshot, HostError> {
        self.state = HostState::Stopping;
        match self
            .gaming
            .stop_managed(self.process_ctrl.as_ref(), &mut self.registry)
        {
            Ok(()) => {
                if self.active_mode == Some(EngineMode::Gaming) {
                    self.active_mode = None;
                    self.active_engine = None;
                }
                self.state = HostState::Stopped;
                self.record_event("INFO", "gaming_adapter", "Stopped managed Gaming host");
                Ok(self.get_host_status())
            }
            Err(err) => {
                self.state = HostState::Ready;
                self.record_event("WARN", "gaming_adapter", &err.message);
                Err(err)
            }
        }
    }

    /// Starts the Desktop engine (returns `NotImplemented` when live launch is disabled).
    pub fn start_desktop(&mut self) -> Result<HostStatusSnapshot, HostError> {
        if !self
            .desktop
            .desktop_status(self.process_ctrl.as_ref(), &self.registry, None)
            .live_launch_supported
        {
            return Err(HostError::new(
                ErrorCode::NotImplemented,
                "NOT_IMPLEMENTED: Desktop Mode live launch is disabled in Milestone 2 until HDR tone-mapping and audio routing fixes are verified",
            ));
        }

        let caps = self.capability_probe.probe_fast_network(self.state);
        let Some(lan_ip) = caps.active_lan_ip.as_deref() else {
            self.state = HostState::Failed;
            return Err(HostError::new(
                ErrorCode::NetworkUnavailable,
                "Cannot start Desktop engine without a verified private LAN IPv4 address",
            ));
        };

        self.state = HostState::Starting;
        match self
            .desktop
            .start(self.process_ctrl.as_ref(), &mut self.registry, Some(lan_ip))
        {
            Ok(StartOutcome::StartedManaged(rec)) => {
                self.active_mode = Some(EngineMode::Desktop);
                self.active_engine = Some(EngineId::NexadeskDesktop);
                self.awaiting_host_consent = true;
                self.state = HostState::AwaitingPermission;
                self.record_event(
                    "INFO",
                    "desktop_adapter",
                    &format!(
                        "Started managed Desktop agent PID={} on {}",
                        rec.pid, lan_ip
                    ),
                );
                Ok(self.get_host_status())
            }
            Ok(StartOutcome::ReusedExisting { pid, .. }) => {
                self.active_mode = Some(EngineMode::Desktop);
                self.active_engine = Some(EngineId::NexadeskDesktop);
                self.state = HostState::Ready;
                self.record_event(
                    "INFO",
                    "desktop_adapter",
                    &format!("Reused existing Desktop agent PID={}", pid),
                );
                Ok(self.get_host_status())
            }
            Err(err) => {
                self.state = HostState::Failed;
                self.record_failure(&err.message);
                Err(err)
            }
        }
    }

    /// Safely stops only a NexaDesk-managed Desktop engine instance.
    pub fn stop_desktop(&mut self) -> Result<HostStatusSnapshot, HostError> {
        if !self
            .desktop
            .desktop_status(self.process_ctrl.as_ref(), &self.registry, None)
            .live_launch_supported
        {
            return Err(HostError::new(
                ErrorCode::NotImplemented,
                "NOT_IMPLEMENTED: StopDesktop is disabled while Desktop Mode live launch is unimplemented",
            ));
        }

        self.state = HostState::Stopping;
        match self
            .desktop
            .stop_managed(self.process_ctrl.as_ref(), &mut self.registry)
        {
            Ok(()) => {
                if self.active_mode == Some(EngineMode::Desktop) {
                    self.active_mode = None;
                    self.active_engine = None;
                }
                self.awaiting_host_consent = false;
                self.state = HostState::Stopped;
                self.record_event("INFO", "desktop_adapter", "Stopped managed Desktop host");
                Ok(self.get_host_status())
            }
            Err(err) => {
                self.state = HostState::Ready;
                self.record_event("WARN", "desktop_adapter", &err.message);
                Err(err)
            }
        }
    }

    /// Returns current session visibility, consent, and honest per-engine permission support.
    pub fn get_session_status(&self) -> SessionStatus {
        let caps = self.capability_probe.probe_fast_network(self.state);
        let support: Option<PermissionSupport> = match self.active_mode {
            Some(EngineMode::Gaming) => Some(self.gaming.permission_support()),
            Some(EngineMode::Desktop) => Some(self.desktop.permission_support()),
            None => None,
        };
        SessionStatus {
            host_state: self.state,
            active_mode: self.active_mode,
            active_engine: self.active_engine,
            visible_indicator_active: matches!(
                self.state,
                HostState::Ready | HostState::SessionActive | HostState::AwaitingPermission
            ),
            awaiting_host_consent: self.awaiting_host_consent,
            remote_peer_hint: None,
            permissions: self.permissions.clone(),
            permission_enforcement: support,
            local_lan_ip: caps.active_lan_ip,
            network_profile: caps.firewall_profile,
        }
    }

    /// Updates user-controlled session permissions and rejects false claims when unsupported.
    pub fn set_session_permissions(
        &mut self,
        requested: SessionPermissions,
    ) -> Result<SessionStatus, HostError> {
        if self.active_mode == Some(EngineMode::Gaming) && !requested.view {
            return Err(HostError::new(
                ErrorCode::UnsupportedEngineCapability,
                "Sunshine does not enforce view=false mid-session; use EmergencyDisconnect instead",
            ));
        }
        if self.active_mode == Some(EngineMode::Desktop)
            && (!requested.input || !requested.audio || !requested.view)
        {
            return Err(HostError::new(
                ErrorCode::UnsupportedEngineCapability,
                "Current Desktop engine adapter cannot enforce per-channel permission toggles dynamically",
            ));
        }

        self.permissions = requested;
        self.record_event("INFO", "permissions", "Updated session permission policy");
        Ok(self.get_session_status())
    }

    /// Immediately terminates any NexaDesk-managed active engine session cleanly without killing unmanaged apps.
    pub fn emergency_disconnect(&mut self) -> Result<HostStatusSnapshot, HostError> {
        self.state = HostState::Stopping;
        let g_res = self
            .gaming
            .stop_managed(self.process_ctrl.as_ref(), &mut self.registry);
        let d_res = if self
            .desktop
            .desktop_status(self.process_ctrl.as_ref(), &self.registry, None)
            .live_launch_supported
        {
            self.desktop
                .stop_managed(self.process_ctrl.as_ref(), &mut self.registry)
        } else {
            Ok(())
        };

        self.awaiting_host_consent = false;

        if let Err(err) = g_res.and(d_res) {
            if err.code == ErrorCode::UnmanagedProcessProtected {
                self.state = HostState::Ready;
            } else {
                self.state = HostState::Failed;
            }
            self.record_event("WARN", "emergency_disconnect", &err.message);
            return Err(err);
        }

        self.active_mode = None;
        self.active_engine = None;
        self.state = HostState::Stopped;
        self.record_event(
            "WARN",
            "emergency_disconnect",
            "Emergency disconnect cleared all NexaDesk-managed host sessions",
        );
        Ok(self.get_host_status())
    }

    /// Bounded crash backoff helper ensuring crash-restart loops cannot spin forever.
    pub fn can_attempt_bounded_restart(&self) -> bool {
        self.consecutive_failures < self.restart_policy.max_consecutive_failures
    }

    /// Returns bounded diagnostic events (already redacted).
    pub fn diagnostics(&self) -> Vec<DiagnosticEvent> {
        self.diagnostics.iter().cloned().collect()
    }

    /// Exposes whether Gaming process is managed in ownership registry (useful for tests/status).
    pub fn gaming_health_raw(&self, lan_ip: Option<&str>) -> (EngineHealth, Option<u32>, bool) {
        self.gaming
            .check_health(self.process_ctrl.as_ref(), &self.registry, lan_ip)
    }

    /// Collects host gaming telemetry, classifies any detected bottlenecks, and returns adaptive profile advice.
    pub fn get_gaming_telemetry(&mut self) -> GamingTelemetryReport {
        let (sample, is_24ghz) = if self.is_production_runtime {
            let caps = self.capability_probe.probe(self.state);
            let is_24 = caps.wifi_band.as_deref().is_some_and(|b| b.contains("2.4"));
            (collect_live_telemetry(self.process_ctrl.as_ref()), is_24)
        } else {
            let caps = self.capability_probe.probe(self.state);
            let is_24 = caps.wifi_band.as_deref().is_some_and(|b| b.contains("2.4"));
            let pids = self.process_ctrl.find_running_by_name("sunshine");
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let sample = HostTelemetrySample {
                timestamp_epoch_ms: now_ms,
                cpu_total_pct: Some(18.0),
                ram_used_mb: caps
                    .total_memory_mb
                    .saturating_sub(caps.available_memory_mb),
                ram_total_mb: caps.total_memory_mb,
                gpu_name: caps.gpu_name.clone(),
                gpu_temp_c: Some(45.0),
                gpu_util_pct: Some(25),
                vram_util_pct: Some(20),
                nvenc_encoder_util_pct: Some(10),
                vram_used_mb: Some(1024),
                vram_total_mb: caps.gpu_vram_mb,
                vram_pressure_pct: Some(25.0),
                gpu_clock_mhz: Some(1500),
                gpu_power_w: Some(30.0),
                game_rendered_fps: None,
                stream_target_fps: Some(60),
                stream_codec: Some("hevc_nvenc".to_string()),
                stream_bitrate_kbps: Some(10_000),
                stream_active_udp: false,
                sunshine_pid: pids.first().copied(),
                sunshine_running: !pids.is_empty(),
                vb_cable_available: caps.vb_cable_status == CapabilityStatus::Available,
                audio_fx_recommended: true,
                controller_backend: caps.controller_backend_name.clone(),
                controller_connected: None,
                client_telemetry_status: CLIENT_TELEMETRY_UNAVAILABLE.to_string(),
                notes: vec!["Synthetic test probe".to_string()],
            };
            (sample, is_24)
        };

        let sunshine_diag = if self.is_production_runtime {
            read_live_sunshine_log_diagnostics()
        } else {
            None
        };
        let detected = classify_session_stutter_events(&sample, None, None, sunshine_diag.as_ref());
        self.stutter_history.push_all(detected.clone());
        let rec = recommend_gaming_profile_with_diagnostics(
            GamingQualityPreset::Balanced,
            &sample,
            None,
            is_24ghz,
            false,
            sunshine_diag.as_ref(),
        );
        GamingTelemetryReport {
            sample,
            detected_stutters: detected,
            recent_stutter_history: self.stutter_history.events(),
            recommended_profile: rec,
            sunshine_diagnostics: sunshine_diag,
        }
    }

    /// Evaluates LAN, Ethernet, and Trusted VPN paths with anti-flapping hysteresis.
    pub fn evaluate_network_paths(&mut self) -> FailoverDecision {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let caps_full = self.capability_probe.probe(self.state);
        let is_24 = caps_full
            .wifi_band
            .as_deref()
            .is_some_and(|b| b.contains("2.4"));
        let candidates = if self.is_production_runtime {
            discover_windows_network_paths(is_24)
        } else {
            caps_full
                .active_lan_ip
                .map(|ip| {
                    vec![NetworkPathCandidate {
                        id: format!("Wi-Fi:{ip}"),
                        adapter_name: "Wi-Fi".to_string(),
                        kind: PathKind::DirectLanWifi,
                        ip_address: ip,
                        network_profile: caps_full
                            .firewall_profile
                            .unwrap_or_else(|| "Unknown".to_string()),
                        vpn_provider: None,
                        nominal_link_mbps: Some(72.2),
                        is_wifi_24ghz: is_24,
                        sunshine_reachable: !self
                            .process_ctrl
                            .find_running_by_name("sunshine")
                            .is_empty(),
                    }]
                })
                .unwrap_or_default()
        };

        if candidates.is_empty() {
            self.failover.state = ConnectionState::ConnectionFailed;
        }
        self.failover.evaluate(&candidates, &[], now_secs)
    }

    /// Generates hardware-aware Gaming profile recommendation without mutating Sunshine config.
    pub fn recommend_profile(
        &mut self,
        preset: GamingQualityPreset,
    ) -> AdaptiveProfileRecommendation {
        let report = self.get_gaming_telemetry();
        let caps_full = self.capability_probe.probe(self.state);
        let is_24ghz = caps_full
            .wifi_band
            .as_deref()
            .is_some_and(|b| b.contains("2.4"));
        recommend_gaming_profile_with_diagnostics(
            preset,
            &report.sample,
            None,
            is_24ghz,
            false,
            report.sunshine_diagnostics.as_ref(),
        )
    }

    /// Records a timestamped user-triggered stutter/incident marker without disturbing gameplay.
    pub fn mark_incident(&mut self, note: Option<String>) -> Result<IncidentMarker, HostError> {
        let marker = record_incident_marker(note.as_deref(), None)?;
        self.record_event(
            "WARN",
            "incident_marker",
            &format!(
                "Incident marker pinned at {}: {}",
                marker.timestamp_epoch_ms, marker.note
            ),
        );
        Ok(marker)
    }

    /// Returns a read-only audit of all registered virtual gamepad backends without modifying drivers.
    pub fn get_virtual_gamepad_status(&self) -> VirtualGamepadMatrix {
        VirtualGamepadRegistry::production_read_only().snapshot()
    }

    /// Returns a read-only Desktop audio readiness audit using detected Windows endpoints.
    pub fn get_desktop_audio_audit(&self) -> DesktopAudioAuditReport {
        let caps = self.capability_probe.probe(self.state);
        audit_desktop_audio_pipeline(&caps.audio_capture_endpoints)
    }

    /// Runs strictly read-only Phase 8 WAN diagnostics (never mutates firewall, routes, or Sunshine).
    pub fn get_wan_diagnostics(&self) -> WanDiagnosticReport {
        probe_host_wan_diagnostics(&self.wan_policy, &[], 0)
    }

    /// Returns current disabled-by-default WAN remote access policy.
    pub fn get_wan_policy(&self) -> WanHostPolicy {
        self.wan_policy.clone()
    }

    /// Explicitly toggles owner-controlled WAN remote access (clears active WAN session on disable).
    pub fn set_wan_remote_access(&mut self, enabled: bool) -> WanHostPolicy {
        self.wan_policy.remote_access_enabled = enabled;
        if !enabled {
            self.wan_policy.active_wan_session_id = None;
            self.wan_policy.active_remote_device_id = None;
            self.record_event("INFO", "wan", "WAN remote access disabled safely");
        } else {
            self.record_event(
                "WARN",
                "wan",
                "WAN remote access enabled by owner opt-in (overlay + auth required)",
            );
        }
        self.wan_policy.clone()
    }

    /// Safely disconnects an active WAN session without altering local USB/Wi-Fi streaming.
    pub fn disconnect_wan_session(&mut self) -> WanHostPolicy {
        self.wan_policy.active_wan_session_id = None;
        self.wan_policy.active_remote_device_id = None;
        self.record_event("INFO", "wan", "WAN remote session disconnected safely");
        self.wan_policy.clone()
    }

    fn record_failure(&mut self, msg: &str) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        self.record_event("ERROR", "host_manager", msg);
    }

    fn record_event(&mut self, severity: &str, source: &str, message: &str) {
        if self.diagnostics.len() >= MAX_DIAGNOSTIC_EVENTS {
            self.diagnostics.pop_front();
        }
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        self.diagnostics.push_back(DiagnosticEvent {
            timestamp_epoch_ms: now_ms,
            severity: severity.to_string(),
            source: source.to_string(),
            message: redact_sensitive_text(message),
        });
    }
}
