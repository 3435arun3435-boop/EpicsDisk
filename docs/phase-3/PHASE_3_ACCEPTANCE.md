# Phase 3 Acceptance Checklist

**Current status (`2026-11-30` on `phase-3/native-host-manager`):** **IN PROGRESS (Milestone 4A Complete: `VirtualGamepadBackend` Abstraction, `Alia5/VIIPER` Feasibility, Desktop HDR/Audio Root-Cause Proofs & Reference Converters `PASS`; Physical VIIPER / Live HDR / Desktop Audio / 30-Min Soak `NOT TESTED` / `PENDING USER RUN`).** Frozen Phase 2 baseline verified (`phase-2-frozen-2026-11-29` @ `10bcb2c`), Common Rust Host Manager + Tauri 2 System Tray Dashboard + Priority 1 Gaming Stability + Milestone 4A modules verified via **`25/25` Rust tests**, **`4/4` TS tests**, **`17/17` PS1 tests**, Release `nexadesk-desktop.exe` + `nexadesk-host-manager.exe`, and live non-destructive IPC checks preserving `sunshine PID 11980`.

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
- [x] Restricted local Named Pipe IPC (`\\.\pipe\nexadesk-host-manager`, current-user SID SDDL ACL + `PIPE_REJECT_REMOTE_CLIENTS` + `Local\NexaDeskHostManagerRuntimeMutex` + multi-client loop + thin CLI) schema-validated & tested (`10/10` Rust tests + live IPC roundtrips).
- [x] Atomic state persistence (`%LOCALAPPDATA%\NexaDesk\native-host-state.json`) and Win32 kernel `GetProcessTimes` anti-PID-reuse verification implemented & tested.
- [x] Visible session indicator & honest per-engine permission enforcement (`UnsupportedEngineCapability` when engine cannot toggle; `NotImplemented` for live Desktop launch) implemented.
- [x] Emergency disconnect stops only NexaDesk-managed engines cleanly.

## Windows 11 host (`IN PROGRESS`)
- [x] Gaming stability telemetry, 14-cause stutter classifier, GTX 1650 adaptive profile recommender, LAN/Ethernet/VPN failover state machine, `Start/Stop-NexaDesk-Gaming-SoakTest.ps1`, and localhost-locked `https://127.0.0.1:47990` browser launch verified (`20/20` Rust + `17/17` PS1 + live streaming `PID 11980` checks).
- [ ] Physical 30-minute user gameplay soak & second Android phone pairing (`PENDING USER RUN` per [GAMING_30_MINUTE_SOAK_TEST.md](GAMING_30_MINUTE_SOAK_TEST.md)).
- [x] Windows System Tray & Tauri 2 Control Dashboard (`apps/desktop/`) built and verified live.
- [x] Gaming adapter (`GamingSunshineAdapter`) verified live (cold start, reuse without duplicates, healthy port check `[47984, 47989, 47990, 48010]`, managed stop, unmanaged external refusal, and preserved `Check-NexaDesk-Gaming.ps1`).
- [x] Desktop host source root-causes proven & reference HDR tone-mapper + audio audit module added (`DESKTOP_HDR_ROOT_CAUSE_REPORT.md`, `DESKTOP_AUDIO_ROOT_CAUSE_REPORT.md`; live HDR display & audible Desktop playback remain `NOT TESTED`, `CONDITIONAL_NOT_IMPLEMENTED` gating preserved).
- [x] `VirtualGamepadBackend` trait & registry implemented (`VIIPER_VIRTUAL_GAMEPAD_FEASIBILITY.md`; `ViGEmBus` reported `DETECTED` test-only, `VIIPER` reported `UNAVAILABLE`, zero unverified driver installation).
- [x] Audio endpoint (`VB-CABLE` `CABLE Input`) and `MonitorDataStore` HDR / `dxgi-info.exe` display state accurately reported.
- [x] No Session 0 dependency and zero unapproved driver/service/firewall changes.

## macOS host (`DEFERRED`)
- [ ] Formally **DEFERRED** (`environment unavailable` — no Apple hardware).

## Reporting
- [x] Milestone 2 & 3 runtime/UI integration, permission & session test results updated (`PHASE_3_RUNTIME_INTEGRATION_REPORT.md`, `PHASE_3_MILESTONE_3_UI_REPORT.md`, `HOST_PERMISSION_TEST_RESULTS.md`, `HOST_SESSION_TEST_RESULTS.md`).
- [x] Gate report, Phase 3 report, `DEVELOPMENT_STATUS.md`, and `CHANGELOG.md` updated.

## Exit decision
- [ ] PASS
- [x] **IN PROGRESS / PARTIAL** — Phase 3 Native Host Manager, System Tray Dashboard, Priority 1 Gaming Stability, and **Milestone 4A** (`VirtualGamepadBackend`, Desktop HDR/Audio root-cause proofs & unit-tested reference modules) verified (`25/25` Rust tests, `4/4` TS tests, `17/17` PS1 tests, Release builds & live IPC checks); live VIIPER driver integration, live Desktop HDR/audio fixes, physical 30-min user Gaming soak, and WAN-disconnect validation remain before Phase 4.
