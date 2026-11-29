use nexadesk_host_manager::capabilities::CapabilityProbe;
use nexadesk_host_manager::ipc::{
    handle_ipc_frame, CallerContext, IpcCommand, IpcRequest, MAX_IPC_MESSAGE_BYTES,
    PROTOCOL_VERSION,
};
use nexadesk_host_manager::model::{
    CapabilityStatus, DesktopStatusSnapshot, EngineCapabilitySummary, EngineHealth, EngineMode,
    GamingActionOutcome, GamingActionResult, HostState, HostStatusSnapshot, ManagerRuntimeState,
    OwnershipKind, SessionPermissions, WindowsCapabilityReport,
};
use nexadesk_host_manager::process::{
    redact_sensitive_text, verify_record_identity, AtomicStateStore, ManagedProcessRecord,
    ProcessController, ProcessIdentity,
};
use nexadesk_host_manager::{
    DesktopNexaAdapter, EngineAdapter, ErrorCode, GamingSunshineAdapter, HostError, HostManager,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct MockRunningProc {
    stem: String,
    pid: u32,
    exe_path: String,
    creation_time_100ns: u64,
}

#[derive(Default)]
struct MockState {
    next_pid: u32,
    next_ctime: u64,
    running: Vec<MockRunningProc>,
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
            next_ctime: 10_000,
            ..Default::default()
        };
        for (stem, pid) in existing {
            st.next_ctime += 100;
            st.running.push(MockRunningProc {
                stem: stem.to_string(),
                pid,
                exe_path: format!(r"C:\External\{stem}.exe"),
                creation_time_100ns: st.next_ctime,
            });
        }
        Self {
            state: Arc::new(Mutex::new(st)),
        }
    }

    fn simulate_pid_reuse(&self, pid: u32, new_stem: &str, new_exe_path: &str, new_ctime: u64) {
        let mut st = self.state.lock().unwrap();
        if let Some(entry) = st.running.iter_mut().find(|p| p.pid == pid) {
            entry.stem = new_stem.to_string();
            entry.exe_path = new_exe_path.to_string();
            entry.creation_time_100ns = new_ctime;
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
        st.next_ctime += 100;
        let pid = st.next_pid;
        let ctime = st.next_ctime;
        let stem = exe_path.file_stem().unwrap().to_string_lossy().to_string();
        let exe_str = exe_path.to_string_lossy().into_owned();
        st.running.push(MockRunningProc {
            stem,
            pid,
            exe_path: exe_str.clone(),
            creation_time_100ns: ctime,
        });
        Ok(ManagedProcessRecord {
            engine_id: nexadesk_host_manager::EngineId::Sunshine,
            mode: EngineMode::Gaming,
            pid,
            executable_path: exe_str,
            start_time_epoch_secs: 1_796_000_000,
            creation_time_100ns: Some(ctime),
            ownership: OwnershipKind::ManagedByNative,
            allowed_args: allowed_args.to_vec(),
        })
    }

    fn is_pid_alive(&self, pid: u32) -> bool {
        self.state
            .lock()
            .unwrap()
            .running
            .iter()
            .any(|p| p.pid == pid)
    }

    fn find_running_by_name(&self, exe_stem: &str) -> Vec<u32> {
        self.state
            .lock()
            .unwrap()
            .running
            .iter()
            .filter(|p| p.stem.eq_ignore_ascii_case(exe_stem))
            .map(|p| p.pid)
            .collect()
    }

    fn query_process_identity(&self, pid: u32) -> Option<ProcessIdentity> {
        self.state
            .lock()
            .unwrap()
            .running
            .iter()
            .find(|p| p.pid == pid)
            .map(|p| ProcessIdentity {
                pid: p.pid,
                executable_path: Some(p.exe_path.clone()),
                creation_time_100ns: Some(p.creation_time_100ns),
            })
    }

    fn terminate_owned(&self, record: &ManagedProcessRecord) -> Result<(), HostError> {
        let identity = self.query_process_identity(record.pid);
        verify_record_identity(record, identity.as_ref())?;
        let mut st = self.state.lock().unwrap();
        st.terminate_calls += 1;
        st.running.retain(|p| p.pid != record.pid);
        Ok(())
    }
}

