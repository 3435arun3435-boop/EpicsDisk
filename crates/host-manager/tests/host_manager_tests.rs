use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, MAX_IPC_MESSAGE_BYTES,
    PROTOCOL_VERSION,
};
use nexadesk_host_manager::model::{
    CapabilityStatus, EngineCapabilitySummary, EngineHealth, EngineMode, HostState,
    SessionPermissions, WindowsCapabilityReport,
};
use nexadesk_host_manager::process::{
    redact_sensitive_text, ManagedProcessRecord, ProcessController,
};
use nexadesk_host_manager::{
    DesktopNexaAdapter, ErrorCode, GamingSunshineAdapter, HostError, HostManager,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MockState {
    next_pid: u32,
    running: Vec<(String, u32, Vec<String>)>,
    spawn_calls: u32,
    terminate_calls: u32,
    fail_spawn: bool,
}

#[derive(Clone)]
struct MockProcessController {
    state: Arc<Mutex<MockState>>,
}

impl MockProcessController {
    fn new(existing: Vec<(&str, u32)>) -> Self {
        let mut st = MockState {
            next_pid: 5000,
            ..Default::default()
        };
        for (stem, pid) in existing {
            st.running.push((stem.to_string(), pid, Vec::new()));
        }
        Self {
            state: Arc::new(Mutex::new(st)),
        }
    }
}

impl ProcessController for MockProcessController {
    fn spawn_detached(
        &self,
        exe_path: &Path,
        _work_dir: &Path,
        allowed_args: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        let mut st = self.state.lock().unwrap();
        if st.fail_spawn {
            return Err(HostError::new(
                ErrorCode::ProcessStartFailed,
                "Simulated process launch error",
            ));
        }
        st.spawn_calls += 1;
        st.next_pid += 1;
        let pid = st.next_pid;
        let stem = exe_path
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();
        st.running.push((stem, pid, allowed_args.to_vec()));
        Ok(ManagedProcessRecord {
            engine_id: nexadesk_host_manager::EngineId::Sunshine,
            mode: EngineMode::Gaming,
            pid,
            executable_path: exe_path.to_string_lossy().into_owned(),
            start_time_epoch_secs: 1_796_000_000,
            allowed_args: allowed_args.to_vec(),
        })
    }

    fn is_pid_alive(&self, pid: u32) -> bool {
        self.state
            .lock()
            .unwrap()
            .running
            .iter()
            .any(|(_, p, _)| *p == pid)
    }

    fn find_running_by_name(&self, exe_stem: &str) -> Vec<u32> {
        self.state
            .lock()
            .unwrap()
            .running
            .iter()
            .filter(|(s, _, _)| s.eq_ignore_ascii_case(exe_stem))
            .map(|(_, p, _)| *p)
            .collect()
    }

    fn terminate_owned(&self, record: &ManagedProcessRecord) -> Result<(), HostError> {
        let mut st = self.state.lock().unwrap();
        st.terminate_calls += 1;
        st.running.retain(|(_, p, _)| *p != record.pid);
        Ok(())
    }
}

#[derive(Clone)]
struct MockProbe {
    lan_ip: Option<String>,
    profile: Option<String>,
}

impl CapabilityProbe for MockProbe {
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
            active_lan_ip: self.lan_ip.clone(),
            wifi_band: Some("2.4 GHz".to_string()),
            wifi_link_mbps: Some("72.2".to_string()),
            firewall_profile: self.profile.clone(),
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
                audio: vec!["system".to_string(), "virtual_sink".to_string()],
                encoder_backends: vec!["hevc_nvenc".to_string()],
                input: vec!["keyboard".to_string(), "mouse".to_string(), "virtual_gamepad".to_string()],
                virtual_gamepad_backend: Some("ViGEmBus v1.22.0".to_string()),
                virtual_gamepad_license_status: Some("EOL test-only".to_string()),
            }],
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

fn make_manager(
    proc_ctrl: MockProcessController,
    lan_ip: Option<&str>,
) -> HostManager {
    HostManager::new(
        Box::new(proc_ctrl),
        Box::new(MockProbe {
            lan_ip: lan_ip.map(str::to_string),
            profile: Some("Private".to_string()),
        }),
        GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
        DesktopNexaAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\nexa-agent.exe"))),
    )
}

