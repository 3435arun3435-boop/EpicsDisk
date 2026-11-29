# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-29  
**Status:** **IN PROGRESS (Milestone 2 Live Windows Runtime, Multi-Client Named Pipe IPC & Gaming Orchestration `PASS`; Desktop HDR/Audio, Tray UI & Phone E2E Pending)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host state machine, atomic state persistence, anti-PID-reuse, corrupt state recovery, backoff, redaction | **`PASS`** | `cargo test --workspace` (`10/10` tests passed; `cargo clippy -- -D warnings` & `cargo fmt --check` clean) |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL (`D:(A;;GA;;;S-1-5-...)`), `PIPE_REJECT_REMOTE_CLIENTS`, single-instance mutex (`DuplicateServer`), multi-client disconnect recovery | **`PASS`** | Live duplicate `--serve` exit `1`, persistent multi-client + disconnect test passed, graceful `--shutdown-manager` verified |
| H3-WIN-02 | Windows 11 x64 | Gaming Host (`Sunshine`) live `--serve` cold start, duplicate prevention, healthy ports (`[47984, 47989, 47990, 48010]`), managed stop, external unmanaged refusal, PowerShell fallback | **`PASS`** | Live managed `PID 12080` / `PID 15180` (`MANAGED_BY_NATIVE` in `native-host-state.json`), external `PID 952` protected (`UNMANAGED_PROCESS_REFUSED`), `Check-NexaDesk-Gaming.ps1 -Json` `PASS` |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) `--desktop-status`, explicit `NotImplemented` IPC safety, experimental IP-bind test, & HDR/audio fixes | **`PARTIAL`** | `--desktop-status` (`CONDITIONAL_NOT_IMPLEMENTED`) & `--start-desktop`/`--stop-desktop` (`not_implemented`) verified live over Named Pipe; upstream HDR `gpu.rs` & audio fixes remain open |
| H3-WIN-03 | Windows 11 -> Android | Real Phase 3 Native `--serve` + Sunshine supervised end-to-end Windows -> `moto g34 5G` session & WAN-disconnect | **`NOT TESTED`** | `Wi-Fi` profile currently `Public` (`CONNECTION_NEEDS_ATTENTION`); physical Android live session via `--serve` & WAN-disconnect deferred |
| H3-WIN-04 | Windows 11 x64 | Windows System Tray shell, display unplug/replug, `Alia5/VIIPER` prototype integration | **`NOT TESTED`** | Deferred to next Phase 3 milestone |
| H3-MAC-01 | macOS | Start/stop Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
| H3-MAC-02 | macOS | Screen Recording, Accessibility, Audio Tap gating, display change, emergency stop | **`DEFERRED`** | No Apple hardware available |
