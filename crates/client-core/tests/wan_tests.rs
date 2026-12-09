use nexadesk_client_core::connectivity::{
    ExtendedSessionPermissions, TrustedDeviceRecord, TrustedDeviceRegistry,
};
use nexadesk_client_core::wan::{
    authorize_wan_session, evaluate_wan_stream_health, validate_wan_overlay_ip,
    PeerIdentityAssertion, TailscaleOverlayProvider, TunnelConnectOutcome, WanError,
    WanTunnelProvider,
};
use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, PROTOCOL_VERSION,
};
use nexadesk_host_manager::model::{HostState, WindowsCapabilityReport};
use nexadesk_host_manager::process::OsProcessController;
use nexadesk_host_manager::wan::{
    classify_ip_scope, classify_nat_indicator, compute_latency_summary, estimated_gb_for_duration,
    estimated_gb_per_hour, mask_ip_for_logs, mask_ipv4_for_logs, DataCapStatus, NatClassification,
    NetworkScope, StreamingMode, TunnelRouteType, WanConnectionState, WanHostPolicy,
    WanProfilePreset, WanStreamProfile,
};
use nexadesk_host_manager::{DesktopNexaAdapter, GamingSunshineAdapter, HostManager};
use std::collections::BTreeMap;

struct DummyProbe;
impl CapabilityProbe for DummyProbe {
    fn probe(&self, host_state: HostState) -> WindowsCapabilityReport {
        WindowsCapabilityReport {
            schema_version: "1.0".into(),
            platform: "windows".into(),
            os_version: "11".into(),
            architecture: "x86_64".into(),
            host_state,
            cpu_logical_cores: 8,
            total_memory_mb: 16209,
            available_memory_mb: 8000,
            gpu_name: Some("NVIDIA GeForce GTX 1650".into()),
            gpu_driver: Some("566.36".into()),
            gpu_vram_mb: Some(4096),
            nvenc_status: nexadesk_host_manager::CapabilityStatus::Available,
            dxgi_hdr_support: nexadesk_host_manager::CapabilityStatus::Supported,
            display_hdr_active: nexadesk_host_manager::CapabilityStatus::Unavailable,
            display_count: Some(1),
            active_lan_adapter: Some("Wi-Fi".into()),
            active_lan_ip: Some("192.168.1.25".into()),
            wifi_band: Some("5 GHz".into()),
            wifi_link_mbps: Some("300".into()),
            firewall_profile: Some("Private".into()),
            firewall_private_rules_status: nexadesk_host_manager::CapabilityStatus::Available,
            firewall_public_exposure_warning: false,
            sunshine_install_status: nexadesk_host_manager::CapabilityStatus::Available,
            sunshine_running: false,
            vb_cable_status: nexadesk_host_manager::CapabilityStatus::Available,
            audio_capture_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".into()],
            controller_backend_name: None,
            controller_backend_status: nexadesk_host_manager::CapabilityStatus::Unavailable,
            controller_production_target: "VIIPER".into(),
            engines: Vec::new(),
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

#[test]
fn streaming_modes_keep_usb_and_local_wifi_offline_capable() {
    assert!(StreamingMode::UsbWired.must_work_offline());
    assert!(StreamingMode::LocalWifi.must_work_offline());
    assert!(!StreamingMode::SecureWan.must_work_offline());
    assert!(StreamingMode::SecureWan.requires_internet());
}

#[test]
fn wan_tunnel_parses_tailscale_direct_relay_unreachable_and_enforces_security_gates() {
    let key_direct = "nodekey:0123456789abcdef0123456789abcdef";
    let key_relay = "nodekey:fedcba9876543210fedcba9876543210";
    let key_v6 = "nodekey:aaaa1111bbbb2222cccc3333dddd4444";
    let key_expired = "nodekey:99998888777766665555444433332222";
    let sample_ts = format!(
        r#"{{
      "BackendState": "Running",
      "Self": {{
        "PublicKey": "nodekey:self0000111122223333444455556666",
        "TailscaleIPs": ["100.88.10.2", "fd7a:115c:a1e0::2"],
        "Online": true
      }},
      "Peer": {{
        "host-direct": {{
          "ID": "n100",
          "HostName": "win-host-pc",
          "PublicKey": "{key_direct}",
          "TailscaleIPs": ["100.88.10.10", "fd7a:115c:a1e0::10"],
          "Online": true,
          "Expired": false,
          "CurAddr": "49.205.12.88:41641",
          "Relay": "blr"
        }},
        "host-relay": {{
          "ID": "n101",
          "HostName": "win-relay-pc",
          "PublicKey": "{key_relay}",
          "TailscaleIPs": ["100.88.10.11"],
          "Online": true,
          "Expired": false,
          "CurAddr": "",
          "Relay": "sin"
        }},
        "host-v6-only": {{
          "ID": "n102",
          "HostName": "win-v6-pc",
          "PublicKey": "{key_v6}",
          "TailscaleIPs": ["fd7a:115c:a1e0::42"],
          "Online": true,
          "Expired": false,
          "CurAddr": "[2001:db8::1]:41641",
          "Relay": "bom"
        }},
        "host-no-key": {{
          "ID": "n103",
          "HostName": "win-unauth-pc",
          "TailscaleIPs": ["100.88.10.13"],
          "Online": true,
          "Expired": false,
          "CurAddr": "49.205.12.90:41641"
        }},
        "host-expired": {{
          "ID": "n104",
          "HostName": "win-expired-pc",
          "PublicKey": "{key_expired}",
          "TailscaleIPs": ["100.88.10.14"],
          "Online": true,
          "Expired": true,
          "CurAddr": "",
          "Relay": "sin"
        }},
        "host-offline": {{
          "ID": "n105",
          "HostName": "win-down-pc",
          "PublicKey": "nodekey:dddd0000111122223333444455556666",
          "TailscaleIPs": ["100.88.10.12"],
          "Online": false,
          "Expired": false,
          "CurAddr": "",
          "Relay": ""
        }}
      }}
    }}"#
    );

    let mut provider =
        TailscaleOverlayProvider::from_status_json(&sample_ts).expect("valid status");
    assert!(provider.is_available());

    // Direct peer-to-peer route requires matching cryptographic PublicKey
    let direct = provider
        .connect_to_peer(key_direct, "100.88.10.10")
        .expect("authenticated direct peer connects");
    assert_eq!(direct.route_type, TunnelRouteType::DirectPeerToPeer);
    assert_eq!(direct.connection_state, WanConnectionState::ConnectedDirect);
    assert_eq!(direct.status_message, "Direct connection established.");
    assert!(direct.peer_authorized);

    // Valid IPv6 overlay peer (Tailscale fd7a:115c:a1e0::/48) is accepted & NOT misclassified!
    let v6_direct = provider
        .connect_to_authenticated_peer(
            "fd7a:115c:a1e0::42",
            &PeerIdentityAssertion {
                expected_public_key: key_v6.to_string(),
                expected_peer_id: Some("n102".to_string()),
                require_running_backend: true,
            },
        )
        .expect("authenticated IPv6 overlay peer connects");
    assert_eq!(v6_direct.route_type, TunnelRouteType::DirectPeerToPeer);
    assert_eq!(v6_direct.overlay_ip, "fd7a:115c:a1e0::42");

    // Wrong PublicKey at valid 100.64.0.0/10 IP MUST fail cryptographic peer authentication
    assert!(matches!(
        provider.connect_to_peer("nodekey:ffffffffffffffffffffffffffffffff", "100.88.10.10"),
        Err(WanError::PeerIdentityMismatch { .. })
    ));

    // Peer in 100.64.0.0/10 lacking cryptographic PublicKey MUST be rejected
    assert!(matches!(
        provider.connect_to_peer(key_direct, "100.88.10.13"),
        Err(WanError::UnauthenticatedPeer(_))
    ));

    // Expired node key MUST be rejected
    assert_eq!(
        provider.connect_to_peer(key_expired, "100.88.10.14"),
        Err(WanError::PeerKeyExpiredOrUnauthorized)
    );

    // Encrypted relay fallback when UDP CurAddr unavailable
    let relayed = provider
        .connect_to_peer(key_relay, "100.88.10.11")
        .expect("relay fallback connects");
    assert_eq!(relayed.route_type, TunnelRouteType::EncryptedRelay);
    assert_eq!(
        relayed.connection_state,
        WanConnectionState::ConnectedRelayed
    );
    assert_eq!(relayed.status_message, "Relay connection in use.");

    // Offline peer fails honestly
    assert_eq!(
        provider.connect_to_peer("nodekey:dddd0000111122223333444455556666", "100.88.10.12"),
        Err(WanError::RouteUnreachable)
    );

    // Public unencrypted raw IPv4 and IPv6 rejected; Tailscale IPv6 ULA accepted
    assert!(validate_wan_overlay_ip("fd7a:115c:a1e0::42").is_ok());
    assert!(matches!(
        validate_wan_overlay_ip("2001:4860:4860::8888"),
        Err(WanError::PublicRawIpRequiresEncryptedOverlay(_))
    ));
    assert!(matches!(
        validate_wan_overlay_ip("fe80::1"),
        Err(WanError::PublicRawIpRequiresEncryptedOverlay(_))
    ));
    assert!(matches!(
        validate_wan_overlay_ip("49.205.12.88"),
        Err(WanError::PublicRawIpRequiresEncryptedOverlay(_))
    ));
    assert!(matches!(
        validate_wan_overlay_ip("192.168.1.10"),
        Err(WanError::PublicRawIpRequiresEncryptedOverlay(_))
    ));

    // Security gates: disabled by default + unauthorized/revoked rejection
    let mut policy = WanHostPolicy::default();
    let mut reg = TrustedDeviceRegistry::default();
    reg.register(TrustedDeviceRecord {
        device_id: "moto-g34".into(),
        device_name: "Moto G34 5G".into(),
        platform: "android".into(),
        host_id: "win-host-pc".into(),
        paired_at_secs: 100,
        last_seen_secs: 100,
        expires_at_secs: Some(5000),
        revoked: false,
        permissions: ExtendedSessionPermissions::default(),
        allowed_folders: Vec::new(),
    });

    assert_eq!(
        authorize_wan_session(
            StreamingMode::SecureWan,
            &policy,
            &reg,
            "moto-g34",
            &direct,
            200
        ),
        Err(WanError::RemoteAccessDisabledByDefault)
    );

    policy.remote_access_enabled = true;
    assert_eq!(
        authorize_wan_session(
            StreamingMode::LocalWifi,
            &policy,
            &reg,
            "moto-g34",
            &direct,
            200
        ),
        Err(WanError::ModeMismatchRequiresSecureWan)
    );
    assert_eq!(
        authorize_wan_session(
            StreamingMode::SecureWan,
            &policy,
            &reg,
            "unknown-dev",
            &direct,
            200
        ),
        Err(WanError::UnauthorizedOrRevokedDevice)
    );
    assert_eq!(
        authorize_wan_session(
            StreamingMode::SecureWan,
            &policy,
            &reg,
            "moto-g34",
            &direct,
            200
        ),
        Ok(WanConnectionState::ConnectedDirect)
    );

    // Spoofed outcome without peer authorization fails authorize_wan_session
    let spoofed = TunnelConnectOutcome {
        peer_authorized: false,
        ..direct.clone()
    };
    assert!(matches!(
        authorize_wan_session(
            StreamingMode::SecureWan,
            &policy,
            &reg,
            "moto-g34",
            &spoofed,
            200
        ),
        Err(WanError::UnauthenticatedPeer(_))
    ));

    // Revocation immediately locks out remote device
    assert!(reg.revoke_device("moto-g34"));
    assert_eq!(
        authorize_wan_session(
            StreamingMode::SecureWan,
            &policy,
            &reg,
            "moto-g34",
            &direct,
            200
        ),
        Err(WanError::UnauthorizedOrRevokedDevice)
    );

    // Real Tailscale 1.106.4 NeedsLogin output must report unavailable cleanly (never falsely online)
    let needs_login_json = r#"{
      "BackendState": "NeedsLogin",
      "AuthURL": "https://login.tailscale.com/a/example",
      "Self": { "HostName": "DESKTOP-IRV97TL", "Online": false, "TailscaleIPs": [] },
      "Peer": {}
    }"#;
    let needs_login_prov =
        TailscaleOverlayProvider::from_status_json(needs_login_json).expect("parses NeedsLogin");
    assert!(!needs_login_prov.is_available());

