use nexadesk_client_core::connectivity::{
    ClipboardSyncGate, ConnectivityError, ExtendedSessionPermissions, FileTransferAuthorizer,
    PowerActionController, PowerActionKind, QrPairingPayload, TrustedDeviceRecord,
    TrustedDeviceRegistry,
};
use nexadesk_client_core::{
    sha256_hex, CredentialStore, HostTransport, LocalPipeHostTransport, PairedCredential,
    PreferredModeStore, TransportConfig, TransportConnectionState,
};
use nexadesk_host_manager::{EngineMode, ErrorCode, IpcCommand, IpcRequest, PROTOCOL_VERSION};
use std::path::PathBuf;

#[test]
fn local_pipe_transport_is_not_simulated_and_reports_honest_connection_state() {
    let mut transport = LocalPipeHostTransport::new(
        r"\\.\pipe\nexadesk-nonexistent-test-pipe-999",
        TransportConfig {
            max_retries: 1,
            retry_backoff_ms: 5,
        },
    );
    assert!(!transport.is_simulated());
    assert_eq!(transport.state(), TransportConnectionState::Disconnected);

    let req = IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "t-real-1".to_string(),
        action: IpcCommand::GetHostStatus,
    };
    let err = transport
        .send(req)
        .expect_err("nonexistent pipe must never pretend to succeed");
    assert!(matches!(
        err.code,
        ErrorCode::Timeout | ErrorCode::IoError | ErrorCode::NotImplemented
    ));
    assert_eq!(transport.state(), TransportConnectionState::Failed);
}

