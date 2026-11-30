//! Phase 3 Milestone 4A — Virtual Gamepad Backend Abstraction (Track A).
//!
//! Defines a clean, policy-strict backend abstraction separating NexaDesk's Host Manager
//! from concrete Windows virtual controller drivers.
//!
//! Safety & honesty invariants:
//! - Never installs kernel drivers, USBIP filters, or third-party tools.
//! - Reports EOL `ViGEmBus v1.22.0` strictly as `DetectedTestOnly` (`DETECTED`), never production `Ready`.
//! - Reports `Alia5/VIIPER` strictly as `Unavailable` until formally integrated, signed-driver audited,
//!   and loopback-security verified on Windows 11.
//! - Never silently switches controller backends on an active Gaming or Desktop session.

use crate::error::{ErrorCode, HostError};
use crate::model::CapabilityStatus;
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::process::Command;

/// Supported or planned virtual gamepad backend implementations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamepadBackendKind {
    /// Legacy EOL `nefarius/ViGEmBus` retained exclusively for Phase 2/3 test reference.
    LegacyVigemTestOnly,
    /// Candidate future `Alia5/VIIPER` userspace server + `usbip-win2` Windows driver stack.
    ViiperPrototype,
    /// Reserved future production Windows backend slot.
    FutureWindowsSupported,
    /// Deterministic in-memory mock backend for automated tests only.
    Mock,
}

/// Honest readiness status for a virtual gamepad backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamepadBackendStatus {
    Unsupported,
    Unavailable,
    DetectedTestOnly,
    Ready,
    Error,
}

impl GamepadBackendStatus {
    /// Converts internal backend status into the host capability manifest status enum.
    pub fn to_capability_status(self) -> CapabilityStatus {
        match self {
            Self::Unsupported => CapabilityStatus::Unsupported,
            Self::Unavailable => CapabilityStatus::Unavailable,
            Self::DetectedTestOnly => CapabilityStatus::Detected,
            Self::Ready => CapabilityStatus::Supported,
            Self::Error => CapabilityStatus::Error,
        }
    }
}

/// Feature and security boundary flags for a virtual gamepad backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamepadCapabilities {
    pub xinput_emulation: bool,
    pub ds4_emulation: bool,
    pub dualsense_emulation: bool,
    pub dual_rumble: bool,
    pub trigger_rumble: bool,
    pub motion_gyro: bool,
    pub loopback_only_transport: bool,
    pub requires_kernel_driver: bool,
    pub requires_admin_install: bool,
    pub eol_driver: bool,
    pub production_approved: bool,
}

/// Ownership, licensing, and installation-boundary metadata for a backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamepadOwnership {
    pub driver_service_name: Option<String>,
    pub binary_name: Option<String>,
    pub managed_by_nexadesk: bool,
    pub license: String,
    pub install_boundary: String,
}

/// Result of a non-destructive read-only backend probe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamepadProbeOutcome {
    pub status: GamepadBackendStatus,
    pub summary: String,
    pub blockers: Vec<String>,
}

/// Trait implemented by all virtual gamepad backends.
pub trait VirtualGamepadBackend: Send + Sync {
    fn kind(&self) -> GamepadBackendKind;
    fn display_name(&self) -> &'static str;
    fn status(&self) -> GamepadBackendStatus;
    fn capabilities(&self) -> GamepadCapabilities;
    fn ownership(&self) -> GamepadOwnership;
    fn probe(&self) -> GamepadProbeOutcome;
    fn reset_all_inputs(&self) -> Result<(), HostError>;
}

/// Serializable summary of one registered virtual gamepad backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualGamepadBackendSummary {
    pub kind: GamepadBackendKind,
    pub display_name: String,
    pub status: GamepadBackendStatus,
    pub capability_status: CapabilityStatus,
    pub capabilities: GamepadCapabilities,
    pub ownership: GamepadOwnership,
    pub probe: GamepadProbeOutcome,
}

/// Complete registry snapshot returned by IPC / capability audits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualGamepadMatrix {
    pub selected_test_reference: Option<GamepadBackendKind>,
    pub production_backend_ready: bool,
    pub live_viiper_verified: bool,
    pub active_policy_note: String,
    pub backends: Vec<VirtualGamepadBackendSummary>,
}

/// Legacy EOL `ViGEmBus v1.22.0` read-only observer backend.
#[derive(Debug, Default, Clone)]
pub struct LegacyVigemBackend {
    running_override: Option<bool>,
}

impl LegacyVigemBackend {
    /// Creates a deterministic test instance without querying the host Windows Service Control Manager.
    pub fn with_detected(running: bool) -> Self {
        Self {
            running_override: Some(running),
        }
    }

