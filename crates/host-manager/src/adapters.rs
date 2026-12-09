//! Gaming (Sunshine) and Desktop (Conditional NexaDesk Agent) engine adapters.

use crate::contracts::{
    ComponentDistributionBoundary, EncoderBackendKind, EngineCapabilities, EngineError,
    EngineLifecycle, InputCapability, ProtocolCompatibilityRange, TransportCapability, VideoCodec,
};
use crate::error::{ErrorCode, HostError};
use crate::model::{
    DesktopStatusSnapshot, EngineHealth, EngineId, EngineMode, GamingProfileConfig, OwnershipKind,
    PermissionEnforcement, PermissionSupport, RuntimeEngineDetails,
};
use crate::process::{
    redact_home_path, ManagedProcessRecord, OwnershipRegistry, PowershellLauncherState,
    ProcessController,
};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;
use std::time::Duration;

const SUNSHINE_TCP_PORTS: &[u16] = &[47984, 47989, 47990, 48010];
#[cfg(windows)]
const SUNSHINE_UDP_PORTS: &[u16] = &[47998, 47999, 48000];

/// Outcome of starting an engine via an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOutcome {
    StartedManaged(ManagedProcessRecord),
    ReusedExisting { pid: u32, ownership: OwnershipKind },
}

/// Typed engine boundary separating NexaDesk Host Manager from streaming protocols.
pub trait EngineAdapter: Send + Sync {
    fn mode(&self) -> EngineMode;
    fn engine_id(&self) -> EngineId;
    fn detect_executable(&self) -> Option<PathBuf>;
    fn check_health(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> (EngineHealth, Option<u32>, bool);
    fn start(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> Result<StartOutcome, HostError>;
    fn stop_managed(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
    ) -> Result<(), HostError>;
    fn permission_support(&self) -> PermissionSupport;

    /// Returns static + runtime-supported capabilities for this engine boundary.
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            engine_id: self.engine_id(),
            supported_modes: vec![self.mode()],
            distribution_boundary: self.licensing_boundary(),
            video_codecs: vec![VideoCodec::H264, VideoCodec::Hevc],
            encoder_backends: vec![EncoderBackendKind::SoftwareX264],
            supports_hdr10: false,
            supports_hdr_to_sdr_tonemap: false,
            supports_desktop_capture: self.mode() == EngineMode::Desktop,
            supports_audio_capture: true,
            audio_sample_rate_hz: 48_000,
            max_width: 1920,
            max_height: 1080,
            max_fps: 60,
            max_bitrate_kbps: 20_000,
            transports: vec![TransportCapability::LocalLan],
            inputs: vec![InputCapability::Keyboard, InputCapability::MouseRelative],
            protocol_range: self.protocol_range(),
        }
    }

    /// Returns supported NexaDesk engine contract protocol compatibility range.
    fn protocol_range(&self) -> ProtocolCompatibilityRange {
        ProtocolCompatibilityRange::phase9_default()
    }

    /// Returns the component distribution/licensing isolation boundary.
    fn licensing_boundary(&self) -> ComponentDistributionBoundary {
        ComponentDistributionBoundary::SeparateProcessGpl
    }

    /// Derives honest [`EngineLifecycle`] from health probe + binary availability.
    fn lifecycle(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> EngineLifecycle {
        let (health, pid, _) = self.check_health(process_ctrl, registry, lan_ip);
        EngineLifecycle::from_health_probe(health, pid, self.detect_executable().is_some())
    }
}

/// Stage 3.4 Gaming Engine Adapter wrapping the verified portable Sunshine installation.
#[derive(Debug, Clone)]
pub struct GamingSunshineAdapter {
    pub baseline: GamingProfileConfig,
    override_exe: Option<PathBuf>,
    probe_live_ports: bool,
}

impl Default for GamingSunshineAdapter {
    fn default() -> Self {
        Self {
            baseline: GamingProfileConfig::default(),
            override_exe: None,
            probe_live_ports: true,
        }
    }
}

impl GamingSunshineAdapter {
    /// Creates a Gaming adapter with an optional explicit Sunshine path for unit tests.
    pub fn with_executable(exe: Option<PathBuf>) -> Self {
        Self {
            baseline: GamingProfileConfig::default(),
            override_exe: exe,
            probe_live_ports: false,
        }
    }

