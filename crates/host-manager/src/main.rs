//! CLI entrypoint and Thin Native IPC Client for `nexadesk-host-manager`.

use nexadesk_host_manager::{
    AtomicStateStore, DesktopNexaAdapter, ErrorCode, GamingQualityPreset, GamingSunshineAdapter,
    HostManager, IpcCommand, OsProcessController, WindowsCapabilityProbe, WINDOWS_PIPE_NAME,
    WINDOWS_RUNTIME_MUTEX_NAME,
};

fn build_production_manager() -> HostManager {
    let store = AtomicStateStore::new(AtomicStateStore::default_path());
    HostManager::new_with_store(
        Box::new(OsProcessController),
        Box::new(WindowsCapabilityProbe),
        GamingSunshineAdapter::default(),
        DesktopNexaAdapter::default(),
        store,
        true,
    )
}

#[cfg(windows)]
fn run_ipc_cli(cmd: IpcCommand, allow_not_running_status: bool) -> i32 {
    match nexadesk_host_manager::ipc::send_ipc_command(WINDOWS_PIPE_NAME, cmd) {
        Ok(resp) => {
            if resp.ok {
                if let Some(val) = resp.result {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&val)
                            .unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
                    );
                } else {
                    println!("{{\"ok\":true}}");
                }
                0
            } else if let Some(err) = resp.error {
                eprintln!(
                    "{}",
                    serde_json::to_string_pretty(&err).unwrap_or_else(|_| err.to_string())
                );
                1
            } else {
                eprintln!("IPC request failed with unknown error");
                1
            }
        }
        Err(err) if err.code == ErrorCode::Timeout && err.message.contains("NOT_RUNNING") => {
            let msg = serde_json::json!({
                "runtime_state": "NOT_RUNNING",
                "pipe": WINDOWS_PIPE_NAME,
                "message": "NexaDesk Native Host Manager runtime is NOT_RUNNING. Start it with: nexadesk-host-manager --serve"
            });
            println!("{}", serde_json::to_string_pretty(&msg).unwrap_or_default());
            if allow_not_running_status {
                0
            } else {
                1
            }
        }
        Err(err) => {
            eprintln!("IPC transport error: {err}");
            1
        }
    }
}