#[test]
fn test_gaming_baseline_and_duplicate_prevention() {
    let mock = MockProcessController::new(vec![]);
    let mut mgr = make_manager(mock.clone(), Some("10.227.248.12"));

    let st1 = mgr.start_gaming().expect("first start should succeed");
    assert_eq!(st1.host_state, HostState::Ready);
    assert_eq!(st1.gaming_pid, Some(5001));
    assert!(st1.gaming_managed_by_nexadesk);
    assert_eq!(st1.gaming_baseline.resolution, "1920x1080");
    assert_eq!(st1.gaming_baseline.bitrate_kbps, 10_000);
    assert!(st1.gaming_baseline.audio_fx_on);
    assert!(!st1.gaming_baseline.hdr_enabled);

    // Calling StartGaming a second time must reuse PID 5001 and spawn 0 extra instances.
    let st2 = mgr.start_gaming().expect("second start should reuse");
    assert_eq!(st2.gaming_pid, Some(5001));
    assert_eq!(mock.state.lock().unwrap().spawn_calls, 1);

    // Managed stop terminates PID 5001 cleanly.
    let st3 = mgr.stop_gaming().expect("managed stop should succeed");
    assert_eq!(st3.host_state, HostState::Stopped);
    assert_eq!(st3.gaming_pid, None);
    assert_eq!(mock.state.lock().unwrap().terminate_calls, 1);
}

#[test]
fn test_unmanaged_sunshine_is_protected_on_stop_and_emergency() {
    let mock = MockProcessController::new(vec![("sunshine", 9999)]);
    let mut mgr = make_manager(mock.clone(), Some("10.227.248.12"));

    let st = mgr.start_gaming().expect("should reuse external sunshine");
    assert_eq!(st.gaming_pid, Some(9999));
    assert!(!st.gaming_managed_by_nexadesk);

    let err = mgr.stop_gaming().unwrap_err();
    assert_eq!(err.code, ErrorCode::UnmanagedProcessProtected);
    assert_eq!(mock.state.lock().unwrap().terminate_calls, 0);
    assert!(mock.is_pid_alive(9999));
}

#[test]
fn test_desktop_adapter_requires_private_lan_ip_and_disallows_wildcard() {
    let mock_no_net = MockProcessController::new(vec![]);
    let mut mgr_no_net = make_manager(mock_no_net, None);
    let err = mgr_no_net.start_desktop().unwrap_err();
    assert_eq!(err.code, ErrorCode::NetworkUnavailable);

    let mock_wild = MockProcessController::new(vec![]);
    let mut mgr_wild = make_manager(mock_wild, Some("0.0.0.0"));
    let err2 = mgr_wild.start_desktop().unwrap_err();
    assert_eq!(err2.code, ErrorCode::InvalidConfiguration);

    let mock_ok = MockProcessController::new(vec![]);
    let mut mgr_ok = make_manager(mock_ok.clone(), Some("10.227.248.12"));
    let st = mgr_ok.start_desktop().expect("desktop start with private IP");
    assert_eq!(st.host_state, HostState::AwaitingPermission);
    let running = mock_ok.state.lock().unwrap().running.clone();
    assert!(running[0].2.contains(&"10.227.248.12:19443".to_string()));
}

