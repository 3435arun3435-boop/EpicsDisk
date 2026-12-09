//! NexaDesk Tauri 2 Desktop Shell + Windows System Tray + Native Named Pipe IPC bridge.
//! All blocking Named Pipe and `--serve` startup calls run on `spawn_blocking` so the
//! Windows UI thread and System Tray stay responsive at all times.

pub mod bridge;
pub mod control_plane_client;
pub mod tray;

use bridge::{BridgeError, HostManagerBridge, ShutdownAck};
use control_plane_client::{
    ControlPlaneAuditEventView, ControlPlaneConfigInput, ControlPlaneCurrentSessionView,
    ControlPlaneDeviceView, ControlPlanePairingChallengeView, ControlPlanePairingOutcome,
    ControlPlaneSessionView, ControlPlaneStatusSnapshot, ControlPlaneWanAuthOutcomeView,
    ControlPlaneWanStatusView, DesktopConfirmPairingInput, DesktopControlPlaneBridge,
    UpdateDevicePermissionsInput,
};
use nexadesk_host_manager::wan::{WanDiagnosticReport, WanHostPolicy, WanProfilePreset};
use nexadesk_host_manager::{
    AdaptiveProfileRecommendation, DesktopAudioAuditReport, DesktopStatusSnapshot,
    FailoverDecision, GamingActionResult, GamingTelemetryReport, HostStatusSnapshot,
    IncidentMarker, SessionPermissions, SessionStatus, VirtualGamepadMatrix,
    WindowsCapabilityReport,
};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, Runtime, State, WindowEvent};
use tray::{build_tray, refresh_tray_from_bridge, spawn_tray_poller, ExitControlState};

async fn run_blocking_bridge<T, F>(bridge: HostManagerBridge, op: F) -> Result<T, BridgeError>
where
    T: Send + 'static,
    F: FnOnce(HostManagerBridge) -> Result<T, BridgeError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || op(bridge))
        .await
        .map_err(|e| {
            BridgeError::custom("io_error", format!("Background task error: {e}"), false)
        })?
}

#[tauri::command]
async fn get_host_status(
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_host_status()).await
}

#[tauri::command]
async fn get_capabilities(
    bridge: State<'_, HostManagerBridge>,
) -> Result<WindowsCapabilityReport, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_capabilities()).await
}

#[tauri::command]
async fn get_gaming_status(
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_gaming_status()).await
}

#[tauri::command]
async fn start_gaming<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<GamingActionResult, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.start_gaming()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn stop_gaming<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.stop_gaming()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn restart_gaming<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<GamingActionResult, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.restart_gaming()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn get_desktop_status(
    bridge: State<'_, HostManagerBridge>,
) -> Result<DesktopStatusSnapshot, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_desktop_status()).await
}

#[tauri::command]
async fn start_desktop(
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.start_desktop()).await
}

#[tauri::command]
async fn stop_desktop(
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.stop_desktop()).await
}

#[tauri::command]
async fn get_session_status(
    bridge: State<'_, HostManagerBridge>,
) -> Result<SessionStatus, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_session_status()).await
}

#[tauri::command]
async fn emergency_disconnect<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.emergency_disconnect()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn start_host_manager<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<HostStatusSnapshot, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.start_host_manager()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn shutdown_host_manager<R: Runtime>(
    app: AppHandle<R>,
    bridge: State<'_, HostManagerBridge>,
) -> Result<ShutdownAck, BridgeError> {
    let b = bridge.inner().clone();
    let res = run_blocking_bridge(b.clone(), |br| br.shutdown_host_manager()).await;
    tauri::async_runtime::spawn_blocking(move || refresh_tray_from_bridge(&app, &b));
    res
}

#[tauri::command]
async fn get_gaming_telemetry(
    bridge: State<'_, HostManagerBridge>,
) -> Result<GamingTelemetryReport, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_gaming_telemetry()).await
}

#[tauri::command]
async fn mark_incident(
    bridge: State<'_, HostManagerBridge>,
    note: Option<String>,
) -> Result<IncidentMarker, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), move |b| b.mark_incident(note)).await
}

#[tauri::command]
async fn get_network_paths(
    bridge: State<'_, HostManagerBridge>,
) -> Result<FailoverDecision, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_network_paths()).await
}

