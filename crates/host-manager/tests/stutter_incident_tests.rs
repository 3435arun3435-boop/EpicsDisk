//! Regression tests for the Phase 3 20-minute recurring gameplay stutter investigation:
//! - Reproducing original blind spots (`NvEnc encode wait timeout`, `WSAENOBUFS 10055`, dual concurrent sessions, HDR capture mode switches)
//! - Boundary conditions, idle VB-CABLE false-positive prevention, missing telemetry -> Unknown/InsufficientData
//! - Conflicting host vs network vs client decoder telemetry separation
//! - Gradual multi-minute session degradation detection & non-intrusive owner incident markers

use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::gaming_profiles::{
    recommend_gaming_profile_with_diagnostics, GamingQualityPreset,
};
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, PROTOCOL_VERSION,
};
use nexadesk_host_manager::model::{CapabilityStatus, HostState, WindowsCapabilityReport};
use nexadesk_host_manager::process::{
    AtomicStateStore, ManagedProcessRecord, ProcessController, ProcessIdentity,
};
use nexadesk_host_manager::stutter::{
    classify_session_stutter_events, classify_stutter_events, detect_gradual_degradation,
    ConfidenceLevel, StutterCause,
};
use nexadesk_host_manager::telemetry::{
    parse_sunshine_log_diagnostics, record_incident_marker, ClientOverlayMetrics,
    HostTelemetrySample, IncidentMarker, NetworkProbeSample, CLIENT_TELEMETRY_UNAVAILABLE,
};
use nexadesk_host_manager::{
    DesktopNexaAdapter, ErrorCode, GamingSunshineAdapter, HostError, HostManager,
};
use std::collections::BTreeMap;
use std::path::Path;