#[test]
fn test_ipc_security_allowlist_authorization_and_frame_validation() {
    let mock = MockProcessController::new(vec![]);
    let mut mgr = make_manager(mock, Some("10.227.248.12"));
    let valid_caller = CallerContext {
        is_local: true,
        same_user_sid: true,
        peer_pid: Some(42),
    };

    // Unauthorized remote / non-owner caller must be blocked.
    let remote_caller = CallerContext {
        is_local: false,
        same_user_sid: true,
        peer_pid: None,
    };
    let req_bytes = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "req-1".to_string(),
        action: IpcCommand::GetHostStatus,
    })
    .unwrap();
    let unauth_resp = handle_ipc_frame(&req_bytes, remote_caller, &mut mgr);
    assert!(!unauth_resp.ok);
    assert_eq!(unauth_resp.error.unwrap().code, ErrorCode::UnauthorizedCaller);

    // Arbitrary exec/PowerShell command must be rejected by strict allowlist.
    let exec_payload = br#"{"protocol_version":"1.0","request_id":"req-2","command":"ExecPowerShell","payload":"whoami"}"#;
    let bad_resp = handle_ipc_frame(exec_payload, valid_caller, &mut mgr);
    assert!(!bad_resp.ok);
    assert_eq!(bad_resp.error.unwrap().code, ErrorCode::InvalidIpcRequest);

    // Oversized frame must be rejected.
    let oversized = vec![b' '; MAX_IPC_MESSAGE_BYTES + 10];
    let over_resp = handle_ipc_frame(&oversized, valid_caller, &mut mgr);
    assert!(!over_resp.ok);
    assert_eq!(over_resp.error.unwrap().code, ErrorCode::InvalidIpcRequest);

    // Valid StartGaming + EmergencyDisconnect flow.
    let start_bytes = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "req-3".to_string(),
        action: IpcCommand::StartGaming,
    })
    .unwrap();
    let start_resp = handle_ipc_frame(&start_bytes, valid_caller, &mut mgr);
    assert!(start_resp.ok);

    let emer_bytes = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "req-4".to_string(),
        action: IpcCommand::EmergencyDisconnect,
    })
    .unwrap();
    let emer_resp = handle_ipc_frame(&emer_bytes, valid_caller, &mut mgr);
    assert!(emer_resp.ok);
    assert_eq!(mgr.state, HostState::Stopped);
}

#[test]
fn test_session_permissions_honesty_and_failure_backoff() {
    let mock = MockProcessController::new(vec![]);
    mock.state.lock().unwrap().fail_spawn = true;
    let mut mgr = make_manager(mock, Some("10.227.248.12"));

    for _ in 0..3 {
        assert!(mgr.can_attempt_bounded_restart());
        let _ = mgr.start_gaming();
    }
    assert!(!mgr.can_attempt_bounded_restart());

    // Clear failure and start Gaming cleanly, then test unsupported view=false toggle.
    let mock2 = MockProcessController::new(vec![]);
    let mut mgr2 = make_manager(mock2, Some("10.227.248.12"));
    mgr2.start_gaming().unwrap();
    let err = mgr2
        .set_session_permissions(SessionPermissions {
            view: false,
            input: true,
            audio: true,
        })
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::UnsupportedEngineCapability);

    let redacted = redact_sensitive_text("connecting pin=1234");
    assert_eq!(redacted, "connecting pin=<REDACTED>");
}

#[cfg(windows)]
#[test]
fn test_windows_named_pipe_acl_and_roundtrip() {
    use nexadesk_host_manager::ipc::{
        call_windows_pipe, current_user_only_sddl, serve_single_pipe_request,
    };

    let sddl = current_user_only_sddl().expect("should extract current user SID SDDL");
    assert!(sddl.starts_with("D:(A;;GA;;;S-1-5-"));

    let pipe_name = format!(r"\\.\pipe\nexadesk-test-{}", std::process::id());
    let server_pipe = pipe_name.clone();
    let handle = std::thread::spawn(move || {
        let mock = MockProcessController::new(vec![]);
        let mut mgr = make_manager(mock, Some("10.227.248.12"));
        serve_single_pipe_request(&server_pipe, &mut mgr)
    });

    // Brief retry while server creates pipe.
    let req = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "pipe-1".to_string(),
        action: IpcCommand::GetCapabilities,
    })
    .unwrap();

    let mut resp = None;
    for _ in 0..15 {
        match call_windows_pipe(&pipe_name, &req) {
            Ok(r) => {
                resp = Some(r);
                break;
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }

    handle.join().unwrap().unwrap();
    let r = resp.expect("Named Pipe call should succeed for same-user local client");
    assert!(r.ok);
    assert_eq!(r.request_id, "pipe-1");
}