#[tauri::command]
async fn recommend_gaming_profile(
    bridge: State<'_, HostManagerBridge>,
    preset: String,
) -> Result<AdaptiveProfileRecommendation, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), move |b| {
        b.recommend_gaming_profile(&preset)
    })
    .await
}

#[tauri::command]
async fn get_desktop_audio_audit(
    bridge: State<'_, HostManagerBridge>,
) -> Result<DesktopAudioAuditReport, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_desktop_audio_audit()).await
}

#[tauri::command]
async fn get_virtual_gamepad_status(
    bridge: State<'_, HostManagerBridge>,
) -> Result<VirtualGamepadMatrix, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_virtual_gamepad_status()).await
}

#[tauri::command]
async fn set_session_permissions(
    bridge: State<'_, HostManagerBridge>,
    permissions: SessionPermissions,
) -> Result<SessionStatus, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), move |b| {
        b.set_session_permissions(permissions)
    })
    .await
}

#[tauri::command]
async fn configure_control_plane(
    cp: State<'_, DesktopControlPlaneBridge>,
    config: ControlPlaneConfigInput,
) -> Result<ControlPlaneStatusSnapshot, BridgeError> {
    cp.configure(config)
}

#[tauri::command]
async fn get_control_plane_status(
    cp: State<'_, DesktopControlPlaneBridge>,
    probe_health: Option<bool>,
) -> Result<ControlPlaneStatusSnapshot, BridgeError> {
    if probe_health.unwrap_or(false) {
        cp.check_health().await
    } else {
        Ok(cp.status_snapshot())
    }
}

#[tauri::command]
async fn create_control_plane_pairing(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
    ttl_secs: Option<u64>,
) -> Result<ControlPlanePairingChallengeView, BridgeError> {
    cp.create_pairing_challenge(admin_token, ttl_secs).await
}

#[tauri::command]
async fn confirm_control_plane_pairing(
    cp: State<'_, DesktopControlPlaneBridge>,
    input: DesktopConfirmPairingInput,
) -> Result<ControlPlanePairingOutcome, BridgeError> {
    cp.confirm_pairing(input).await
}

#[tauri::command]
async fn cancel_control_plane_pairing(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
    challenge_id: String,
) -> Result<bool, BridgeError> {
    cp.cancel_pairing_challenge(admin_token, &challenge_id)
        .await
}

#[tauri::command]
async fn list_control_plane_devices(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
) -> Result<Vec<ControlPlaneDeviceView>, BridgeError> {
    cp.list_devices(admin_token).await
}

#[tauri::command]
async fn update_control_plane_device_permissions(
    cp: State<'_, DesktopControlPlaneBridge>,
    input: UpdateDevicePermissionsInput,
) -> Result<ControlPlaneDeviceView, BridgeError> {
    cp.update_device_permissions(input).await
}

#[tauri::command]
async fn revoke_control_plane_device(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
    device_id: String,
) -> Result<bool, BridgeError> {
    cp.revoke_device(admin_token, &device_id).await
}

#[tauri::command]
async fn get_control_plane_session(
    cp: State<'_, DesktopControlPlaneBridge>,
) -> Result<ControlPlaneCurrentSessionView, BridgeError> {
    cp.get_current_session().await
}

#[tauri::command]
async fn reconnect_control_plane_session(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
    session_id: String,
    device_id: String,
) -> Result<ControlPlaneSessionView, BridgeError> {
    cp.reconnect_session(admin_token, &session_id, &device_id)
        .await
}

#[tauri::command]
async fn disconnect_control_plane_session(
    cp: State<'_, DesktopControlPlaneBridge>,
    session_id: Option<String>,
) -> Result<bool, BridgeError> {
    cp.disconnect_session(session_id).await
}

#[tauri::command]
async fn list_control_plane_audit(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
) -> Result<Vec<ControlPlaneAuditEventView>, BridgeError> {
    cp.list_audit_events(admin_token).await
}

#[tauri::command]
async fn get_wan_diagnostics(
    bridge: State<'_, HostManagerBridge>,
) -> Result<WanDiagnosticReport, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_wan_diagnostics()).await
}

