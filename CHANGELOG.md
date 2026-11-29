# Changelog

All notable NexaDesk changes are recorded here. Entries describe committed, reviewable changes only.

## [Unreleased]

### Added — 2026-11-29 (Phase 3 Milestone 3: Windows System Tray & Tauri 2 Native Host Control Dashboard)
- **Tauri 2 Native Desktop App & Windows System Tray (`apps/desktop/`):** Added React 19 + TypeScript + Tauri 2 desktop dashboard (`Overview`, `Gaming`, `Desktop`, `Hardware`, `Diagnostics`, `Settings`, `About`, Dark/Light themes) and Windows System Tray (`Open NexaDesk`, dynamic `Gaming Host Status`, `Start Gaming`, `Stop Gaming`, `Emergency Disconnect`, `Desktop Status`, `Open Diagnostics`, `Exit UI`) with dynamic RGBA status icons and minimize-to-tray window close preserving active Host Manager & Sunshine streams.
- **Hardened Async Named Pipe IPC Bridge (`apps/desktop/src-tauri/src/bridge.rs`, `lib.rs`):** Routed all UI & Tray operations exclusively over `\\.\pipe\nexadesk-host-manager` on `spawn_blocking` workers with local transport serialization (`LOCAL_PIPE_SERIALIZER`), bounded `--serve` startup/reconnect discovery, redacted errors, least-privilege Tauri CSP/capabilities (`core:default` only, zero `plugin-shell`/`plugin-fs`), and fast 5s-cached `probe_fast_network` status polling (`crates/host-manager/src/capabilities.rs`, `ipc.rs`).
- **Verification & Reporting (`15/15` Rust + `4/4` TS + Live UI `PASS`):** Passed `npm test` (`4/4`), `npm run build` (`vite 8.4.0`), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (`10` host-manager + `5` desktop bridge tests incl. live Windows Named Pipe roundtrip), Release `npx tauri build --no-bundle`, and live Windows UIAutomation walkthrough (`nexadesk-desktop.exe`); documented in `docs/phase-3/PHASE_3_MILESTONE_3_UI_REPORT.md`, `PHASE_3_ACCEPTANCE.md`, `HOST_SESSION_TEST_RESULTS.md`, `DEVELOPMENT_STATUS.md`, and `docs/PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md`.