    fn is_service_running(&self) -> bool {
        if let Some(v) = self.running_override {
            return v;
        }
        #[cfg(windows)]
        {
            if let Ok(out) = Command::new("sc").args(["query", "ViGEmBus"]).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                return text.contains("RUNNING");
            }
            false
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
}

impl VirtualGamepadBackend for LegacyVigemBackend {
    fn kind(&self) -> GamepadBackendKind {
        GamepadBackendKind::LegacyVigemTestOnly
    }

    fn display_name(&self) -> &'static str {
        "ViGEmBus v1.22.0 (EOL Phase 2/3 test-only)"
    }

    fn status(&self) -> GamepadBackendStatus {
        if self.is_service_running() {
            GamepadBackendStatus::DetectedTestOnly
        } else {
            GamepadBackendStatus::Unavailable
        }
    }

    fn capabilities(&self) -> GamepadCapabilities {
        GamepadCapabilities {
            xinput_emulation: true,
            ds4_emulation: true,
            dualsense_emulation: false,
            dual_rumble: true,
            trigger_rumble: false,
            motion_gyro: false,
            loopback_only_transport: false,
            requires_kernel_driver: true,
            requires_admin_install: true,
            eol_driver: true,
            production_approved: false,
        }
    }

    fn ownership(&self) -> GamepadOwnership {
        GamepadOwnership {
            driver_service_name: Some("ViGEmBus".to_string()),
            binary_name: Some("ViGEmBus.sys".to_string()),
            managed_by_nexadesk: false,
            license: "BSD-3-Clause (Archived/EOL upstream 2023-11-02)".to_string(),
            install_boundary:
                "Pre-existing user-approved test driver; Host Manager never installs or removes it"
                    .to_string(),
        }
    }

    fn probe(&self) -> GamepadProbeOutcome {
        if self.is_service_running() {
            GamepadProbeOutcome {
                status: GamepadBackendStatus::DetectedTestOnly,
                summary: "ViGEmBus kernel service is RUNNING on Windows (Phase 2 OTG test reference only; EOL, not for production).".to_string(),
                blockers: vec![
                    "Upstream nefarius/ViGEmBus is archived/EOL and lacks DualSense/trigger rumble support."
                        .to_string(),
                ],
            }
        } else {
            GamepadProbeOutcome {
                status: GamepadBackendStatus::Unavailable,
                summary: "ViGEmBus service is not running or not installed.".to_string(),
                blockers: vec!["EOL driver absent; keep uninstalled unless performing legacy test verification.".to_string()],
            }
        }
    }

    fn reset_all_inputs(&self) -> Result<(), HostError> {
        // Sunshine owns virtual PDO lifecycle during active sessions; Host Manager does not inject IOCTLs directly.
        Err(HostError::new(
            ErrorCode::NotImplemented,
            "NOT_IMPLEMENTED: Legacy ViGEmBus PDOs are owned by Sunshine, not directly resettable by Host Manager",
        ))
    }
}

/// Candidate `Alia5/VIIPER` backend adapter (strictly unverified/unavailable in Milestone 4A).
#[derive(Debug, Default, Clone)]
pub struct ViiperPrototypeBackend {
    pub loopback_bind_host: String,
    pub requires_non_loopback_key_file: bool,
}

impl ViiperPrototypeBackend {
    pub fn new() -> Self {
        Self {
            loopback_bind_host: "127.0.0.1".to_string(),
            requires_non_loopback_key_file: true,
        }
    }
}

impl VirtualGamepadBackend for ViiperPrototypeBackend {
    fn kind(&self) -> GamepadBackendKind {
        GamepadBackendKind::ViiperPrototype
    }