    /// Registry key used to isolate managed Sunshine ownership.
    pub const OWNERSHIP_KEY: &'static str = "gaming.sunshine";

    /// Classifies how a live Sunshine PID is owned without touching external launchers.
    pub fn classify_ownership(
        &self,
        pid: u32,
        registry: &OwnershipRegistry,
        ps_state: Option<&PowershellLauncherState>,
    ) -> OwnershipKind {
        if registry.is_managed_pid(Self::OWNERSHIP_KEY, pid) {
            return OwnershipKind::ManagedByNative;
        }
        if let Some(ps) = ps_state {
            if ps.managed_pid == Some(pid) {
                return OwnershipKind::PowershellLauncher;
            }
        }
        OwnershipKind::ExternalUnmanaged
    }

    /// Collects sanitized Sunshine paths, ports, and ownership telemetry.
    pub fn collect_details(
        &self,
        pid: Option<u32>,
        ownership: Option<OwnershipKind>,
        process_ctrl: &dyn ProcessController,
        lan_ip: Option<&str>,
    ) -> RuntimeEngineDetails {
        let detected_exe = self.detect_executable();
        let live_exe = pid
            .and_then(|p| process_ctrl.query_process_identity(p))
            .and_then(|id| id.executable_path)
            .map(PathBuf::from);
        let exe_for_info = live_exe.as_ref().or(detected_exe.as_ref());

        let config_path = exe_for_info
            .and_then(|p| find_sunshine_conf(p))
            .map(|c| redact_home_path(&c));
        let binding_mode = exe_for_info
            .and_then(|p| find_sunshine_conf(p))
            .and_then(|c| read_sunshine_binding_mode(&c));
        let version = exe_for_info.and_then(|p| extract_sunshine_version(p));

        let (tcp_ports, udp_ports) = if self.probe_live_ports {
            if let Some(running_pid) = pid {
                let tcp = probe_active_tcp_ports(lan_ip);
                let udp = detect_udp_ports_for_pid(running_pid);
                (tcp, udp)
            } else {
                (Vec::new(), Vec::new())
            }
        } else {
            (Vec::new(), Vec::new())
        };

        RuntimeEngineDetails {
            executable_path: exe_for_info.map(|p| redact_home_path(p)),
            config_path,
            version,
            binding_mode,
            tcp_ports,
            udp_ports,
            ownership,
        }
    }
}

impl EngineAdapter for GamingSunshineAdapter {
    fn mode(&self) -> EngineMode {
        EngineMode::Gaming
    }

    fn engine_id(&self) -> EngineId {
        EngineId::Sunshine
    }

    fn detect_executable(&self) -> Option<PathBuf> {
        self.override_exe.clone().or_else(detect_sunshine_path)
    }

