use nexadesk_client_core::{sha256_hex, MockHostTransport, PairedCredential, SessionEvent};
use nexadesk_controller_core::{
    ControllerCapacityError, NormalizedControllerState, RawControllerInput, TransportKind,
};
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

#[test]
fn macos_coordinator_persists_state_atomically_and_enforces_8_slot_limit() {
    let dir = std::env::temp_dir().join(format!("nexadesk_macos_persist_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let mut coord = MacOsClientCoordinator::new(MockHostTransport::default());
    coord
        .preferences
        .set_preference("mbp-m3", EngineMode::Gaming);
    coord.credentials.save(PairedCredential {
        host_id: "win-1".to_string(),
        host_name: "WinHost".to_string(),
        host_fingerprint_sha256: sha256_hex(b"cert-1"),
        device_id: "mbp-m3".to_string(),
        session_token_hash_hex: sha256_hex(b"secret-tok"),
        paired_at_secs: 100,
        revoked: false,
    });

    for idx in 0..8u8 {
        assert_eq!(
            coord.try_register_macos_controller(
                &format!("pad-{idx}"),
                &format!("MacPad {idx}"),
                TransportKind::Bluetooth,
                "mbp-m3",
            ),
            Ok(idx)
        );
    }
    assert_eq!(
        coord.try_register_macos_controller(
            "pad-9",
            "MacPad 9",
            TransportKind::Bluetooth,
            "mbp-m3",
        ),
        Err(ControllerCapacityError::SlotsFull)
    );

    coord.save_state_to_dir(&dir).expect("atomic macos save");
    let mut restored = MacOsClientCoordinator::new(MockHostTransport::default());
    let warnings = restored.load_state_from_dir(&dir);
    assert!(warnings.is_empty());
    assert_eq!(restored.effective_mode("mbp-m3", None), EngineMode::Gaming);
    assert!(restored
        .credentials
        .verify_host_session("win-1", &sha256_hex(b"cert-1"), "secret-tok")
        .is_ok());

    let _ = std::fs::remove_dir_all(&dir);
}
