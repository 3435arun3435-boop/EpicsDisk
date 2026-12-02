use nexadesk_client_core::{
    compute_pairing_proof, resolve_client_mode, sha256_hex, validate_target_ipv4,
    verify_pairing_response, AuthenticatedHostClient, ClientDeviceClass, ClientSessionState,
    ClientSessionStateMachine, CredentialStore, DeviceIdentity, DiscoveryError, HostTransport,
    MockHostTransport, ModeSelectionInput, PairingChallenge, PairingError, PreferredModeStore,
    SessionEvent,
};
use nexadesk_host_manager::{EngineMode, ErrorCode, IpcCommand, SessionPermissions};

#[test]
fn client_mode_precedence_honors_manual_override_and_saved_preference() {
    let mut store = PreferredModeStore::default();
    let phone_input = ModeSelectionInput {
        device_id: "moto-g34-01".to_string(),
        device_class: ClientDeviceClass::AndroidPhone,
        has_touch: true,
        has_hardware_keyboard: false,
        has_pointer: false,
        controller_connected: false,
        active_session_mode: None,
        user_manual_override: None,
    };
    assert_eq!(
        resolve_client_mode(&phone_input, &store),
        EngineMode::Gaming
    );

    store.set_preference("moto-g34-01", EngineMode::Desktop);
    assert_eq!(
        resolve_client_mode(&phone_input, &store),
        EngineMode::Desktop
    );

    let mut overridden = phone_input.clone();
    overridden.user_manual_override = Some(EngineMode::Gaming);
    assert_eq!(resolve_client_mode(&overridden, &store), EngineMode::Gaming);

    let mac_input = ModeSelectionInput {
        device_id: "mbp-14".to_string(),
        device_class: ClientDeviceClass::MacOsDesktop,
        has_touch: false,
        has_hardware_keyboard: true,
        has_pointer: true,
        controller_connected: false,
        active_session_mode: None,
        user_manual_override: None,
    };
    assert_eq!(resolve_client_mode(&mac_input, &store), EngineMode::Desktop);
}

#[test]
fn discovery_validation_rejects_wildcard_loopback_and_unapproved_public_ip() {
    assert_eq!(
        validate_target_ipv4("0.0.0.0", false),
        Err(DiscoveryError::WildcardDisallowed)
    );
    assert_eq!(
        validate_target_ipv4("127.0.0.1", false),
        Err(DiscoveryError::LoopbackDisallowedForRemoteClient)
    );
    assert!(validate_target_ipv4("10.227.248.12", false).is_ok());
    assert!(validate_target_ipv4("100.64.0.15", false).is_ok());
    assert!(matches!(
        validate_target_ipv4("8.8.8.8", false),
        Err(DiscoveryError::PublicInternetRequiresExplicitApproval(_))
    ));
}

#[test]
fn pairing_challenge_enforces_expiry_replay_protection_and_revocation() {
    let fp = sha256_hex(b"host-cert-pub-demo");
    let dev = DeviceIdentity {
        device_id: "moto-g34-za22".to_string(),
        device_name: "Moto G34 5G".to_string(),
        platform: "android".to_string(),
    };
    let mut expired = PairingChallenge {
        challenge_id: "chg-1".to_string(),
        host_id: "win-desktop".to_string(),
        host_fingerprint_sha256: fp.clone(),
        nonce_hex: "aabbcc".to_string(),
        issued_at_secs: 100,
        expires_at_secs: 220,
        consumed: false,
    };
    let proof_exp = compute_pairing_proof("482910", &expired, &dev);
    assert_eq!(
        verify_pairing_response(&mut expired, "482910", &fp, &dev, &proof_exp, "tok", 221),
        Err(PairingError::Expired)
    );

    let mut chg = PairingChallenge {
        challenge_id: "chg-2".to_string(),
        host_id: "win-desktop".to_string(),
        host_fingerprint_sha256: fp.clone(),
        nonce_hex: "deadbeef".to_string(),
        issued_at_secs: 300,
        expires_at_secs: 420,
        consumed: false,
    };
    let bad_proof = compute_pairing_proof("000000", &chg, &dev);
    assert_eq!(
        verify_pairing_response(&mut chg, "482910", &fp, &dev, &bad_proof, "secret-1", 310),
        Err(PairingError::InvalidProof)
    );

    let good_proof = compute_pairing_proof("482910", &chg, &dev);
    let cred = verify_pairing_response(&mut chg, "482910", &fp, &dev, &good_proof, "secret-1", 315)
        .expect("valid pairing succeeds");
    // Replay must fail because challenge is consumed.
    assert_eq!(
        verify_pairing_response(&mut chg, "482910", &fp, &dev, &good_proof, "secret-2", 316),
        Err(PairingError::AlreadyConsumed)
    );

    let mut store = CredentialStore::default();
    store.save(cred);
    assert!(store
        .verify_host_session("win-desktop", &fp, "secret-1")
        .is_ok());
    assert_eq!(
        store.verify_host_session("win-desktop", &fp, "wrong-secret"),
        Err(PairingError::InvalidProof)
    );
    assert_eq!(
        store.verify_host_session("win-desktop", "wrong-fp", "secret-1"),
        Err(PairingError::FingerprintMismatch)
    );
    assert!(store.revoke("win-desktop"));
    assert_eq!(
        store.verify_host_session("win-desktop", &fp, "secret-1"),
        Err(PairingError::CredentialRevoked)
    );
}

