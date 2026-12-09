//! Phase 9 Engine Contracts unit and contract tests.

use nexadesk_host_manager::{
    negotiate_protocol_compatibility, nexadesk_component_catalog, ComponentDistributionBoundary,
    DesktopNexaAdapter, EngineAdapter, EngineError, EngineErrorCode, EngineId, EngineLifecycle,
    ErrorCode, GamingSunshineAdapter, HostError, ManagedProcessRecord,
    NativeStreamingEngineBoundary, OwnershipRegistry, ProcessController, ProcessIdentity,
    ProtocolCompatibilityRange, ProtocolVersion, SessionState,
};
use std::path::Path;

struct StaticProcessController {
    running_sunshine: Vec<u32>,
}

impl ProcessController for StaticProcessController {
    fn find_running_by_name(&self, name_no_ext: &str) -> Vec<u32> {
        if name_no_ext.eq_ignore_ascii_case("sunshine") {
            self.running_sunshine.clone()
        } else {
            Vec::new()
        }
    }

    fn spawn_detached(
        &self,
        _exe: &Path,
        _work_dir: &Path,
        _args: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        Err(HostError::new(
            ErrorCode::ProcessStartFailed,
            "not used in Phase 9 contract test",
        ))
    }

    fn terminate_owned(&self, _rec: &ManagedProcessRecord) -> Result<(), HostError> {
        Ok(())
    }

    fn is_pid_alive(&self, pid: u32) -> bool {
        self.running_sunshine.contains(&pid)
    }

    fn query_process_identity(&self, _pid: u32) -> Option<ProcessIdentity> {
        None
    }
}

#[test]
fn engine_lifecycle_enforces_valid_and_rejects_invalid_transitions() {
    let mut state = EngineLifecycle::Uninitialized;
    state = state.transition_to(EngineLifecycle::Probing).unwrap();
    state = state.transition_to(EngineLifecycle::Stopped).unwrap();
    state = state.transition_to(EngineLifecycle::Starting).unwrap();
    state = state.transition_to(EngineLifecycle::Running).unwrap();
    state = state.transition_to(EngineLifecycle::Degraded).unwrap();
    state = state.transition_to(EngineLifecycle::Running).unwrap();
    state = state.transition_to(EngineLifecycle::Stopping).unwrap();
    state = state.transition_to(EngineLifecycle::Stopped).unwrap();
    assert_eq!(state, EngineLifecycle::Stopped);

    let bad = EngineLifecycle::Stopped
        .transition_to(EngineLifecycle::Running)
        .unwrap_err();
    assert_eq!(bad.code(), EngineErrorCode::InvalidLifecycleTransition);

    let unsupported_bad = EngineLifecycle::Unsupported
        .transition_to(EngineLifecycle::Starting)
        .unwrap_err();
    assert_eq!(
        unsupported_bad.code(),
        EngineErrorCode::InvalidLifecycleTransition
    );
}

#[test]
fn session_state_blocks_unauthenticated_and_revoked_bypasses() {
    let mut s = SessionState::Idle;
    assert_eq!(
        s.transition_to(SessionState::Streaming).unwrap_err().code(),
        EngineErrorCode::InvalidSessionTransition
    );

    s = s.transition_to(SessionState::Authorizing).unwrap();
    s = s.transition_to(SessionState::AwaitingConsent).unwrap();
    s = s.transition_to(SessionState::Connecting).unwrap();
    s = s.transition_to(SessionState::Streaming).unwrap();
    s = s.transition_to(SessionState::Reconnecting).unwrap();
    s = s.transition_to(SessionState::Streaming).unwrap();
    s = s.transition_to(SessionState::Revoked).unwrap();

    // Revoked session must never reconnect or re-stream directly.
    assert!(s.transition_to(SessionState::Connecting).is_err());
    assert!(s.transition_to(SessionState::Streaming).is_err());
    assert!(s.transition_to(SessionState::Reconnecting).is_err());

    // Only explicit reset/re-authorization is permitted.
    assert_eq!(
        s.transition_to(SessionState::Idle).unwrap(),
        SessionState::Idle
    );
}

