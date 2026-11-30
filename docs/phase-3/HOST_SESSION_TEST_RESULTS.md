# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-30  
**Status:** **IN PROGRESS — `FIX IMPLEMENTED — PHYSICAL VALIDATION PENDING` (Tasks A–G Engineering & Automated/CLI Suites `33/33` Rust / `9/9` TS / `23/23` PS1 `PASS`; Physical Tests `PENDING USER RUN` per [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](PHASE_3_GAMING_STABILITY_ACCEPTANCE.md))**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host manager (`10`), stability/failover (`5`), Milestone 4A (`5`), Stutter Regression (`4`), Desktop HDR/Audio (`2`), Network Recovery (`2`), Tauri bridge (`5`), TS input/helpers (`9`) & PS1 (`23`) | **`PASS`** | `cargo test --workspace` (`33/33`), `npm test` (`9/9`), `Test-NexaDesk-GamingLauncher.ps1` (`23/23`); `fmt`/`clippy -D warnings` clean; Release builds PASS |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL, `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex, `origin_web_ui_allowed=pc` localhost browser guard | **`PASS`** | Real pipe roundtrips, zero `sunshine.conf`/Display/Audio/Firewall/Wi-Fi mutations, zero driver installs |
| H3-WIN-02 | Windows 11 x64 | Live `--status`, `--capabilities`, `--gamepad-status`, `--desktop-audio-audit`, `--telemetry`, `--network-paths`, `--recommend-profile balanced`, `--shutdown-manager` | **`PASS`** | Live `sunshine PID 11860` (`POWERSHELL_LAUNCHER`) undisturbed; caught `nvenc_encode_timeout_count=3`, `encoder_recreate_count=3`, `hdr_capture=true`, `vram=3769/4096 MB (92.0%)`, `Public` Wi-Fi warning |
| H3-WIN-04 | Windows 11 x64 | Tauri 2 Windows System Tray + Control Dashboard lifecycle & minimize-to-tray preserving active Gaming | **`PASS`** | Live `nexadesk-desktop.exe` UIAutomation verified + Release rebuild (`nexadesk-desktop.exe`) PASS |
| H3-WIN-05 | Windows 11 -> Android | Sustained Gameplay Stutter Revalidation (`5m` smoke, `20m` compare, `2x30m` repeat runs w/ `1s` soak + overlay stats) | **`PENDING USER RUN`** | [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](PHASE_3_GAMING_STABILITY_ACCEPTANCE.md); prior 20-min play test hit dual-stream NVENC timeouts & `2.4 GHz` RFI/10055 storms |
| H3-WIN-01 | Windows 11 x64 | Desktop live HDR toggle, audible browser audio, Android trackpad UX, offline WAN disconnect & `Alia5/VIIPER` owner-approved install | **`PENDING USER RUN`** | Software/state-machine modules & unit tests verified (`desktop_pipeline_tests`, `desktopInputController.test.ts`, `network_recovery_tests`); physical tests await owner run |
| H3-MAC-01/02 | macOS | Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