#[test]
fn credential_and_preferred_mode_stores_persist_atomically_to_disk() {
    let dir = std::env::temp_dir().join(format!("nexadesk_client_persist_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cred_path = dir.join("creds.json");
    let mode_path = dir.join("modes.json");

    let fp = sha256_hex(b"host-cert-fp");
    let mut store = CredentialStore::default();
    store.save(PairedCredential {
        host_id: "win-1".to_string(),
        host_name: "WinHost".to_string(),
        host_fingerprint_sha256: fp.clone(),
        device_id: "moto-1".to_string(),
        session_token_hash_hex: sha256_hex(b"sec-token-1"),
        paired_at_secs: 1000,
        revoked: false,
    });
    store.save_to_file(&cred_path).expect("save credentials");

    let (reloaded, warn) = CredentialStore::load_from_file(&cred_path);
    assert!(warn.is_none());
    assert!(reloaded
        .verify_host_session("win-1", &fp, "sec-token-1")
        .is_ok());

    let mut modes = PreferredModeStore::default();
    modes.set_preference("moto-1", EngineMode::Gaming);
    modes.save_to_file(&mode_path).expect("save mode store");
    let (reloaded_modes, mwarn) = PreferredModeStore::load_from_file(&mode_path);
    assert!(mwarn.is_none());
    assert_eq!(
        reloaded_modes.get_preference("moto-1"),
        Some(EngineMode::Gaming)
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn phase6_qr_pairing_registry_file_transfer_clipboard_and_power_gates() {
    let fp = sha256_hex(b"host-tls-cert");
    let qr = QrPairingPayload {
        host_id: "win-host-01".to_string(),
        host_name: "DESKTOP-GAMING".to_string(),
        lan_ip: "10.179.80.12".to_string(),
        host_fingerprint_sha256: fp.clone(),
        challenge_id: "chg-qr-1".to_string(),
        nonce_hex: "deadbeef01".to_string(),
        expires_at_secs: 2000,
    };
    let uri = qr.to_pairing_uri().expect("valid QR payload");
    assert!(!uri.contains("pin="));
    assert!(!uri.contains("secret="));

    let parsed = QrPairingPayload::parse_pairing_uri(&uri, 1500).expect("valid parse");
    assert_eq!(parsed, qr);
    assert_eq!(
        QrPairingPayload::parse_pairing_uri(&uri, 2001),
        Err(ConnectivityError::ChallengeExpired)
    );

    // Reject SSRF/public/secret-bearing QR URIs
    assert!(QrPairingPayload::parse_pairing_uri("nexadesk-pair://v1?ip=8.8.8.8", 1500).is_err());
    assert!(QrPairingPayload::parse_pairing_uri(&format!("{uri}&pin=1234"), 1500).is_err());

    // Registry + Folder-scoped file transfer + integrity + traversal prevention
    let dir = std::env::temp_dir().join(format!("nexadesk_phase6_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shared_dir = dir.join("SharedSaves");
    std::fs::create_dir_all(&shared_dir).unwrap();
    let allowed_file = shared_dir.join("save.dat");
    let escaped = shared_dir.join("..").join("secret.txt");

    let mut reg = TrustedDeviceRegistry::default();
    reg.register(TrustedDeviceRecord {
        device_id: "moto-g34".to_string(),
        device_name: "Moto G34".to_string(),
        platform: "android".to_string(),
        host_id: "win-host-01".to_string(),
        paired_at_secs: 1000,
        last_seen_secs: 1000,
        expires_at_secs: Some(5000),
        revoked: false,
        permissions: ExtendedSessionPermissions {
            view: true,
            input: true,
            audio: true,
            files: true,
            clipboard: false,
            gamepad: true,
            system_actions: false,
        },
        allowed_folders: vec![shared_dir.clone()],
    });

    assert!(FileTransferAuthorizer::authorize_path(&reg, "moto-g34", &allowed_file, 1500).is_ok());
    assert_eq!(
        FileTransferAuthorizer::authorize_path(&reg, "moto-g34", &escaped, 1500),
        Err(ConnectivityError::PathOutsideGrantedFolders)
    );
    assert_eq!(
        FileTransferAuthorizer::authorize_path(
            &reg,
            "moto-g34",
            &PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts"),
            1500
        ),
        Err(ConnectivityError::PathOutsideGrantedFolders)
    );
    let data = b"nexadesk-integrity-payload";
    assert!(FileTransferAuthorizer::verify_file_sha256(data, &sha256_hex(data)).is_ok());
    assert_eq!(
        FileTransferAuthorizer::verify_file_sha256(data, "0".repeat(64).as_str()),
        Err(ConnectivityError::IntegrityMismatch)
    );

    // Clipboard opt-in gate
    let mut clip = ClipboardSyncGate::default();
    assert!(!clip.opt_in_enabled);
    assert_eq!(
        clip.authorize_sync(&reg, "moto-g34", "hello", 1500),
        Err(ConnectivityError::PermissionDenied)
    );
    clip.opt_in_enabled = true;
    // Still denied while device clipboard permission is false
    assert_eq!(
        clip.authorize_sync(&reg, "moto-g34", "hello", 1500),
        Err(ConnectivityError::PermissionDenied)
    );

    // Allowlisted power action requires system_actions permission + 2-step confirmation
    let mut pwr = PowerActionController::default();
    assert_eq!(
        pwr.request_confirmation(&reg, "moto-g34", PowerActionKind::RestartHost, 1500),
        Err(ConnectivityError::PermissionDenied)
    );
    reg.devices
        .get_mut("moto-g34")
        .unwrap()
        .permissions
        .system_actions = true;
    let tok = pwr
        .request_confirmation(&reg, "moto-g34", PowerActionKind::RestartHost, 1500)
        .expect("token issued");
    assert_eq!(
        pwr.confirm_and_authorize(&reg, "moto-g34", &tok, 1510),
        Ok(PowerActionKind::RestartHost)
    );
    // Replay rejected
    assert_eq!(
        pwr.confirm_and_authorize(&reg, "moto-g34", &tok, 1511),
        Err(ConnectivityError::InvalidOrUsedConfirmation)
    );

    // Revocation immediately blocks operations
    assert!(reg.revoke_device("moto-g34"));
    assert_eq!(
        FileTransferAuthorizer::authorize_path(&reg, "moto-g34", &allowed_file, 1520),
        Err(ConnectivityError::DeviceRevokedOrExpired)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn local_pipe_transport_and_authenticated_client_roundtrip_over_windows_pipe() {
    use nexadesk_client_core::AuthenticatedHostClient;
    use nexadesk_host_manager::ipc::serve_pipe_loop;
    use nexadesk_host_manager::{
        CapabilityProbe, CapabilityStatus, DesktopNexaAdapter, EngineCapabilitySummary,
        EngineHealth, GamingSunshineAdapter, HostError, HostManager, HostState,
        ManagedProcessRecord, ProcessController, ProcessIdentity, WindowsCapabilityReport,
    };
    use std::collections::BTreeMap;
    use std::path::Path;

    struct NoopProc;
    impl ProcessController for NoopProc {
        fn spawn_detached(
            &self,
            _exe: &Path,
            _wd: &Path,
            _args: &[String],
        ) -> Result<ManagedProcessRecord, HostError> {
            Err(HostError::new(ErrorCode::NotImplemented, "mock"))
        }
        fn is_pid_alive(&self, _pid: u32) -> bool {
            false
        }
        fn find_running_by_name(&self, _stem: &str) -> Vec<u32> {
            Vec::new()
        }
        fn query_process_identity(&self, _pid: u32) -> Option<ProcessIdentity> {
            None
        }
        fn terminate_owned(&self, _record: &ManagedProcessRecord) -> Result<(), HostError> {
            Ok(())
        }
    }

    struct StubProbe;
    impl CapabilityProbe for StubProbe {
        fn probe(&self, host_state: HostState) -> WindowsCapabilityReport {
            WindowsCapabilityReport {
                schema_version: "1.0.0".to_string(),
                platform: "windows".to_string(),
                os_version: "Windows 11 Test".to_string(),
                architecture: "x86_64".to_string(),
                host_state,
                cpu_logical_cores: 8,
                total_memory_mb: 16384,
                available_memory_mb: 8192,
                gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
                gpu_driver: Some("621.40".to_string()),
                gpu_vram_mb: Some(4096),
                nvenc_status: CapabilityStatus::Supported,
                dxgi_hdr_support: CapabilityStatus::Available,
                display_hdr_active: CapabilityStatus::Unavailable,
                display_count: Some(1),
                active_lan_adapter: Some("Wi-Fi".to_string()),
                active_lan_ip: Some("10.179.80.12".to_string()),
                wifi_band: Some("2.4 GHz".to_string()),
                wifi_link_mbps: Some("72.2".to_string()),
                firewall_profile: Some("Private".to_string()),
                firewall_private_rules_status: CapabilityStatus::Available,
                firewall_public_exposure_warning: false,
                sunshine_install_status: CapabilityStatus::Available,
                sunshine_running: false,
                vb_cable_status: CapabilityStatus::Available,
                audio_capture_endpoints: vec!["Speakers".to_string()],
                controller_backend_name: None,
                controller_backend_status: CapabilityStatus::Unavailable,
                controller_production_target: "Alia5/VIIPER".to_string(),
                engines: vec![EngineCapabilitySummary {
                    engine_id: "sunshine".to_string(),
                    version: "v2026".to_string(),
                    upstream_commit: "738edb64".to_string(),
                    mode: EngineMode::Gaming,
                    available: true,
                    health: EngineHealth::NotRunning,
                    capture: vec!["display".to_string()],
                    audio: vec!["virtual_sink".to_string()],
                    encoder_backends: vec!["hevc_nvenc".to_string()],
                    input: Vec::new(),
                    virtual_gamepad_backend: None,
                    virtual_gamepad_license_status: None,
                }],
                permissions: BTreeMap::new(),
                limitations: Vec::new(),
            }
        }
    }

    let pipe_name = format!(r"\\.\pipe\nexadesk-client-core-test-{}", std::process::id());
    let server_pipe = pipe_name.clone();
    let handle = std::thread::spawn(move || {
        let mut mgr = HostManager::new(
            Box::new(NoopProc),
            Box::new(StubProbe),
            GamingSunshineAdapter::with_executable(None),
            DesktopNexaAdapter::with_executable(None),
        );
        serve_pipe_loop(&server_pipe, None, &mut mgr, None)
    });

    let transport = LocalPipeHostTransport::new(
        &pipe_name,
        TransportConfig {
            max_retries: 10,
            retry_backoff_ms: 25,
        },
    );
    let fp = sha256_hex(b"host-tls-fp");
    let mut store = CredentialStore::default();
    store.save(PairedCredential {
        host_id: "win-1".to_string(),
        host_name: "WinHost".to_string(),
        host_fingerprint_sha256: fp.clone(),
        device_id: "moto-g34".to_string(),
        session_token_hash_hex: sha256_hex(b"pipe-token"),
        paired_at_secs: 1000,
        revoked: false,
    });
    let mut client = AuthenticatedHostClient::new(transport);
    assert!(!client.transport.is_simulated());

    // Wrong token must fail locally before touching the pipe
    let unauth = client
        .dispatch_authenticated(
            &store,
            "win-1",
            &fp,
            "wrong-token",
            IpcCommand::GetHostStatus,
        )
        .expect_err("wrong token rejected");
    assert_eq!(unauth.code, ErrorCode::UnauthorizedCaller);

    // Valid token roundtrips over live Windows Named Pipe
    let status_resp = client
        .dispatch_authenticated(
            &store,
            "win-1",
            &fp,
            "pipe-token",
            IpcCommand::GetHostStatus,
        )
        .expect("LocalPipeHostTransport should talk cleanly to serve_pipe_loop");
    assert!(status_resp.ok);
    assert_eq!(
        client.transport.state(),
        TransportConnectionState::Connected
    );

    let desktop_resp = client
        .dispatch_authenticated(&store, "win-1", &fp, "pipe-token", IpcCommand::StartDesktop)
        .expect("desktop command still returns structured IPC response");
    assert!(!desktop_resp.ok);
    assert_eq!(
        desktop_resp.error.as_ref().map(|e| e.code),
        Some(ErrorCode::NotImplemented)
    );

    let shut_resp = client
        .dispatch_authenticated(
            &store,
            "win-1",
            &fp,
            "pipe-token",
            IpcCommand::ShutdownManager,
        )
        .expect("shutdown response");
    assert!(shut_resp.ok);
    handle.join().unwrap().unwrap();
}
