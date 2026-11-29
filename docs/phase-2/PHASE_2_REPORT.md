# NexaDesk Phase 2 — Engine Audit & Proof-of-Concept Report

**Date:** 2026-11-29  
**Branch:** `phase-2/engine-poc` (branched from closed Phase 1 `main` @ `6af6d4e`)  
**Remote:** `https://github.com/3435arun3435-boop/EpicsDisk.git` (`origin`)  
**Phase 2 status:** **IN PROGRESS (~84%)** — Stage A (`MSVC 14.44.35207`, `rustc`/`cargo` `1.100.1`, `CMake 4.4.4`, `Ninja 1.13.2`, `.NET 10.0.404`), Stage B (`Temurin JDK 17.0.21.1`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` with `platforms/android-37.0` + `ndk/29.0.14206865` + `adb 37.0.3`), clean unmodified Release builds (`SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk` Rust + NativeAOT, `moonlight-android` APK), **live Windows 11 -> `moto g34 5G` (Android `15`) `1080p hevc_nvenc` video + `VB-CABLE` `virtual_sink` Opus audio + USB OTG XInput gamepad (`ViGEmBus v1.22.0` + `SDL3` + gameplay `PASS`)**, Windows USB Xbox 360 probe (`PAD-07`), and Desktop `nexa-agent` loopback smoke are **complete**. Live `dollarkillerx/NexaDesk` client-to-host desktop viewer session, remaining controller tests (`PAD-01`/`PAD-03`/`PAD-04`/`PAD-08`..`PAD-10`), `Public` firewall rule cleanup, `ADR-0003` finalization, macOS (`Hardware unavailable — Deferred`), and deferred-SDK builds remain open. **Phase 3 has not started.**

---

## 1. Phase 1 Gate & GitHub Remote Verification

- Verified `docs/phase-1/PHASE_1_REPORT.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md`, and `DEVELOPMENT_STATUS.md`.
- Configured `origin` to the user-designated GitHub repository `https://github.com/3435arun3435-boop/EpicsDisk.git`.
- Merged initial remote commit `7d074b0` (`# EpicsDisk`) cleanly (`4067a7d`, `--allow-unrelated-histories -s ours`) without force-pushing or rewriting history, recorded Phase 1 closeout (`6af6d4e`), and pushed `main` to `origin/main` via Windows Git Credential Manager. (`gh` CLI remains `NOT FOUND`.)
- Integrated `NexaDesk-Phase2-STARTER-KIT.zip` cleanly onto branch `phase-2/engine-poc` (`88bafbf`) while preserving all Phase 1 updates, recorded the Phase 2 source/license/SBOM/controller audit (`48f8bfd`), and pushed `phase-2/engine-poc` to `origin` (`https://github.com/3435arun3435-boop/EpicsDisk.git`).

---

## 2. Windows 11 Toolchain, Sunshine Lite Smoke & Environment Verification (`2026-11-28`)

Executed the staged Windows 11 installation & verification runbook cleanly (`C:` `17.01 GB` free, `D:` `13.28 GB` free after Stage B; transcripts retained in gitignored `.phase2-work/logs/`, latest preflight in `artifacts/phase-2/phase2-preflight.txt`):

| Item | Status | Observed Evidence |
|---|---|---|
| Stage A — VS/MSVC | `PASS` | Visual Studio 2022 Build Tools `17.14.45` (`VC\Tools\MSVC\14.44.35207`, Win11 SDK `10.0.26100`); MSVC `cl /nologo` compiled and ran `probe.c` -> `probe.exe` in VS 2022 Dev PowerShell |
| Stage A — Rust MSVC | `PASS` | `stable-x86_64-pc-windows-msvc`, `rustc 1.100.1 (2026-11-25)`, `cargo 1.100.1`, `rustfmt`, `clippy` |
| Stage A — CMake + Ninja | `PASS` | `cmake version 4.4.4`, `ninja 1.13.2` |
| Stage A — .NET 10 | `PASS` | `.NET SDK 10.0.404` |
| Stage B — JDK 17 | `PASS` | Eclipse Temurin `17.0.21.1+2` (`JAVA_HOME=C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot`); Oracle Java 8 preserved intact on fallback `PATH` |
| Stage B — Android API 37 + NDK | `PASS` | Android Studio `2026.2.2.10` + `D:\Android\Sdk` (`platforms/android-37.0` `ApiLevel=37.0` rev `2`, `ndk/29.0.14206865`, `build-tools/37.0.0`, `platform-tools 37.0.3` / `adb 1.0.41`, `cmdline-tools/latest 23.0.0`); User `ANDROID_HOME`, `ANDROID_SDK_ROOT`, `ANDROID_NDK_HOME`, `PATH` configured. Note: API 37 installs under `platforms/android-37.0` rather than `platforms/android-37`; Android Studio GUI first-run Gradle JDK setting has not been opened interactively yet. |
| Sunshine checksum | `PASS` | Official `v2026.914.233613` `Sunshine-Windows-AMD64-lite.zip` (`38,060,196` bytes) matched release SHA-256 `233008e46f4c0e501a586cbfd6c4fd4a4c0d414a0b5fc7f13c070eb92ec3824b` (`commit: 63d35f702ee9e362e43263742981836ec0710384`, distinct from `738edb64` pinned source checkout) |
| Sunshine local process + Web UI | `PASS` | Launched as current user (`D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\sunshine.exe`, `origin_web_ui_allowed = pc`), zero services installed; `dxgi-info` detected `NVIDIA GeForce GTX 1650`, `h264_nvenc` + `hevc_nvenc` probed OK, `https://127.0.0.1:47990/` returned `HTTP 307` and LAN IP `:47990` returned `HTTP 403`; user credentials created locally |
| Sunshine LAN stream | **`PASS`** (Video + Audio + USB OTG Gamepad) | Hardened firewall (`Private` `Jio fiber 5G 182`, `LocalSubnet` rules; note 2 auto `Public` `Sunshine` rules remain for cleanup), installed `VB-CABLE` (`virtual_sink = CABLE Input (VB-Audio Virtual Cable)`, Opus 48 kHz), installed user-approved EOL `ViGEmBus v1.22.0`, sideloaded `app-nonRoot-debug.apk` on `moto g34 5G` (`Android 15`), and verified `1920x1080` `hevc_nvenc` video + phone audio + USB OTG XInput gamepad (`Gamepad 0 will be Xbox 360 controller`, `USB\VID_045E&PID_028E\01` `Status: OK`, `SDL3` `XInput#0`, `Rumble Pulse: true`, user gameplay `"working perfect"`). |
| Gamepad driver | `ViGEmBus v1.22.0` **INSTALLED** (Phase 2 test-only; user-approved) | User-approved install of EOL `ViGEmBus v1.22.0` (`2026-11-28`, `ViGEmBus.sys` `249400` bytes, `Win32_SystemDriver` `Running`, `Nefarius Virtual Gamepad Emulation Bus` `Status: OK`; Sunshine startup logs zero ViGEmBus warnings). Researched `libvirtualhid` (paid), `Alia5/VIIPER` (`v0.9.0`, `GPL-3.0`/`MIT`, `usbip-win2`, localhost-only TCP — selected Phase 3/5 production target), and `hifihedgehog/HIDMaestro` (`v2.4.1`). |
| Physical controller / Android phone tests | `PARTIAL` (`PAD-02` & `PAD-07` `PASS` / Remaining `BLOCKED`) | `moto g34 5G` (`Android 15`) verified end-to-end USB OTG XInput gamepad (`PAD-02` PASS `2026-11-29` via `ViGEmBus` + `SDL3` `phase2_sdl3_probe.exe` & `testcontroller.exe` + real PC gameplay `"working perfect"`); Windows USB `Xbox 360 Controller` (`0x045e:0x028e`, `xusb22`) verified locally (`PAD-07` PASS). Remaining: Bluetooth (`PAD-01`, `PAD-08`), Generic HID (`PAD-03`, `PAD-09`), PlayStation (`PAD-04`), mid-session unplug (`PAD-10`). |

**Remaining deferred SDKs (per runbook scope):** `gh`, `vcpkg`, `Flutter 3.24.5`, `LLVM/libclang`, `MSYS2 UCRT64`, `Qt 6.11+` (`qmake`), CUDA, macOS/Xcode, and any virtual HID driver. Note: toolchain verification does **not** constitute Phase 2 completion; unmodified source builds and real LAN/controller hardware tests remain open.

---

## 3. Upstream Clones & Source/License Audit Summary

All 7 repositories were cloned unmodified (`--depth 1`) into gitignored `.phase2-work/upstream/`:

1. **`dollarkillerx/NexaDesk`** (`main` @ `1aec0cbb244bdfe7c84bae6a32bf17a304156327`, `v0.1.48`, `AGPL-3.0-or-later`, `372` `Cargo.lock` packages, `0` git forks) — Clean C ABI (`crates/nexa-client/src/abi.rs`), QUIC/FEC, named-pipe `nexa-agent`, Avalonia `.NET 10` UI; **no native Android app (browser WebRTC has no audio)**, **no Windows `SYSTEM` UAC service yet**, **no gamepad/rumble code**. Unmodified Release build **PASS** (`cargo clippy` `0` warnings; `nexa_client.dll` + `nexa-agent.exe` + `nexa-term-host.exe` + NativeAOT `NexaDesk.exe` `30.3 MB`; `cargo test --lib` `544/544` w/ `CARGO_PROFILE_TEST_DEBUG=0`; full debug integration tests hit `13.1 GB` `D:` limit; `dotnet test` `374` pass / `1` fail / hang abort); local `nexa-agent.exe` loopback smoke (`127.0.0.1`) **PASS** (`GPU H.264 up to 4096x2304 at 120 fps` encoder init).
2. **`rustdesk/rustdesk`** (`master` @ `1210eb292c7b91b2435b7f53b5e4ae57a3805cca`, `1.5.3`, `AGPL-3.0` `LICENCE`, `1,026` `Cargo.lock` packages including `61` git forks + `vcpkg`) — Mature Windows service/UAC + native Flutter Android/macOS clients; **no gamepad/rumble code**. Clean build `BLOCKED` (deferred `vcpkg`, `Flutter 3.24.5`, `LLVM`).
3. **`rustdesk/rustdesk-server`** (`master` @ `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`, `1.1.16` / `1.1.17`, `AGPL-3.0`, `574` `Cargo.lock` packages, submodule `libs/hbb_common` @ `69cea8da`) — Clean Release MSVC build & `127.0.0.1` loopback server startup (`hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe`, Ed25519 keygen) **PASS** (`5m 24s`); client relay stream `NOT RUN`.
4. **`SunshineStream/Sunshine`** (`master` @ `738edb646494753fed1a4e4155389ae8e6e11fba`, `v2026.914.233613` / HEAD tag `v2026.1128.53041`, `GPL-3.0-only` + `NOTICE`) — Source confirms `libvirtualhid` (`Virtual HID Broker`, LizardByte Source-Available License, paid machine license) is mandatory for macOS gamepads and primary on Windows, with Windows-only **EOL `ViGEmBus`** fallback (`x360` + `ds4` only, no trigger rumble). Source build `BLOCKED` (deferred `MSYS2 UCRT64`); prebuilt `v2026.914.233613` (`63d35f70`) Lite local smoke + Windows->Android `1080p` `hevc_nvenc` LAN video stream `PASS` (audio `BLOCKED`, gamepad `BLOCKED`).
5. **`moonlight-stream/moonlight-android`** (`master` @ `b48494cb96bff23d8886c4775cc4f39a1075495d`, `v12.2`, `GPL-3.0`, submodules `moonlight-common-c` `874ac954` / `enet` `aca87840` / `nanors` `b1e3c22c`) — `ControllerHandler.java` verified for hot-plug, Xbox One S BT fixes, API 31+ quad/dual `VibratorManager`, and separate `deviceVibrator` phone fallback. Clean Gradle/NDK build + `moto g34 5G` (Android `15`) sideload + live `hevcDLowLat` LAN stream **PASS** (`app-nonRoot-debug.apk` `17,710,517` bytes); physical controller tests `BLOCKED` (no controller connected).
6. **`moonlight-stream/moonlight-qt`** (`master` @ `a85f933ed0bcdefd47e70719a3b8d2f98b840897`, `v6.2.0`+, `GPL-3.0`, `h264bitstream` `LGPL-2.1`) — Currently links **SDL2** upstream (`app/app.pro`, `gamepad.cpp`) via `moonlight-qt-deps` `v22`. Windows build `BLOCKED` (deferred `Qt 6.11+`); macOS `NOT RUN — environment unavailable`.
7. **`libsdl-org/SDL`** (`main` @ `b21ee37bbb6eeb37b76202403b7515e787d3a24a`, `3.5.0` dev / tag `release-3.4.20`, `Zlib`) — Verified `SDL_xinputjoystick.c` sets `RumbleTriggers = NULL` and hardcodes `CAP_RUMBLE_BOOLEAN = true`, whereas `SDL_hidapi_xboxone.c`, `SDL_hidapi_ps5.c`, and `SDL_mfijoystick.m` (`GCController.haptics`) expose richer runtime rumble/trigger-rumble capabilities. Out-of-tree CMake/Ninja/MSVC build **PASS** (`568/568` targets, `SDL3.dll` + `testcontroller.exe`; `ctest` `23/25` non-interactive passed w/ `time_dateTimeConversion` failure; Joystick automation `3/3` passed w/ `SDL_AUDIO_DRIVER=dummy`); live `Xbox 360 Controller` (`0x045e:0x028e`) hardware probe **PASS** (`CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false` / unsupported, resting axes `0`).

---

## 4. Phase 2 Deliverables Created / Updated

- [ENGINE_COMPATIBILITY_REPORT.md](ENGINE_COMPATIBILITY_REPORT.md)
- [ENGINE_POC_MATRIX.md](ENGINE_POC_MATRIX.md)
- [UPSTREAM_BUILD_LOG.md](UPSTREAM_BUILD_LOG.md)
- [CONTROLLER_HAPTICS_TEST_RESULTS.md](CONTROLLER_HAPTICS_TEST_RESULTS.md)
- [ENGINE_SELECTION_DECISION.md](ENGINE_SELECTION_DECISION.md)
- [PHASE_2_ACCEPTANCE.md](PHASE_2_ACCEPTANCE.md)
- [ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md) (Proposed/Provisional)
- [PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md](../PROJECT_PROGRESS_AND_CONTINUATION_PLAN.md) (Phases 1–7 remaining plan, error/fix playbook, and next-session restart checklist)
- [THIRD_PARTY_LICENSE_AUDIT.md](../../compliance/THIRD_PARTY_LICENSE_AUDIT.md)
- [compliance/SBOM/README.md](../../compliance/SBOM/README.md), [generate_upstream_sbom.py](../../compliance/SBOM/generate_upstream_sbom.py), [upstream-manifests-inventory.json](../../compliance/SBOM/upstream-manifests-inventory.json)
- Updated [UPSTREAMS.md](../../UPSTREAMS.md), [DEVELOPMENT_STATUS.md](../../DEVELOPMENT_STATUS.md), [CHANGELOG.md](../../CHANGELOG.md)

---

## 5. Exact Remaining Blockers & Next Actions to Close Phase 2

1. **Run live `dollarkillerx/NexaDesk` desktop viewer LAN/HTTPS session** (`NexaDesk.exe` or `https://10.227.248.12:19443/` client-to-host) so Desktop Mode has real stream/input evidence alongside Gaming Mode (`deferred SDKs` `vcpkg`/`Flutter 3.24.5`/`LLVM`, `MSYS2 UCRT64`, `Qt 6.11+` remain optional unless chosen).
2. **Security cleanup & hotspot hardening:** Remove the two auto-created `Public` `Sunshine` (`RemoteAddress: Any`) firewall rules (retaining only `NexaDesk Phase2 Sunshine Private`), and enable WPA2 encryption on mobile hotspot (`Jio fiber 5G` currently `Open`).
3. **Complete remaining controller matrix items (`PAD-01`, `PAD-03`, `PAD-04`, `PAD-08`..`PAD-10`):** Test Bluetooth Xbox/Generic HID/DualSense and mid-session unplug cleanup + separate phone-vibration fallback logging (Note: `VB-CABLE` virtual audio + `PAD-02` USB OTG XInput gamepad + `PAD-07` Windows USB Xbox 360 are already `PASS`).
4. **Formalize macOS deferral:** Mark macOS (`macOS 15.0+` / `Xcode 15+`) formally as `Hardware unavailable — Deferred` in `ADR-0003`.
5. Finalize [ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md) (`Accepted`) and close [PHASE_2_ACCEPTANCE.md](PHASE_2_ACCEPTANCE.md) **before** merging `phase-2/engine-poc` -> `main` and starting Phase 3.
