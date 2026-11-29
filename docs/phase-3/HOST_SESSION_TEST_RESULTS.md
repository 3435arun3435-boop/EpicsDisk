# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-30  
**Status:** **IN PROGRESS (Native Runtime, System Tray Dashboard, Telemetry/Stutter/Failover Engine & Web UI Automation `PASS`; Physical 30-Min User Soak `PENDING USER RUN`)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host manager, state store, Tauri bridge, telemetry, stutter classifier, adaptive profiles, LAN/VPN failover & PS1 tests | **`PASS`** | `cargo test --workspace` (`20/20`), `npm test` (`4/4`), `Test-NexaDesk-GamingLauncher.ps1` (`17/17`); `fmt`/`clippy -D warnings` clean |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL, `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex, `origin_web_ui_allowed=pc` localhost browser guard | **`PASS`** | Real pipe roundtrips, zero `plugin-shell`, non-localhost Web UI URLs refused, zero stored credentials/PINs |
| H3-WIN-02 | Windows 11 x64 | Gaming Host (`Sunshine`) telemetry (`--telemetry`), `--network-paths`, `--recommend-profile`, `Start-NexaDesk-Gaming.ps1` browser open & debounce, `SoakTest` CSV/JSON flush | **`PASS`** | Live streaming `PID 11980` (`NVENC 13%`, `45.5C`, `761/4096 MB`, UDP `47998-48000`), `Opened Sunshine Web UI at https://127.0.0.1:47990`, debounce skipped duplicate in `5s`, soak `summary.json` flushed cleanly |
| H3-WIN-04 | Windows 11 x64 | Tauri 2 Windows System Tray + Control Dashboard lifecycle & minimize-to-tray preserving active Gaming | **`PASS`** | Live `nexadesk-desktop.exe` UIAutomation verified (`5/5` bridge + all 7 tabs) |
| H3-WIN-05 | Windows 11 -> Android | Physical 30-Minute User Gameplay Soak (`Tests A–F`) & Second Android Device Pairing (`Test G`) | **`PENDING USER RUN`** | `Start/Stop-NexaDesk-Gaming-SoakTest.ps1` verified; requires owner's physical 30-min controller session & `Private` Wi-Fi toggle |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) HDR tone-mapping & browser audio fixes | **`PARTIAL`** | Explicit `CONDITIONAL_NOT_IMPLEMENTED` gating verified; upstream `gpu.rs` & audio fixes remain open |
| H3-MAC-01/02 | macOS | Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