#[test]
fn session_state_machine_and_authenticated_host_bridge_lifecycle() {
    let mut sm = ClientSessionStateMachine::default();
    assert_eq!(sm.state, ClientSessionState::Disconnected);
    assert!(sm
        .apply(SessionEvent::RequestStartMode(EngineMode::Gaming))
        .is_err());

    sm.apply(SessionEvent::BeginDiscovery).unwrap();
    sm.apply(SessionEvent::HostConnected).unwrap();
    sm.apply(SessionEvent::BeginAuthentication).unwrap();
    sm.apply(SessionEvent::AuthenticatedReady).unwrap();
    assert_eq!(sm.state, ClientSessionState::Ready);

    sm.apply(SessionEvent::RequestStartMode(EngineMode::Gaming))
        .unwrap();
    assert_eq!(sm.state, ClientSessionState::StartingGaming);
    sm.apply(SessionEvent::ModeStreamStarted(EngineMode::Gaming))
        .unwrap();
    assert_eq!(sm.state, ClientSessionState::GamingActive);
    assert!(sm.is_streaming_input_authorized());

    // Interrupting stream tears down inputs & haptics safely and enters Reconnecting.
    let interrupted = sm
        .apply(SessionEvent::ConnectionInterrupted(
            "Wi-Fi drop".to_string(),
        ))
        .unwrap();
    assert_eq!(interrupted.state, ClientSessionState::Reconnecting);
    assert!(interrupted.teardown_inputs_required);
    assert!(interrupted.stop_haptics_required);
    assert!(!sm.is_streaming_input_authorized());

    sm.apply(SessionEvent::ReconnectSucceeded(Some(EngineMode::Gaming)))
        .unwrap();
    assert_eq!(sm.state, ClientSessionState::GamingActive);

    // Pair credential and verify authenticated MockHostTransport dispatch (never faking live host).
    let fp = sha256_hex(b"host-fp");
    let dev = DeviceIdentity {
        device_id: "mac-1".to_string(),
        device_name: "MacBook Pro".to_string(),
        platform: "macos".to_string(),
    };
    let mut chg = PairingChallenge {
        challenge_id: "c1".to_string(),
        host_id: "h1".to_string(),
        host_fingerprint_sha256: fp.clone(),
        nonce_hex: "ff00".to_string(),
        issued_at_secs: 10,
        expires_at_secs: 130,
        consumed: false,
    };
    let proof = compute_pairing_proof("123456", &chg, &dev);
    let cred = verify_pairing_response(&mut chg, "123456", &fp, &dev, &proof, "tok-abc", 20)
        .expect("pair");
    let mut creds = CredentialStore::default();
    creds.save(cred);

    let mut client = AuthenticatedHostClient::new(MockHostTransport::default());
    assert!(client.transport.is_simulated());
    let start_resp = client
        .dispatch_authenticated(&creds, "h1", &fp, "tok-abc", IpcCommand::StartGaming)
        .unwrap();
    assert!(start_resp.ok);

    let desktop_resp = client
        .dispatch_authenticated(&creds, "h1", &fp, "tok-abc", IpcCommand::StartDesktop)
        .unwrap();
    assert!(!desktop_resp.ok);
    assert_eq!(desktop_resp.error.unwrap().code, ErrorCode::NotImplemented);

    let perm_resp = client
        .update_permissions(
            &creds,
            "h1",
            &fp,
            "tok-abc",
            SessionPermissions {
                view: true,
                input: false,
                audio: true,
            },
        )
        .unwrap();
    assert!(perm_resp.ok);

    // Token stored at rest must be SHA-256 hashed (never plaintext) and refused after revocation.
    let stored = creds.credentials.get("h1").expect("stored credential");
    assert_ne!(stored.session_token_hash_hex, "tok-abc");
    assert_eq!(stored.session_token_hash_hex, sha256_hex(b"tok-abc"));

    assert!(creds.revoke("h1"));
    assert!(client
        .dispatch_authenticated(&creds, "h1", &fp, "tok-abc", IpcCommand::StartGaming)
        .is_err());
    assert!(client
        .dispatch_authenticated(
            &creds,
            "h1",
            "mismatched-fp",
            "tok-abc",
            IpcCommand::StartGaming
        )
        .is_err());
}
