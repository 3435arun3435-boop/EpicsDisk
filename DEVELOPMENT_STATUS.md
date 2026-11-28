# Development Status

**Project:** NexaDesk (working title; active GitHub development remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`; planned public product slug: `nexadesk-personal-control`)  
**Current phase:** Phase 2 — Open-Source Engine Audit & Proof of Concept (`phase-2/engine-poc` branch; Phase 1 closed on `main`)  
**Status:** Stage A/B toolchains, Sunshine `v2026.914.233613` Lite local smoke, clean unmodified Release builds (`SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk` Rust + NativeAOT, `moonlight-android` APK), driver/service audit, and gamepad driver research complete; real LAN streaming POCs, physical controller tests, and deferred-SDK builds remain `BLOCKED` / `NOT RUN`  
**Last updated:** 2026-11-28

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

## Not implemented (intentionally deferred to Phases 2–7)

- [ ] RustDesk / `dollarkillerx/NexaDesk` / Sunshine / Moonlight build and integration proof-of-concepts.
- [ ] Windows or macOS screen capture, audio capture, or live video streaming.
- [ ] Android or macOS client applications.
- [ ] Gamepad enumeration, input injection, dead-zone processing, and physical controller rumble tests.
- [ ] Internet relay or control-plane deployment.

## Phase 2 progress & blockers (`2026-11-28`)

- [x] Integrated Phase 2 starter kit (`docs/phase-2/*`, `scripts/phase2_preflight.ps1`, `artifacts/phase-2/.gitkeep`).
- [x] Ran `scripts/phase2_preflight.ps1` on Windows 11 Pro (`i7-4790S`, `GTX 1650`, `15.8 GB` RAM) without modifying system settings.
- [x] Cloned all 7 upstream repositories unmodified into `.phase2-work/upstream/` (gitignored) and recorded tested SHAs in `UPSTREAMS.md`.
- [x] Completed source-level compatibility, controller/haptics, and third-party license/manifest SBOM audits (`docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `CONTROLLER_HAPTICS_TEST_RESULTS.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/upstream-manifests-inventory.json`).
- [x] Created provisional `ENGINE_SELECTION_DECISION.md` and `docs/decisions/ADR-0003-engine-selection.md` (not finalized pending real builds/tests).
- [x] Unmodified Stage A/B upstream builds executed (`SDL3` `568/568` targets + Joystick `3/3` passed / `ctest` `23/25`; `rustdesk-server` `hbbr.exe`/`hbbs.exe`/`rustdesk-utils.exe` MSVC Release `PASS`; `dollarkillerx/NexaDesk` `clippy` + Release + NativeAOT `NexaDesk.exe` + `cargo test --lib` `544/544` `PASS` while `dotnet test` hit `374` pass / `1` fail / hang abort; `moonlight-android` `app-nonRoot-debug.apk` `17.7 MB` `PASS`).
- [ ] Deferred-SDK upstream builds (`BLOCKED` for `rustdesk` (`vcpkg`, `Flutter 3.24.5`, `LLVM`), `Sunshine` source (`MSYS2 UCRT64`), and `Moonlight Qt` (`Qt 6.11+`) intentionally deferred).
- [x] Stage A & Stage B Windows 11 toolchains installed & verified (`VC 14.44.35207` w/ C smoke test, `rustc`/`cargo` `1.100.1`, `cmake 4.4.4`, `ninja 1.13.2`, `.NET 10.0.404`, `Temurin JDK 17.0.21.1`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` `platforms/android-37.0`, `ndk/29.0.14206865`, `adb 37.0.3`).
- [x] Prebuilt `Sunshine v2026.914.233613` Windows AMD64 Lite (`Private` + `LocalSubnet` firewall, `origin_web_ui_allowed = pc`, zero services/drivers) + `app-nonRoot-debug.apk` on `moto g34 5G` (Android `15`) live LAN video stream verified (`1920x1080` `hevc_nvenc` -> `hevcDLowLat` up to `59.54 fps`; audio `BLOCKED` on `0` PC output devices).
- [x] Windows 11 SDL3 USB `Xbox 360 Controller` (`0x045e:0x028e`) probe (`scripts/phase2_sdl3_probe.c` -> `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false`) + Desktop Mode `127.0.0.1` loopback host/server smokes (`hbbs`/`hbbr`, `nexa-agent` `GPU H.264 4K120`) verified `PASS`.
- [x] Zero-driver confirmation (`pnputil /enum-drivers`: `14` -> `14`) & gamepad driver research recorded (`ViGEmBus`, `libvirtualhid`, `VIIPER`, `HIDMaestro` — `RESEARCH ONLY — NOT INSTALLED`).
- [ ] Remaining controller/audio/desktop POCs (`audio` `0` PC endpoints; Bluetooth/Generic HID & Android OTG controller `PAD-01`..`PAD-04`, `PAD-08`..`PAD-10`; live Desktop viewer stream & Sunshine virtual driver policy).
- [ ] macOS host/client POCs (`NOT RUN — environment unavailable`: no Mac host available).

## Environment limitations

Windows 11 Pro (`Build 22621`, `git version 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, Oracle `Java 1.8.0_251` fallback) now has Stage A (`rustc 1.100.1`, `cargo 1.100.1`, VS 2022 `17.14.45` / `MSVC 14.44.35207`, `cmake 4.4.4`, `ninja 1.13.2`, `.NET 10.0.404`) and Stage B (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` `platforms/android-37.0` + `ndk/29.0.14206865` + `adb 37.0.3`) installed, with a paired `moto g34 5G` (Android `15`) phone and physical USB `Xbox 360 Controller` (`0x045e:0x028e`) verified. GitHub CLI (`gh`), deferred SDKs (`vcpkg`, `flutter`, `LLVM`, `MSYS2`, `qmake`), virtual HID drivers, active PC audio output/loopback devices (`0` endpoints), and macOS/Xcode remain absent. Full desktop viewer LAN stream, audio capture, Bluetooth/HID/Android controller passthrough, and macOS validation remain open. See [PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md](docs/PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md) for the full Phases 1–7 remaining work plan and error/fix playbook.

## Phase 2 completion gate

Phase 2 remains **IN PROGRESS / BLOCKED** until missing toolchains, user-approved host installers/driver policy, Android/controller hardware (and Mac access if targeted) are available to turn `BLOCKED` / `NOT RUN` rows in `docs/phase-2/ENGINE_POC_MATRIX.md` and `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md` into verified real-hardware evidence. **Phase 3 must not start automatically.**
