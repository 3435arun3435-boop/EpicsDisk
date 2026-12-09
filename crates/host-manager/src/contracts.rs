//! Phase 9 typed engine contracts, lifecycle/session state machines, protocol
//! compatibility negotiation, and component licensing boundaries.

use crate::error::{ErrorCode, HostError};
use crate::model::{EngineHealth, EngineId, EngineMode};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Current host-side NexaDesk engine contract protocol version.
pub const NEXADESK_ENGINE_PROTOCOL_MAJOR: u16 = 1;
pub const NEXADESK_ENGINE_PROTOCOL_MINOR: u16 = 1;
pub const NEXADESK_ENGINE_PROTOCOL_PATCH: u16 = 0;

/// Machine-readable classification for engine contract failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineErrorCode {
    ExecutableMissing,
    VersionIncompatible,
    ProtocolMismatch,
    InvalidLifecycleTransition,
    InvalidSessionTransition,
    CapabilityUnsupported,
    LicenseBoundaryBlocked,
    ProcessOwnershipConflict,
    Timeout,
    Internal,
}

/// Typed engine boundary error convertible into [`HostError`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineError {
    ExecutableMissing {
        engine_id: EngineId,
        reason: String,
    },
    VersionIncompatible {
        expected: String,
        found: String,
    },
    ProtocolMismatch {
        host_min: String,
        host_max: String,
        client_requested: String,
    },
    InvalidLifecycleTransition {
        from: EngineLifecycle,
        to: EngineLifecycle,
    },
    InvalidSessionTransition {
        from: SessionState,
        to: SessionState,
    },
    CapabilityUnsupported {
        engine_id: EngineId,
        capability: String,
    },
    LicenseBoundaryBlocked {
        component: String,
        license: String,
        reason: String,
    },
    ProcessOwnershipConflict {
        pid: u32,
        reason: String,
    },
    Timeout {
        operation: String,
    },
    Internal {
        reason: String,
    },
}

impl EngineError {
    /// Returns the stable machine-readable error code for this variant.
    pub fn code(&self) -> EngineErrorCode {
        match self {
            Self::ExecutableMissing { .. } => EngineErrorCode::ExecutableMissing,
            Self::VersionIncompatible { .. } => EngineErrorCode::VersionIncompatible,
            Self::ProtocolMismatch { .. } => EngineErrorCode::ProtocolMismatch,
            Self::InvalidLifecycleTransition { .. } => EngineErrorCode::InvalidLifecycleTransition,
            Self::InvalidSessionTransition { .. } => EngineErrorCode::InvalidSessionTransition,
            Self::CapabilityUnsupported { .. } => EngineErrorCode::CapabilityUnsupported,
            Self::LicenseBoundaryBlocked { .. } => EngineErrorCode::LicenseBoundaryBlocked,
            Self::ProcessOwnershipConflict { .. } => EngineErrorCode::ProcessOwnershipConflict,
            Self::Timeout { .. } => EngineErrorCode::Timeout,
            Self::Internal { .. } => EngineErrorCode::Internal,
        }
    }