    assert_eq!(provider.disconnect(), WanConnectionState::Disconnected);
}

#[test]
fn wan_data_consumption_formula_and_adaptive_stepdown_protect_mobile_data() {
    assert_eq!(estimated_gb_per_hour(3_000), 1.35);
    assert_eq!(estimated_gb_per_hour(5_000), 2.25);
    assert_eq!(estimated_gb_per_hour(10_000), 4.5);
    assert_eq!(estimated_gb_for_duration(5_000, 1800), 1.125);

    let hq = WanStreamProfile::from_preset(WanProfilePreset::HighQuality);
    let step1 =
        evaluate_wan_stream_health(&hq, true, Some(2.0), 1.7, Some(32.0), Some(2.5), Some(8.0));
    assert!(step1.stepped_down);
    assert_eq!(step1.recommended_profile.preset, WanProfilePreset::Balanced);
    assert_eq!(step1.data_cap_status, DataCapStatus::WarningNearCap);

    let step2 = evaluate_wan_stream_health(
        &step1.recommended_profile,
        true,
        Some(2.0),
        2.1,
        Some(30.0),
        Some(3.0),
        Some(4.0),
    );
    assert!(step2.stepped_down);
    assert_eq!(
        step2.recommended_profile.preset,
        WanProfilePreset::MobileSaver
    );
    assert_eq!(step2.data_cap_status, DataCapStatus::CapExceeded);
}