    fn check_health(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> (EngineHealth, Option<u32>, bool) {
        let running = process_ctrl.find_running_by_name("sunshine");
        let Some(&pid) = running.first() else {
            return (EngineHealth::NotRunning, None, false);
        };
        let is_managed = registry.is_managed_pid(Self::OWNERSHIP_KEY, pid);
        let port_ok = if self.probe_live_ports {
            let ip = lan_ip.unwrap_or("127.0.0.1");
            [47989, 47984, 48010]
                .iter()
                .any(|&p| probe_tcp_port(ip, p) || probe_tcp_port("127.0.0.1", p))
        } else {
            lan_ip
                .map(|ip| probe_tcp_port(ip, 47989))
                .unwrap_or_else(|| probe_tcp_port("127.0.0.1", 47989))
        };
        let health = if port_ok {
            EngineHealth::Healthy
        } else {
            EngineHealth::Unhealthy
        };
        (health, Some(pid), is_managed)
    }

    fn start(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
        _lan_ip: Option<&str>,
    ) -> Result<StartOutcome, HostError> {
        // Never spawn duplicate Sunshine instances if one already runs.
        let running = process_ctrl.find_running_by_name("sunshine");
        if let Some(&pid) = running.first() {
            let ownership = if registry.is_managed_pid(Self::OWNERSHIP_KEY, pid) {
                OwnershipKind::ManagedByNative
            } else {
                OwnershipKind::ExternalUnmanaged
            };
            return Ok(StartOutcome::ReusedExisting { pid, ownership });
        }

        let exe = self.detect_executable().ok_or_else(|| {
            HostError::new(
                ErrorCode::EngineNotFound,
                "Sunshine executable was not found on this Windows host",
            )
        })?;
        let work_dir = exe.parent().unwrap_or_else(|| Path::new("."));

        // Read-only config integrity check: never rewrite existing sunshine.conf.
        if let Some(conf) = find_sunshine_conf(&exe) {
            let _ = read_sunshine_virtual_sink(&conf);
        }

        // Fixed allowlisted launch: zero interpolated CLI arguments.
        let mut rec = process_ctrl.spawn_detached(&exe, work_dir, &[])?;
        rec.engine_id = EngineId::Sunshine;
        rec.mode = EngineMode::Gaming;
        rec.ownership = OwnershipKind::ManagedByNative;
        registry.register(Self::OWNERSHIP_KEY, rec.clone());
        Ok(StartOutcome::StartedManaged(rec))
    }

    fn stop_managed(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
    ) -> Result<(), HostError> {
        let running = process_ctrl.find_running_by_name("sunshine");
        if running.is_empty() {
            registry.remove(Self::OWNERSHIP_KEY);
            return Ok(());
        }

        let Some(rec) = registry.get(Self::OWNERSHIP_KEY).cloned() else {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                "UNMANAGED_PROCESS_REFUSED: Sunshine is running outside Native Host Manager ownership; refusing to terminate",
            ));
        };

        if rec.ownership != OwnershipKind::ManagedByNative {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                "UNMANAGED_PROCESS_REFUSED: Sunshine process is not owned by Native Host Manager",
            ));
        }

        if !running.contains(&rec.pid) {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                "UNMANAGED_PROCESS_REFUSED: Running Sunshine PID does not match Native Host Manager managed record",
            ));
        }

        process_ctrl.terminate_owned(&rec)?;
        registry.remove(Self::OWNERSHIP_KEY);
        Ok(())
    }

    fn permission_support(&self) -> PermissionSupport {
        PermissionSupport {
            view_toggle: PermissionEnforcement::Unsupported,
            input_toggle: PermissionEnforcement::Partial,
            audio_toggle: PermissionEnforcement::Partial,
            host_consent_prompt: PermissionEnforcement::Partial,
            notes: vec![
                "Sunshine enforces PIN pairing on first client connect.".to_string(),
                "Sunshine does not expose an external mid-session view-only toggle.".to_string(),
            ],
        }
    }

    fn licensing_boundary(&self) -> ComponentDistributionBoundary {
        ComponentDistributionBoundary::SeparateProcessGpl
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            engine_id: EngineId::Sunshine,
            supported_modes: vec![EngineMode::Gaming, EngineMode::Desktop],
            distribution_boundary: ComponentDistributionBoundary::SeparateProcessGpl,
            video_codecs: vec![VideoCodec::H264, VideoCodec::Hevc, VideoCodec::Av1],
            encoder_backends: vec![
                EncoderBackendKind::Nvenc,
                EncoderBackendKind::QuickSync,
                EncoderBackendKind::Amf,
                EncoderBackendKind::SoftwareX264,
            ],
            supports_hdr10: true,
            supports_hdr_to_sdr_tonemap: true,
            supports_desktop_capture: true,
            supports_audio_capture: true,
            audio_sample_rate_hz: 48_000,
            max_width: 3840,
            max_height: 2160,
            max_fps: 120,
            max_bitrate_kbps: 100_000,
            transports: vec![
                TransportCapability::UsbWired,
                TransportCapability::LocalLan,
                TransportCapability::OverlayWan,
            ],
            inputs: vec![
                InputCapability::Keyboard,
                InputCapability::MouseRelative,
                InputCapability::MouseAbsolute,
                InputCapability::GamepadXInput,
                InputCapability::GamepadHid,
                InputCapability::HapticsRumble,
            ],
            protocol_range: self.protocol_range(),
        }
    }
}

