//! Windows System Tray integration for NexaDesk Host Control.
//! Distinguishes UI Exit cleanly from Stop Gaming, Shutdown Host Manager, and Emergency Disconnect.

use crate::bridge::{BridgeError, HostManagerBridge};
use nexadesk_host_manager::{HostState, HostStatusSnapshot, ManagerRuntimeState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub const TRAY_ID: &str = "nexadesk-tray";

/// Controls explicit application exit (`Exit UI`) vs minimize-to-tray window close.
#[derive(Clone, Default)]
pub struct ExitControlState {
    pub allow_exit: Arc<AtomicBool>,
}

/// Visual state reflected on the 32x32 tray badge icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayVisualState {
    RunningHealthy,
    RunningIdle,
    Attention,
    Stopped,
    Error,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TrayActionNotification {
    pub kind: String,
    pub ok: bool,
    pub message: String,
}

/// Holds tray menu handles for live text/icon updates.
pub struct TrayHandles<R: Runtime> {
    pub tray: TrayIcon<R>,
    pub gaming_status_item: MenuItem<R>,
    pub desktop_status_item: MenuItem<R>,
}

pub fn build_tray<R: Runtime>(
    app: &AppHandle<R>,
    bridge: HostManagerBridge,
    exit_ctrl: ExitControlState,
) -> tauri::Result<TrayHandles<R>> {
    let open_item = MenuItem::with_id(app, "open_nexadesk", "Open NexaDesk", true, None::<&str>)?;
    let gaming_status_item = MenuItem::with_id(
        app,
        "gaming_status",
        "Gaming Host Status: Checking...",
        true,
        None::<&str>,
    )?;
    let start_gaming_item =
        MenuItem::with_id(app, "start_gaming", "Start Gaming", true, None::<&str>)?;
    let stop_gaming_item =
        MenuItem::with_id(app, "stop_gaming", "Stop Gaming", true, None::<&str>)?;
    let emergency_item = MenuItem::with_id(
        app,
        "emergency_disconnect",
        "Emergency Disconnect",
        true,
        None::<&str>,
    )?;
    let desktop_status_item = MenuItem::with_id(
        app,
        "desktop_status",
        "Desktop Status: CONDITIONAL_NOT_IMPLEMENTED",
        true,
        None::<&str>,
    )?;
    let diagnostics_item = MenuItem::with_id(
        app,
        "open_diagnostics",
        "Open Diagnostics",
        true,
        None::<&str>,
    )?;
    let exit_item = MenuItem::with_id(app, "exit_ui", "Exit UI", true, None::<&str>)?;

    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &gaming_status_item,
            &sep1,
            &start_gaming_item,
            &stop_gaming_item,
            &emergency_item,
            &sep2,
            &desktop_status_item,
            &diagnostics_item,
            &exit_item,
        ],
    )?;

    let tray_icon = render_tray_icon(TrayVisualState::Attention);
    let tray = TrayIconBuilder::with_id(TRAY_ID)
        .icon(tray_icon)
        .tooltip("NexaDesk Host Control — Connecting...")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle(), None);
            }
        })
        .on_menu_event(move |app_handle, event| {
            let id = event.id.as_ref();
            match id {
                "open_nexadesk" => show_main_window(app_handle, Some("overview")),
                "gaming_status" => show_main_window(app_handle, Some("gaming")),
                "desktop_status" => show_main_window(app_handle, Some("desktop")),
                "open_diagnostics" => show_main_window(app_handle, Some("diagnostics")),
                "exit_ui" => {
                    exit_ctrl.allow_exit.store(true, Ordering::SeqCst);
                    app_handle.exit(0);
                }
                "start_gaming" | "stop_gaming" | "emergency_disconnect" => {
                    let action = id.to_string();
                    let br = bridge.clone();
                    let handle = app_handle.clone();
                    std::thread::spawn(move || {
                        let note = match action.as_str() {
                            "start_gaming" => match br.start_gaming() {
                                Ok(res) => TrayActionNotification {
                                    kind: "start_gaming".to_string(),
                                    ok: true,
                                    message: res.message,
                                },
                                Err(err) => err_note("start_gaming", &err),
                            },
                            "stop_gaming" => match br.stop_gaming() {
                                Ok(_) => TrayActionNotification {
                                    kind: "stop_gaming".to_string(),
                                    ok: true,
                                    message: "Managed Sunshine host stopped cleanly.".to_string(),
                                },
                                Err(err) => err_note("stop_gaming", &err),
                            },
                            _ => match br.emergency_disconnect() {
                                Ok(_) => TrayActionNotification {
                                    kind: "emergency_disconnect".to_string(),
                                    ok: true,
                                    message: "Emergency disconnect completed.".to_string(),
                                },
                                Err(err) => err_note("emergency_disconnect", &err),
                            },
                        };
                        let _ = handle.emit("nexadesk://tray-action", note);
                        refresh_tray_from_bridge(&handle, &br);
                    });
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(TrayHandles {
        tray,
        gaming_status_item,
        desktop_status_item,
    })
}

fn err_note(kind: &str, err: &BridgeError) -> TrayActionNotification {
    TrayActionNotification {
        kind: kind.to_string(),
        ok: false,
        message: err.to_string(),
    }
}

pub fn show_main_window<R: Runtime>(app: &AppHandle<R>, tab: Option<&str>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if let Some(target_tab) = tab {
        let _ = app.emit("nexadesk://navigate", target_tab.to_string());
    }
}

pub fn refresh_tray_from_bridge<R: Runtime>(app: &AppHandle<R>, bridge: &HostManagerBridge) {
    let status = bridge.get_host_status();
    if let Some(handles) = app.try_state::<TrayHandles<R>>() {
        match status {
            Ok(snap) => {
                let visual = classify_visual_state(&snap);
                let g_label = format_gaming_tray_label(&snap);
                let tooltip = format_tray_tooltip(&snap);
                let _ = handles.gaming_status_item.set_text(&g_label);
                let _ = handles
                    .desktop_status_item
                    .set_text("Desktop Status: CONDITIONAL_NOT_IMPLEMENTED");
                let _ = handles.tray.set_tooltip(Some(&tooltip));
                let _ = handles.tray.set_icon(Some(render_tray_icon(visual)));
            }
            Err(err) => {
                let visual = if err.manager_not_running {
                    TrayVisualState::Stopped
                } else {
                    TrayVisualState::Error
                };
                let label = if err.manager_not_running {
                    "Gaming Host Status: Manager NOT_RUNNING"
                } else {
                    "Gaming Host Status: IPC ERROR"
                };
                let tip = if err.manager_not_running {
                    "NexaDesk — Host Manager NOT_RUNNING"
                } else {
                    "NexaDesk — Host Manager Error (Open Diagnostics)"
                };
                let _ = handles.gaming_status_item.set_text(label);
                let _ = handles.tray.set_tooltip(Some(tip));
                let _ = handles.tray.set_icon(Some(render_tray_icon(visual)));
            }
        }
    }
}

pub fn spawn_tray_poller<R: Runtime>(app: AppHandle<R>, bridge: HostManagerBridge) {
    std::thread::spawn(move || loop {
        refresh_tray_from_bridge(&app, &bridge);
        std::thread::sleep(Duration::from_secs(4));
    });
}

fn classify_visual_state(snap: &HostStatusSnapshot) -> TrayVisualState {
    if snap.host_state == HostState::Failed || snap.runtime_state == ManagerRuntimeState::Error {
        return TrayVisualState::Error;
    }
    if snap.connection_status == "CONNECTION_NEEDS_ATTENTION"
        || snap.connection_status == "NETWORK_UNAVAILABLE"
    {
        return TrayVisualState::Attention;
    }
    if snap.gaming_pid.is_some() {
        return TrayVisualState::RunningHealthy;
    }
    TrayVisualState::RunningIdle
}

fn format_gaming_tray_label(snap: &HostStatusSnapshot) -> String {
    match (snap.gaming_pid, snap.connection_status.as_str()) {
        (Some(pid), "CONNECTION_NEEDS_ATTENTION") => {
            format!("Gaming Host Status: ATTENTION (PID {pid})")
        }
        (Some(pid), _) => format!("Gaming Host Status: {:?} (PID {pid})", snap.gaming_health),
        (None, _) => "Gaming Host Status: STOPPED".to_string(),
    }
}

fn format_tray_tooltip(snap: &HostStatusSnapshot) -> String {
    let ip = snap.local_lan_ip.as_deref().unwrap_or("No LAN");
    let net = snap.network_profile.as_deref().unwrap_or("Unknown");
    match snap.gaming_pid {
        Some(pid) => format!("NexaDesk — RUNNING | Gaming PID {pid} | {ip} ({net})"),
        None => format!("NexaDesk — RUNNING | Gaming STOPPED | {ip} ({net})"),
    }
}

/// Renders a sharp 32x32 RGBA status icon dynamically in memory without external assets.
pub fn render_tray_icon(state: TrayVisualState) -> Image<'static> {
    const SIZE: usize = 32;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);

    let (ring, badge) = match state {
        TrayVisualState::RunningHealthy => ([56u8, 189, 248, 255], [16u8, 185, 129, 255]),
        TrayVisualState::RunningIdle => ([56u8, 189, 248, 255], [56u8, 189, 248, 255]),
        TrayVisualState::Attention => ([245u8, 158, 11, 255], [245u8, 158, 11, 255]),
        TrayVisualState::Stopped => ([100u8, 116, 139, 255], [100u8, 116, 139, 255]),
        TrayVisualState::Error => ([239u8, 68, 68, 255], [239u8, 68, 68, 255]),
    };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let dx = (fx - 16.0).abs();
            let dy = (fy - 16.0).abs();

            // Corner status dot at bottom-right (center 24.5, 24.5, radius 5.5)
            let bdx = fx - 24.5;
            let bdy = fy - 24.5;
            let bdist = (bdx * bdx + bdy * bdy).sqrt();
            if bdist <= 5.2 {
                rgba.extend_from_slice(&badge);
                continue;
            }
            if bdist <= 6.8 {
                rgba.extend_from_slice(&[15, 23, 42, 255]);
                continue;
            }

            if dx < 14.5 && dy < 14.5 {
                let dist = (dx * dx + dy * dy).sqrt();
                if (6.5..=10.5).contains(&dist) {
                    rgba.extend_from_slice(&ring);
                } else {
                    rgba.extend_from_slice(&[15, 23, 42, 255]);
                }
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    Image::new_owned(rgba, SIZE as u32, SIZE as u32)
}
