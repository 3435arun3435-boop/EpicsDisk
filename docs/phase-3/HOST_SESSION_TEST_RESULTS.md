# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-30  
**Status:** **IN PROGRESS (Milestone 4A Code, HDR/Audio Root-Cause Proofs, Virtual Gamepad Abstraction, Gaming Stability & UI Automation `PASS`; Physical VIIPER / HDR / Desktop Audio `NOT TESTED`; 30-Min Soak `PENDING USER RUN`)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host manager, state store, Tauri bridge, stability/failover, Milestone 4A (`VirtualGamepadBackend`, `desktop_hdr`, `desktop_audio`) & PS1 tests | **`PASS`** | `cargo test --workspace` (`25/25`), `npm test` (`4/4`), `Test-NexaDesk-GamingLauncher.ps1` (`17/17`); `fmt`/`clippy -D warnings` clean; `tauri build --no-bundle` PASS |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL, `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex, `origin_web_ui_allowed=pc` localhost browser guard | **`PASS`** | Real pipe roundtrips, zero `plugin-shell`, zero VIIPER/kernel driver install, zero firewall/HDR/audio mutations |
| H3-WIN-02 | Windows 11 x64 | Live `--status`, `--gamepad-status`, `--desktop-audio-audit`, `--capabilities` & `--shutdown-manager` against live Sunshine | **`PASS`** | `PID 11980` (`StartTime: 29-11-2026 23:45:42`) preserved untouched; `ViGEmBus` `DETECTED`, `VIIPER` `UNAVAILABLE`, `browser_web_rtc_unimplemented` |
| H3-WIN-04 | Windows 11 x64 | Tauri 2 Windows System Tray + Control Dashboard lifecycle & minimize-to-tray preserving active Gaming | **`PASS`** | Live `nexadesk-desktop.exe` UIAutomation verified (`5/5` bridge + all 7 tabs) + Release rebuild PASS |
| H3-WIN-05 | Windows 11 -> Android | Physical 30-Minute User Gameplay Soak (`Tests A–F`) & Second Android Device Pairing (`Test G`) | **`PENDING USER RUN`** | `Start/Stop-NexaDesk-Gaming-SoakTest.ps1` verified; requires owner's physical 30-min controller session & `Private` Wi-Fi toggle |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) HDR `R16G16B16A16_FLOAT` capture & browser audio live tests; `Alia5/VIIPER` live Windows 11 test | **`NOT TESTED`** | Source root causes proven & reference Rust converters unit-tested; live HDR display, audible Desktop playback & VIIPER driver install deferred |
| H3-MAC-01/02 | macOS | Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