/// Stage 3.5 Desktop Engine Adapter wrapping conditional `nexa-agent.exe` without `0.0.0.0` binding.
#[derive(Debug, Clone, Default)]
pub struct DesktopNexaAdapter {
    override_exe: Option<PathBuf>,
    live_launch_enabled: bool,
}

impl DesktopNexaAdapter {
    /// Creates a Desktop adapter with live launch explicitly disabled (Milestone 2 safe default).
    pub fn with_executable(exe: Option<PathBuf>) -> Self {
        Self {
            override_exe: exe,
            live_launch_enabled: false,
        }
    }

    /// Creates a Desktop adapter allowing isolated IP-binding unit tests without live execution.
    pub fn with_experimental_launch(exe: Option<PathBuf>) -> Self {
        Self {
            override_exe: exe,
            live_launch_enabled: true,
        }
    }

    pub const OWNERSHIP_KEY: &'static str = "desktop.nexadesk";

    /// Returns honest conditional availability and known limitations for `GetDesktopStatus`.
    pub fn desktop_status(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> DesktopStatusSnapshot {
        let (health, pid, _managed) = self.check_health(process_ctrl, registry, lan_ip);
        let available = self.detect_executable().is_some();
        let status_code = if pid.is_some() {
            "ACTIVE_EXTERNAL"
        } else if available {
            "CONDITIONAL_NOT_IMPLEMENTED"
        } else {
            "UNAVAILABLE"
        };

        DesktopStatusSnapshot {
            engine_id: EngineId::NexadeskDesktop,
            health,
            available,
            live_launch_supported: self.live_launch_enabled,
            pid,
            status_code: status_code.to_string(),
            message: if self.live_launch_enabled {
                "Experimental Desktop agent launch enabled.".to_string()
            } else {
                "NOT_IMPLEMENTED: Desktop Mode live launch is disabled in Host Manager while HDR R16G16B16A16_FLOAT tone-mapping and browser desktop audio remain unresolved.".to_string()
            },
            limits: vec![
                "Browser viewer lacks HDR R16G16B16A16_FLOAT tone-mapping.".to_string(),
                "Browser viewer renders <video muted> without desktop audio stream.".to_string(),
                "Pointer/mouse ergonomics over browser viewer remain limited on Android."
                    .to_string(),
            ],
        }
    }
}

impl EngineAdapter for DesktopNexaAdapter {
    fn mode(&self) -> EngineMode {
        EngineMode::Desktop
    }

    fn engine_id(&self) -> EngineId {
        EngineId::NexadeskDesktop
    }

    fn detect_executable(&self) -> Option<PathBuf> {
        self.override_exe.clone().or_else(detect_desktop_agent_path)
    }

