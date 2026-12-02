use nexadesk_client_core::{MockHostTransport, SessionEvent};
use nexadesk_controller_core::{NormalizedControllerState, RawControllerInput, TransportKind};
use nexadesk_host_manager::{EngineMode, SessionPermissions};
use nexadesk_macos_client_lib::{probe_macos_runtime_honesty, MacOsClientCoordinator};

#[test]
fn macos_client_honesty_report_and_desktop_first_lifecycle() {
    let runtime = probe_macos_runtime_honesty();
    assert!(!runtime.apple_hardware_verified);
    if !cfg!(target_os = "macos") {
        assert!(!runtime.running_on_macos);
    }

    let mut coord = MacOsClientCoordinator::new(MockHostTransport::default());
    assert_eq!(coord.effective_mode("mbp-14", None), EngineMode::Desktop);

    coord
        .register_macos_controller("gc-1", "Xbox BT Mac", TransportKind::Bluetooth, "mbp-14")
        .to_string();
    // MacBook with hardware keyboard retains Desktop default unless overridden cleanly.
    assert_eq!(coord.effective_mode("mbp-14", None), EngineMode::Desktop);
    assert_eq!(
        coord.effective_mode("mbp-14", Some(EngineMode::Gaming)),
        EngineMode::Gaming
    );

    coord.session.apply(SessionEvent::BeginDiscovery).unwrap();
    coord.session.apply(SessionEvent::HostConnected).unwrap();
    coord
        .session
        .apply(SessionEvent::BeginAuthentication)
        .unwrap();
    coord
        .session
        .apply(SessionEvent::AuthenticatedReady)
        .unwrap();
    coord
        .session
        .apply(SessionEvent::RequestStartMode(EngineMode::Desktop))
        .unwrap();
    coord
        .session
        .apply(SessionEvent::ModeStreamStarted(EngineMode::Desktop))
        .unwrap();
    assert!(coord.session.is_streaming_input_authorized());

    // Simulate held trigger/stick input on registered controller, then verify disconnect zeroes it.
    let active_raw = RawControllerInput {
        left_x: 0.9,
        right_trigger: 0.8,
        ..Default::default()
    };
    let perms = SessionPermissions {
        view: true,
        input: true,
        audio: true,
    };
    coord
        .controllers
        .process_input("gc-1", &active_raw, &coord.session, &perms)
        .unwrap();

    coord.disconnect_cleanly();
    assert!(!coord.session.is_streaming_input_authorized());
    assert_eq!(
        coord.controllers.get("gc-1").unwrap().state,
        NormalizedControllerState::neutral()
    );
}
