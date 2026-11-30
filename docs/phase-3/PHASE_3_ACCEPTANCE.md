# Phase 3 Acceptance Checklist

**Current status (`2026-11-30` on `phase-3/native-host-manager`):** **IN PROGRESS — `FIX IMPLEMENTED — PHYSICAL VALIDATION PENDING` (Tasks A–G Engineering & Automated Verification Complete: `33/33` Rust / `9/9` TS / `23/23` PS1 `PASS`; Release Builds & Live CLI Roundtrip `PASS`; 9 Physical User Tests `PENDING USER RUN` per [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](PHASE_3_GAMING_STABILITY_ACCEPTANCE.md)).** Frozen Phase 2 baseline verified (`phase-2-frozen-2026-11-29` @ `10bcb2c`); live Sunshine (`PID 11860`) undisturbed.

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
- [x] Recurring 20-min gameplay stutter root causes proven (`STUTTER_INCIDENT_20MIN_ROOT_CAUSE_REPORT.md`), classifier/profile blind spots & `1s` soak collector + `Mark-NexaDesk-Incident.ps1` fixed (`29/29` Rust + `23/23` PS1 tests `PASS`).
- [ ] Physical sustained gameplay revalidation (`5m` smoke, `20m` comparison, `2x30m` repeat soak + second phone checks) — **`PENDING USER RUN`** per [STUTTER_PHYSICAL_REVALIDATION_PLAN.md](STUTTER_PHYSICAL_REVALIDATION_PLAN.md); Gaming Stability MUST NOT be closed as fixed until repeated real sessions pass.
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
- [x] **IN PROGRESS / PARTIAL (`PHYSICAL VALIDATION PENDING`)** — Phase 3 Native Host Manager, System Tray Dashboard, Priority 1 Gaming Stability & Failover Hardening, Milestone 4A, and Completion Tasks A–G verified via automated suites (`33/33` Rust, `9/9` TS, `23/23` PS1, Release `nexadesk-host-manager.exe` & `nexadesk-desktop.exe`, live CLI checks preserving `PID 11860`); **physical 5m/20m/2x30m Gaming soak, live HDR monitor, audible Desktop audio, Android trackpad UX, offline WAN disconnect test, and `VIIPER` driver approval remain `PENDING USER RUN` before closing Phase 3 or entering Phase 4.**