    fn check_health(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> (EngineHealth, Option<u32>, bool) {
        let running = process_ctrl.find_running_by_name("nexa-agent");
        let Some(&pid) = running.first() else {
            return (EngineHealth::NotRunning, None, false);
        };
        let is_managed = registry.is_managed_pid(Self::OWNERSHIP_KEY, pid);
        let reachable = lan_ip.is_some_and(|ip| probe_tcp_port(ip, 19443));
        (
            if reachable {
                EngineHealth::Healthy
            } else {
                EngineHealth::Unhealthy
            },
            Some(pid),
            is_managed,
        )
    }

    fn start(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
        lan_ip: Option<&str>,
    ) -> Result<StartOutcome, HostError> {
        if !self.live_launch_enabled {
            return Err(HostError::new(
                ErrorCode::NotImplemented,
                "NOT_IMPLEMENTED: StartDesktop is disabled until Desktop Mode HDR tone-mapping and audio fixes are verified",
            ));
        }

        let running = process_ctrl.find_running_by_name("nexa-agent");
        if let Some(&pid) = running.first() {
            return Ok(StartOutcome::ReusedExisting {
                pid,
                ownership: OwnershipKind::ExternalUnmanaged,
            });
        }

        let ip = lan_ip.ok_or_else(|| {
            HostError::new(
                ErrorCode::NetworkUnavailable,
                "Refusing to start Desktop agent without an explicit private LAN IPv4 address (0.0.0.0 disallowed)",
            )
        })?;
        if ip == "0.0.0.0" {
            return Err(HostError::new(
                ErrorCode::InvalidConfiguration,
                "Refusing wildcard 0.0.0.0 bind for Desktop engine",
            ));
        }

        let exe = self.detect_executable().ok_or_else(|| {
            HostError::new(
                ErrorCode::EngineNotFound,
                "nexa-agent.exe was not found on this Windows host",
            )
        })?;
        let work_dir = exe.parent().unwrap_or_else(|| Path::new("."));
        let args = vec![
            "--listen".to_string(),
            format!("{ip}:19400"),
            "--web".to_string(),
            format!("{ip}:19443"),
            "--consent".to_string(),
            "terminal".to_string(),
        ];

        let mut rec = process_ctrl.spawn_detached(&exe, work_dir, &args)?;
        rec.engine_id = EngineId::NexadeskDesktop;
        rec.mode = EngineMode::Desktop;
        rec.ownership = OwnershipKind::ManagedByNative;
        registry.register(Self::OWNERSHIP_KEY, rec.clone());
        Ok(StartOutcome::StartedManaged(rec))
    }

    fn stop_managed(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
    ) -> Result<(), HostError> {
        if !self.live_launch_enabled {
            return Err(HostError::new(
                ErrorCode::NotImplemented,
                "NOT_IMPLEMENTED: StopDesktop is disabled while Desktop Mode live control is unimplemented",
            ));
        }

        let running = process_ctrl.find_running_by_name("nexa-agent");
        if running.is_empty() {
            registry.remove(Self::OWNERSHIP_KEY);
            return Ok(());
        }
        let Some(rec) = registry.get(Self::OWNERSHIP_KEY).cloned() else {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                "nexa-agent is running without NexaDesk Host Manager ownership; refusing to terminate",
            ));
        };
        process_ctrl.terminate_owned(&rec)?;
        registry.remove(Self::OWNERSHIP_KEY);
        Ok(())
    }

    fn permission_support(&self) -> PermissionSupport {
        PermissionSupport {
            view_toggle: PermissionEnforcement::Unsupported,
            input_toggle: PermissionEnforcement::Unsupported,
            audio_toggle: PermissionEnforcement::Unsupported,
            host_consent_prompt: PermissionEnforcement::Enforced,
            notes: vec![
                "Conditional status: browser viewer lacks HDR R16G16B16A16_FLOAT tone-mapping and desktop audio (<video muted>).".to_string(),
                "Host consent (--consent terminal) enforced before stream negotiation.".to_string(),
            ],
        }
    }

    fn licensing_boundary(&self) -> ComponentDistributionBoundary {
        ComponentDistributionBoundary::BlockedPendingGplReview
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            engine_id: EngineId::NexadeskDesktop,
            supported_modes: vec![EngineMode::Desktop],
            distribution_boundary: ComponentDistributionBoundary::BlockedPendingGplReview,
            video_codecs: vec![VideoCodec::H264],
            encoder_backends: vec![EncoderBackendKind::Nvenc, EncoderBackendKind::SoftwareX264],
            supports_hdr10: false,
            supports_hdr_to_sdr_tonemap: false,
            supports_desktop_capture: self.live_launch_enabled,
            supports_audio_capture: false,
            audio_sample_rate_hz: 48_000,
            max_width: 1920,
            max_height: 1080,
            max_fps: 60,
            max_bitrate_kbps: 25_000,
            transports: vec![TransportCapability::LocalLan],
            inputs: vec![
                InputCapability::Keyboard,
                InputCapability::MouseRelative,
                InputCapability::MouseAbsolute,
                InputCapability::MultiTouch,
            ],
            protocol_range: self.protocol_range(),
        }
    }
}