#[derive(Clone)]
struct MockProbe {
    lan_ip: Option<String>,
    profile: Option<String>,
    public_warning: bool,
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
            firewall_public_exposure_warning: self.public_warning,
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
                input: vec![
                    "keyboard".to_string(),
                    "mouse".to_string(),
                    "virtual_gamepad".to_string(),
                ],
                virtual_gamepad_backend: Some("ViGEmBus v1.22.0".to_string()),
                virtual_gamepad_license_status: Some("EOL test-only".to_string()),
            }],
            permissions: BTreeMap::new(),
            limitations: Vec::new(),
        }
    }
}

fn make_manager(proc_ctrl: MockProcessController, lan_ip: Option<&str>) -> HostManager {
    HostManager::new(
        Box::new(proc_ctrl),
        Box::new(MockProbe {
            lan_ip: lan_ip.map(str::to_string),
            profile: Some("Private".to_string()),
            public_warning: false,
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
    assert_eq!(st1.gaming_ownership, Some(OwnershipKind::ManagedByNative));
    assert_eq!(st1.gaming_baseline.resolution, "1920x1080");
    assert_eq!(st1.gaming_baseline.bitrate_kbps, 10_000);
    assert!(st1.gaming_baseline.audio_fx_on);
    assert!(!st1.gaming_baseline.hdr_enabled);

    // Calling StartGaming a second time must reuse PID 5001 and spawn 0 extra instances.
    let action = mgr
        .start_gaming_action()
        .expect("second start should reuse");
    assert_eq!(action.outcome, GamingActionOutcome::HostAlreadyRunning);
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

    let act = mgr
        .start_gaming_action()
        .expect("should reuse external sunshine");
    assert_eq!(act.outcome, GamingActionOutcome::HostAlreadyRunning);
    let st = mgr.get_host_status();
    assert_eq!(st.gaming_pid, Some(9999));
    assert!(!st.gaming_managed_by_nexadesk);
    assert_eq!(st.gaming_ownership, Some(OwnershipKind::ExternalUnmanaged));

    let err = mgr.stop_gaming().unwrap_err();
    assert_eq!(err.code, ErrorCode::UnmanagedProcessProtected);
    assert_eq!(mock.state.lock().unwrap().terminate_calls, 0);
    assert!(mock.is_pid_alive(9999));

    let err_em = mgr.emergency_disconnect().unwrap_err();
    assert_eq!(err_em.code, ErrorCode::UnmanagedProcessProtected);
    assert!(mock.is_pid_alive(9999));
}

#[test]
fn test_anti_pid_reuse_protection_refuses_mismatched_process() {
    let mock = MockProcessController::new(vec![]);
    let mut mgr = make_manager(mock.clone(), Some("10.227.248.12"));

    let st = mgr.start_gaming().unwrap();
    assert_eq!(st.gaming_pid, Some(5001));

    // Simulate Sunshine 5001 exiting and OS reusing PID 5001 for notepad.exe, OR creation time mismatch.
    mock.simulate_pid_reuse(5001, "sunshine", r"C:\Mock\sunshine.exe", 999_999);
    let err = mgr.stop_gaming().unwrap_err();
    assert_eq!(err.code, ErrorCode::UnmanagedProcessProtected);
    assert_eq!(mock.state.lock().unwrap().terminate_calls, 0);
    assert!(mock.is_pid_alive(5001));
}

#[test]
fn test_desktop_default_returns_not_implemented_and_conditional_status() {
    let mock = MockProcessController::new(vec![]);
    let mut mgr = make_manager(mock, Some("10.227.248.12"));

    let status: DesktopStatusSnapshot = mgr.get_desktop_status();
    assert!(!status.live_launch_supported);
    assert_eq!(status.status_code, "CONDITIONAL_NOT_IMPLEMENTED");
    assert!(!status.limits.is_empty());

    let start_err = mgr.start_desktop().unwrap_err();
    assert_eq!(start_err.code, ErrorCode::NotImplemented);

    let stop_err = mgr.stop_desktop().unwrap_err();
    assert_eq!(stop_err.code, ErrorCode::NotImplemented);
}

#[test]
fn test_desktop_experimental_adapter_requires_private_lan_ip_and_disallows_wildcard() {
    let mock_no_net = MockProcessController::new(vec![]);
    let desktop = DesktopNexaAdapter::with_experimental_launch(Some(PathBuf::from(
        r"C:\Mock\nexa-agent.exe",
    )));
    let mut reg = nexadesk_host_manager::OwnershipRegistry::in_memory();

    let err = desktop.start(&mock_no_net, &mut reg, None).unwrap_err();
    assert_eq!(err.code, ErrorCode::NetworkUnavailable);

    let err2 = desktop
        .start(&mock_no_net, &mut reg, Some("0.0.0.0"))
        .unwrap_err();
    assert_eq!(err2.code, ErrorCode::InvalidConfiguration);

    let ok = desktop
        .start(&mock_no_net, &mut reg, Some("10.227.248.12"))
        .unwrap();
    match ok {
        nexadesk_host_manager::StartOutcome::StartedManaged(rec) => {
            assert!(rec
                .allowed_args
                .contains(&"10.227.248.12:19443".to_string()));
        }
        _ => panic!("expected StartedManaged"),
    }
}

#[test]
fn test_atomic_state_store_persistence_recovery_and_corrupt_recovery() {
    let tmp_dir = std::env::temp_dir().join(format!("nexadesk-state-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    let state_path = tmp_dir.join("native-host-state.json");
    let store = AtomicStateStore::new(state_path.clone());

    // 1. Missing state file loads cleanly.
    let (empty_state, warn) = store.load();
    assert!(warn.is_none());
    assert!(empty_state.records.is_empty());

    // 2. Start Gaming with store -> writes atomic file.
    let mock = MockProcessController::new(vec![]);
    {
        let mut mgr = HostManager::new_with_store(
            Box::new(mock.clone()),
            Box::new(MockProbe {
                lan_ip: Some("10.227.248.12".to_string()),
                profile: Some("Public".to_string()),
                public_warning: true,
            }),
            GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
            DesktopNexaAdapter::default(),
            store.clone(),
            false,
        );
        let st = mgr.start_gaming().unwrap();
        assert_eq!(st.gaming_pid, Some(5001));
        assert_eq!(st.connection_status, "CONNECTION_NEEDS_ATTENTION");
    }
    assert!(state_path.is_file());

    // 3. Reconstruct HostManager from persisted state while PID 5001 still alive -> retains ownership!
    {
        let mut mgr2 = HostManager::new_with_store(
            Box::new(mock.clone()),
            Box::new(MockProbe {
                lan_ip: Some("10.227.248.12".to_string()),
                profile: Some("Private".to_string()),
                public_warning: false,
            }),
            GamingSunshineAdapter::with_executable(Some(PathBuf::from(r"C:\Mock\sunshine.exe"))),
            DesktopNexaAdapter::default(),
            store.clone(),
            false,
        );
        let st2 = mgr2.get_host_status();
        assert_eq!(st2.gaming_pid, Some(5001));
        assert!(st2.gaming_managed_by_nexadesk);
        mgr2.stop_gaming().unwrap();
        assert_eq!(mock.state.lock().unwrap().terminate_calls, 1);
    }

    // 4. Corrupt file recovery does not crash and defaults safely.
    fs::write(&state_path, "{corrupt json!!!").unwrap();
    let (recovered, corrupt_warn) = store.load();
    assert!(corrupt_warn.is_some());
    assert!(recovered.records.is_empty());

    let _ = fs::remove_dir_all(&tmp_dir);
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
    assert_eq!(
        unauth_resp.error.unwrap().code,
        ErrorCode::UnauthorizedCaller
    );

    let exec_payload = br#"{"protocol_version":"1.0","request_id":"req-2","command":"ExecPowerShell","payload":"whoami"}"#;
    let bad_resp = handle_ipc_frame(exec_payload, valid_caller, &mut mgr);
    assert!(!bad_resp.ok);
    assert_eq!(bad_resp.error.unwrap().code, ErrorCode::InvalidIpcRequest);

    let oversized = vec![b' '; MAX_IPC_MESSAGE_BYTES + 10];
    let over_resp = handle_ipc_frame(&oversized, valid_caller, &mut mgr);
    assert!(!over_resp.ok);
    assert_eq!(over_resp.error.unwrap().code, ErrorCode::InvalidIpcRequest);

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
        call_windows_pipe, current_user_only_sddl, required_pipe_mode_flags,
        serve_single_pipe_request,
    };
    use windows_sys::Win32::System::Pipes::PIPE_REJECT_REMOTE_CLIENTS;

    let sddl = current_user_only_sddl().expect("should extract current user SID SDDL");
    assert!(sddl.starts_with("D:(A;;GA;;;S-1-5-"));
    assert_ne!(required_pipe_mode_flags() & PIPE_REJECT_REMOTE_CLIENTS, 0);

    let pipe_name = format!(r"\\.\pipe\nexadesk-single-test-{}", std::process::id());
    let server_pipe = pipe_name.clone();
    let handle = std::thread::spawn(move || {
        let mock = MockProcessController::new(vec![]);
        let mut mgr = make_manager(mock, Some("10.227.248.12"));
        serve_single_pipe_request(&server_pipe, &mut mgr)
    });

    let req = serde_json::to_vec(&IpcRequest {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: "pipe-1".to_string(),
        action: IpcCommand::GetCapabilities,
    })
    .unwrap();

    let mut resp = None;
    for _ in 0..20 {
        match call_windows_pipe(&pipe_name, &req) {
            Ok(r) => {
                resp = Some(r);
                break;
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(40)),
        }
    }

    handle.join().unwrap().unwrap();
    let r = resp.expect("Named Pipe call should succeed for same-user local client");
    assert!(r.ok);
    assert_eq!(r.request_id, "pipe-1");
}

#[cfg(windows)]
#[test]
fn test_persistent_multi_client_named_pipe_server_mutex_and_shutdown() {
    use nexadesk_host_manager::ipc::{send_ipc_command, serve_pipe_loop, SingleInstanceGuard};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING,
    };

    let pipe_name = format!(r"\\.\pipe\nexadesk-multi-test-{}", std::process::id());
    let mutex_name = format!(r"Local\NexaDeskMultiTestMutex-{}", std::process::id());
    let server_pipe = pipe_name.clone();
    let server_mutex = mutex_name.clone();

    let handle = std::thread::spawn(move || {
        let mock = MockProcessController::new(vec![]);
        let mut mgr = make_manager(mock, Some("10.227.248.12"));
        serve_pipe_loop(&server_pipe, Some(&server_mutex), &mut mgr, None)
    });

    // Wait for server to bind pipe.
    let mut initial = None;
    for _ in 0..25 {
        if let Ok(r) = send_ipc_command(&pipe_name, IpcCommand::GetHostStatus) {
            initial = Some(r);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    let st_resp = initial.expect("server should accept first client");
    assert!(st_resp.ok);
    let snap: HostStatusSnapshot = serde_json::from_value(st_resp.result.unwrap()).unwrap();
    assert_eq!(snap.runtime_state, ManagerRuntimeState::Ready);

    // Duplicate server guard must fail while server holds mutex.
    let dup_err = SingleInstanceGuard::acquire(&mutex_name)
        .err()
        .expect("duplicate mutex must fail");
    assert_eq!(dup_err.code, ErrorCode::DuplicateServer);

    // Client connects and disconnects immediately without sending bytes (server must recover cleanly).
    let wide: Vec<u16> = OsStr::new(&pipe_name)
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let h = CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        if h != INVALID_HANDLE_VALUE {
            CloseHandle(h);
        }
    }

    // Multiple sequential commands over the same persistent server.
    let start_r = send_ipc_command(&pipe_name, IpcCommand::StartGaming).unwrap();
    assert!(start_r.ok);
    let start_action: GamingActionResult = serde_json::from_value(start_r.result.unwrap()).unwrap();
    assert_eq!(start_action.outcome, GamingActionOutcome::HostReady);

    let desk_status_r = send_ipc_command(&pipe_name, IpcCommand::GetDesktopStatus).unwrap();
    assert!(desk_status_r.ok);
    let desk_status: DesktopStatusSnapshot =
        serde_json::from_value(desk_status_r.result.unwrap()).unwrap();
    assert!(!desk_status.live_launch_supported);

    let desk_start_r = send_ipc_command(&pipe_name, IpcCommand::StartDesktop).unwrap();
    assert!(!desk_start_r.ok);
    assert_eq!(desk_start_r.error.unwrap().code, ErrorCode::NotImplemented);

    let stop_r = send_ipc_command(&pipe_name, IpcCommand::StopGaming).unwrap();
    assert!(stop_r.ok);

    // Graceful shutdown command exits server loop cleanly.
    let shut_r = send_ipc_command(&pipe_name, IpcCommand::ShutdownManager).unwrap();
    assert!(shut_r.ok);

    handle.join().unwrap().unwrap();

    // Mutex should be released after graceful exit.
    let guard = SingleInstanceGuard::acquire(&mutex_name).expect("mutex released cleanly");
    drop(guard);
}
