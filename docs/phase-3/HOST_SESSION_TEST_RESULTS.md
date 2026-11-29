# Phase 3 — Host Session & Integration Test Results

**Date:** 2026-11-29  
**Status:** **IN PROGRESS (Windows Core & Named Pipe IPC `PASS`; Live Desktop HDR/Audio & Controller Production Backend Pending)**

| Test ID | Platform | Scope | Status | Measured Evidence / Reason |
|---|---|---|---|---|
| H3-UNIT-01 | Cross-platform | Host state machine, manifest schema, IPC allowlist, restart backoff, redaction | **`PASS`** | `cargo test --workspace` (`6/6` tests passed in `0.40s` on `phase-3/native-host-manager`) |
| H3-SEC-01 | Windows 11 x64 | Current-user SID Named Pipe ACL (`D:(A;;GA;;;S-1-5-...)`), unauthorized/oversized/exec IPC rejection | **`PASS`** | `test_ipc_security_allowlist_authorization_and_frame_validation` + live `test_windows_named_pipe_acl_and_roundtrip` passed |
| H3-WIN-02 | Windows 11 x64 | Gaming Host (`Sunshine`) adapter start/reuse/unmanaged protection + PowerShell launcher fallback | **`PASS`** | `test_gaming_baseline_and_duplicate_prevention`, `test_unmanaged_sunshine_is_protected_on_stop_and_emergency`, live `--status` (`PID 9624` detected unmanaged without touching) & `Check-NexaDesk-Gaming.ps1` passed |
| H3-WIN-01 | Windows 11 x64 | Desktop Host (`nexa-agent.exe`) adapter private-IP/no-wildcard enforcement & HDR/audio fixes | **`PARTIAL`** | `test_desktop_adapter_requires_private_lan_ip_and_disallows_wildcard` passed; upstream HDR `gpu.rs` tone-mapping & desktop audio remain open |
| H3-WIN-03 | Windows 11 -> Android | Real Phase 3 Host Manager supervised end-to-end Windows -> `moto g34 5G` session & WAN-disconnect | **`NOT TESTED`** | Core IPC/adapter verified on Windows 11; physical Android test via Rust Host Manager & WAN-disconnect not yet run |
| H3-WIN-04 | Windows 11 x64 | Live display unplug/replug, audio endpoint change, `Alia5/VIIPER` prototype integration | **`NOT TESTED`** | Deferred to next Phase 3 stage |
| H3-MAC-01 | macOS | Start/stop Desktop & Gaming host engines + permission states | **`DEFERRED`** | No Apple hardware available |
| H3-MAC-02 | macOS | Screen Recording, Accessibility, Audio Tap gating, display change, emergency stop | **`DEFERRED`** | No Apple hardware available |