    fn display_name(&self) -> &'static str {
        "Alia5/VIIPER + usbip-win2 (Candidate / Unverified)"
    }

    fn status(&self) -> GamepadBackendStatus {
        // Honest invariant: VIIPER is NOT installed and NOT live-verified in Milestone 4A.
        GamepadBackendStatus::Unavailable
    }

    fn capabilities(&self) -> GamepadCapabilities {
        GamepadCapabilities {
            xinput_emulation: true,
            ds4_emulation: true,
            dualsense_emulation: true,
            dual_rumble: true,
            trigger_rumble: true,
            motion_gyro: true,
            loopback_only_transport: true,
            requires_kernel_driver: true,
            requires_admin_install: true,
            eol_driver: false,
            production_approved: false,
        }
    }

    fn ownership(&self) -> GamepadOwnership {
        GamepadOwnership {
            driver_service_name: Some("usbip2_filter / usbip-win2 UDE".to_string()),
            binary_name: Some("viiper.exe".to_string()),
            managed_by_nexadesk: false,
            license: "MIT (server/TCP client libs) / GPL-3.0 (libVIIPER C ABI); usbip-win2 GPL".to_string(),
            install_boundary: "Requires elevated admin UAC install for signed usbip-win2 kernel driver + strict 127.0.0.1 binding".to_string(),
        }
    }

    fn probe(&self) -> GamepadProbeOutcome {
        GamepadProbeOutcome {
            status: GamepadBackendStatus::Unavailable,
            summary: format!(
                "Alia5/VIIPER is not installed or live-integrated (planned loopback bind: {}; TCP auth file enforced if non-loopback).",
                self.loopback_bind_host
            ),
            blockers: vec![
                "Kernel USB/IP client driver (vadimgrn/usbip-win2) is not installed on this host."
                    .to_string(),
                "Stock Sunshine v2026.914.233613 does not natively connect to VIIPER without a dedicated bridge or feeder."
                    .to_string(),
                "Physical Windows 11 Secure Boot + game compatibility validation has NOT been performed."
                    .to_string(),
            ],
        }
    }

    fn reset_all_inputs(&self) -> Result<(), HostError> {
        Err(HostError::new(
            ErrorCode::NotImplemented,
            "UNAVAILABLE: VIIPER backend is not integrated or running",
        ))
    }
}

/// Reserved slot for future signed Windows-native virtual controller integration.
#[derive(Debug, Default, Clone)]
pub struct FutureWindowsGamepadBackend;

impl VirtualGamepadBackend for FutureWindowsGamepadBackend {
    fn kind(&self) -> GamepadBackendKind {
        GamepadBackendKind::FutureWindowsSupported
    }

    fn display_name(&self) -> &'static str {
        "Future NexaDesk Production Windows Gamepad Backend"
    }

    fn status(&self) -> GamepadBackendStatus {
        GamepadBackendStatus::Unsupported
    }

    fn capabilities(&self) -> GamepadCapabilities {
        GamepadCapabilities {
            xinput_emulation: false,
            ds4_emulation: false,
            dualsense_emulation: false,
            dual_rumble: false,
            trigger_rumble: false,
            motion_gyro: false,
            loopback_only_transport: true,
            requires_kernel_driver: true,
            requires_admin_install: true,
            eol_driver: false,
            production_approved: false,
        }
    }

    fn ownership(&self) -> GamepadOwnership {
        GamepadOwnership {
            driver_service_name: None,
            binary_name: None,
            managed_by_nexadesk: false,
            license: "TBD (MIT/BSD/Dual-process boundary required if GPLv3 daemon is used)"
                .to_string(),
            install_boundary: "Reserved for signed Phase 4/5 installer milestone".to_string(),
        }
    }

    fn probe(&self) -> GamepadProbeOutcome {
        GamepadProbeOutcome {
            status: GamepadBackendStatus::Unsupported,
            summary: "Reserved future backend slot; no implementation ships in Milestone 4A."
                .to_string(),
            blockers: vec![
                "Implementation deferred pending signed driver packaging decision.".to_string(),
            ],
        }
    }

    fn reset_all_inputs(&self) -> Result<(), HostError> {
        Err(HostError::new(
            ErrorCode::NotImplemented,
            "UNSUPPORTED: Future Windows gamepad backend is not implemented",
        ))
    }
}

/// Deterministic mock virtual gamepad backend strictly for unit & regression tests.
#[derive(Debug, Clone)]
pub struct MockGamepadBackend {
    pub status: GamepadBackendStatus,
    pub active_slots: u8,
    pub reset_count: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub fail_reset: bool,
}

impl Default for MockGamepadBackend {
    fn default() -> Self {
        Self {
            status: GamepadBackendStatus::Ready,
            active_slots: 1,
            reset_count: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0)),
            fail_reset: false,
        }
    }
}

impl VirtualGamepadBackend for MockGamepadBackend {
    fn kind(&self) -> GamepadBackendKind {
        GamepadBackendKind::Mock
    }