fn print_help() {
    println!(
        "NexaDesk Native Host Manager (Milestone 2)\n\
         Runtime Server:\n  \
           --serve                 Start persistent current-user Named Pipe server\n\
           --serve-pipe-once       Serve a single Named Pipe IPC frame and exit\n\n\
         Thin Named Pipe IPC Client Commands (connects to {WINDOWS_PIPE_NAME}):\n  \
           --status                Query live Host & Sunshine runtime status (or report NOT_RUNNING)\n  \
           --capabilities          Run read-only Windows capability probe via Host Manager\n  \
           --start-gaming          Start managed Sunshine or reuse running instance cleanly\n  \
           --stop-gaming           Stop ONLY Native-managed Sunshine (refuses unmanaged PIDs)\n  \
           --desktop-status        Report honest conditional Desktop mode limits\n  \
           --desktop-audio-audit   Read-only Desktop WASAPI & browser WebRTC audio readiness audit\n  \
           --gamepad-status        Read-only virtual gamepad backend matrix (ViGEm/VIIPER/Future)\n  \
           --start-desktop         Returns explicit NOT_IMPLEMENTED until Desktop HDR/audio fixes land\n  \
           --stop-desktop          Returns explicit NOT_IMPLEMENTED\n  \
           --telemetry             Collect live GPU/VRAM/NVENC/CPU/audio telemetry & stutter events\n  \
           --mark-incident [note]  Record non-blocking timestamped stutter marker without restarting streams\n  \
           --network-paths         Discover LAN/Ethernet/VPN paths and evaluate failover state\n  \
           --recommend-profile [p] Recommend adaptive settings (quality|balanced|smooth|low-latency)\n  \
           --session-status        Query current session permissions and indicator state\n  \
           --emergency-disconnect  Stop NexaDesk-managed active sessions safely\n  \
           --shutdown-manager      Gracefully stop the --serve runtime without killing active games"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = args.first().map(|s| s.as_str());

    match flag {
        Some("--help" | "-h") => {
            print_help();
        }
        #[cfg(windows)]
        Some("--serve") => {
            let mut mgr = build_production_manager();
            if let Err(err) = nexadesk_host_manager::ipc::serve_pipe_loop(
                WINDOWS_PIPE_NAME,
                Some(WINDOWS_RUNTIME_MUTEX_NAME),
                &mut mgr,
                None,
            ) {
                eprintln!("Host Manager server exit: {err}");
                std::process::exit(1);
            }
        }
        #[cfg(windows)]
        Some("--serve-pipe-once") => {
            let mut mgr = build_production_manager();
            if let Err(err) =
                nexadesk_host_manager::ipc::serve_single_pipe_request(WINDOWS_PIPE_NAME, &mut mgr)
            {
                eprintln!("IPC pipe error: {err}");
                std::process::exit(1);
            }
        }
        #[cfg(windows)]
        Some("--status") | None => std::process::exit(run_ipc_cli(IpcCommand::GetHostStatus, true)),
        #[cfg(windows)]
        Some("--capabilities") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetCapabilities, false))
        }
        #[cfg(windows)]
        Some("--start-gaming") => std::process::exit(run_ipc_cli(IpcCommand::StartGaming, false)),
        #[cfg(windows)]
        Some("--stop-gaming") => std::process::exit(run_ipc_cli(IpcCommand::StopGaming, false)),
        #[cfg(windows)]
        Some("--desktop-status") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetDesktopStatus, false))
        }
        #[cfg(windows)]
        Some("--desktop-audio-audit") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetDesktopAudioAudit, false))
        }
        #[cfg(windows)]
        Some("--gamepad-status") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetVirtualGamepadStatus, false))
        }
        #[cfg(windows)]
        Some("--start-desktop") => std::process::exit(run_ipc_cli(IpcCommand::StartDesktop, false)),
        #[cfg(windows)]
        Some("--stop-desktop") => std::process::exit(run_ipc_cli(IpcCommand::StopDesktop, false)),
        #[cfg(windows)]
        Some("--telemetry") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetGamingTelemetry, false))
        }
        #[cfg(windows)]
        Some("--mark-incident") => {
            let note = if args.len() > 1 {
                Some(args[1..].join(" "))
            } else {
                None
            };
            std::process::exit(run_ipc_cli(IpcCommand::MarkIncident(note), false))
        }
        #[cfg(windows)]
        Some("--network-paths") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetNetworkPaths, false))
        }
        #[cfg(windows)]
        Some("--recommend-profile") => {
            let preset = match args.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
                Some("quality") => GamingQualityPreset::Quality,
                Some("smooth") => GamingQualityPreset::SmoothGameplay,
                Some("low-latency") => GamingQualityPreset::LowLatency,
                _ => GamingQualityPreset::Balanced,
            };
            std::process::exit(run_ipc_cli(
                IpcCommand::RecommendGamingProfile(preset),
                false,
            ))
        }
        #[cfg(windows)]
        Some("--session-status") => {
            std::process::exit(run_ipc_cli(IpcCommand::GetSessionStatus, false))
        }
        #[cfg(windows)]
        Some("--emergency-disconnect") => {
            std::process::exit(run_ipc_cli(IpcCommand::EmergencyDisconnect, false))
        }
        #[cfg(windows)]
        Some("--shutdown-manager") => {
            std::process::exit(run_ipc_cli(IpcCommand::ShutdownManager, false))
        }
        #[cfg(not(windows))]
        _ => {
            let mut mgr = build_production_manager();
            let st = mgr.get_host_status();
            println!("{}", serde_json::to_string_pretty(&st).unwrap_or_default());
        }
        #[cfg(windows)]
        Some(other) => {
            eprintln!("Unknown flag '{other}'. Run --help for supported commands.");
            std::process::exit(2);
        }
    }
}
