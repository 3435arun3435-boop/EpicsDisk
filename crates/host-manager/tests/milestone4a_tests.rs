//! Unit and integration tests for Phase 3 Milestone 4A:
//! - Track A: VirtualGamepadBackend abstraction & strict status/safety invariants
//! - Track B: Desktop HDR `R16G16B16A16_FLOAT` -> `B8G8R8A8_UNORM` diagnostics & tone-mapping
//! - Track C: Desktop audio pipeline audit & browser WebRTC gap verification

use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::desktop_audio::{
    audit_desktop_audio_pipeline, classify_audio_endpoint, AudioEndpointKind,
    DesktopAudioTransportStatus,
};
use nexadesk_host_manager::desktop_hdr::{
    convert_frame_to_bgra8_sdr, f16_bits_to_f32, linear_to_srgb_u8, tone_map_scrgb_pixel,
    validate_copy_resource_compatibility, DxgiPixelFormat, HdrToneMapConfig, HdrToneMapOperator,
};
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, PROTOCOL_VERSION,
};
use nexadesk_host_manager::model::{
    CapabilityStatus, EngineCapabilitySummary, EngineHealth, EngineMode, HostState,
    WindowsCapabilityReport,
};
use nexadesk_host_manager::process::{
    AtomicStateStore, ManagedProcessRecord, ProcessController, ProcessIdentity,
};
use nexadesk_host_manager::virtual_gamepad::{
    FutureWindowsGamepadBackend, GamepadBackendKind, GamepadBackendStatus, LegacyVigemBackend,
    MockGamepadBackend, ViiperPrototypeBackend, VirtualGamepadBackend, VirtualGamepadMatrix,
    VirtualGamepadRegistry,
};
use nexadesk_host_manager::{
    DesktopNexaAdapter, ErrorCode, GamingSunshineAdapter, HostError, HostManager,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::Ordering;

fn f32_to_f16_bits(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;

    if exp == 255 {
        return if mant == 0 {
            sign | 0x7C00
        } else {
            sign | 0x7E00
        };
    }
    let new_exp = exp - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7C00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let m = (mant | 0x0080_0000) >> (14 - new_exp);
        return sign | (m as u16);
    }
    sign | ((new_exp as u16) << 10) | ((mant >> 13) as u16)
}

fn encode_rgba_f16_pixel(r: f32, g: f32, b: f32, a: f32) -> [u8; 8] {
    let mut out = [0u8; 8];
    out[0..2].copy_from_slice(&f32_to_f16_bits(r).to_le_bytes());
    out[2..4].copy_from_slice(&f32_to_f16_bits(g).to_le_bytes());
    out[4..6].copy_from_slice(&f32_to_f16_bits(b).to_le_bytes());
    out[6..8].copy_from_slice(&f32_to_f16_bits(a).to_le_bytes());
    out
}

#[derive(Default)]
struct DummyProcCtrl;

impl ProcessController for DummyProcCtrl {
    fn spawn_detached(
        &self,
        _exe_path: &Path,
        _work_dir: &Path,
        _allowed_args: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        Err(HostError::new(
            ErrorCode::ProcessStartFailed,
            "unused in test",
        ))
    }
    fn terminate_owned(&self, _record: &ManagedProcessRecord) -> Result<(), HostError> {
        Ok(())
    }
    fn is_pid_alive(&self, _pid: u32) -> bool {
        false
    }
    fn query_process_identity(&self, _pid: u32) -> Option<ProcessIdentity> {
        None
    }
    fn find_running_by_name(&self, _image_stem: &str) -> Vec<u32> {
        Vec::new()
    }
}

struct DummyCapProbe;

