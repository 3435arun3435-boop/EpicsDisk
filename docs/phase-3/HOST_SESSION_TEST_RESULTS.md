# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-30  
**Status:** **IN PROGRESS — `FIX IMPLEMENTED — PHYSICAL RETEST PENDING` (20-Min Stutter Root-Cause Forensics, Classifier/Collector Fixes & Automated/CLI Suites `PASS`; Physical 20m/30m Gameplay Revalidation `PENDING USER RUN`; VIIPER/HDR/Audio `NOT TESTED`)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host manager, state store, Tauri bridge, stability/failover, Milestone 4A, Stutter Regression (`stutter_incident_tests`) & PS1 tests | **`PASS`** | `cargo test --workspace` (`29/29`), `npm test` (`4/4`), `Test-NexaDesk-GamingLauncher.ps1` (`23/23`); `fmt`/`clippy -D warnings` clean; Release builds PASS |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL, `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex, `origin_web_ui_allowed=pc` localhost browser guard | **`PASS`** | Real pipe roundtrips, zero `sunshine.conf`/Display/Audio/Firewall/Wi-Fi mutations, zero driver installs |
| H3-WIN-02 | Windows 11 x64 | Live `--telemetry` (Sunshine log correlation), `--mark-incident`, `--gamepad-status`, `--desktop-audio-audit`, `--capabilities` & `--shutdown-manager` | **`PASS`** | `PID 11980` undisturbed; live `--telemetry` caught `nvenc_encode_timeout_count=14`, `encoder_recreate_count=17`, `wsasend_enobufs_10055_count=7438`, `max_concurrent_sessions=2`, `hdr_capture=true` |
| H3-WIN-04 | Windows 11 x64 | Tauri 2 Windows System Tray + Control Dashboard lifecycle & minimize-to-tray preserving active Gaming | **`PASS`** | Live `nexadesk-desktop.exe` UIAutomation verified (`5/5` bridge + all 7 tabs) + Release rebuild PASS |
| H3-WIN-05 | Windows 11 -> Android | Sustained Gameplay Stutter Revalidation (`5m` smoke, `20m` compare, `2x30m` repeat runs w/ `1s` soak + overlay stats) | **`PENDING USER RUN`** | `STUTTER_PHYSICAL_REVALIDATION_PLAN.md`; prior 20-min play test hit dual-stream NVENC timeouts & `2.4 GHz` RFI/10055 storms — incident stays open until repeated real runs pass |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) HDR `R16G16B16A16_FLOAT` capture & browser audio live tests; `Alia5/VIIPER` live Windows 11 test | **`NOT TESTED`** | Source root causes proven & reference Rust converters unit-tested; live HDR display, audible Desktop playback & VIIPER driver install deferred |
| H3-MAC-01/02 | macOS | Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