    /// Returns true if the failure is transient or operator-recoverable without binary replacement.
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Self::InvalidLifecycleTransition { .. }
                | Self::InvalidSessionTransition { .. }
                | Self::ProcessOwnershipConflict { .. }
                | Self::Timeout { .. }
        )
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExecutableMissing { engine_id, reason } => {
                write!(f, "executable missing for {engine_id:?}: {reason}")
            }
            Self::VersionIncompatible { expected, found } => {
                write!(f, "incompatible version: expected {expected}, found {found}")
            }
            Self::ProtocolMismatch {
                host_min,
                host_max,
                client_requested,
            } => write!(
                f,
                "protocol mismatch: host supports {host_min}..={host_max}, peer requested {client_requested}"
            ),
            Self::InvalidLifecycleTransition { from, to } => {
                write!(f, "invalid engine lifecycle transition: {from:?} -> {to:?}")
            }
            Self::InvalidSessionTransition { from, to } => {
                write!(f, "invalid session state transition: {from:?} -> {to:?}")
            }
            Self::CapabilityUnsupported {
                engine_id,
                capability,
            } => write!(f, "{engine_id:?} does not support capability: {capability}"),
            Self::LicenseBoundaryBlocked {
                component,
                license,
                reason,
            } => write!(
                f,
                "license boundary blocked component '{component}' ({license}): {reason}"
            ),
            Self::ProcessOwnershipConflict { pid, reason } => {
                write!(f, "process ownership conflict on PID {pid}: {reason}")
            }
            Self::Timeout { operation } => write!(f, "engine operation timed out: {operation}"),
            Self::Internal { reason } => write!(f, "internal engine error: {reason}"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<EngineError> for HostError {
    fn from(err: EngineError) -> Self {
        let code = match err.code() {
            EngineErrorCode::ExecutableMissing => ErrorCode::EngineNotFound,
            EngineErrorCode::VersionIncompatible | EngineErrorCode::ProtocolMismatch => {
                ErrorCode::InvalidConfiguration
            }
            EngineErrorCode::InvalidLifecycleTransition
            | EngineErrorCode::InvalidSessionTransition => ErrorCode::InvalidIpcRequest,
            EngineErrorCode::CapabilityUnsupported => ErrorCode::UnsupportedEngineCapability,
            EngineErrorCode::LicenseBoundaryBlocked => ErrorCode::PermissionDenied,
            EngineErrorCode::ProcessOwnershipConflict => ErrorCode::UnmanagedProcessProtected,
            EngineErrorCode::Timeout => ErrorCode::Timeout,
            EngineErrorCode::Internal => ErrorCode::IoError,
        };
        HostError::new(code, err.to_string())
    }
}

/// Semantic protocol version for host/client capability negotiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl ProtocolVersion {
    /// Creates a typed `major.minor.patch` version.
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Parses `"MAJOR.MINOR.PATCH"` strictly without defaulting invalid segments.
    pub fn parse(raw: &str) -> Result<Self, EngineError> {
        let parts: Vec<&str> = raw.trim().split('.').collect();
        if parts.len() != 3 {
            return Err(EngineError::VersionIncompatible {
                expected: "MAJOR.MINOR.PATCH".to_string(),
                found: raw.to_string(),
            });
        }
        let parse_u16 = |seg: &str| {
            seg.parse::<u16>()
                .map_err(|_| EngineError::VersionIncompatible {
                    expected: "numeric semver segment".to_string(),
                    found: raw.to_string(),
                })
        };
        Ok(Self::new(
            parse_u16(parts[0])?,
            parse_u16(parts[1])?,
            parse_u16(parts[2])?,
        ))
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Inclusive protocol version window advertised by an engine or client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolCompatibilityRange {
    pub min: ProtocolVersion,
    pub max: ProtocolVersion,
}

impl ProtocolCompatibilityRange {
    /// Constructs a validated compatibility window; returns an error if `min > max`.
    pub fn new(min: ProtocolVersion, max: ProtocolVersion) -> Result<Self, EngineError> {
        if min > max {
            return Err(EngineError::VersionIncompatible {
                expected: format!("min <= max ({min})"),
                found: format!("{min}..={max}"),
            });
        }
        Ok(Self { min, max })
    }

    /// Default contract compatibility window for Phase 9+ engines (`1.0.0..=1.1.0`).
    pub const fn phase9_default() -> Self {
        Self {
            min: ProtocolVersion::new(1, 0, 0),
            max: ProtocolVersion::new(
                NEXADESK_ENGINE_PROTOCOL_MAJOR,
                NEXADESK_ENGINE_PROTOCOL_MINOR,
                NEXADESK_ENGINE_PROTOCOL_PATCH,
            ),
        }
    }
}

/// Result of negotiating host and client protocol compatibility windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityDecision {
    pub negotiated_version: ProtocolVersion,
    pub exact_match: bool,
}

/// Negotiates the highest compatible protocol version within matching major bounds.
pub fn negotiate_protocol_compatibility(
    host: ProtocolCompatibilityRange,
    client: ProtocolCompatibilityRange,
) -> Result<CompatibilityDecision, EngineError> {
    if host.min > host.max {
        return Err(EngineError::VersionIncompatible {
            expected: "valid host min <= max".to_string(),
            found: format!("{}..={}", host.min, host.max),
        });
    }
    if client.min > client.max {
        return Err(EngineError::VersionIncompatible {
            expected: "valid client min <= max".to_string(),
            found: format!("{}..={}", client.min, client.max),
        });
    }

    let low = host.min.max(client.min);
    let high = host.max.min(client.max);
    if low.major != high.major || low > high || host.max.major != client.max.major {
        return Err(EngineError::ProtocolMismatch {
            host_min: host.min.to_string(),
            host_max: host.max.to_string(),
            client_requested: format!("{}..={}", client.min, client.max),
        });
    }

    Ok(CompatibilityDecision {
        negotiated_version: high,
        exact_match: host.max == client.max,
    })
}

/// Deterministic lifecycle state machine for supervised host engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineLifecycle {
    Uninitialized,
    Probing,
    Stopped,
    Starting,
    Running,
    Degraded,
    Stopping,
    Failed,
    Unsupported,
}

