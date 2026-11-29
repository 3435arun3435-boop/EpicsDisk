# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-29  
**Status:** **IN PROGRESS (Milestones 2 & 3 Native Runtime, Multi-Client Named Pipe IPC, Windows System Tray & Tauri 2 Control Dashboard `PASS`; Desktop HDR/Audio, VIIPER & Phone E2E Pending)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host state machine, atomic state persistence, anti-PID-reuse, Tauri bridge mocks & TS state helpers | **`PASS`** | `cargo test --workspace` (`15/15`: `10` host-manager + `5` desktop bridge) & `npm test` (`4/4`); `fmt`/`clippy -D warnings`/`vite build` clean |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL, `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex, Tauri least-privilege CSP/bridge | **`PASS`** | Real pipe roundtrips (`test_real_windows_named_pipe_bridge_roundtrip`), duplicate `--serve` guard, zero `plugin-shell`/`fs`, secret redaction verified |
| H3-WIN-02 | Windows 11 x64 | Gaming Host (`Sunshine`) CLI + UI live start, duplicate prevention, TCP `[47984, 47989, 47990, 48010]`, managed stop, emergency disconnect, external refusal, PowerShell fallback | **`PASS`** | Live `nexadesk-desktop.exe` UIAutomation verified managed `PID 2376`, `COUNT=1`, `BEFORE=1 AFTER=0` Emergency Disconnect, external `PID 7316` protected, `Check-NexaDesk-Gaming.ps1` intact |
| H3-WIN-04 | Windows 11 x64 | Tauri 2 Windows System Tray + Control Dashboard lifecycle, minimize-to-tray preserving Gaming, Hardware/Diagnostics views, reopen reconnect | **`PASS`** | `1_UI_OPENED=True`, `3_MANAGER_STARTED_BY_UI=True`, `5_CLOSE_TO_TRAY WIN_HIDDEN=True MANAGER_ALIVE=True SUNSHINE_ALIVE=True`, `10_SHUTDOWN_FROM_UI`, `REOPEN_RECONNECTED=True` |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) `--desktop-status`, UI disabled state, explicit `NotImplemented` IPC safety, & HDR/audio fixes | **`PARTIAL`** | Live UI verified disabled buttons (`START_ENABLED=False STOP_ENABLED=False`) & `CONDITIONAL_NOT_IMPLEMENTED`; upstream HDR `gpu.rs` & audio fixes remain open |
| H3-WIN-03 | Windows 11 -> Android | Real Phase 3 Native `--serve` + Tauri UI + Sunshine end-to-end Windows -> `moto g34 5G` session & WAN-disconnect | **`NOT TESTED`** | `Wi-Fi` profile currently `Public` (`CONNECTION_NEEDS_ATTENTION`); physical Android live session via `--serve` & WAN-disconnect deferred |
| H3-MAC-01 | macOS | Start/stop Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
| H3-MAC-02 | macOS | Screen Recording, Accessibility, Audio Tap gating, display change, emergency stop | **`DEFERRED`** | No Apple hardware available |
