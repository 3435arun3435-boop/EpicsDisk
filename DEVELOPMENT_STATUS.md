# Development Status

**Project:** NexaDesk (working title; active GitHub development remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`; planned public product slug: `nexadesk-personal-control`)  
**Current phase:** Phase 7 Gaming Baseline Investigation, Client Control Plane Integration & Release Readiness (`phase-7/gaming-baseline-and-client-integration`, branched cleanly from `phase-6/telemetry-soak-hardening` @ `44a19e9ea`; `phase-6/secure-control-plane-mvp` @ `0d61ccd6`; `phase-4/software-implementation-slices` @ `78cd9564`; `phase-4/audit-and-continuation` @ `df4c0128`; `phase-4/ci-gradle-and-g1-validation` @ `c5ab094`; Phase 3 preserved on `phase-3/native-host-manager` @ `949de0ed`; Phase 2 frozen at `phase-2-frozen-2026-11-29` @ `10bcb2c`; Phase 1 closed on `main`)  
**Status:** Completed initial pre-fix gaming baseline & root-cause investigation ([GAMING_BASELINE_REPORT.md](docs/GAMING_BASELINE_REPORT.md), [GAMING_ISSUE_ANALYSIS.md](docs/GAMING_ISSUE_ANALYSIS.md), [GAMING_RECOMMENDATIONS.md](docs/GAMING_RECOMMENDATIONS.md) — `1,034` samples / `17.2m` captured before unplanned OS restart `Event 1074`); fixed software defects `SW-BUG-01..03` (ADB `rndis0` auto-discovery, dual `0.0.0.0/0` route warning, live transport subnet resolution, Sunshine `Ping Timeout` diagnostics in PowerShell + `nexadesk-host-manager`, 60s soak checkpoints); integrated real certificate-pinned TLS Control Plane API clients into both **Desktop (`apps/desktop`)** and **Android (`apps/android`)** with live TLS server E2E tests; and published [LAN_AND_WAN_READINESS.md](docs/LAN_AND_WAN_READINESS.md) and [PHYSICAL_HARDWARE_ACCEPTANCE.md](docs/PHYSICAL_HARDWARE_ACCEPTANCE.md). Phase 2 formally **FROZEN** (`phase-2-frozen-2026-11-29`, [PHASE_2_FINAL_FREEZE.md](docs/releases/PHASE_2_FINAL_FREEZE.md)). Latest local software checks pass (`61/61` Rust workspace tests + Clippy `-D warnings`, `23/23` Android JUnit4 + `assembleDebug`, `14/14` Desktop TS + build, `3/3` macOS TS + build, `20/20` Pester, `51/51` PowerShell launcher, `583`-component SBOM `--check`, `RELEASE_HYGIENE_PASS`). **Post-fix 60-min gameplay soak**, `G-1..G-4`, `D-1..D-3`, `N-1`, `V-1`, owner approvals for `PROP-01..05` / `-ApproveInstall`, and Apple hardware remain **`NOT YET EXECUTED` / `PENDING OWNER APPROVAL` / `BLOCKED`**. Project is **NOT `PRODUCTION READY`**.  
**Last updated:** 2026-12-05

## Completed in Phase 1

- [x] Confirmed Windows 11 and macOS host scope, plus Android and macOS client scope.
- [x] Confirmed open-source hybrid integration strategy with separated Desktop Mode and Gaming Mode engines.
- [x] Defined seven development phases and exit gates.
- [x] Created repository scaffold, PR/issue templates, and governance documentation.
- [x] Documented Desktop Mode (RustDesk vs. `dollarkillerx/NexaDesk` Phase 2 comparison) and Gaming Mode (Sunshine + Moonlight) separation across `README.md`, `FINAL_ARCHITECTURE.md`, `ADR-0001`, `UPSTREAMS.md`, and `engines/README.md`.
- [x] Documented automatic device/session detection precedence and manual override.
- [x] Added Xbox/XInput-compatible, PlayStation-compatible, and generic HID controller discovery, hot-plug, dead-zone, calibration, capability probing, and haptics separation requirements in `controllers/CONTROLLER_AND_HAPTICS_SPEC.md`.
- [x] Verified upstream repository canonical URLs, default branches, latest release tags, HEAD commit SHAs, build documentation links, and root license/notice files as of `2026-11-28` without copying or compiling upstream source.
- [x] Recorded Sunshine's canonical repository move (`LizardByte/Sunshine` -> `SunshineStream/Sunshine`) and its macOS/Windows `Virtual HID Broker` vs. EOL `ViGEmBus` host driver constraints.
- [x] Recorded the existing public `dollarkillerx/NexaDesk` name collision and `nexadesk-personal-control` slug decision.
- [x] Validated all internal Markdown links (0 broken links) and scanned tracked files for secrets/PII (0 findings).
- [x] Preserved original local Git history (`e5eb85f`, `fc0db78`, `190d029`) and recorded Phase 1 audit results in `docs/phase-1/PHASE_1_REPORT.md`.
- [x] Configured user-specified GitHub remote (`https://github.com/3435arun3435-boop/EpicsDisk.git`), merged initial remote commit (`7d074b0`) without rewriting history (`4067a7d`), and pushed `main` via Git Credential Manager.

## Pending / optional setup on the user's Windows machine

- [ ] Optional: install GitHub CLI (`winget install --id GitHub.cli -e --source winget`) and sign in (`gh auth login`) if `gh` automation is desired.
- [ ] Phase 2 toolchain installation (only install required SDKs/compilers for builds you choose to run locally): Rust/Cargo, MSVC C++ Build Tools, CMake, Ninja, .NET SDK, Android Studio + SDK + NDK, Qt 6.11+, and physical Xbox/HID controllers.

## Not implemented (historical Phase 1 baseline — reconciled `2026-11-30`)

> **[2026-11-30 Reconciliation]:** The checklist below was originally written during Phase 1 (`main` @ `6af6d4e`) and is preserved verbatim for historical accuracy. Subsequent phases implemented:
> - **Phase 2 (`phase-2-frozen-2026-11-29` @ `10bcb2c`):** Engine POCs verified and frozen.
> - **Phase 3 (`phase-3/native-host-manager` @ `949de0ed`):** Native Windows Host Manager, Tauri desktop tray UI, telemetry, and soak tools (9 physical gates still `PENDING`).
> - **Phase 4 & 5 (`phase-4/*`, `phase-5/controller-gaming`):** Shared `crates/client-core/`, `crates/controller-core/`, native Kotlin/Compose Android app (`apps/android/`), and cross-platform macOS client shell (`apps/macos/` + `platform/macos/NexaDeskMacBridge.swift`) are now implemented and verified in CI/unit tests (`PHYSICAL VALIDATION PENDING`; Apple hardware `BLOCKED`).
> - **Unimplemented / Still Deferred:** Public internet relay/control-plane deployment (Phase 6), live non-conditional Desktop Mode stream release, and verified Apple hardware execution.

- [x] *(Reconciled in Phase 2)* RustDesk / `dollarkillerx/NexaDesk` / Sunshine / Moonlight build and integration proof-of-concepts.
- [ ] *(Partial / Conditional — Desktop live launch gated)* Windows or macOS screen capture, audio capture, or live video streaming (`Sunshine` gaming streaming works in Phase 2 POC; Desktop browser viewer HDR/audio/touch and `macOS` remain gated/blocked).
- [x] *(Reconciled in Phase 4 Milestone 1 & 2)* Android client (`apps/android/`) and macOS client shell (`apps/macos/`) implemented (`Moto G34 5G` physical tests `PENDING`; Apple hardware build/run `BLOCKED`).
- [x] *(Software Foundation Reconciled in Phase 5.1; Hardware Pending)* Pure-Rust normalized gamepad model & Android `InputManager` bridge (`crates/controller-core/`, `AndroidControllerBridge.kt`) implemented (`PAD-02` verified via `ViGEmBus` test driver; Bluetooth/HID/PlayStation & `VIIPER` `V-1` production driver still `PENDING`).
- [ ] Internet relay or control-plane deployment (deferred to Phase 6).

## Phase 2 progress & blockers (`2026-11-28`)

- [x] Integrated Phase 2 starter kit (`docs/phase-2/*`, `scripts/phase2_preflight.ps1`, `artifacts/phase-2/.gitkeep`).
- [x] Ran `scripts/phase2_preflight.ps1` on Windows 11 Pro (`i7-4790S`, `GTX 1650`, `15.8 GB` RAM) without modifying system settings.
- [x] Cloned all 7 upstream repositories unmodified into `.phase2-work/upstream/` (gitignored) and recorded tested SHAs in `UPSTREAMS.md`.
- [x] Completed source-level compatibility, controller/haptics, and third-party license/manifest SBOM audits (`docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `CONTROLLER_HAPTICS_TEST_RESULTS.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/upstream-manifests-inventory.json`).
- [x] Created provisional `ENGINE_SELECTION_DECISION.md` and `docs/decisions/ADR-0003-engine-selection.md` (not finalized pending real builds/tests).
- [x] Unmodified Stage A/B upstream builds executed (`SDL3` `568/568` targets + Joystick `3/3` passed / `ctest` `23/25`; `rustdesk-server` `hbbr.exe`/`hbbs.exe`/`rustdesk-utils.exe` MSVC Release `PASS`; `dollarkillerx/NexaDesk` `clippy` + Release + NativeAOT `NexaDesk.exe` + `cargo test --lib` `544/544` `PASS` while `dotnet test` hit `374` pass / `1` fail / hang abort; `moonlight-android` `app-nonRoot-debug.apk` `17.7 MB` `PASS`).
- [ ] Deferred-SDK upstream builds (`BLOCKED` for `rustdesk` (`vcpkg`, `Flutter 3.24.5`, `LLVM`), `Sunshine` source (`MSYS2 UCRT64`), and `Moonlight Qt` (`Qt 6.11+`) intentionally deferred).
- [x] Stage A & Stage B Windows 11 toolchains installed & verified (`VC 14.44.35207` w/ C smoke test, `rustc`/`cargo` `1.100.1`, `cmake 4.4.4`, `ninja 1.13.2`, `.NET 10.0.404`, `Temurin JDK 17.0.21.1`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` `platforms/android-37.0`, `ndk/29.0.14206865`, `adb 37.0.3`).
- [x] Prebuilt `Sunshine v2026.914.233613` Windows AMD64 Lite (`Private` + `LocalSubnet` firewall, `origin_web_ui_allowed = pc`, zero services) + `app-nonRoot-debug.apk` on `moto g34 5G` (Android `15`) live LAN Gaming stream verified (`1920x1080` `hevc_nvenc` + HDR->SDR tone-map -> `hevcDLowLat` `57-71 fps`, `VB-CABLE` `virtual_sink` Opus 48 kHz + Audio FX A/B diagnostic (`290` drops OFF vs `57` drops ON @ `10 Mbps`) + 3 reconnects OK, and USB OTG XInput gamepad `PASS` via `ViGEmBus v1.22.0` + `SDL3` `XInput#0` + gameplay `"working perfect"`). **20-min sustained audio listen stays `PARTIAL` pending user confirmation.**
- [x] Security cleanup & hotspot hardening (`PASS`): backed up Windows Firewall (`firewall-backup-2026-11-29.wfw`), removed the 2 `Public` `Sunshine` Query User rules (`RemoteAddress: Any`), retained `Private` + `LocalSubnet` rules for `sunshine.exe` and `nexa-agent.exe`, and verified **WPA2-Personal (`CCMP`)** on `Jio fiber 5G`.
- [x] Live `dollarkillerx/NexaDesk` (`nexa-agent.exe`) LAN Desktop POC executed (`PARTIAL`): verified TLS (`10.227.248.12:19443`, SHA-256) and Chrome WebRTC SDR (`2.2-194.6 Mbps @ ~58 fps`); exposed Windows HDR black screen (`gpu.rs` `B8G8R8A8_UNORM` vs `R16G16B16A16_FLOAT` -> `76 Kbps`), missing browser audio (`<video muted>`), and hard mobile touch-mouse control (`DESK-05..06` `NOT RUN`).
- [x] Windows 11 SDL3 USB `Xbox 360 Controller` (`0x045e:0x028e`) probe (`scripts/phase2_sdl3_probe.c` -> `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false`) + Desktop Mode `127.0.0.1` loopback host/server smokes (`hbbs`/`hbbr`, `nexa-agent` `GPU H.264 4K120`) verified `PASS`.
- [x] Virtual gamepad driver decision & Phase 2 install recorded: user-approved EOL `ViGEmBus v1.22.0` installed (`2026-11-28`) solely for Phase 2 testing (`PAD-02` verified); `Alia5/VIIPER` (`v0.9.0`, `GPL-3.0`/`MIT`, `127.0.0.1`) retained as Phase 3/5 open-source production target (`libvirtualhid` and `HIDMaestro` research-only).
- [x] **One-Click Windows Gaming Host & LAN Usability (`2026-11-29`):** Added `scripts/windows/` (`NexaDesk-Gaming-Common.ps1`, `Start-NexaDesk-Gaming.ps1`, `Stop-NexaDesk-Gaming.ps1`, `Check-NexaDesk-Gaming.ps1`, `Install-NexaDesk-Shortcuts.ps1`) and [ONE_CLICK_GAMING_GUIDE.md](docs/user-guides/ONE_CLICK_GAMING_GUIDE.md); verified Desktop shortcuts (`START NEXADESK GAMING` / `STOP NEXADESK GAMING`), dynamic Sunshine/LAN IP detection, duplicate-instance reuse, ownership-checked stop safety, and live `moto g34 5G` Moonlight NSD + `1080p` stream + reconnect over `10.227.248.12`. See also [LAN_DIRECT_STREAMING_REPORT.md](docs/diagnostics/LAN_DIRECT_STREAMING_REPORT.md).
- [ ] Remaining Phase 2 carry-overs: 20-minute sustained audible confirmation (`AUDIO_STABILITY_REPORT.md`), Desktop HDR/audio/UX fixes (or `RustDesk` comparison in Phase 3), remaining controller cases (`PAD-01` BT, `PAD-03`/`PAD-09` HID, `PAD-04` PS, `PAD-08` Win BT, `PAD-10` hot-unplug cleanup, separate phone-fallback rumble logging), and `ADR-0003` final unconditioned sign-off (currently `Conditional`).
- [ ] macOS host/client POCs (`NOT RUN — environment unavailable`: formally **DEFERRED** due to unavailable Mac hardware).

## Environment limitations

Windows 11 Pro (`Build 22621`, `git version 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, Oracle `Java 1.8.0_251` fallback) now has Stage A (`rustc 1.100.1`, `cargo 1.100.1`, VS 2022 `17.14.45` / `MSVC 14.44.35207`, `cmake 4.4.4`, `ninja 1.13.2`, `.NET 10.0.404`) and Stage B (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` `platforms/android-37.0` + `ndk/29.0.14206865` + `adb 37.0.3`) installed, with `VB-CABLE` (`CABLE Input`), user-approved EOL `ViGEmBus v1.22.0` (`Nefarius Virtual Gamepad Emulation Bus` `Status: OK`), paired `moto g34 5G` (Android `15`), `PAD-07` Windows USB Xbox 360 probe, and `PAD-02` Android USB OTG Xbox 360 gameplay verified (`C:` `15.22 GB` / `D:` `12.49 GB` free). GitHub CLI (`gh`), deferred SDKs (`vcpkg`, `flutter`, `LLVM`, `MSYS2`, `qmake`), Bluetooth/PlayStation/Generic HID hardware tests, live Desktop viewer LAN stream, and macOS/Xcode remain open. See [PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md](docs/PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md) for the full Phases 1–7 remaining work plan and error/fix playbook.

## Phase 2 closeout gate

Phase 2 closeout on `phase-2/final-poc-closeout` records `Security Hardening` (`PASS`), `Gaming Video/PAD-02/PAD-07` (`PASS`), `Audio Stability` (`PARTIAL` — root cause + A/B `290 -> 57` drops verified, 20-min human listen pending), `Desktop Browser Viewer` (`PARTIAL` — SDR live, HDR/audio/mobile-mouse gaps documented), `PAD-01/03/04/08..10` (`BLOCKED`/`NOT RUN`), and `macOS` (**Formally Deferred**). **`ADR-0003` is `Conditional`, and Phase 3 code implementation must not start until review/merge approval.**