impl CapabilityProbe for DummyCapProbe {
    fn probe(&self, host_state: HostState) -> WindowsCapabilityReport {
        WindowsCapabilityReport {
            schema_version: "1.0.0".to_string(),
            platform: "windows".to_string(),
            os_version: "Windows 11 Pro Test".to_string(),
            architecture: "x86_64".to_string(),
            host_state,
            cpu_logical_cores: 8,
            total_memory_mb: 16384,
            available_memory_mb: 8192,
            gpu_name: Some("NVIDIA GeForce GTX 1650".to_string()),
            gpu_driver: Some("595.79".to_string()),
            gpu_vram_mb: Some(4096),
            nvenc_status: CapabilityStatus::Supported,
            dxgi_hdr_support: CapabilityStatus::Detected,
            display_hdr_active: CapabilityStatus::Unavailable,
            display_count: Some(1),
            active_lan_adapter: Some("Wi-Fi".to_string()),
            active_lan_ip: Some("10.227.248.12".to_string()),
            wifi_band: Some("5 GHz".to_string()),
            wifi_link_mbps: Some("433".to_string()),
            firewall_profile: Some("Private".to_string()),
            firewall_private_rules_status: CapabilityStatus::Available,
            firewall_public_exposure_warning: false,
            sunshine_install_status: CapabilityStatus::Available,
            sunshine_running: false,
            vb_cable_status: CapabilityStatus::Available,
            audio_capture_endpoints: vec![
                "CABLE Input (VB-Audio Virtual Cable)".to_string(),
                "Speakers (Realtek High Definition Audio)".to_string(),
            ],
            controller_backend_name: Some("ViGEmBus v1.22.0 (EOL Phase 2/3 test-only)".to_string()),
            controller_backend_status: CapabilityStatus::Detected,
            controller_production_target: "Alia5/VIIPER v0.9.0 (127.0.0.1 loopback)".to_string(),
            engines: vec![EngineCapabilitySummary {
                engine_id: "sunshine".to_string(),
                version: "v2026.914.233613".to_string(),
                upstream_commit: "738edb64".to_string(),
                mode: EngineMode::Gaming,
                available: true,
                health: EngineHealth::NotRunning,
                capture: vec!["display".to_string()],
                audio: vec!["system".to_string(), "virtual_sink".to_string()],
                encoder_backends: vec!["hevc_nvenc".to_string()],
                input: vec!["keyboard".to_string(), "mouse".to_string()],
                virtual_gamepad_backend: None,
                virtual_gamepad_license_status: None,
            }],
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

#[test]
fn track_a_gamepad_backends_never_falsely_claim_viiper_or_vigem_production_ready() {
    let vigem_running = LegacyVigemBackend::with_detected(true);
    assert_eq!(
        vigem_running.status(),
        GamepadBackendStatus::DetectedTestOnly
    );
    assert_eq!(
        vigem_running.status().to_capability_status(),
        CapabilityStatus::Detected
    );
    assert!(vigem_running.capabilities().eol_driver);
    assert!(!vigem_running.capabilities().production_approved);

    let vigem_absent = LegacyVigemBackend::with_detected(false);
    assert_eq!(vigem_absent.status(), GamepadBackendStatus::Unavailable);

    let viiper = ViiperPrototypeBackend::new();
    assert_eq!(viiper.status(), GamepadBackendStatus::Unavailable);
    assert!(!viiper.capabilities().production_approved);
    assert!(viiper.capabilities().loopback_only_transport);
    assert!(viiper.capabilities().requires_kernel_driver);
    assert!(viiper.capabilities().requires_admin_install);
    assert!(viiper.reset_all_inputs().is_err());

    let future = FutureWindowsGamepadBackend;
    assert_eq!(future.status(), GamepadBackendStatus::Unsupported);
    assert!(!future.capabilities().production_approved);
}

#[test]
fn track_a_registry_blocks_silent_backend_switch_and_supports_mock_reset() {
    let mock = MockGamepadBackend::default();
    let counter = mock.reset_count.clone();

    let registry = VirtualGamepadRegistry::from_backends(vec![
        Box::new(LegacyVigemBackend::with_detected(true)),
        Box::new(ViiperPrototypeBackend::new()),
        Box::new(mock.clone()),
    ]);

    let snap = registry.snapshot();
    assert!(!snap.production_backend_ready);
    assert!(!snap.live_viiper_verified);
    assert_eq!(
        snap.selected_test_reference,
        Some(GamepadBackendKind::LegacyVigemTestOnly)
    );

    // Must refuse activating unverified VIIPER or switching while a session is active.
    let err_viiper = registry
        .validate_switch(GamepadBackendKind::ViiperPrototype, false)
        .err()
        .expect("VIIPER must not validate as Ready");
    assert_eq!(err_viiper.code, ErrorCode::NotImplemented);

    let err_busy = registry
        .validate_switch(GamepadBackendKind::Mock, true)
        .err()
        .expect("Cannot switch backend during an active session");
    assert_eq!(err_busy.code, ErrorCode::EngineAlreadyRunning);

    let ready_mock = registry
        .validate_switch(GamepadBackendKind::Mock, false)
        .expect("Mock test backend validates when session idle");
    ready_mock.reset_all_inputs().unwrap();
    assert_eq!(counter.load(Ordering::SeqCst), 1);

    let broken_mock = MockGamepadBackend {
        fail_reset: true,
        ..Default::default()
    };
    assert!(broken_mock.reset_all_inputs().is_err());
}

#[test]
fn track_a_ipc_reports_virtual_gamepad_and_audio_audits() {
    let temp = std::env::temp_dir().join("nexadesk_m4a_test_state.json");
    let mut mgr = HostManager::new_with_store(
        Box::new(DummyProcCtrl),
        Box::new(DummyCapProbe),
        GamingSunshineAdapter::with_executable(None),
        DesktopNexaAdapter::with_executable(None),
        AtomicStateStore::new(temp),
        false,
    );
    let caller = CallerContext {
        is_local: true,
        same_user_sid: true,
        peer_pid: Some(4242),
    };

    let gp_req = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "m4a-gp-1".to_string(),
        action: IpcCommand::GetVirtualGamepadStatus,
    })
    .unwrap();
    let gp_resp = handle_ipc_frame(&gp_req, caller, &mut mgr);
    assert!(gp_resp.ok);
    let matrix: VirtualGamepadMatrix = serde_json::from_value(gp_resp.result.unwrap()).unwrap();
    assert!(!matrix.production_backend_ready);
    assert!(!matrix.live_viiper_verified);
    assert_eq!(matrix.backends.len(), 3);

    let aud_req = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "m4a-aud-1".to_string(),
        action: IpcCommand::GetDesktopAudioAudit,
    })
    .unwrap();
    let aud_resp = handle_ipc_frame(&aud_req, caller, &mut mgr);
    assert!(aud_resp.ok);
    let aud: nexadesk_host_manager::DesktopAudioAuditReport =
        serde_json::from_value(aud_resp.result.unwrap()).unwrap();
    assert!(aud.vb_cable_present);
    assert!(aud.physical_render_present);
    assert_eq!(
        aud.native_wasapi_status,
        DesktopAudioTransportStatus::NativeLoopbackReady
    );
    assert_eq!(
        aud.browser_viewer_status,
        DesktopAudioTransportStatus::BrowserWebRtcUnimplemented
    );
    assert!(!aud.physical_audio_playback_verified);
}