    fn display_name(&self) -> &'static str {
        "Mock Virtual Gamepad Backend (Tests Only)"
    }

    fn status(&self) -> GamepadBackendStatus {
        self.status
    }

    fn capabilities(&self) -> GamepadCapabilities {
        GamepadCapabilities {
            xinput_emulation: true,
            ds4_emulation: true,
            dualsense_emulation: true,
            dual_rumble: true,
            trigger_rumble: true,
            motion_gyro: false,
            loopback_only_transport: true,
            requires_kernel_driver: false,
            requires_admin_install: false,
            eol_driver: false,
            production_approved: false,
        }
    }

    fn ownership(&self) -> GamepadOwnership {
        GamepadOwnership {
            driver_service_name: None,
            binary_name: None,
            managed_by_nexadesk: true,
            license: "Internal test mock".to_string(),
            install_boundary: "In-memory only; zero OS driver interaction".to_string(),
        }
    }

    fn probe(&self) -> GamepadProbeOutcome {
        GamepadProbeOutcome {
            status: self.status,
            summary: format!("Mock backend with {} simulated slot(s)", self.active_slots),
            blockers: if self.status == GamepadBackendStatus::Ready {
                Vec::new()
            } else {
                vec!["Simulated mock backend non-ready state".to_string()]
            },
        }
    }

    fn reset_all_inputs(&self) -> Result<(), HostError> {
        if self.fail_reset {
            return Err(HostError::new(
                ErrorCode::IoError,
                "Simulated mock input reset error",
            ));
        }
        self.reset_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

/// Ordered registry inspecting known virtual gamepad backends safely without mutating host state.
pub struct VirtualGamepadRegistry {
    backends: Vec<Box<dyn VirtualGamepadBackend>>,
}

impl Default for VirtualGamepadRegistry {
    fn default() -> Self {
        Self::production_read_only()
    }
}

impl VirtualGamepadRegistry {
    /// Builds the standard read-only registry (no mock backend injected in production reports).
    pub fn production_read_only() -> Self {
        Self {
            backends: vec![
                Box::new(LegacyVigemBackend::default()),
                Box::new(ViiperPrototypeBackend::new()),
                Box::new(FutureWindowsGamepadBackend),
            ],
        }
    }

    /// Builds a registry from explicit backends (used in unit tests).
    pub fn from_backends(backends: Vec<Box<dyn VirtualGamepadBackend>>) -> Self {
        Self { backends }
    }

    /// Evaluates every registered backend and produces an honest matrix snapshot.
    pub fn snapshot(&self) -> VirtualGamepadMatrix {
        let mut summaries = Vec::with_capacity(self.backends.len());
        let mut selected_test_reference = None;
        let mut production_backend_ready = false;

        for backend in &self.backends {
            let probe = backend.probe();
            let status = probe.status;
            let caps = backend.capabilities();
            if backend.kind() == GamepadBackendKind::LegacyVigemTestOnly
                && status == GamepadBackendStatus::DetectedTestOnly
                && selected_test_reference.is_none()
            {
                selected_test_reference = Some(backend.kind());
            }
            if status == GamepadBackendStatus::Ready && caps.production_approved {
                production_backend_ready = true;
            }
            summaries.push(VirtualGamepadBackendSummary {
                kind: backend.kind(),
                display_name: backend.display_name().to_string(),
                status,
                capability_status: status.to_capability_status(),
                capabilities: caps,
                ownership: backend.ownership(),
                probe,
            });
        }

        VirtualGamepadMatrix {
            selected_test_reference,
            production_backend_ready,
            live_viiper_verified: false,
            active_policy_note: "ViGEmBus is EOL test-only (DETECTED when active); Alia5/VIIPER requires explicit driver/admin decision and remains UNAVAILABLE (NOT INSTALLED, NOT TESTED live)."
                .to_string(),
            backends: summaries,
        }
    }

    /// Validates whether switching to `target` is allowed (never silently enables unready/unverified backends).
    pub fn validate_switch(
        &self,
        target: GamepadBackendKind,
        session_active: bool,
    ) -> Result<&dyn VirtualGamepadBackend, HostError> {
        if session_active {
            return Err(HostError::new(
                ErrorCode::EngineAlreadyRunning,
                "Cannot switch virtual gamepad backend while an active streaming session is running",
            ));
        }
        let Some(found) = self.backends.iter().find(|b| b.kind() == target) else {
            return Err(HostError::new(
                ErrorCode::InvalidIpcRequest,
                "Requested virtual gamepad backend is not registered",
            ));
        };
        if found.status() != GamepadBackendStatus::Ready {
            return Err(HostError::new(
                ErrorCode::NotImplemented,
                format!(
                    "Cannot activate '{}' because its verified status is {:?}, not Ready",
                    found.display_name(),
                    found.status()
                ),
            ));
        }
        Ok(found.as_ref())
    }
}

/// Concise controller backend detection helper used by `capabilities.rs` (preserves legacy schema).
pub fn detect_legacy_vigem_summary() -> (Option<String>, CapabilityStatus) {
    let vigem = LegacyVigemBackend::default();
    let status = vigem.status();
    if status == GamepadBackendStatus::DetectedTestOnly {
        (
            Some(vigem.display_name().to_string()),
            status.to_capability_status(),
        )
    } else {
        (None, CapabilityStatus::Unavailable)
    }
}