/// Phase 9 bundled/native streaming engine contract boundary (`ADR-0005` & `ADR-0007`).
/// Execution remains gated until Phase 10/11 runtime supervision and license approval close.
#[derive(Debug, Clone, Default)]
pub struct NativeStreamingEngineBoundary {
    pub gpl_redistribution_approved: bool,
    pub pinned_binary_sha256: Option<String>,
    pub bundle_executable: Option<PathBuf>,
}

impl NativeStreamingEngineBoundary {
    /// Creates a license-gated native engine boundary matching Phase 9 policy.
    pub fn gated_default() -> Self {
        Self::default()
    }
}

impl EngineAdapter for NativeStreamingEngineBoundary {
    fn mode(&self) -> EngineMode {
        EngineMode::Gaming
    }

    fn engine_id(&self) -> EngineId {
        EngineId::NexadeskNative
    }

    fn detect_executable(&self) -> Option<PathBuf> {
        self.bundle_executable
            .as_ref()
            .filter(|p| p.is_file())
            .cloned()
    }

    fn check_health(
        &self,
        _process_ctrl: &dyn ProcessController,
        _registry: &OwnershipRegistry,
        _lan_ip: Option<&str>,
    ) -> (EngineHealth, Option<u32>, bool) {
        (EngineHealth::NotRunning, None, false)
    }

    fn start(
        &self,
        _process_ctrl: &dyn ProcessController,
        _registry: &mut OwnershipRegistry,
        _lan_ip: Option<&str>,
    ) -> Result<StartOutcome, HostError> {
        if !self.gpl_redistribution_approved {
            let err = EngineError::LicenseBoundaryBlocked {
                component: "nexadesk-bundled-gaming-engine".to_string(),
                license: "GPL-3.0-only".to_string(),
                reason: "Phase 9 boundary blocks bundled GPL component execution until ADR-0007 review & owner approval complete".to_string(),
            };
            return Err(err.into());
        }
        Err(EngineError::ExecutableMissing {
            engine_id: EngineId::NexadeskNative,
            reason: "Native bundled runtime supervision starts in Phase 10/11".to_string(),
        }
        .into())
    }

    fn stop_managed(
        &self,
        _process_ctrl: &dyn ProcessController,
        _registry: &mut OwnershipRegistry,
    ) -> Result<(), HostError> {
        Ok(())
    }

    fn permission_support(&self) -> PermissionSupport {
        PermissionSupport {
            view_toggle: PermissionEnforcement::Enforced,
            input_toggle: PermissionEnforcement::Enforced,
            audio_toggle: PermissionEnforcement::Enforced,
            host_consent_prompt: PermissionEnforcement::Enforced,
            notes: vec![
                "Target Phase 10/11 bundled native boundary enforces explicit view/input/audio session gates.".to_string(),
            ],
        }
    }

    fn licensing_boundary(&self) -> ComponentDistributionBoundary {
        if self.gpl_redistribution_approved {
            ComponentDistributionBoundary::SeparateProcessGpl
        } else {
            ComponentDistributionBoundary::BlockedPendingGplReview
        }
    }
}

/// Locates portable or installed `sunshine.exe` cleanly without hardcoding user-specific paths.
pub fn detect_sunshine_path() -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("NEXADESK_SUNSHINE_EXE") {
        let p = PathBuf::from(env_path);
        if p.is_file() {
            return Some(p);
        }
    }

    let mut candidates = Vec::new();
    for drive in ['D', 'C', 'E', 'F'] {
        let base = PathBuf::from(format!("{drive}:\\NexaDesk\\Tools\\Sunshine"));
        if base.is_dir() {
            if let Ok(entries) = fs::read_dir(&base) {
                for entry in entries.flatten() {
                    let candidate = entry.path().join("Sunshine").join("sunshine.exe");
                    if candidate.is_file() {
                        candidates.push(candidate);
                    }
                }
            }
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(PathBuf::from(pf).join("Sunshine").join("sunshine.exe"));
    }
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local_app)
                .join("Programs")
                .join("Sunshine")
                .join("sunshine.exe"),
        );
    }

    candidates.into_iter().find(|p| p.is_file())
}