impl EngineLifecycle {
    /// Validates whether transitioning directly from `self` to `next` is legal.
    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        match self {
            Self::Uninitialized => matches!(next, Self::Probing | Self::Failed),
            Self::Probing => matches!(
                next,
                Self::Stopped | Self::Running | Self::Unsupported | Self::Failed
            ),
            Self::Stopped => matches!(next, Self::Probing | Self::Starting | Self::Unsupported),
            Self::Starting => matches!(
                next,
                Self::Running | Self::Degraded | Self::Failed | Self::Stopping
            ),
            Self::Running => matches!(next, Self::Degraded | Self::Stopping | Self::Failed),
            Self::Degraded => matches!(next, Self::Running | Self::Stopping | Self::Failed),
            Self::Stopping => matches!(next, Self::Stopped | Self::Failed),
            Self::Failed => matches!(
                next,
                Self::Probing | Self::Starting | Self::Stopped | Self::Unsupported
            ),
            Self::Unsupported => matches!(next, Self::Uninitialized | Self::Probing),
        }
    }

    /// Transitions to `next` or returns [`EngineError::InvalidLifecycleTransition`].
    pub fn transition_to(self, next: Self) -> Result<Self, EngineError> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(EngineError::InvalidLifecycleTransition {
                from: self,
                to: next,
            })
        }
    }

    /// Maps an observed `(EngineHealth, pid, is_available)` probe into an honest lifecycle state.
    pub fn from_health_probe(
        health: EngineHealth,
        pid: Option<u32>,
        executable_found: bool,
    ) -> Self {
        match (health, pid, executable_found) {
            (EngineHealth::Healthy, Some(_), _) => Self::Running,
            (EngineHealth::Unhealthy, Some(_), _) => Self::Degraded,
            (EngineHealth::NotRunning, _, true) => Self::Stopped,
            (EngineHealth::NotRunning, None, false) => Self::Unsupported,
            _ => Self::Probing,
        }
    }
}

/// Deterministic streaming session state covering authorization, pairing, streaming, and revocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    Idle,
    Authorizing,
    AwaitingConsent,
    Pairing,
    Connecting,
    Streaming,
    Reconnecting,
    Disconnecting,
    Closed,
    Revoked,
    Failed,
}