### Added — 2026-11-29 (Phase 3 Milestone 2: Persistent Named Pipe Runtime, Atomic State Store & Live Gaming Orchestration)
- **Persistent Multi-Client Named Pipe Server & Security (`crates/host-manager/src/ipc.rs`):** Upgraded `nexadesk-host-manager --serve` with single-instance Windows Mutex protection (`Local\NexaDeskHostManagerRuntimeMutex`), `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`, current-user SID DACL (`D:(A;;GA;;;<USER_SID>)`), early client-disconnect recovery, `ManagerRuntimeState` (`NOT_RUNNING`..`READY`..`STOPPING`..`STOPPED`), and graceful `--shutdown-manager` leaving active streams untouched.
- **Thin Named Pipe IPC Client (`crates/host-manager/src/main.rs`):** Updated `--status`, `--capabilities`, `--start-gaming`, `--stop-gaming`, `--desktop-status`, `--start-desktop`, `--stop-desktop`, `--session-status`, and `--emergency-disconnect` to route over `\\.\pipe\nexadesk-host-manager` cleanly (reporting `NOT_RUNNING` when `--serve` is inactive without spoofing local state).
- **Atomic State Store & Kernel Anti-PID-Reuse (`crates/host-manager/src/process.rs`, `adapters.rs`, `manager.rs`):** Added `%LOCALAPPDATA%\NexaDesk\native-host-state.json` atomic persistence (`sync_all` + rename, isolated from PowerShell's `gaming-host-state.json`), Win32 `GetProcessTimes` (`creation_time_100ns`) + normalized `QueryFullProcessImageNameW` checks, live Sunshine TCP/UDP port & config version inspection, explicit `NotImplemented` / `CONDITIONAL_NOT_IMPLEMENTED` Desktop IPC gating, and `CONNECTION_NEEDS_ATTENTION` reporting when the active LAN network profile is `Public`.
- **Verification & Reporting:** Passed `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (`10/10`), live Windows Named Pipe tests (duplicate server reject, managed start/reuse/healthy `[47984, 47989, 47990, 48010]`/stop, external `PID 952` refusal, Desktop `not_implemented`, `--shutdown-manager`), and `Check-NexaDesk-Gaming.ps1`; documented in `docs/phase-3/PHASE_3_RUNTIME_INTEGRATION_REPORT.md`, `PHASE_3_ACCEPTANCE.md`, `HOST_SESSION_TEST_RESULTS.md`, `DEVELOPMENT_STATUS.md`, and `PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md`.

### Added — 2026-11-29 (Phase 2 Final Freeze & Phase 3 Native Rust Host Manager kickoff on `phase-3/native-host-manager`)
- **Phase 2 Formal Freeze (`10bcb2c`, tag `phase-2-frozen-2026-11-29`):** Created `docs/releases/PHASE_2_FINAL_FREEZE.md` capturing all verified Phase 2 POC, LAN diagnostics (`LAN_DIRECT_STREAMING_REPORT.md`), and One-Click Gaming deliverables alongside honest `PASS`/`PARTIAL`/`NOT TESTED`/`BLOCKED`/`DEFERRED` results.
- **Phase 3 Rust Host Manager Foundation (`Cargo.toml`, `crates/host-manager/`):** Implemented Common Host Manager state machine (`Stopped -> Starting -> AwaitingPermission -> Ready -> SessionActive -> Stopping -> Stopped`, `Failed`), strict process ownership protection (never kills unmanaged Sunshine instances), secret/PIN redaction, restricted local Windows Named Pipe IPC (`\\.\pipe\nexadesk-host-manager` with `D:(A;;GA;;;<USER_SID>)` ACL + 64 KiB frame limit + typed `IpcCommand` allowlist), read-only Windows 11 capability probes (`--capabilities` detecting `GTX 1650`, `NVENC`, `MonitorDataStore` + `dxgi-info` HDR state, `Wi-Fi` `2.4 GHz` IP/profile, `VB-CABLE`, `ViGEmBus`), `GamingSunshineAdapter`, and `DesktopNexaAdapter` (explicit LAN IP required, `0.0.0.0` rejected).
- **Tests & Docs (`6/6` Rust tests `PASS`):** Passed `cargo test --workspace` (`CARGO_PROFILE_TEST_DEBUG=0`, incl. live Windows Named Pipe ACL roundtrip), live `--capabilities` / `--status`, and non-intrusive PowerShell fallback check; updated Phase 3 docs (`PHASE_3_GATE_REPORT.md`, `PHASE_3_REPORT.md`, `PHASE_3_ACCEPTANCE.md`, `HOST_ENGINE_COMPATIBILITY.md`, `HOST_PERMISSION_TEST_RESULTS.md`, `HOST_SESSION_TEST_RESULTS.md`), `DEVELOPMENT_STATUS.md`, `PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md`, and `ADR-0003-engine-selection.md`.

### Added — 2026-11-29 (One-Click Gaming Host launchers, Desktop shortcuts & LAN diagnostics)
- Added Windows One-Click Gaming Host scripts in `scripts/windows/` (`NexaDesk-Gaming-Common.ps1`, `Start-NexaDesk-Gaming.ps1`, `Stop-NexaDesk-Gaming.ps1`, `Check-NexaDesk-Gaming.ps1`, `Install-NexaDesk-Shortcuts.ps1`) with dynamic Sunshine discovery, private LAN IP detection, port readiness validation, duplicate-instance reuse, strict PID/StartTime ownership tracking (`%LOCALAPPDATA%\NexaDesk\gaming-host-state.json`), and Windows tray balloon notifications.
- Installed user-level Desktop shortcuts (`START NEXADESK GAMING.lnk`, `STOP NEXADESK GAMING.lnk`) without requiring Administrator privileges or Windows startup entries.
- Added user guide `docs/user-guides/ONE_CLICK_GAMING_GUIDE.md` and updated `DEVELOPMENT_STATUS.md`; verified end-to-end startup, duplicate prevention, safe stop, unmanaged-process protection, and `moto g34 5G` Moonlight LAN discovery/stream/reconnect (`10.227.248.12:47989`).

### Added — 2026-11-29 (Phase 2 closeout: audio stability A/B, Desktop LAN POC, firewall/WPA2 security & docs)
- **Audio Stability Diagnostic (`PARTIAL` — `docs/phase-2/AUDIO_STABILITY_REPORT.md`):** Verified 0 Windows WASAPI/`VB-CABLE` host errors; measured 2.4 GHz Wi-Fi latency spikes (`40-299 ms` vs USB RNDIS `1-3 ms`), disabled USB selective suspend (`RTL8188ETV`), and ran Profile A vs Profile B (`Audio FX OFF` `10 ms` `1920 true` = `290` drops vs `Audio FX ON` `80 ms` `FrmCnt=3848` = `57` drops @ `10 Mbps`), 3 reconnects, and Windows HDR->SDR tone-mapping (`1080p @ 60 fps`). 20-minute sustained listening test remains open.
- **Desktop Browser Viewer LAN POC (`PARTIAL` — `docs/phase-2/DESKTOP_VIEWER_POC_REPORT.md`):** Ran `nexa-agent.exe` (`10.227.248.12:19400/:19443`, TLS SHA-256 verified) with `moto g34 5G` Chrome WebRTC; SDR streamed `2.2-194.6 Mbps @ ~58 fps`, while Windows HDR produced a `76.0 Kbps` black screen (`capture.rs` `R16G16B16A16_FLOAT` vs `gpu.rs` `B8G8R8A8_UNORM`), upstream `<video muted>` had no audio, and mobile touch mouse was difficult (`DESK-05..06` `NOT RUN`).
- **Security Cleanup (`PASS` — `docs/phase-2/SECURITY_AUDIT_2026-11-29.md`):** Backed up Windows Firewall (`firewall-backup-2026-11-29.wfw`), removed the 2 `Public` `Sunshine` (`RemoteAddress: Any`) rules, kept `Private` + `LocalSubnet` rules for `sunshine.exe` and `nexa-agent.exe`, and verified WPA2-Personal (`CCMP`) on `Jio fiber 5G`.
- **Closeout Governance (`phase-2/final-poc-closeout`):** Updated `ADR-0003` (`Conditional`), `PHASE_2_ACCEPTANCE.md`, `ENGINE_POC_MATRIX.md`, `ENGINE_SELECTION_DECISION.md`, `PHASE_2_REPORT.md`, `DEVELOPMENT_STATUS.md`, and `PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md` (with 10-point Phase 3 readiness plan; `macOS` formally deferred).

### Added — 2026-11-29 (Phase 2 VB-CABLE headless audio & ViGEmBus Android USB OTG XInput gamepad POC)
- Verified WHQL-signed `VB-CABLE` (`CABLE Input (VB-Audio Virtual Cable)`, `CABLE In 16ch`) with Sunshine `virtual_sink`, resolving `0x80070490` and delivering live `Opus 48 kHz, 2 channels, 96 kbps` audio on `moto g34 5G` without physical speakers/headphones attached.
- Installed user-approved EOL `ViGEmBus v1.22.0` (`ViGEmBus.sys` `249400` bytes, `Nefarius Virtual Gamepad Emulation Bus` `Status: OK`, zero Sunshine startup warnings) for Phase 2 testing only (retaining `Alia5/VIIPER` as Phase 3/5 production target).
- Executed end-to-end Android USB OTG XInput gamepad test (`PAD-02` **PASS**): `moto g34 5G` (`10.227.248.32`) -> `Moonlight Android` -> `Sunshine` (`Gamepad 0 will be Xbox 360 controller`) -> `ViGEmBus` (`USB\VID_045E&PID_028E\01` `Status: OK` under `ROOT\SYSTEM\0001`) -> `SDL3` (`phase2_sdl3_probe.exe` & `testcontroller.exe` `XInput#0`, resting axes `0`, `Rumble Pulse: true`) + real PC gameplay (`"working perfect"`).
- Updated Phase 2 tracking, acceptance, controller/haptics, matrix, and continuation docs (`~84%` Phase 2 estimate).

### Added — 2026-11-28 (Phase 2 USB Xbox 360 probe, readiness scripts & Desktop loopback POCs)
- Added non-invasive Phase 2 hardware verification tools `scripts/phase2_sdl3_probe.c` and `scripts/phase2_hardware_check.ps1`.
- Executed `phase2_sdl3_probe.c` against live USB `Xbox 360 Controller for Windows` (`0x045e:0x028e`, `xusb22`): verified `type=xbox360`, resting axes `0`, `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false` (`unsupported` as expected) — closing `PAD-07` SDL3 Windows probe (`PASS`).
- Executed local `127.0.0.1` loopback Desktop Mode smoke tests for `rustdesk-server` (`hbbs`/`hbbr` `21115`–`21119` + Ed25519 keygen) and `dollarkillerx/NexaDesk` (`nexa-agent.exe` `GPU H.264 up to 4096x2304 at 120 fps` encoder init + TLS cert).

### Added — 2026-11-28 (Master continuation plan & error/fix playbook)
- Added `docs/PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md` covering Phases 1–7 done vs. remaining work, all observed setup/build/network/ADB errors with root causes and exact fixes, and a clean restart checklist; linked from `DEVELOPMENT_STATUS.md` and `docs/phase-2/PHASE_2_REPORT.md`.

### Added — 2026-11-28 (Phase 2 Windows 11 -> Android live Gaming LAN stream POC)
- Removed `Public`-profile `Query User` rules on `sunshine.exe`, set `Wi-Fi` to `Private`, configured `Private` + `LocalSubnet` Sunshine firewall rules, and locked Web UI to localhost (`origin_web_ui_allowed = pc`).
- Authorized `moto g34 5G` (`Android 15`, SDK `35`) over ADB, installed `app-nonRoot-debug.apk` (`com.limelight.debug`), paired `DESKTOP-IRV97TL`, and verified live `1920x1080` `hevc_nvenc` -> Qualcomm `hevcDLowLat` streaming up to `59.54 fps` (audio `BLOCKED` on `0x80070490` / `0` PC devices; gamepad `BLOCKED` pending controller & driver).

### Added — 2026-11-28 (Phase 2 unmodified Stage A/B upstream build results)
- Built unmodified `libsdl-org/SDL` (`b21ee37b`) out-of-tree (`568/568` targets, `SDL3.dll` + `testcontroller.exe`; `ctest` `23/25` non-interactive, `testautomation --filter joystick` `3/3`).
- Built unmodified `rustdesk/rustdesk-server` (`680b6039` + `libs/hbb_common` `69cea8da`) Release MSVC (`hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe`).
- Built unmodified `dollarkillerx/NexaDesk` (`1aec0cbb`): `cargo clippy` (`exit=0`), Release + NativeAOT `NexaDesk.exe`, `cargo test --lib` (`544/544` w/ `CARGO_PROFILE_TEST_DEBUG=0`); recorded `dotnet test` (`374` passed, `1` failed, aborted on `10s` hang).
- Built unmodified `moonlight-stream/moonlight-android` (`b48494cb` + `moonlight-common-c` `874ac954`) `app-nonRoot-debug.apk` (`17,710,517` bytes) using AGP `9.4.0`, Gradle `9.7.1`, `platforms/android-37.0`, and NDK `29.0.14206865`.

### Added — 2026-11-28 (Phase 2 Stage A/B toolchain verification & Sunshine Lite local smoke)
- Installed and verified Windows 11 Stage A build toolchains (`VS 2022 Build Tools 17.14.45` / `MSVC 14.44.35207` with C compiler smoke test, `rustc`/`cargo` `1.100.1` MSVC, `CMake 4.4.4`, `Ninja 1.13.2`, `.NET SDK 10.0.404`) and Stage B Android toolchains (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` with `platforms/android-37.0`, `ndk/29.0.14206865`, `build-tools/37.0.0`, `platform-tools 37.0.3` / `adb 1.0.41`).
- Verified `Sunshine v2026.914.233613` (`63d35f70`) Windows AMD64 Lite archive SHA-256 (`233008e46f4c0e501a586cbfd6c4fd4a4c0d414a0b5fc7f13c070eb92ec3824b`), user-session startup (`GTX 1650 NVENC H.264/HEVC`, `0` audio devices, `ViGEmBus` missing), and `https://localhost:47990` Web UI (`HTTP 307`) with zero Windows services and zero added drivers (`pnputil` `14` -> `14`).
- Added `ViGEmBus`, `libvirtualhid`, `Alia5/VIIPER` (`v0.9.0`), and `hifihedgehog/HIDMaestro` (`v2.4.1`) driver research findings (`RESEARCH ONLY — NOT INSTALLED`) and refreshed Phase 2 preflight/status docs (`phase-2/engine-poc` remains `IN PROGRESS / BLOCKED`).

### Added — 2026-11-28 (Phase 2 upstream audit & evidence records)
- Generated Windows 11 preflight record (`artifacts/phase-2/phase2-preflight.txt`, gitignored) and cloned all 7 upstream repositories unmodified into `.phase2-work/upstream/` (gitignored).
- Added `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/README.md`, `compliance/SBOM/generate_upstream_sbom.py`, and `compliance/SBOM/upstream-manifests-inventory.json`.
- Added `docs/phase-2/UPSTREAM_BUILD_LOG.md`, `docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md`, `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/phase-2/PHASE_2_REPORT.md`, and `docs/decisions/ADR-0003-engine-selection.md` (Proposed/Provisional).
- Populated `docs/phase-2/ENGINE_POC_MATRIX.md`, `docs/phase-2/PHASE_2_ACCEPTANCE.md`, `UPSTREAMS.md`, and `DEVELOPMENT_STATUS.md` with exact audited commit SHAs, Sunshine `Virtual HID Broker` vs. EOL `ViGEmBus` source findings, SDL3 `SDL_xinputjoystick.c` vs. HIDAPI findings, and honest `BLOCKED` / `NOT RUN` build/hardware gates.

### Added — 2026-11-28 (Phase 2 starter kit)
- Added Phase 2 start guide, Antigravity execution task, engine POC matrix, controller/haptics test plan, upstream build log template, Phase 2 acceptance checklist, and non-invasive Windows preflight script (`scripts/phase2_preflight.ps1`).
- Updated `.gitignore` to exclude `.phase2-work/` and generated `artifacts/phase-2/` outputs.

### Added — 2026-11-28 (Phase 1)
- Initial seven-phase roadmap and project scaffold.
- Hybrid desktop/gaming architecture baseline.
- Initial upstream repository and license inventory.
- Automatic device detection and mode-precedence specification.
- Controller discovery, Xbox/XInput compatibility, mapping, dead-zone, and haptics specification.
- Phase 1 plan, acceptance checklist, Windows setup guide, Antigravity task prompt, and `docs/phase-1/PHASE_1_REPORT.md`.

### Changed — 2026-11-28
- Aligned `ADR-0001`, `FINAL_ARCHITECTURE.md`, `UPSTREAMS.md`, `engines/README.md`, `docs/phase-3/README.md`, and `docs/phase-6/README.md` on the Phase 2 RustDesk vs. `dollarkillerx/NexaDesk` desktop-engine evaluation.
- Verified upstream repository canonical URLs (including `SunshineStream/Sunshine`), commit SHAs, release tags, build requirements, and license/notice files in `docs/research/UPSTREAM_REPOSITORY_AUDIT.md` and `compliance/LICENSE_POLICY.md`.
- Updated `controllers/CONTROLLER_AND_HAPTICS_SPEC.md` with dead-zone/calibration rules, SDL3/Moonlight capability details, and verified Sunshine `Virtual HID Broker` vs. EOL `ViGEmBus` host driver findings.
- Updated `DEVELOPMENT_STATUS.md`, `README.md`, `docs/phase-1/PHASE_1_EXECUTION_PLAN.md`, and `docs/phase-1/PHASE_1_ACCEPTANCE.md` with Phase 1 audit results and exact GitHub CLI publication status.

### Pending
- GitHub CLI installation/authentication and remote repository creation/push (`nexadesk-personal-control`).
- Phase 2 upstream build and integration proof-of-concepts.
