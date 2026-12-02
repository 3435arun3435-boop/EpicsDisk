//! NexaDesk Tauri 2 Desktop Shell + Windows System Tray + Native Named Pipe IPC bridge.
//! All blocking Named Pipe and `--serve` startup calls run on `spawn_blocking` so the
//! Windows UI thread and System Tray stay responsive at all times.

pub mod bridge;
pub mod tray;

use bridge::{BridgeError, HostManagerBridge, ShutdownAck};
use nexadesk_host_manager::{
    DesktopStatusSnapshot, GamingActionResult, HostStatusSnapshot, SessionStatus,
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

/// Launches the Tauri 2 Windows System Tray + Native Host Control Dashboard.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let bridge = HostManagerBridge::default();
    let exit_ctrl = ExitControlState::default();

    let exit_for_setup = exit_ctrl.clone();
    let bridge_for_setup = bridge.clone();
    let exit_for_window = exit_ctrl.clone();

    tauri::Builder::default()
        .manage(bridge)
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running NexaDesk desktop application");
}