impl SessionState {
    /// Returns true if transitioning directly from `self` to `next` preserves security invariants.
    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        match self {
            Self::Idle => matches!(next, Self::Authorizing | Self::Closed),
            Self::Authorizing => matches!(
                next,
                Self::AwaitingConsent
                    | Self::Pairing
                    | Self::Connecting
                    | Self::Revoked
                    | Self::Failed
                    | Self::Closed
            ),
            Self::AwaitingConsent => matches!(
                next,
                Self::Pairing | Self::Connecting | Self::Revoked | Self::Failed | Self::Closed
            ),
            Self::Pairing => matches!(
                next,
                Self::Connecting | Self::Revoked | Self::Failed | Self::Closed
            ),
            Self::Connecting => matches!(
                next,
                Self::Streaming
                    | Self::Reconnecting
                    | Self::Disconnecting
                    | Self::Revoked
                    | Self::Failed
            ),
            Self::Streaming => matches!(
                next,
                Self::Reconnecting | Self::Disconnecting | Self::Revoked | Self::Failed
            ),
            Self::Reconnecting => matches!(
                next,
                Self::Streaming | Self::Disconnecting | Self::Revoked | Self::Failed
            ),
            Self::Disconnecting => matches!(next, Self::Closed | Self::Revoked | Self::Failed),
            // Revoked and Failed sessions must never jump straight back to Connecting or Streaming.
            Self::Revoked | Self::Failed | Self::Closed => {
                matches!(next, Self::Idle | Self::Authorizing)
            }
        }
    }

    /// Transitions cleanly or returns [`EngineError::InvalidSessionTransition`].
    pub fn transition_to(self, next: Self) -> Result<Self, EngineError> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(EngineError::InvalidSessionTransition {
                from: self,
                to: next,
            })
        }
    }
}

