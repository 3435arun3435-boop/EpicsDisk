use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::gaming_profiles::{recommend_gaming_profile, GamingQualityPreset};
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, PROTOCOL_VERSION,
};
use nexadesk_host_manager::network_failover::{
    detect_vpn_provider, score_network_path, ConnectionState, NetworkFailoverController,
    NetworkPathCandidate, PathKind, PathQualityMetrics,
};
use nexadesk_host_manager::process::{ManagedProcessRecord, ProcessController, ProcessIdentity};
use nexadesk_host_manager::stutter::{classify_stutter_events, StutterCause, StutterHistory};
use nexadesk_host_manager::telemetry::{
    parse_nvidia_smi_telemetry_line, ClientOverlayMetrics, HostTelemetrySample, NetworkProbeSample,
    CLIENT_TELEMETRY_UNAVAILABLE,
};
use nexadesk_host_manager::{
    CapabilityStatus, DesktopNexaAdapter, EngineCapabilitySummary, EngineHealth, EngineMode,
    ErrorCode, GamingSunshineAdapter, HostError, HostManager, HostState, WindowsCapabilityReport,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn sample_host(vram_used: u64, vram_total: u64) -> HostTelemetrySample {
    HostTelemetrySample {
        timestamp_epoch_ms: 1_796_000_000_000,
        cpu_total_pct: Some(25.0),
        ram_used_mb: 8000,
        ram_total_mb: 16209,
        gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
        gpu_temp_c: Some(58.0),
        gpu_util_pct: Some(45),
        vram_util_pct: Some(30),
        nvenc_encoder_util_pct: Some(15),
        vram_used_mb: Some(vram_used),
        vram_total_mb: Some(vram_total),
        vram_pressure_pct: Some((vram_used as f32 / vram_total as f32) * 100.0),
        gpu_clock_mhz: Some(1560),
        gpu_power_w: Some(45.0),
        game_rendered_fps: None,
        stream_target_fps: Some(60),
        stream_codec: Some("hevc_nvenc".to_string()),
        stream_bitrate_kbps: Some(10_000),
        stream_active_udp: true,
        sunshine_pid: Some(11980),
        sunshine_running: true,
        vb_cable_available: true,
        audio_fx_recommended: true,
        controller_backend: Some("ViGEmBus v1.22.0".to_string()),
        controller_connected: Some(true),
        client_telemetry_status: CLIENT_TELEMETRY_UNAVAILABLE.to_string(),
        notes: Vec::new(),
    }
}

fn wifi_candidate(reachable: bool) -> NetworkPathCandidate {
    NetworkPathCandidate {
        id: "Wi-Fi:10.227.248.12".to_string(),
        adapter_name: "Wi-Fi".to_string(),
        kind: PathKind::DirectLanWifi,
        ip_address: "10.227.248.12".to_string(),
        network_profile: "Private".to_string(),
        vpn_provider: None,
        nominal_link_mbps: Some(72.2),
        is_wifi_24ghz: true,
        sunshine_reachable: reachable,
    }
}

fn vpn_candidate(reachable: bool) -> NetworkPathCandidate {
    NetworkPathCandidate {
        id: "Tailscale:100.64.10.2".to_string(),
        adapter_name: "Tailscale".to_string(),
        kind: PathKind::TrustedVpnOverlay,
        ip_address: "100.64.10.2".to_string(),
        network_profile: "Private".to_string(),
        vpn_provider: Some("Tailscale".to_string()),
        nominal_link_mbps: Some(1000.0),
        is_wifi_24ghz: false,
        sunshine_reachable: reachable,
    }
}

#[test]
fn test_network_vpn_discovery_distinguishes_vpn_from_lan_and_scores_quality() {
    assert_eq!(
        detect_vpn_provider("Tailscale", "Tailscale Tunnel", "100.80.1.5"),
        Some("Tailscale".to_string())
    );
    assert_eq!(
        detect_vpn_provider("wg0", "WireGuard Tunnel", "10.66.0.2"),
        Some("WireGuard".to_string())
    );
    assert_eq!(
        detect_vpn_provider("Wi-Fi", "Realtek RTL8188ETV", "10.227.248.12"),
        None
    );

    let wifi = wifi_candidate(true);
    let vpn = vpn_candidate(true);

    // Healthy LAN outperforms healthy VPN overlay even with lower nominal link speed (72.2 vs 1000).
    let wifi_healthy = PathQualityMetrics {
        path_id: wifi.id.clone(),
        rtt_ms: Some(4.0),
        p95_rtt_ms: Some(9.0),
        jitter_ms: Some(2.0),
        packet_loss_pct: Some(0.0),
        available_bandwidth_mbps: Some(35.0),
        consecutive_failures: 0,
        stable_windows: 5,
    };
    let vpn_healthy = PathQualityMetrics {
        path_id: vpn.id.clone(),
        rtt_ms: Some(18.0),
        p95_rtt_ms: Some(26.0),
        jitter_ms: Some(4.0),
        packet_loss_pct: Some(0.0),
        available_bandwidth_mbps: Some(40.0),
        consecutive_failures: 0,
        stable_windows: 5,
    };
    assert!(
        score_network_path(&wifi, Some(&wifi_healthy)).score
            > score_network_path(&vpn, Some(&vpn_healthy)).score
    );
    assert!(!score_network_path(&wifi_candidate(false), None).healthy);
}

#[test]
fn test_failover_hysteresis_cooldown_recovery_and_no_alt_route() {
    let wifi = wifi_candidate(true);
    let vpn = vpn_candidate(true);
    let candidates = vec![wifi.clone(), vpn.clone()];

    let mut ctrl = NetworkFailoverController::default();

    // Window 0: initial healthy LAN selection -> LanAvailable.
    let m_good = vec![
        PathQualityMetrics {
            path_id: wifi.id.clone(),
            rtt_ms: Some(4.0),
            p95_rtt_ms: Some(10.0),
            jitter_ms: Some(2.0),
            packet_loss_pct: Some(0.0),
            available_bandwidth_mbps: None,
            consecutive_failures: 0,
            stable_windows: 1,
        },
        PathQualityMetrics {
            path_id: vpn.id.clone(),
            rtt_ms: Some(15.0),
            p95_rtt_ms: Some(22.0),
            jitter_ms: Some(3.0),
            packet_loss_pct: Some(0.0),
            available_bandwidth_mbps: None,
            consecutive_failures: 0,
            stable_windows: 1,
        },
    ];
    let d0 = ctrl.evaluate(&candidates, &m_good, 100);
    assert_eq!(d0.state, ConnectionState::LanAvailable);
    assert_eq!(d0.active_path_id.as_deref(), Some(wifi.id.as_str()));

    // Windows 1 & 2: bad Wi-Fi (high jitter + loss) stays LanDegraded due to 3-window hysteresis!
    let m_bad = vec![
        PathQualityMetrics {
            path_id: wifi.id.clone(),
            rtt_ms: Some(90.0),
            p95_rtt_ms: Some(220.0),
            jitter_ms: Some(48.0),
            packet_loss_pct: Some(4.0),
            available_bandwidth_mbps: None,
            consecutive_failures: 1,
            stable_windows: 0,
        },
        m_good[1].clone(),
    ];
    let d1 = ctrl.evaluate(&candidates, &m_bad, 105);
    assert_eq!(d1.state, ConnectionState::LanDegraded);
    assert!(!d1.moonlight_reconnect_required);

    let d2 = ctrl.evaluate(&candidates, &m_bad, 110);
    assert_eq!(d2.state, ConnectionState::LanDegraded);

    // Transient spike recovered before threshold -> resets hysteresis without flapping!
    let d_transient_ok = ctrl.evaluate(&candidates, &m_good, 115);
    assert_eq!(d_transient_ok.state, ConnectionState::LanConnected);
    assert_eq!(ctrl.consecutive_poor_windows, 0);

    // Sustained 3 poor windows -> FailingOver to VPN, explicitly warning Moonlight reconnect needed (NEVER premature Recovered!).
    let _ = ctrl.evaluate(&candidates, &m_bad, 120);
    let _ = ctrl.evaluate(&candidates, &m_bad, 125);
    let d_failover = ctrl.evaluate(&candidates, &m_bad, 130);
    assert_eq!(d_failover.state, ConnectionState::FailingOver);
    assert_eq!(d_failover.active_path_id.as_deref(), Some(vpn.id.as_str()));
    assert!(d_failover.moonlight_reconnect_required);
    assert!(!d_failover.transparent_roaming_supported);

    // Only once VPN verifies healthy on next probe -> Recovered!
    let d_rec = ctrl.evaluate(&candidates, &m_good, 135);
    assert_eq!(d_rec.state, ConnectionState::Recovered);

    // If ONLY degraded LAN exists with no alternate route -> never fakes failover.
    let mut single_ctrl = NetworkFailoverController::default();
    let _ = single_ctrl.evaluate(std::slice::from_ref(&wifi), &m_good[..1], 100);
    for t in [105, 110, 115] {
        let dec = single_ctrl.evaluate(std::slice::from_ref(&wifi), &m_bad[..1], t);
        assert_eq!(dec.state, ConnectionState::LanDegraded);
        assert!(!dec.moonlight_reconnect_required);
    }

    // Complete disconnection -> ConnectionFailed; later reconnect restores LanAvailable/LanConnected.
    let d_down = single_ctrl.evaluate(&[wifi_candidate(false)], &[], 120);
    assert_eq!(d_down.state, ConnectionState::ConnectionFailed);
    let d_back = single_ctrl.evaluate(&[wifi_candidate(true)], &m_good[..1], 125);
    assert_eq!(d_back.state, ConnectionState::LanConnected);
}

#[test]
fn test_stutter_classifications_distinguish_vram_nvenc_thermal_network_client_audio_controller() {
    let mut host = sample_host(3800, 4096); // 92.7% VRAM pressure on GTX 1650!
    host.gpu_temp_c = Some(86.0); // Thermal throttling
    host.nvenc_encoder_util_pct = Some(91); // NVENC bottleneck
    host.controller_connected = Some(false); // Controller disconnect
    host.vb_cable_available = false; // Audio sink missing

    // Verify game_rendered_fps is NOT fabricated from stream_target_fps!
    assert_eq!(host.game_rendered_fps, None);
    assert_eq!(host.stream_target_fps, Some(60));
    assert_eq!(host.client_telemetry_status, CLIENT_TELEMETRY_UNAVAILABLE);

    let net = NetworkProbeSample {
        path_id: "Wi-Fi:10.227.248.12".to_string(),
        rtt_ms: Some(45.0),
        avg_rtt_ms: Some(42.0),
        median_rtt_ms: Some(39.0),
        p95_rtt_ms: Some(180.0),
        jitter_ms: Some(32.0),
        packet_loss_pct: Some(2.5),
        reachable: true,
    };

    let client = ClientOverlayMetrics {
        decode_time_ms: Some(19.5),
        render_time_ms: Some(16.0),
        audio_drops: Some(12),
        ..Default::default()
    };

    let events = classify_stutter_events(&host, Some(&net), Some(&client));
    let causes: Vec<StutterCause> = events.iter().map(|e| e.cause).collect();

    assert!(causes.contains(&StutterCause::ThermalOrPowerThrottling));
    assert!(causes.contains(&StutterCause::VramPressure));
    assert!(causes.contains(&StutterCause::NvencEncodingBottleneck));
    assert!(causes.contains(&StutterCause::NetworkPacketLoss));
    assert!(causes.contains(&StutterCause::NetworkJitter));
    assert!(causes.contains(&StutterCause::ClientDecoderBottleneck));
    assert!(causes.contains(&StutterCause::ClientRenderBottleneck));
    assert!(causes.contains(&StutterCause::AudioBufferUnderrun));
    assert!(causes.contains(&StutterCause::ControllerDisconnect));

    // History CSV & JSON export integrity
    let mut history = StutterHistory::with_capacity(64);
    history.push_all(events);
    let csv = history.export_csv();
    let json = history.export_json().unwrap();
    assert!(csv.contains("VRAM_PRESSURE"));
    assert!(json.contains("NETWORK_JITTER"));
}

#[test]
fn test_nvidia_smi_parser_and_adaptive_profile_vram_24ghz_downgrade() {
    let parsed = parse_nvidia_smi_telemetry_line(
        "NVIDIA GeForce GTX 1650, 39.40, 62, 41, 18, 3600, 4096, 1665, 58.2",
    )
    .expect("should parse real nvidia-smi format");
    assert_eq!(parsed.encoder_util_pct, Some(18));
    assert_eq!(parsed.vram_used_mb, Some(3600));
    assert_eq!(parsed.clock_mhz, Some(1665));

    // GTX 1650 with 3600/4096 MB (87.8% VRAM) + 2.4 GHz Wi-Fi MUST safely downgrade 1440p Quality -> 1080p!
    let high_vram_host = sample_host(3600, 4096);
    let rec = recommend_gaming_profile(
        GamingQualityPreset::Quality,
        &high_vram_host,
        None,
        true,
        false,
    );
    assert_eq!(rec.resolution, "1920x1080");
    assert!(!rec.sunshine_conf_mutated);
    assert!(rec.requires_user_approval);
    assert!(rec.audio_fx_on);

    // Ethernet / low-VRAM path allows 1440p Quality evaluation with clear 40-50 FPS note.
    let cool_host = sample_host(1200, 4096);
    let rec_2k =
        recommend_gaming_profile(GamingQualityPreset::Quality, &cool_host, None, false, false);
    assert_eq!(rec_2k.resolution, "2560x1440");
    assert!(rec_2k.expected_game_fps_note.contains("40-50"));
}

struct StubProc;
impl ProcessController for StubProc {
    fn spawn_detached(
        &self,
        _e: &Path,
        _w: &Path,
        _a: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        Err(HostError::new(ErrorCode::NotImplemented, "stub"))
    }
    fn is_pid_alive(&self, _p: u32) -> bool {
        false
    }
    fn find_running_by_name(&self, stem: &str) -> Vec<u32> {
        if stem == "sunshine" {
            vec![11980]
        } else {
            Vec::new()
        }
    }
    fn query_process_identity(&self, _p: u32) -> Option<ProcessIdentity> {
        None
    }
    fn terminate_owned(&self, _r: &ManagedProcessRecord) -> Result<(), HostError> {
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
            total_memory_mb: 16209,
            available_memory_mb: 8200,
            gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
            gpu_driver: Some("621.40".to_string()),
            gpu_vram_mb: Some(4096),
            nvenc_status: CapabilityStatus::Supported,
            dxgi_hdr_support: CapabilityStatus::Available,
            display_hdr_active: CapabilityStatus::Unavailable,
            display_count: Some(1),
            active_lan_adapter: Some("Wi-Fi".to_string()),
            active_lan_ip: Some("10.227.248.12".to_string()),
            wifi_band: Some("2.4 GHz".to_string()),
            wifi_link_mbps: Some("72.2".to_string()),
            firewall_profile: Some("Private".to_string()),
            firewall_private_rules_status: CapabilityStatus::Available,
            firewall_public_exposure_warning: false,
            sunshine_install_status: CapabilityStatus::Available,
            sunshine_running: true,
            vb_cable_status: CapabilityStatus::Available,
            audio_capture_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".to_string()],
            controller_backend_name: Some("ViGEmBus v1.22.0".to_string()),
            controller_backend_status: CapabilityStatus::Detected,
            controller_production_target: "Alia5/VIIPER v0.9.0".to_string(),
            engines: vec![EngineCapabilitySummary {
                engine_id: "sunshine".to_string(),
                version: "v2026.914.233613".to_string(),
                upstream_commit: "738edb64".to_string(),
                mode: EngineMode::Gaming,
                available: true,
                health: EngineHealth::Healthy,
                capture: vec!["display".to_string()],
                audio: vec!["virtual_sink".to_string()],
                encoder_backends: vec!["hevc_nvenc".to_string()],
                input: vec!["virtual_gamepad".to_string()],
                virtual_gamepad_backend: Some("ViGEmBus v1.22.0".to_string()),
                virtual_gamepad_license_status: Some("EOL test-only".to_string()),
            }],
            permissions: BTreeMap::new(),
            limitations: vec!["Wi-Fi adapter is on 2.4 GHz".to_string()],
        }
    }
}

#[test]
fn test_ipc_exposes_telemetry_network_paths_and_profile_recommendation() {
    let mut mgr = HostManager::new(
        Box::new(StubProc),
        Box::new(StubProbe),
        GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
        DesktopNexaAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\nexa-agent.exe"))),
    );
    let caller = CallerContext {
        is_local: true,
        same_user_sid: true,
        peer_pid: Some(123),
    };

    for (rid, cmd) in [
        ("t1", IpcCommand::GetGamingTelemetry),
        ("t2", IpcCommand::GetNetworkPaths),
        (
            "t3",
            IpcCommand::RecommendGamingProfile(GamingQualityPreset::SmoothGameplay),
        ),
    ] {
        let bytes = serde_json::to_vec(&IpcRequest {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: rid.to_string(),
            action: cmd,
        })
        .unwrap();
        let resp = handle_ipc_frame(&bytes, caller, &mut mgr);
        assert!(resp.ok, "IPC command {rid} should succeed");
    }
}