#[test]
fn track_b_detects_copyresource_mismatch_and_tone_maps_hdr_without_breaking_sdr() {
    // Reproduce exact upstream D3D11 CopyResource mismatch from nexa-media/windows/{capture,gpu}.rs
    let mismatch = validate_copy_resource_compatibility(
        DxgiPixelFormat::R16G16B16A16Float,
        DxgiPixelFormat::B8G8R8A8Unorm,
    )
    .expect_err("FP16 -> BGRA8 CopyResource must fail validation");
    assert_eq!(mismatch.code, "D3D11_COPYRESOURCE_FORMAT_MISMATCH");

    assert!(validate_copy_resource_compatibility(
        DxgiPixelFormat::B8G8R8A8Unorm,
        DxgiPixelFormat::B8G8R8A8Unorm
    )
    .is_ok());

    // Half-float decode checks
    assert!((f16_bits_to_f32(0x3C00) - 1.0).abs() < 1e-4);
    assert!((f16_bits_to_f32(0x0000) - 0.0).abs() < 1e-6);
    assert_eq!(linear_to_srgb_u8(0.0), 0);
    assert_eq!(linear_to_srgb_u8(1.0), 255);

    // Build 2x1 HDR scRGB frame (16 bytes per row): bright HDR red-orange (4.0, 1.0, 0.25) + paper white (1.0, 1.0, 1.0)
    let mut hdr_buf = Vec::new();
    hdr_buf.extend_from_slice(&encode_rgba_f16_pixel(4.0, 1.0, 0.25, 1.0));
    hdr_buf.extend_from_slice(&encode_rgba_f16_pixel(1.0, 1.0, 1.0, 1.0));

    let bgra = convert_frame_to_bgra8_sdr(
        &hdr_buf,
        DxgiPixelFormat::R16G16B16A16Float,
        2,
        1,
        16,
        &HdrToneMapConfig::default(),
    )
    .expect("HDR tone-map conversion succeeds");
    assert_eq!(bgra.len(), 8);
    // Pixel 0 BGRA ordering: R > G > B, all non-zero and non-black
    assert!(bgra[2] > bgra[1] && bgra[1] > bgra[0]);
    assert!(bgra[2] > 180);
    assert_eq!(bgra[3], 255);
    // Pixel 1 paper white (1.0, 1.0, 1.0): neutral grey/white, not black
    assert_eq!(bgra[4], bgra[5]);
    assert_eq!(bgra[5], bgra[6]);
    assert!(bgra[4] > 150);

    // ACES Filmic curve + pathological NaN / -Inf / +Inf pixel safety
    let aces_cfg = HdrToneMapConfig {
        operator: HdrToneMapOperator::AcesFilmicApprox,
        ..Default::default()
    };
    let nan_px = encode_rgba_f16_pixel(f32::NAN, f32::NEG_INFINITY, f32::INFINITY, 1.0);
    let mapped_nan = tone_map_scrgb_pixel(nan_px, &aces_cfg);
    assert_eq!(mapped_nan, [0, 0, 0, 255]);

    // Wrong 4-bpp pitch on R16G16B16A16_FLOAT must be rejected (guards against capture.rs w*4 truncation)
    let truncated_err = convert_frame_to_bgra8_sdr(
        &hdr_buf[..8],
        DxgiPixelFormat::R16G16B16A16Float,
        2,
        1,
        8,
        &HdrToneMapConfig::default(),
    )
    .expect_err("Truncated pitch on 8-bpp surface must error cleanly");
    assert_eq!(truncated_err.code, ErrorCode::InvalidIpcRequest);

    // SDR B8G8R8A8_UNORM must remain bit-exact passthrough!
    let sdr_in = vec![12u8, 34, 56, 255, 90, 120, 200, 255];
    let sdr_out = convert_frame_to_bgra8_sdr(
        &sdr_in,
        DxgiPixelFormat::B8G8R8A8Unorm,
        2,
        1,
        8,
        &HdrToneMapConfig::default(),
    )
    .unwrap();
    assert_eq!(sdr_out, sdr_in);
}

