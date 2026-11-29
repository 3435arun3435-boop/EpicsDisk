//! Common Rust Host Manager supervising Gaming and Desktop engine adapters.

use crate::adapters::{
    DesktopNexaAdapter, EngineAdapter, GamingSunshineAdapter, StartOutcome,
};
use crate::capabilities::CapabilityProbe;
use crate::error::{ErrorCode, HostError};
use crate::model::{
    DiagnosticEvent, EngineHealth, EngineId, EngineMode, HostState, HostStatusSnapshot,
    PermissionSupport, RestartPolicy, SessionPermissions, SessionStatus,
    WindowsCapabilityReport,
};
use crate::process::{redact_sensitive_text, OwnershipRegistry, ProcessController};
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_DIAGNOSTIC_EVENTS: usize = 128;

/// Coordinates engine lifecycle, session visibility, permissions, diagnostics, and emergency stop.
pub struct HostManager {
    pub state: HostState,
    pub active_mode: Option<EngineMode>,
    pub active_engine: Option<EngineId>,
    pub awaiting_host_consent: bool,
    pub permissions: SessionPermissions,
    pub restart_policy: RestartPolicy,
    consecutive_failures: u32,
    registry: OwnershipRegistry,
    diagnostics: VecDeque<DiagnosticEvent>,
    process_ctrl: Box<dyn ProcessController>,
    capability_probe: Box<dyn CapabilityProbe>,
    pub gaming: GamingSunshineAdapter,
    pub desktop: DesktopNexaAdapter,
}

impl HostManager {
    /// Initializes a new Host Manager with injected process controller and capability probe.
    pub fn new(
        process_ctrl: Box<dyn ProcessController>,
        capability_probe: Box<dyn CapabilityProbe>,
        gaming: GamingSunshineAdapter,
        desktop: DesktopNexaAdapter,
    ) -> Self {
        let mut mgr = Self {
            state: HostState::Stopped,
            active_mode: None,
            active_engine: None,
            awaiting_host_consent: false,
            permissions: SessionPermissions::default(),
            restart_policy: RestartPolicy::default(),
            consecutive_failures: 0,
            registry: OwnershipRegistry::default(),
            diagnostics: VecDeque::with_capacity(MAX_DIAGNOSTIC_EVENTS),
            process_ctrl,
            capability_probe,
            gaming,
            desktop,
        };
        mgr.record_event("INFO", "host_manager", "NexaDesk Host Manager initialized");
        mgr
    }

    /// Runs the read-only capability probe without modifying host firewall, drivers, or HDR.
    pub fn get_capabilities(&self) -> WindowsCapabilityReport {
        self.capability_probe.probe(self.state)
    }

    /// Returns a live status snapshot combining runtime engine health and network warnings.
    pub fn get_host_status(&mut self) -> HostStatusSnapshot {
        let caps = self.capability_probe.probe(self.state);
        let lan_ip = caps.active_lan_ip.as_deref();
        let (gaming_health, gaming_pid, gaming_managed) =
            self.gaming
                .check_health(self.process_ctrl.as_ref(), &self.registry, lan_ip);
        let (desktop_health, desktop_pid, desktop_managed) =
            self.desktop
                .check_health(self.process_ctrl.as_ref(), &self.registry, lan_ip);

        if self.state == HostState::Stopped && gaming_pid.is_some() {
            self.state = HostState::Ready;
            self.active_mode = Some(EngineMode::Gaming);
            self.active_engine = Some(EngineId::Sunshine);
        }

        let mut warnings = caps.limitations.clone();
        if gaming_pid.is_some() && !gaming_managed {
            warnings.push(
                "Sunshine is running outside NexaDesk ownership; StopGaming will not terminate unmanaged processes."
                    .to_string(),
            );
        }

        HostStatusSnapshot {
            protocol_version: "1.0".to_string(),
            host_state: self.state,
            active_mode: self.active_mode,
            gaming_health,
            gaming_pid,
            gaming_managed_by_nexadesk: gaming_managed,
            desktop_health,
            desktop_pid,
            desktop_managed_by_nexadesk: desktop_managed,
            local_lan_ip: caps.active_lan_ip,
            network_profile: caps.firewall_profile,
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
        let caps = self.capability_probe.probe(self.state);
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
            Ok(StartOutcome::ReusedExisting { pid }) => {
                self.consecutive_failures = 0;
                self.active_mode = Some(EngineMode::Gaming);
                self.active_engine = Some(EngineId::Sunshine);
                self.state = HostState::Ready;
                self.record_event(
                    "INFO",
                    "gaming_adapter",
                    &format!("Reused existing Sunshine PID={} without duplication", pid),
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

    /// Starts the Conditional Desktop engine bound strictly to the verified private LAN IP.
    pub fn start_desktop(&mut self) -> Result<HostStatusSnapshot, HostError> {
        let caps = self.capability_probe.probe(self.state);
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
                    &format!("Started managed Desktop agent PID={} on {}", rec.pid, lan_ip),
                );
                Ok(self.get_host_status())
            }
            Ok(StartOutcome::ReusedExisting { pid }) => {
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
        let caps = self.capability_probe.probe(self.state);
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
        // Stage 3.6 rule: never pretend view-only/input toggles are secured if engine cannot enforce.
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

    /// Immediately terminates any NexaDesk-managed active engine session cleanly.
    pub fn emergency_disconnect(&mut self) -> Result<HostStatusSnapshot, HostError> {
        self.state = HostState::Stopping;
        let g_res = self
            .gaming
            .stop_managed(self.process_ctrl.as_ref(), &mut self.registry);
        let d_res = self
            .desktop
            .stop_managed(self.process_ctrl.as_ref(), &mut self.registry);

        self.awaiting_host_consent = false;
        self.active_mode = None;
        self.active_engine = None;

        if let Err(err) = g_res.and(d_res) {
            self.state = HostState::Failed;
            self.record_event("WARN", "emergency_disconnect", &err.message);
            return Err(err);
        }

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