#[test]
fn wan_diagnostics_mask_public_ips_classify_nat_and_compute_honest_quantiles() {
    assert_eq!(mask_ipv4_for_logs("203.0.113.77"), "203.0.x.x");
    assert_eq!(mask_ipv4_for_logs("100.77.14.9"), "100.77.14.9");
    assert_eq!(mask_ipv4_for_logs("192.168.1.40"), "192.168.1.40");
    assert_eq!(mask_ip_for_logs("2001:4860:4860::8888"), "2001:4860:x:x::");
    assert_eq!(mask_ip_for_logs("fd7a:115c:a1e0::42"), "fd7a:115c:a1e0::42");

    assert_eq!(classify_ip_scope("100.77.14.9"), NetworkScope::OverlayCgnat);
    assert_eq!(
        classify_ip_scope("fd7a:115c:a1e0::42"),
        NetworkScope::OverlayCgnat
    );
    assert_eq!(classify_ip_scope("192.168.1.40"), NetworkScope::LocalLan);
    assert_eq!(classify_ip_scope("fe80::1"), NetworkScope::LocalLan);
    assert_eq!(classify_ip_scope("49.205.12.88"), NetworkScope::RemoteWan);
    assert_eq!(
        classify_ip_scope("2001:4860:4860::8888"),
        NetworkScope::RemoteWan
    );
    assert_eq!(classify_ip_scope("0.0.0.0"), NetworkScope::Offline);

    assert_eq!(
        classify_nat_indicator("192.168.1.10", Some("100.64.5.12"), true),
        NatClassification::CarrierGradeNat
    );
    assert_eq!(
        classify_nat_indicator("192.168.1.10", None, true),
        NatClassification::DoubleNatOrSymmetricSuspected
    );

    let empty = compute_latency_summary(&[], 0);
    assert_eq!(empty.avg_ms, None);
    assert_eq!(empty.packet_loss_pct, None);

    let stats = compute_latency_summary(&[18.0, 22.0, 20.0, 40.0], 5);
    assert_eq!(stats.sample_count, 4);
    assert_eq!(stats.avg_ms, Some(25.0));
    assert_eq!(stats.median_ms, Some(21.0));
    assert_eq!(stats.max_ms, Some(40.0));
    assert_eq!(stats.packet_loss_pct, Some(20.0));
    assert!(stats.jitter_ms.is_some());
}