#[tauri::command]
async fn get_wan_policy(
    bridge: State<'_, HostManagerBridge>,
) -> Result<WanHostPolicy, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.get_wan_policy()).await
}

#[tauri::command]
async fn set_wan_remote_access(
    bridge: State<'_, HostManagerBridge>,
    enabled: bool,
) -> Result<WanHostPolicy, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), move |b| {
        b.set_wan_remote_access(enabled)
    })
    .await
}

#[tauri::command]
async fn disconnect_wan_session(
    bridge: State<'_, HostManagerBridge>,
) -> Result<WanHostPolicy, BridgeError> {
    run_blocking_bridge(bridge.inner().clone(), |b| b.disconnect_wan_session()).await
}

#[tauri::command]
async fn get_control_plane_wan_status(
    cp: State<'_, DesktopControlPlaneBridge>,
) -> Result<ControlPlaneWanStatusView, BridgeError> {
    cp.get_wan_status().await
}

#[tauri::command]
async fn update_control_plane_wan_config(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
    remote_access_enabled: bool,
    default_profile: Option<WanProfilePreset>,
    max_mobile_bitrate_kbps: Option<u32>,
) -> Result<WanHostPolicy, BridgeError> {
    cp.update_wan_config(
        admin_token,
        remote_access_enabled,
        default_profile,
        max_mobile_bitrate_kbps,
    )
    .await
}

#[tauri::command]
async fn authorize_control_plane_wan_session(
    cp: State<'_, DesktopControlPlaneBridge>,
    overlay_ip: String,
    profile_preset: Option<WanProfilePreset>,
    peer_public_key: Option<String>,
) -> Result<ControlPlaneWanAuthOutcomeView, BridgeError> {
    cp.authorize_wan_session(overlay_ip, profile_preset, peer_public_key)
        .await
}

#[tauri::command]
async fn disconnect_control_plane_wan_session(
    cp: State<'_, DesktopControlPlaneBridge>,
    admin_token: Option<String>,
) -> Result<WanHostPolicy, BridgeError> {
    cp.disconnect_wan_session(admin_token).await
}

/// Launches the Tauri 2 Windows System Tray + Native Host Control Dashboard.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let bridge = HostManagerBridge::default();
    let cp_bridge = DesktopControlPlaneBridge::default();
    let exit_ctrl = ExitControlState::default();

    let exit_for_setup = exit_ctrl.clone();
    let bridge_for_setup = bridge.clone();
    let exit_for_window = exit_ctrl.clone();

    tauri::Builder::default()
        .manage(bridge)
        .manage(cp_bridge)
        .manage(exit_ctrl)
        .setup(move |app| {
            let handles = build_tray(app.handle(), bridge_for_setup.clone(), exit_for_setup)?;
            app.manage(handles);
            spawn_tray_poller(app.handle().clone(), bridge_for_setup);
            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let exit_on_close = std::env::var("NEXADESK_EXIT_ON_CLOSE").as_deref() == Ok("1");
                if !exit_on_close && !exit_for_window.allow_exit.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_host_status,
            get_capabilities,
            get_gaming_status,
            start_gaming,
            stop_gaming,
            restart_gaming,
            get_desktop_status,
            start_desktop,
            stop_desktop,
            get_session_status,
            emergency_disconnect,
            start_host_manager,
            shutdown_host_manager,
            get_gaming_telemetry,
            mark_incident,
            get_network_paths,
            recommend_gaming_profile,
            get_desktop_audio_audit,
            get_virtual_gamepad_status,
            set_session_permissions,
            configure_control_plane,
            get_control_plane_status,
            create_control_plane_pairing,
            confirm_control_plane_pairing,
            cancel_control_plane_pairing,
            list_control_plane_devices,
            update_control_plane_device_permissions,
            revoke_control_plane_device,
            get_control_plane_session,
            reconnect_control_plane_session,
            disconnect_control_plane_session,
            list_control_plane_audit,
            get_wan_diagnostics,
            get_wan_policy,
            set_wan_remote_access,
            disconnect_wan_session,
            get_control_plane_wan_status,
            update_control_plane_wan_config,
            authorize_control_plane_wan_session,
            disconnect_control_plane_wan_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NexaDesk desktop application");
}