fn base_host(ts: u64) -> HostTelemetrySample {
    HostTelemetrySample {
        timestamp_epoch_ms: ts,
        cpu_total_pct: Some(32.0),
        ram_used_mb: 7200,
        ram_total_mb: 16209,
        gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
        gpu_temp_c: Some(52.0),
        gpu_util_pct: Some(58),
        vram_util_pct: Some(35),
        nvenc_encoder_util_pct: Some(13),
        vram_used_mb: Some(1200),
        vram_total_mb: Some(4096),
        vram_pressure_pct: Some(29.3),
        gpu_clock_mhz: Some(1410),
        gpu_power_w: Some(35.0),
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

#[test]
fn parses_real_20min_sunshine_log_anomalies_and_classifies_nvenc_and_enobufs() {
    let sample_log = "\
[2026-11-29 23:53:28.533]: Info: New streaming session started [active sessions: 1]
[2026-11-29 23:53:30.096]: Info: Capture format [DXGI_FORMAT_R16G16B16A16_FLOAT]
[2026-11-29 23:57:32.436]: Info: New streaming session started [active sessions: 2]
[2026-11-30 00:13:45.642]: Warning: WSASendMsg() failed: 10055
[2026-11-30 00:13:45.643]: Warning: WSASendMsg() failed: 10055
[2026-11-30 00:14:13.636]: Warning: WSASendMsg() failed: 10022
[2026-11-30 00:24:10.442]: Warning: ControllerNumber already allocated [0]
[2026-11-30 00:25:47.796]: Error: NvEnc: frame 27567 encode wait timeout
[2026-11-30 00:25:47.796]: Error: NvEnc: frame 3128 encode wait timeout
[2026-11-30 00:25:47.797]: Info: Starting async encoder teardown
";
    let diag = parse_sunshine_log_diagnostics(sample_log);
    assert_eq!(diag.max_concurrent_sessions, 2);
    assert_eq!(diag.nvenc_encode_timeout_count, 2);
    assert_eq!(diag.encoder_recreate_count, 1);
    assert_eq!(diag.wsasend_enobufs_count, 2);
    assert_eq!(diag.wsasend_einval_count, 1);
    assert_eq!(diag.dual_controller_warning_count, 1);
    assert!(diag.hdr_capture_format_detected);
    assert_eq!(
        diag.last_event_timestamp.as_deref(),
        Some("2026-11-30 00:25:47.797")
    );

    // Original blind classifier without Sunshine diagnostics saw 13% NVENC and normal temp -> empty!
    let host = base_host(1_796_000_000_000);
    assert!(classify_stutter_events(&host, None, None).is_empty());

    // Fixed classifier catches BOTH NvencEncodingBottleneck & NetworkCongestion (WSAENOBUFS 10055)
    let events = classify_session_stutter_events(&host, None, None, Some(&diag));
    let causes: Vec<StutterCause> = events.iter().map(|e| e.cause).collect();
    assert!(causes.contains(&StutterCause::NvencEncodingBottleneck));
    assert!(causes.contains(&StutterCause::NetworkCongestion));

    // Profile recommender warns about concurrent sessions + Auto-HDR FP16 and refuses unsafe 1440p without user approval
    let rec = recommend_gaming_profile_with_diagnostics(
        GamingQualityPreset::Quality,
        &host,
        None,
        true,
        false,
        Some(&diag),
    );
    assert_eq!(rec.resolution, "1920x1080");
    assert!(rec.bitrate_kbps <= 10_000);
    assert!(!rec.sunshine_conf_mutated);
    assert!(rec.requires_user_approval);
    assert!(rec
        .warnings
        .iter()
        .any(|w| w.contains("Multiple concurrent Sunshine sessions")));
}

#[test]
fn handles_missing_telemetry_boundaries_and_conflicting_client_vs_network_metrics() {
    // 1. Missing all telemetry -> must emit Unknown / InsufficientData rather than pretending healthy
    let mut empty_host = base_host(1000);
    empty_host.cpu_total_pct = None;
    empty_host.gpu_util_pct = None;
    empty_host.gpu_temp_c = None;
    empty_host.nvenc_encoder_util_pct = None;
    empty_host.vram_pressure_pct = None;
    let unknown_events = classify_stutter_events(&empty_host, None, None);
    assert_eq!(unknown_events.len(), 1);
    assert_eq!(unknown_events[0].cause, StutterCause::Unknown);
    assert_eq!(
        unknown_events[0].confidence,
        ConfidenceLevel::InsufficientData
    );

    // 2. Idle host with !vb_cable_available (stream_active_udp=false, client=None) must NOT false-positive AudioBufferUnderrun
    let mut idle_host = base_host(2000);
    idle_host.stream_active_udp = false;
    idle_host.vb_cable_available = false;
    assert!(classify_stutter_events(&idle_host, None, None).is_empty());

    // 3. Degraded client FPS (39.8 fps) with healthy decoder + missing trigger emits Unknown / InsufficientData
    let healthy_host = base_host(3000);
    let slow_client = ClientOverlayMetrics {
        decode_time_ms: Some(4.0),
        render_time_ms: Some(2.0),
        stream_fps: Some(39.8),
        ..Default::default()
    };
    let degraded_unknown = classify_stutter_events(&healthy_host, None, Some(&slow_client));
    assert_eq!(degraded_unknown.len(), 1);
    assert_eq!(degraded_unknown[0].cause, StutterCause::Unknown);

    // 4. Conflicting evidence: Android decoder fast (4ms) + network high jitter/loss -> network blamed, NEVER client decoder!
    let bad_wifi = NetworkProbeSample {
        path_id: "Wi-Fi:10.227.248.12".to_string(),
        rtt_ms: Some(19.0),
        avg_rtt_ms: Some(19.0),
        median_rtt_ms: Some(15.0),
        p95_rtt_ms: Some(101.0),
        jitter_ms: Some(25.0),
        packet_loss_pct: Some(2.2),
        reachable: true,
    };
    let net_events = classify_stutter_events(&healthy_host, Some(&bad_wifi), Some(&slow_client));
    let net_causes: Vec<StutterCause> = net_events.iter().map(|e| e.cause).collect();
    assert!(net_causes.contains(&StutterCause::NetworkPacketLoss));
    assert!(net_causes.contains(&StutterCause::NetworkJitter));
    assert!(!net_causes.contains(&StutterCause::ClientDecoderBottleneck));
}

#[test]
fn detects_gradual_long_session_thermal_vram_and_jitter_degradation() {
    let mut samples = Vec::new();
    let mut nets = Vec::new();
    for i in 0..9u64 {
        let mut h = base_host(10_000 + i * 60_000);
        // Simulate 20-minute creep: 60C -> 81C, 65% VRAM -> 86% VRAM
        h.gpu_temp_c = Some(60.0 + (i as f32) * 2.75);
        h.vram_pressure_pct = Some(65.0 + (i as f32) * 2.7);
        samples.push(h);

        nets.push(NetworkProbeSample {
            path_id: "Wi-Fi:10.227.248.12".to_string(),
            rtt_ms: Some(5.0 + (i as f32) * 4.0),
            avg_rtt_ms: Some(5.0 + (i as f32) * 4.0),
            median_rtt_ms: Some(4.0 + (i as f32) * 3.0),
            p95_rtt_ms: Some(10.0 + (i as f32) * 10.0),
            jitter_ms: Some(2.0 + (i as f32) * 3.0),
            packet_loss_pct: Some(0.0),
            reachable: true,
        });
    }

    let drift = detect_gradual_degradation(&samples, &nets);
    let causes: Vec<StutterCause> = drift.iter().map(|e| e.cause).collect();
    assert!(causes.contains(&StutterCause::ThermalOrPowerThrottling));
    assert!(causes.contains(&StutterCause::VramPressure));
    assert!(causes.contains(&StutterCause::NetworkJitter));
}

#[derive(Default)]
struct MarkerProcStub;
impl ProcessController for MarkerProcStub {
    fn spawn_detached(
        &self,
        _e: &Path,
        _w: &Path,
        _a: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        Err(HostError::new(ErrorCode::NotImplemented, "stub"))
    }
    fn terminate_owned(&self, _r: &ManagedProcessRecord) -> Result<(), HostError> {
        Ok(())
    }
    fn is_pid_alive(&self, _p: u32) -> bool {
        false
    }
    fn find_running_by_name(&self, _stem: &str) -> Vec<u32> {
        vec![11980]
    }
    fn query_process_identity(&self, _p: u32) -> Option<ProcessIdentity> {
        None
    }
}

struct MarkerCapStub;
impl CapabilityProbe for MarkerCapStub {
    fn probe(&self, host_state: HostState) -> WindowsCapabilityReport {
        WindowsCapabilityReport {
            schema_version: "1.0.0".to_string(),
            platform: "windows".to_string(),
            os_version: "Windows 11 Test".to_string(),
            architecture: "x86_64".to_string(),
            host_state,
            cpu_logical_cores: 8,
            total_memory_mb: 16209,
            available_memory_mb: 8000,
            gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
            gpu_driver: Some("621.40".to_string()),
            gpu_vram_mb: Some(4096),
            nvenc_status: CapabilityStatus::Supported,
            dxgi_hdr_support: CapabilityStatus::Available,
            display_hdr_active: CapabilityStatus::Detected,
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
            audio_capture_endpoints: vec!["CABLE Input".to_string()],
            controller_backend_name: Some("ViGEmBus v1.22.0".to_string()),
            controller_backend_status: CapabilityStatus::Detected,
            controller_production_target: "Alia5/VIIPER".to_string(),
            engines: Vec::new(),
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

#[test]
fn incident_marker_writes_timestamp_non_intrusively_and_works_over_ipc() {
    let dir = std::env::temp_dir().join(format!("nexadesk_marker_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let m = record_incident_marker(Some("Stutter near cutscene minute 20"), Some(&dir))
        .expect("marker writes cleanly");
    assert!(m.timestamp_epoch_ms > 0);
    assert_eq!(m.note, "Stutter near cutscene minute 20");
    let raw = std::fs::read_to_string(dir.join("incident-markers.jsonl")).unwrap();
    assert!(raw.contains("Stutter near cutscene minute 20"));
    let _ = std::fs::remove_dir_all(&dir);

    let state_file = std::env::temp_dir().join("nexadesk_m4b_ipc_state.json");
    let mut mgr = HostManager::new_with_store(
        Box::new(MarkerProcStub),
        Box::new(MarkerCapStub),
        GamingSunshineAdapter::with_executable(None),
        DesktopNexaAdapter::with_executable(None),
        AtomicStateStore::new(state_file),
        false,
    );
    let caller = CallerContext {
        is_local: true,
        same_user_sid: true,
        peer_pid: Some(999),
    };
    let req = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "mark-1".to_string(),
        action: IpcCommand::MarkIncident(Some("Frame freeze test".to_string())),
    })
    .unwrap();
    let resp = handle_ipc_frame(&req, caller, &mut mgr);
    assert!(resp.ok);
    let parsed: IncidentMarker = serde_json::from_value(resp.result.unwrap()).unwrap();
    assert_eq!(parsed.note, "Frame freeze test");
}

#[test]
fn classifies_single_client_hdr_nvenc_burst_and_android_audio_thermal_evidence() {
    // Grounded in real 2026-12-03 TLOU Part I Moto G34 gameplay telemetry (20261203-054750):
    // 1. Single Moonlight session experienced 5 startup NvEnc wait timeouts right before DXGI HDR switch
    let tlou_log = "\
[2026-12-03 05:49:23.482]: Info: New streaming session started [active sessions: 1]
[2026-12-03 05:49:25.100]: Info: Capture format [DXGI_FORMAT_R16G16B16A16_FLOAT]
[2026-12-03 05:50:02.046]: Error: NvEnc: frame 1267 encode wait timeout
[2026-12-03 05:50:03.184]: Error: NvEnc: frame 1276 encode wait timeout
[2026-12-03 05:50:04.134]: Error: NvEnc: frame 1277 encode wait timeout
[2026-12-03 05:50:04.752]: Error: NvEnc: frame 1299 encode wait timeout
[2026-12-03 05:50:09.292]: Error: NvEnc: frame 1557 encode wait timeout
";
    let diag = parse_sunshine_log_diagnostics(tlou_log);
    assert_eq!(diag.max_concurrent_sessions, 1);
    assert_eq!(diag.nvenc_encode_timeout_count, 5);
    assert!(diag.hdr_capture_format_detected);

    let host = base_host(1_796_257_802_000);
    let events = classify_session_stutter_events(&host, None, None, Some(&diag));
    let nvenc_ev = events
        .iter()
        .find(|e| e.cause == StutterCause::NvencEncodingBottleneck)
        .expect("must detect single-client HDR/startup NVENC timeout burst");
    assert!(
        !nvenc_ev
            .recommended_correction
            .contains("Limit streaming to 1 active"),
        "single-client session must not recommend reducing concurrent clients: {}",
        nvenc_ev.recommended_correction
    );
    assert!(
        nvenc_ev.recommended_correction.contains("Auto HDR"),
        "must mention Windows Auto HDR transition cause: {}",
        nvenc_ev.recommended_correction
    );

    // 2. Moto G34 client telemetry: pending_audio_ms=130 & skin_temp=42.995C near 43.0C throttle threshold
    let moto_client = ClientOverlayMetrics {
        pending_audio_ms: Some(130),
        client_skin_temp_c: Some(42.995),
        client_skin_throttle_c: Some(43.0),
        ..Default::default()
    };
    let client_events = classify_session_stutter_events(&host, None, Some(&moto_client), None);
    let audio_ev = client_events
        .iter()
        .find(|e| e.cause == StutterCause::AudioBufferUnderrun)
        .expect("pending audio queue >= 80ms must classify AudioBufferUnderrun");
    assert!(audio_ev.observed_metric.contains("pending_audio_ms=130"));

    let thermal_ev = client_events
        .iter()
        .find(|e| e.cause == StutterCause::ThermalOrPowerThrottling)
        .expect("skin temp approaching HAL 43.0C threshold must classify ThermalOrPowerThrottling");
    assert!(
        thermal_ev
            .observed_metric
            .contains("client_skin_temp_c=42.995")
            || thermal_ev
                .observed_metric
                .contains("client_skin_temp_c=43.00")
            || thermal_ev.observed_metric.contains("client_skin_temp_c=")
    );
}

#[test]
fn parses_sunshine_ping_timeout_disconnects_and_classifies_network_packet_loss() {
    let log_sample = "\
[2026-12-05 05:51:04.100]: Info: CLIENT CONNECTED
[2026-12-05 05:51:04.200]: Warning: WSASendMsg() failed: 10022
[2026-12-05 05:51:35.500]: Info: moonlight (10.179.80.12): Ping Timeout
[2026-12-05 05:51:35.501]: Info: CLIENT DISCONNECTED
";
    let diag = parse_sunshine_log_diagnostics(log_sample);
    assert_eq!(diag.wsasend_einval_count, 1);
    assert_eq!(diag.ping_timeout_disconnect_count, 1);

    let host = base_host(1_796_440_000_000);
    let events = classify_session_stutter_events(&host, None, None, Some(&diag));
    let loss_ev = events
        .iter()
        .find(|e| e.cause == StutterCause::NetworkPacketLoss)
        .expect("Sunshine Ping Timeout must classify NetworkPacketLoss");
    assert_eq!(loss_ev.confidence, ConfidenceLevel::High);
    assert!(loss_ev
        .observed_metric
        .contains("ping_timeout_disconnect_count=1"));
}