#[test]
fn host_manager_ipc_exposes_disabled_by_default_wan_controls_and_read_only_diagnostics() {
    let mut mgr = HostManager::new(
        Box::new(OsProcessController),
        Box::new(DummyProbe),
        GamingSunshineAdapter::with_executable(None),
        DesktopNexaAdapter::default(),
    );
    let caller = CallerContext {
        is_local: true,
        same_user_sid: true,
        peer_pid: Some(100),
    };

    let req_policy = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.into(),
        request_id: "wan-1".into(),
        action: IpcCommand::GetWanPolicy,
    })
    .unwrap();
    let resp1 = handle_ipc_frame(&req_policy, caller, &mut mgr);
    assert!(resp1.ok);
    assert_eq!(resp1.result.unwrap()["remote_access_enabled"], false);

    let req_diag = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.into(),
        request_id: "wan-2".into(),
        action: IpcCommand::GetWanDiagnostics,
    })
    .unwrap();
    let resp2 = handle_ipc_frame(&req_diag, caller, &mut mgr);
    assert!(resp2.ok);
    assert_eq!(
        resp2.result.unwrap()["sunshine_web_ui_locked_localhost"],
        true
    );

    let req_enable = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.into(),
        request_id: "wan-3".into(),
        action: IpcCommand::SetWanRemoteAccess(true),
    })
    .unwrap();
    let resp3 = handle_ipc_frame(&req_enable, caller, &mut mgr);
    assert!(resp3.ok);
    assert_eq!(resp3.result.unwrap()["remote_access_enabled"], true);

    let req_disc = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.into(),
        request_id: "wan-4".into(),
        action: IpcCommand::DisconnectWanSession,
    })
    .unwrap();
    let resp4 = handle_ipc_frame(&req_disc, caller, &mut mgr);
    assert!(resp4.ok);
    assert!(resp4.result.unwrap()["active_wan_session_id"].is_null());
}
