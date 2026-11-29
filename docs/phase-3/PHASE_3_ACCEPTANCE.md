# Phase 3 Acceptance Checklist

**Current status (`2026-11-29` on `phase-3/native-host-manager`):** **IN PROGRESS (Stages 3.1–3.4, 3.6, 3.9, 3.10 Foundation Implemented).** Frozen Phase 2 baseline verified (`phase-2-frozen-2026-11-29` @ `10bcb2c`), Common Rust Host Manager (`crates/host-manager/`), Current-User Named Pipe ACL IPC, Read-Only Windows Capability Probes, and Gaming/Desktop Adapter contracts compiled and passed `6/6` automated tests plus live Windows 11 probes. Live Desktop HDR/audio fixes, `Alia5/VIIPER` production prototype, and WAN-disconnect testing remain open.

## Entry criteria
- [x] Phase 1 completion report reviewed (`docs/phase-1/PHASE_1_REPORT.md`).
- [x] Phase 2 freeze verified (`docs/releases/PHASE_2_FINAL_FREEZE.md`, tag `phase-2-frozen-2026-11-29`).
- [x] Engine selection documented in `ADR-0003` (`Gaming`: Accepted; `Desktop`: Conditional; `macOS`: Deferred).
- [x] Required Windows 11 & Android build/test toolchains verified (`cargo 1.100.1`, `MSVC 14.44.35207`).

## Common host manager (`crates/host-manager/`)
- [x] State machine implemented and unit-tested (`Stopped -> Starting -> AwaitingPermission -> Ready -> SessionActive -> Stopping -> Stopped`, `Failed`).
- [x] Capabilities manifest generated from live read-only Windows 11 runtime probes (`--capabilities` JSON).
- [x] Engine process launch/reuse/safe managed stop/ownership protection implemented & tested (`host_manager_tests.rs`).
- [x] Bounded failure backoff & secret/PIN redaction implemented and unit-tested.
- [x] Restricted local Named Pipe IPC (`\\.\pipe\nexadesk-host-manager`, current-user SID SDDL ACL) schema-validated & tested (`6/6`).
- [x] Visible session indicator & honest per-engine permission enforcement (`UnsupportedEngineCapability` when engine cannot toggle) implemented.
- [x] Emergency disconnect stops only NexaDesk-managed engines cleanly.

## Windows 11 host (`IN PROGRESS`)
- [x] Gaming adapter (`GamingSunshineAdapter`) verified (managed start/reuse/unmanaged protection + live `Check-NexaDesk-Gaming.ps1` verification alongside `PID 9624`).
- [ ] Desktop host adapter live HDR/audio/touch fixes (`Conditional` contract wired in `DesktopNexaAdapter`; `0.0.0.0` bind rejected; upstream `gpu.rs` HDR & audio fixes pending).
- [x] Audio endpoint (`VB-CABLE` `CABLE Input`) and `MonitorDataStore` HDR / `dxgi-info.exe` display state accurately reported.
- [x] No Session 0 dependency and zero unapproved driver/service/firewall changes.

## macOS host (`DEFERRED`)
- [ ] Formally **DEFERRED** (`environment unavailable` — no Apple hardware).

## Reporting
- [x] Permission & session test results updated (`HOST_PERMISSION_TEST_RESULTS.md`, `HOST_SESSION_TEST_RESULTS.md`).
- [x] Gate report, Phase 3 report, `DEVELOPMENT_STATUS.md`, and `CHANGELOG.md` updated.

## Exit decision
- [ ] PASS
- [x] **IN PROGRESS / PARTIAL** — Phase 3 Host Manager core, Windows Named Pipe IPC, capability probes, and Gaming/Desktop adapter contracts implemented and tested (`6/6` Rust tests + live CLI verification); Desktop HDR/audio implementation, `Alia5/VIIPER` prototype, and full Windows->Android Phase 3 end-to-end tests remain before Phase 4.
