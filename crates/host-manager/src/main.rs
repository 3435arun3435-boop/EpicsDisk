//! CLI entrypoint for the NexaDesk Native Host Manager (`nexadesk-host-manager`).

use nexadesk_host_manager::{
    DesktopNexaAdapter, GamingSunshineAdapter, HostManager, OsProcessController,
    WindowsCapabilityProbe,
};

fn build_default_manager() -> HostManager {
    HostManager::new(
        Box::new(OsProcessController),
        Box::new(WindowsCapabilityProbe),
        GamingSunshineAdapter::default(),
        DesktopNexaAdapter::default(),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut mgr = build_default_manager();

    match args.first().map(|s| s.as_str()) {
        Some("--capabilities") => {
            let caps = mgr.get_capabilities();
            println!(
                "{}",
                serde_json::to_string_pretty(&caps).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
            );
        }
        Some("--status") | None => {
            let st = mgr.get_host_status();
            println!(
                "{}",
                serde_json::to_string_pretty(&st).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
            );
        }
        #[cfg(windows)]
        Some("--serve-pipe-once") => {
            if let Err(err) = nexadesk_host_manager::ipc::serve_single_pipe_request(
                nexadesk_host_manager::WINDOWS_PIPE_NAME,
                &mut mgr,
            ) {
                eprintln!("IPC pipe error: {err}");
                std::process::exit(1);
            }
        }
        Some(other) => {
            eprintln!("Unknown flag '{other}'. Supported: --status | --capabilities | --serve-pipe-once");
            std::process::exit(2);
        }
    }
}