/// Legal & redistribution boundary under which an engine or SDK component operates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentDistributionBoundary {
    /// Permissive crate (`MIT`/`Apache-2.0`/`Zlib`) owned or statically linkable inside NexaDesk.
    InProcessPermissive,
    /// Separate-process upstream binary communicated over IPC/local protocol preserving license isolation.
    SeparateProcessGpl,
    /// Requires explicit owner root-LICENSE & corresponding-source approval before bundling/linking.
    BlockedPendingGplReview,
    /// End-user / external optional component not redistributed inside the base binary.
    ExternalUserProvided,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoCodec {
    H264,
    Hevc,
    Av1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncoderBackendKind {
    Nvenc,
    QuickSync,
    Amf,
    VideoToolbox,
    SoftwareX264,
    SoftwareSvtAv1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportCapability {
    UsbWired,
    LocalLan,
    OverlayWan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputCapability {
    Keyboard,
    MouseRelative,
    MouseAbsolute,
    MultiTouch,
    GamepadXInput,
    GamepadHid,
    HapticsRumble,
}

/// Complete typed capability contract exposed by any `EngineAdapter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineCapabilities {
    pub engine_id: EngineId,
    pub supported_modes: Vec<EngineMode>,
    pub distribution_boundary: ComponentDistributionBoundary,
    pub video_codecs: Vec<VideoCodec>,
    pub encoder_backends: Vec<EncoderBackendKind>,
    pub supports_hdr10: bool,
    pub supports_hdr_to_sdr_tonemap: bool,
    pub supports_desktop_capture: bool,
    pub supports_audio_capture: bool,
    pub audio_sample_rate_hz: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub max_fps: u32,
    pub max_bitrate_kbps: u32,
    pub transports: Vec<TransportCapability>,
    pub inputs: Vec<InputCapability>,
    pub protocol_range: ProtocolCompatibilityRange,
}

impl EngineCapabilities {
    /// Verifies that a requested stream profile stays within this adapter's real capabilities.
    pub fn validate_requested_profile(
        &self,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_kbps: u32,
        hdr10: bool,
    ) -> Result<(), EngineError> {
        if width == 0 || height == 0 || fps == 0 || bitrate_kbps == 0 {
            return Err(EngineError::CapabilityUnsupported {
                engine_id: self.engine_id,
                capability: "non-zero width/height/fps/bitrate required".to_string(),
            });
        }
        if width > self.max_width || height > self.max_height {
            return Err(EngineError::CapabilityUnsupported {
                engine_id: self.engine_id,
                capability: format!(
                    "resolution {width}x{height} exceeds max {}x{}",
                    self.max_width, self.max_height
                ),
            });
        }
        if fps > self.max_fps {
            return Err(EngineError::CapabilityUnsupported {
                engine_id: self.engine_id,
                capability: format!("fps {fps} exceeds max {}", self.max_fps),
            });
        }
        if bitrate_kbps > self.max_bitrate_kbps {
            return Err(EngineError::CapabilityUnsupported {
                engine_id: self.engine_id,
                capability: format!(
                    "bitrate {bitrate_kbps} kbps exceeds max {}",
                    self.max_bitrate_kbps
                ),
            });
        }
        if hdr10 && !self.supports_hdr10 {
            return Err(EngineError::CapabilityUnsupported {
                engine_id: self.engine_id,
                capability: "hdr10 output".to_string(),
            });
        }
        Ok(())
    }
}

/// Phase 9 component dependency and licensing inventory entry (`ADR-0007`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentInventoryEntry {
    pub component_id: String,
    pub role: String,
    pub upstream_repo: String,
    pub pinned_version: String,
    pub pinned_commit: String,
    pub spdx_license: String,
    pub boundary: ComponentDistributionBoundary,
    pub license_review_approved: bool,
    pub excluded_from_production: bool,
    pub notes: String,
}

/// Canonical Phase 9 inventory separating approved boundaries from blocked/excluded components.
pub fn nexadesk_component_catalog() -> Vec<ComponentInventoryEntry> {
    vec![
        ComponentInventoryEntry {
            component_id: "nexadesk-workspace".to_string(),
            role: "Host manager, client core, controller core, control plane, Tauri & Android shells".to_string(),
            upstream_repo: "https://github.com/3435arun3435-boop/EpicsDisk".to_string(),
            pinned_version: "0.1.0".to_string(),
            pinned_commit: "phase-9/engine-contracts".to_string(),
            spdx_license: "GPL-3.0-or-later (Cargo metadata; root LICENSE pending owner decision)".to_string(),
            boundary: ComponentDistributionBoundary::BlockedPendingGplReview,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "Original workspace crates; reconcile Cargo.toml GPL-3.0-or-later vs GPL-3.0-only Sunshine and select root LICENSE.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "SunshineStream/Sunshine".to_string(),
            role: "Windows Gaming compatibility host engine".to_string(),
            upstream_repo: "https://github.com/SunshineStream/Sunshine".to_string(),
            pinned_version: "v2026.914.233613".to_string(),
            pinned_commit: "738edb646494753fed1a4e4155389ae8e6e11fba".to_string(),
            spdx_license: "GPL-3.0-only (+ NOTICE)".to_string(),
            boundary: ComponentDistributionBoundary::SeparateProcessGpl,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "Run out-of-process behind GamingSunshineAdapter until corresponding-source/installer review completes.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "moonlight-stream/moonlight-android".to_string(),
            role: "External Android Gaming stream client (OS Intent handoff)".to_string(),
            upstream_repo: "https://github.com/moonlight-stream/moonlight-android".to_string(),
            pinned_version: "v12.2".to_string(),
            pinned_commit: "b48494cb96bff23d8886c4775cc4f39a1075495d".to_string(),
            spdx_license: "GPL-3.0".to_string(),
            boundary: ComponentDistributionBoundary::ExternalUserProvided,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "Invoked out-of-process via MoonlightNativeBridge Intent until Phase 12 licensing/decision closes.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "moonlight-stream/moonlight-common-c".to_string(),
            role: "Candidate Phase 12 in-process Android native streaming core (+ cgutman/enet)".to_string(),
            upstream_repo: "https://github.com/moonlight-stream/moonlight-common-c".to_string(),
            pinned_version: "upstream-master-pin".to_string(),
            pinned_commit: "874ac954".to_string(),
            spdx_license: "GPL-3.0 (+ MIT cgutman/enet submodule)".to_string(),
            boundary: ComponentDistributionBoundary::BlockedPendingGplReview,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "JNI integration blocked until owner approves GPL-3.0 APK distribution & third-party notices.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "dollarkillerx/NexaDesk".to_string(),
            role: "Conditional Desktop WebRTC/QUIC prototype (nexa-agent.exe)".to_string(),
            upstream_repo: "https://github.com/dollarkillerx/NexaDesk".to_string(),
            pinned_version: "v0.1.48".to_string(),
            pinned_commit: "1aec0cbb244bdfe7c84bae6a32bf17a304156327".to_string(),
            spdx_license: "AGPL-3.0-or-later".to_string(),
            boundary: ComponentDistributionBoundary::BlockedPendingGplReview,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "AGPL-3.0 triggers network corresponding-source obligations; replaced/upgraded via Phase 13 pipeline review.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "Tailscale".to_string(),
            role: "Secure WAN WireGuard mesh overlay".to_string(),
            upstream_repo: "https://github.com/tailscale/tailscale".to_string(),
            pinned_version: "1.106.4".to_string(),
            pinned_commit: "88274021ae9e516526b3ff9271d37a89bcb7c73a".to_string(),
            spdx_license: "BSD-3-Clause".to_string(),
            boundary: ComponentDistributionBoundary::ExternalUserProvided,
            license_review_approved: true,
            excluded_from_production: false,
            notes: "Executed as standalone OS service/app cleanly separated over Tailscale CLI/status probes.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "libsdl-org/SDL".to_string(),
            role: "Desktop gamepad input/capability abstraction target".to_string(),
            upstream_repo: "https://github.com/libsdl-org/SDL".to_string(),
            pinned_version: "3.4.20".to_string(),
            pinned_commit: "b21ee37bbb6eeb37b76202403b7515e787d3a24a".to_string(),
            spdx_license: "Zlib".to_string(),
            boundary: ComponentDistributionBoundary::InProcessPermissive,
            license_review_approved: true,
            excluded_from_production: false,
            notes: "Permissive Zlib component approved for desktop gamepad capability probes.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "Alia5/VIIPER".to_string(),
            role: "Proposed Phase 15 open-source production virtual gamepad driver".to_string(),
            upstream_repo: "https://github.com/Alia5/VIIPER".to_string(),
            pinned_version: "v0.9.0".to_string(),
            pinned_commit: "v0.9.0-tag".to_string(),
            spdx_license: "GPL-3.0 / MIT".to_string(),
            boundary: ComponentDistributionBoundary::BlockedPendingGplReview,
            license_review_approved: false,
            excluded_from_production: false,
            notes: "Requires explicit owner kernel-driver approval (V-1) in Phase 15; not bundled or installed today.".to_string(),
        },
        ComponentInventoryEntry {
            component_id: "LizardByte/libvirtualhid".to_string(),
            role: "Upstream Sunshine paid Virtual HID Broker".to_string(),
            upstream_repo: "https://github.com/LizardByte/Virtual-HID-Broker".to_string(),
            pinned_version: "excluded".to_string(),
            pinned_commit: "n/a".to_string(),
            spdx_license: "LizardByte Source-Available (Paid Machine License)".to_string(),
            boundary: ComponentDistributionBoundary::ExternalUserProvided,
            license_review_approved: false,
            excluded_from_production: true,
            notes: "Explicitly excluded from NexaDesk open-source distribution due to paid proprietary machine license terms.".to_string(),
        },
    ]
}