/// Locates compiled `nexa-agent.exe` without mutating build state.
pub fn detect_desktop_agent_path() -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("NEXADESK_DESKTOP_AGENT_EXE") {
        let p = PathBuf::from(env_path);
        if p.is_file() {
            return Some(p);
        }
    }
    let cwd = std::env::current_dir().ok()?;
    let rel = cwd
        .join(".phase2-work")
        .join("builds")
        .join("bin")
        .join("nexadesk-dist")
        .join("nexa-agent.exe");
    if rel.is_file() {
        return Some(rel);
    }
    None
}

/// Finds `config/sunshine.conf` next to the Sunshine binary.
pub fn find_sunshine_conf(sunshine_exe: &Path) -> Option<PathBuf> {
    let conf = sunshine_exe.parent()?.join("config").join("sunshine.conf");
    conf.is_file().then_some(conf)
}

/// Reads `virtual_sink` from `sunshine.conf` without logging credentials or mutating config.
pub fn read_sunshine_virtual_sink(conf_path: &Path) -> Option<String> {
    read_conf_key(conf_path, "virtual_sink")
}

fn read_sunshine_binding_mode(conf_path: &Path) -> Option<String> {
    let fam = read_conf_key(conf_path, "address_family");
    let upnp = read_conf_key(conf_path, "upnp");
    match (fam, upnp) {
        (Some(f), Some(u)) => Some(format!("address_family={f}, upnp={u} (read-only)")),
        (Some(f), None) => Some(format!("address_family={f} (read-only)")),
        (None, Some(u)) => Some(format!("upnp={u} (read-only)")),
        (None, None) => Some("sunshine.conf defaults (read-only)".to_string()),
    }
}

fn read_conf_key(conf_path: &Path, key: &str) -> Option<String> {
    let text = fs::read_to_string(conf_path).ok()?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == key {
                let val = v.trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn extract_sunshine_version(sunshine_exe: &Path) -> Option<String> {
    let parent = sunshine_exe.parent()?;
    let ver_dir = parent.parent()?.file_name()?.to_str()?;
    if ver_dir.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        Some(ver_dir.to_string())
    } else {
        None
    }
}

fn probe_active_tcp_ports(lan_ip: Option<&str>) -> Vec<u16> {
    let mut active = Vec::new();
    for &port in SUNSHINE_TCP_PORTS {
        let open_on_lan = lan_ip.is_some_and(|ip| probe_tcp_port(ip, port));
        let open_on_loopback = probe_tcp_port("127.0.0.1", port);
        if open_on_lan || open_on_loopback {
            active.push(port);
        }
    }
    active
}

pub(crate) fn detect_udp_ports_for_pid(pid: u32) -> Vec<u16> {
    #[cfg(windows)]
    {
        let out = Command::new("netstat").args(["-ano", "-p", "UDP"]).output();
        let Ok(output) = out else {
            return Vec::new();
        };
        let pid_str = pid.to_string();
        let text = String::from_utf8_lossy(&output.stdout);
        let mut ports = Vec::new();
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 4 && cols.last() == Some(&pid_str.as_str()) {
                if let Some((_, port_str)) = cols[1].rsplit_once(':') {
                    if let Ok(port) = port_str.parse::<u16>() {
                        if SUNSHINE_UDP_PORTS.contains(&port) && !ports.contains(&port) {
                            ports.push(port);
                        }
                    }
                }
            }
        }
        ports.sort_unstable();
        ports
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Vec::new()
    }
}

pub(crate) fn probe_tcp_port_with_timeout(ip: &str, port: u16, timeout_ms: u64) -> bool {
    let Ok(addr) = format!("{ip}:{port}").parse::<SocketAddr>() else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms)).is_ok()
}

fn probe_tcp_port(ip: &str, port: u16) -> bool {
    probe_tcp_port_with_timeout(ip, port, 60)
}
