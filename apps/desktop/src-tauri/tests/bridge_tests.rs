use nexadesk_desktop_lib::bridge::{BridgeError, HostManagerBridge, ManagerTransport};
use nexadesk_desktop_lib::tray::{render_tray_icon, TrayVisualState};
use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::process::{ManagedProcessRecord, ProcessController, ProcessIdentity};
use nexadesk_host_manager::{
    CapabilityStatus, DesktopNexaAdapter, DesktopStatusSnapshot, EngineCapabilitySummary,
    EngineHealth, EngineMode, ErrorCode, GamingActionOutcome, GamingActionResult,
    GamingProfileConfig, GamingSunshineAdapter, HostError, HostManager, HostState,
    HostStatusSnapshot, IpcCommand, IpcResponse, ManagerRuntimeState, OwnershipKind,
    RuntimeEngineDetails, SessionPermissions, SessionStatus, WindowsCapabilityReport,
    PROTOCOL_VERSION,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MockTransportState {
    running: bool,
    spawn_calls: u32,
    gaming_pid: Option<u32>,
    gaming_managed: bool,
    fail_io: bool,
    return_invalid_payload: bool,
    commands_seen: Vec<String>,
}

struct MockTransport {
    state: Arc<Mutex<MockTransportState>>,
}

impl MockTransport {
    fn new(running: bool) -> Self {
        Self {
            state: Arc::new(Mutex::new(MockTransportState {
                running,
                ..Default::default()
            })),
        }
    }
}

fn sample_snapshot(st: &MockTransportState) -> HostStatusSnapshot {
    HostStatusSnapshot {
        protocol_version: PROTOCOL_VERSION.to_string(),
        runtime_state: if st.running {
            ManagerRuntimeState::Ready
        } else {
            ManagerRuntimeState::NotRunning
        },
        host_state: if st.gaming_pid.is_some() {
            HostState::Ready
        } else {
            HostState::Stopped
        },
        active_mode: st.gaming_pid.map(|_| EngineMode::Gaming),
        gaming_health: if st.gaming_pid.is_some() {
            EngineHealth::Healthy
        } else {
            EngineHealth::NotRunning
        },
        gaming_pid: st.gaming_pid,
        gaming_managed_by_nexadesk: st.gaming_managed,
        gaming_ownership: st.gaming_pid.map(|_| {
            if st.gaming_managed {
                OwnershipKind::ManagedByNative
            } else {
                OwnershipKind::ExternalUnmanaged
            }
        }),
        gaming_details: RuntimeEngineDetails::default(),
        desktop_health: EngineHealth::NotRunning,
        desktop_pid: None,
        desktop_managed_by_nexadesk: false,
        desktop_live_launch_supported: false,
        local_lan_ip: Some("10.227.248.12".to_string()),
        network_profile: Some("Private".to_string()),
        connection_status: "CONNECTION_READY".to_string(),
        visible_session_indicator: st.gaming_pid.is_some(),
        gaming_baseline: GamingProfileConfig::default(),
        warnings: Vec::new(),
    }
}

impl ManagerTransport for MockTransport {
    fn send_command(&self, _pipe_name: &str, cmd: IpcCommand) -> Result<IpcResponse, HostError> {
        let mut st = self.state.lock().unwrap();
        st.commands_seen.push(format!("{cmd:?}"));

        if st.fail_io {
            return Err(HostError::new(
                ErrorCode::IoError,
                "Simulated broken pipe with token=secret123",
            ));
        }

        if !st.running {
            return Err(HostError::new(
                ErrorCode::Timeout,
                "NOT_RUNNING: NexaDesk Native Host Manager Named Pipe server is not active",
            ));
        }

        if st.return_invalid_payload {
            return Ok(IpcResponse {
                protocol_version: PROTOCOL_VERSION.to_string(),
                request_id: "mock-bad".to_string(),
                ok: true,
                result: Some(Value::String("not-a-snapshot-object".to_string())),
                error: None,
            });
        }

        let ok_resp = |val: Value| IpcResponse {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: "mock-ok".to_string(),
            ok: true,
            result: Some(val),
            error: None,
        };

        let err_resp = |code: ErrorCode, msg: &str| IpcResponse {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: "mock-err".to_string(),
            ok: false,
            result: None,
            error: Some(HostError::new(code, msg)),
        };

        match cmd {
            IpcCommand::GetHostStatus => {
                Ok(ok_resp(serde_json::to_value(sample_snapshot(&st)).unwrap()))
            }
            IpcCommand::StartGaming => {
                if st.gaming_pid.is_none() {
                    st.gaming_pid = Some(4321);
                    st.gaming_managed = true;
                }
                let res = GamingActionResult {
                    outcome: GamingActionOutcome::HostReady,
                    message: "HOST_READY".to_string(),
                    session: SessionStatus {
                        host_state: HostState::Ready,
                        active_mode: Some(EngineMode::Gaming),
                        active_engine: None,
                        visible_indicator_active: true,
                        awaiting_host_consent: false,
                        remote_peer_hint: None,
                        permissions: SessionPermissions::default(),
                        permission_enforcement: None,
                        local_lan_ip: Some("10.227.248.12".to_string()),
                        network_profile: Some("Private".to_string()),
                    },
                    details: RuntimeEngineDetails::default(),
                    warnings: Vec::new(),
                };
                Ok(ok_resp(serde_json::to_value(res).unwrap()))
            }
            IpcCommand::StopGaming => {
                if st.gaming_pid.is_some() && !st.gaming_managed {
                    return Ok(err_resp(
                        ErrorCode::UnmanagedProcessProtected,
                        "UNMANAGED_PROCESS_REFUSED: external Sunshine protected",
                    ));
                }
                st.gaming_pid = None;
                st.gaming_managed = false;
                Ok(ok_resp(serde_json::to_value(sample_snapshot(&st)).unwrap()))
            }
            IpcCommand::EmergencyDisconnect => {
                if st.gaming_pid.is_some() && !st.gaming_managed {
                    return Ok(err_resp(
                        ErrorCode::UnmanagedProcessProtected,
                        "UNMANAGED_PROCESS_REFUSED",
                    ));
                }
                st.gaming_pid = None;
                st.gaming_managed = false;
                Ok(ok_resp(serde_json::to_value(sample_snapshot(&st)).unwrap()))
            }
            IpcCommand::StartDesktop | IpcCommand::StopDesktop => Ok(err_resp(
                ErrorCode::NotImplemented,
                "NOT_IMPLEMENTED: Desktop live launch disabled",
            )),
            IpcCommand::GetDesktopStatus => {
                let d = DesktopStatusSnapshot {
                    engine_id: nexadesk_host_manager::EngineId::NexadeskDesktop,
                    health: EngineHealth::NotRunning,
                    available: true,
                    live_launch_supported: false,
                    pid: None,
                    status_code: "CONDITIONAL_NOT_IMPLEMENTED".to_string(),
                    message: "Disabled".to_string(),
                    limits: vec!["Lacks HDR tone-mapping".to_string()],
                };
                Ok(ok_resp(serde_json::to_value(d).unwrap()))
            }
            IpcCommand::ShutdownManager => {
                st.running = false;
                Ok(ok_resp(serde_json::json!({
                    "runtime_state": "STOPPING",
                    "message": "Stopping cleanly"
                })))
            }
            _ => Ok(err_resp(
                ErrorCode::InvalidIpcRequest,
                "Unsupported in mock",
            )),
        }
    }

    fn spawn_serve(&self, _exe_path: &Path) -> Result<u32, HostError> {
        let mut st = self.state.lock().unwrap();
        st.spawn_calls += 1;
        st.running = true;
        Ok(9001)
    }
}

#[test]
fn test_bridge_not_running_startup_and_duplicate_prevention() {
    let transport = Arc::new(MockTransport::new(false));
    let dummy_exe = std::env::current_exe().unwrap();
    let bridge = HostManagerBridge::with_transport(
        r"\\.\pipe\test-pipe",
        Some(dummy_exe),
        transport.clone(),
    );

    // 1. Detects NOT_RUNNING cleanly.
    let err = bridge.get_host_status().unwrap_err();
    assert!(err.manager_not_running);

    // 2. Explicitly starts Host Manager once.
    let snap = bridge.start_host_manager().unwrap();
    assert_eq!(snap.runtime_state, ManagerRuntimeState::Ready);
    assert_eq!(transport.state.lock().unwrap().spawn_calls, 1);

    // 3. Duplicate start_host_manager reuses existing without spawning another instance.
    let snap2 = bridge.start_host_manager().unwrap();
    assert_eq!(snap2.runtime_state, ManagerRuntimeState::Ready);
    assert_eq!(transport.state.lock().unwrap().spawn_calls, 1);

    // 4. Graceful shutdown reports STOPPING and future checks report NOT_RUNNING.
    let ack = bridge.shutdown_host_manager().unwrap();
    assert_eq!(ack.runtime_state, "STOPPING");
    assert!(bridge.get_host_status().unwrap_err().manager_not_running);
}

#[test]
fn test_bridge_gaming_lifecycle_unmanaged_protection_and_desktop_not_implemented() {
    let transport = Arc::new(MockTransport::new(true));
    let bridge = HostManagerBridge::with_transport(r"\\.\pipe\test-pipe", None, transport.clone());

    let started = bridge.start_gaming().unwrap();
    assert_eq!(started.outcome, GamingActionOutcome::HostReady);

    let stopped = bridge.stop_gaming().unwrap();
    assert_eq!(stopped.gaming_pid, None);

    // Inject unmanaged Sunshine PID: both stop_gaming and restart_gaming must refuse safely.
    {
        let mut st = transport.state.lock().unwrap();
        st.gaming_pid = Some(9999);
        st.gaming_managed = false;
    }
    let stop_err = bridge.stop_gaming().unwrap_err();
    assert_eq!(stop_err.code, "unmanaged_process_protected");
    let restart_err = bridge.restart_gaming().unwrap_err();
    assert_eq!(restart_err.code, "unmanaged_process_protected");

    // Managed restart stops and restarts cleanly.
    {
        let mut st = transport.state.lock().unwrap();
        st.gaming_managed = true;
    }
    let restarted = bridge.restart_gaming().unwrap();
    assert_eq!(restarted.outcome, GamingActionOutcome::HostReady);

    // Emergency disconnect clears managed session.
    let em = bridge.emergency_disconnect().unwrap();
    assert_eq!(em.gaming_pid, None);

    // Desktop NOT_IMPLEMENTED preserved end-to-end.
    let d_stat = bridge.get_desktop_status().unwrap();
    assert!(!d_stat.live_launch_supported);
    assert_eq!(bridge.start_desktop().unwrap_err().code, "not_implemented");
    assert_eq!(bridge.stop_desktop().unwrap_err().code, "not_implemented");
}

#[test]
fn test_bridge_redacts_secrets_and_rejects_invalid_ipc_payloads() {
    let transport = Arc::new(MockTransport::new(true));
    let bridge = HostManagerBridge::with_transport(r"\\.\pipe\test-pipe", None, transport.clone());

    // Transport failure with secret token=... must redact token value.
    transport.state.lock().unwrap().fail_io = true;
    let err = bridge.get_host_status().unwrap_err();
    assert!(!err.message.contains("secret123"));
    assert!(err.message.contains("token=<REDACTED>"));

    // Invalid JSON schema payload from pipe must fail cleanly.
    {
        let mut st = transport.state.lock().unwrap();
        st.fail_io = false;
        st.return_invalid_payload = true;
    }
    let bad = bridge.get_host_status().unwrap_err();
    assert_eq!(bad.code, "invalid_ipc_request");

    // Tray icon renderer produces valid 32x32 RGBA buffers for all visual states.
    for state in [
        TrayVisualState::RunningHealthy,
        TrayVisualState::RunningIdle,
        TrayVisualState::Attention,
        TrayVisualState::Stopped,
        TrayVisualState::Error,
    ] {
        let img = render_tray_icon(state);
        assert_eq!(img.width(), 32);
        assert_eq!(img.height(), 32);
    }
}

struct LiveMockProc;
impl ProcessController for LiveMockProc {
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

struct LiveMockProbe;
impl CapabilityProbe for LiveMockProbe {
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
            active_lan_ip: Some("10.227.248.12".to_string()),
            wifi_band: Some("2.4 GHz".to_string()),
            wifi_link_mbps: Some("72.2".to_string()),
            firewall_profile: Some("Private".to_string()),
            firewall_private_rules_status: CapabilityStatus::Available,
            firewall_public_exposure_warning: false,
            sunshine_install_status: CapabilityStatus::Available,
            sunshine_running: false,
            vb_cable_status: CapabilityStatus::Available,
            audio_capture_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".to_string()],
            controller_backend_name: Some("ViGEmBus v1.22.0".to_string()),
            controller_backend_status: CapabilityStatus::Detected,
            controller_production_target: "Alia5/VIIPER v0.9.0".to_string(),
            engines: vec![EngineCapabilitySummary {
                engine_id: "sunshine".to_string(),
                version: "v2026.914.233613-lite".to_string(),
                upstream_commit: "738edb64".to_string(),
                mode: EngineMode::Gaming,
                available: true,
                health: EngineHealth::NotRunning,
                capture: vec!["display".to_string()],
                audio: vec!["virtual_sink".to_string()],
                encoder_backends: vec!["hevc_nvenc".to_string()],
                input: vec!["virtual_gamepad".to_string()],
                virtual_gamepad_backend: Some("ViGEmBus v1.22.0".to_string()),
                virtual_gamepad_license_status: Some("EOL test-only".to_string()),
            }],
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

#[cfg(windows)]
#[test]
fn test_real_windows_named_pipe_bridge_roundtrip() {
    use nexadesk_desktop_lib::bridge::WindowsPipeTransport;
    use nexadesk_host_manager::ipc::serve_pipe_loop;

    let pipe_name = format!(
        r"\\.\pipe\nexadesk-tauri-bridge-test-{}",
        std::process::id()
    );
    let server_pipe = pipe_name.clone();

    let handle = std::thread::spawn(move || {
        let mut mgr = HostManager::new(
            Box::new(LiveMockProc),
            Box::new(LiveMockProbe),
            GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
            DesktopNexaAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\nexa-agent.exe"))),
        );
        serve_pipe_loop(&server_pipe, None, &mut mgr, None)
    });

    let bridge =
        HostManagerBridge::with_transport(&pipe_name, None, Arc::new(WindowsPipeTransport));

    let mut snap = None;
    for _ in 0..25 {
        if let Ok(s) = bridge.get_host_status() {
            snap = Some(s);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    let st = snap.expect("Tauri bridge should talk cleanly over real Windows Named Pipe");
    assert_eq!(st.runtime_state, ManagerRuntimeState::Ready);

    let caps = bridge.get_capabilities().unwrap();
    assert_eq!(caps.gpu_name.as_deref(), Some("NVIDIA GeForce GTX 1650"));

    let desk = bridge.get_desktop_status().unwrap();
    assert!(!desk.live_launch_supported);
    assert_eq!(bridge.start_desktop().unwrap_err().code, "not_implemented");

    let shut = bridge.shutdown_host_manager().unwrap();
    assert_eq!(shut.runtime_state, "STOPPING");
    handle.join().unwrap().unwrap();
}

#[test]
fn test_bridge_error_from_host_error() {
    let e = BridgeError::from_host_error(HostError::new(
        ErrorCode::Timeout,
        "NOT_RUNNING: pipe missing",
    ));
    assert!(e.manager_not_running);
}

#[test]
fn test_bridge_validates_incident_notes_and_profile_presets_before_ipc() {
    let transport = Arc::new(MockTransport::new(false));
    let bridge = HostManagerBridge::with_transport(r"\\.\pipe\test-pipe", None, transport.clone());

    let too_long = "x".repeat(281);
    let err_len = bridge.mark_incident(Some(too_long)).unwrap_err();
    assert_eq!(err_len.code, "invalid_ipc_request");

    let err_ctrl = bridge
        .mark_incident(Some("\u{0000}\u{0007}".to_string()))
        .unwrap_err();
    assert_eq!(err_ctrl.code, "invalid_ipc_request");

    let err_preset = bridge
        .recommend_gaming_profile("turbo_fake_mode")
        .unwrap_err();
    assert_eq!(err_preset.code, "invalid_ipc_request");
    assert_eq!(transport.state.lock().unwrap().commands_seen.len(), 0);
}

#[cfg(windows)]
#[test]
fn test_bridge_remaining_7_ipc_commands_end_to_end_over_pipe() {
    use nexadesk_desktop_lib::bridge::WindowsPipeTransport;
    use nexadesk_host_manager::ipc::serve_pipe_loop;

    let pipe_name = format!(r"\\.\pipe\nexadesk-tauri-7cmds-test-{}", std::process::id());
    let server_pipe = pipe_name.clone();
    let handle = std::thread::spawn(move || {
        let mut mgr = HostManager::new(
            Box::new(LiveMockProc),
            Box::new(LiveMockProbe),
            GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
            DesktopNexaAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\nexa-agent.exe"))),
        );
        serve_pipe_loop(&server_pipe, None, &mut mgr, None)
    });

    let bridge =
        HostManagerBridge::with_transport(&pipe_name, None, Arc::new(WindowsPipeTransport));

    let mut telemetry = None;
    for _ in 0..25 {
        if let Ok(report) = bridge.get_gaming_telemetry() {
            telemetry = Some(report);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    let report = telemetry.expect("get_gaming_telemetry should succeed over live pipe");
    assert_eq!(report.sample.ram_total_mb, 16384);

    let marker = bridge
        .mark_incident(Some("  stutter during menu transition \n".to_string()))
        .expect("mark_incident should succeed");
    assert_eq!(marker.note, "stutter during menu transition");

    let paths = bridge
        .get_network_paths()
        .expect("get_network_paths should succeed");
    assert!(!paths.transparent_roaming_supported);

    let rec = bridge
        .recommend_gaming_profile("smooth_gameplay")
        .expect("recommend_gaming_profile should succeed");
    assert!(!rec.sunshine_conf_mutated);

    let audio = bridge
        .get_desktop_audio_audit()
        .expect("get_desktop_audio_audit should succeed");
    assert!(!audio.physical_audio_playback_verified);

    let gamepad = bridge
        .get_virtual_gamepad_status()
        .expect("get_virtual_gamepad_status should succeed");
    assert!(!gamepad.live_viiper_verified);

    let sess = bridge
        .set_session_permissions(SessionPermissions {
            view: true,
            input: false,
            audio: true,
        })
        .expect("set_session_permissions should update when no dynamic restriction blocks it");
    assert!(!sess.permissions.input);

    let _ = bridge.shutdown_host_manager().unwrap();
    handle.join().unwrap().unwrap();
}