#[test]
fn track_c_audio_audit_separates_native_wasapi_from_unimplemented_browser_audio() {
    assert_eq!(
        classify_audio_endpoint("CABLE Input (VB-Audio Virtual Cable)"),
        AudioEndpointKind::VbCableVirtual
    );
    assert_eq!(
        classify_audio_endpoint("Speakers (Realtek(R) Audio)"),
        AudioEndpointKind::PhysicalRender
    );

    let empty_audit = audit_desktop_audio_pipeline(&[]);
    assert_eq!(
        empty_audit.native_wasapi_status,
        DesktopAudioTransportStatus::NoActiveRenderEndpoint
    );
    assert_eq!(
        empty_audit.browser_viewer_status,
        DesktopAudioTransportStatus::BrowserWebRtcUnimplemented
    );
    assert!(!empty_audit.physical_audio_playback_verified);
    assert_eq!(empty_audit.browser_blockers.len(), 4);

    let live_audit =
        audit_desktop_audio_pipeline(&["CABLE Input (VB-Audio Virtual Cable)".to_string()]);
    assert!(live_audit.vb_cable_present);
    assert!(!live_audit.physical_render_present);
    assert_eq!(
        live_audit.native_wasapi_status,
        DesktopAudioTransportStatus::NativeLoopbackReady
    );
}
