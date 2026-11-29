//! Gaming (Sunshine) and Desktop (Conditional NexaDesk Agent) engine adapters.

use crate::error::{ErrorCode, HostError};
use crate::model::{
    EngineHealth, EngineId, EngineMode, GamingProfileConfig, PermissionEnforcement,
    PermissionSupport,
};
use crate::process::{ManagedProcessRecord, OwnershipRegistry, ProcessController};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Outcome of starting an engine via an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOutcome {
    StartedManaged(ManagedProcessRecord),
    ReusedExisting { pid: u32 },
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
}

/// Stage 3.4 Gaming Engine Adapter wrapping the verified portable Sunshine installation.
#[derive(Debug, Clone)]
pub struct GamingSunshineAdapter {
    pub baseline: GamingProfileConfig,
    override_exe: Option<PathBuf>,
}

impl Default for GamingSunshineAdapter {
    fn default() -> Self {
        Self {
            baseline: GamingProfileConfig::default(),
            override_exe: None,
        }
    }
}

impl GamingSunshineAdapter {
    /// Creates a Gaming adapter with an optional explicit Sunshine path for testing.
    pub fn with_executable(exe: Option<PathBuf>) -> Self {
        Self {
            baseline: GamingProfileConfig::default(),
            override_exe: exe,
        }
    }

    /// Registry key used to isolate managed Sunshine ownership.
    pub const OWNERSHIP_KEY: &'static str = "gaming.sunshine";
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
        let port_ok = lan_ip
            .map(|ip| probe_tcp_port(ip, 47989))
            .unwrap_or_else(|| probe_tcp_port("127.0.0.1", 47989));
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
            return Ok(StartOutcome::ReusedExisting { pid });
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
                "Sunshine is running externally without NexaDesk ownership; refusing to terminate",
            ));
        };

        if !running.contains(&rec.pid) {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                "Running Sunshine PID does not match NexaDesk managed record; refusing to terminate",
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
}

/// Stage 3.5 Desktop Engine Adapter wrapping conditional `nexa-agent.exe` without `0.0.0.0` binding.
#[derive(Debug, Clone, Default)]
pub struct DesktopNexaAdapter {
    override_exe: Option<PathBuf>,
}

impl DesktopNexaAdapter {
    /// Creates a Desktop adapter with an optional executable path for unit tests.
    pub fn with_executable(exe: Option<PathBuf>) -> Self {
        Self { override_exe: exe }
    }

    pub const OWNERSHIP_KEY: &'static str = "desktop.nexadesk";
}

impl EngineAdapter for DesktopNexaAdapter {
    fn mode(&self) -> EngineMode {
        EngineMode::Desktop
    }

    fn engine_id(&self) -> EngineId {
        EngineId::NexadeskDesktop
    }

    fn detect_executable(&self) -> Option<PathBuf> {
        self.override_exe
            .clone()
            .or_else(detect_desktop_agent_path)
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
        let running = process_ctrl.find_running_by_name("nexa-agent");
        if let Some(&pid) = running.first() {
            return Ok(StartOutcome::ReusedExisting { pid });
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
        registry.register(Self::OWNERSHIP_KEY, rec.clone());
        Ok(StartOutcome::StartedManaged(rec))
    }

    fn stop_managed(
        &self,
        process_ctrl: &dyn ProcessController,
        registry: &mut OwnershipRegistry,
    ) -> Result<(), HostError> {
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
    let text = fs::read_to_string(conf_path).ok()?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == "virtual_sink" {
                let val = v.trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn probe_tcp_port(ip: &str, port: u16) -> bool {
    let Ok(addr) = format!("{ip}:{port}").parse::<SocketAddr>() else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_millis(400)).is_ok()
}