#[test]
fn protocol_version_negotiation_handles_overlap_and_rejects_mismatches() {
    let host = ProtocolCompatibilityRange::new(
        ProtocolVersion::parse("1.0.0").unwrap(),
        ProtocolVersion::parse("1.2.0").unwrap(),
    )
    .unwrap();
    let client = ProtocolCompatibilityRange::new(
        ProtocolVersion::parse("1.1.0").unwrap(),
        ProtocolVersion::parse("1.3.0").unwrap(),
    )
    .unwrap();

    let decision = negotiate_protocol_compatibility(host, client).unwrap();
    assert_eq!(decision.negotiated_version, ProtocolVersion::new(1, 2, 0));
    assert!(!decision.exact_match);

    let incompatible = ProtocolCompatibilityRange::new(
        ProtocolVersion::new(2, 0, 0),
        ProtocolVersion::new(2, 1, 0),
    )
    .unwrap();
    let mismatch = negotiate_protocol_compatibility(host, incompatible).unwrap_err();
    assert_eq!(mismatch.code(), EngineErrorCode::ProtocolMismatch);
}

#[test]
fn capabilities_and_adapter_boundaries_preserve_compatibility_and_gpl_gate() {
    let sunshine = GamingSunshineAdapter::with_executable(None);
    let sun_caps = sunshine.capabilities();
    assert_eq!(sun_caps.engine_id, EngineId::Sunshine);
    assert!(sun_caps.supports_hdr10);
    assert!(sun_caps
        .validate_requested_profile(1920, 1080, 60, 10_000, true)
        .is_ok());
    assert_eq!(
        sun_caps
            .validate_requested_profile(3840, 2160, 240, 10_000, false)
            .unwrap_err()
            .code(),
        EngineErrorCode::CapabilityUnsupported
    );

    let desktop = DesktopNexaAdapter::with_executable(None);
    let desk_caps = desktop.capabilities();
    assert!(!desk_caps.supports_hdr10);
    assert!(!desk_caps.supports_audio_capture);
    assert!(desk_caps
        .validate_requested_profile(1920, 1080, 60, 10_000, true)
        .is_err());

    let ctrl = StaticProcessController {
        running_sunshine: vec![13380],
    };
    let mut reg = OwnershipRegistry::default();
    assert_eq!(
        sunshine.lifecycle(&ctrl, &reg, Some("192.0.2.1")),
        EngineLifecycle::Degraded
    );
    assert_eq!(
        EngineLifecycle::from_health_probe(
            nexadesk_host_manager::EngineHealth::Healthy,
            Some(13380),
            true
        ),
        EngineLifecycle::Running
    );
    assert_eq!(
        EngineLifecycle::from_health_probe(
            nexadesk_host_manager::EngineHealth::NotRunning,
            None,
            false
        ),
        EngineLifecycle::Unsupported
    );

    let native_gate = NativeStreamingEngineBoundary::gated_default();
    assert_eq!(
        native_gate.licensing_boundary(),
        ComponentDistributionBoundary::BlockedPendingGplReview
    );
    let err = native_gate.start(&ctrl, &mut reg, None).unwrap_err();
    assert_eq!(err.code, ErrorCode::PermissionDenied);
    assert!(err.message.contains("GPL-3.0-only"));
}

#[test]
fn component_catalog_flags_blocked_and_excluded_components_honestly() {
    let catalog = nexadesk_component_catalog();
    let sunshine = catalog
        .iter()
        .find(|c| c.component_id == "SunshineStream/Sunshine")
        .unwrap();
    assert_eq!(
        sunshine.boundary,
        ComponentDistributionBoundary::SeparateProcessGpl
    );
    assert!(!sunshine.license_review_approved);

    let moonlight_c = catalog
        .iter()
        .find(|c| c.component_id == "moonlight-stream/moonlight-common-c")
        .unwrap();
    assert_eq!(
        moonlight_c.boundary,
        ComponentDistributionBoundary::BlockedPendingGplReview
    );

    let virtual_hid = catalog
        .iter()
        .find(|c| c.component_id == "LizardByte/libvirtualhid")
        .unwrap();
    assert!(virtual_hid.excluded_from_production);

    // Ensure EngineError -> HostError conversion never leaks recoverable vs fatal mismatch.
    let host_err: HostError = EngineError::Timeout {
        operation: "probe".to_string(),
    }
    .into();
    assert_eq!(host_err.code, ErrorCode::Timeout);
}
