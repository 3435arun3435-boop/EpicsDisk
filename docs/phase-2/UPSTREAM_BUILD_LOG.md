# Phase 2 Upstream Build Log

**Date:** 2026-11-28  
**Host environment (from `artifacts/phase-2/phase2-preflight.txt` & Stage A/B runbook verification):**
- **OS:** Microsoft Windows 11 Pro (`10.0.22621`, Build `22621`, 64-bit)
- **CPU / RAM:** Intel(R) Core(TM) i7-4790S CPU @ 3.20GHz, 15.8 GB RAM
- **GPUs:** NVIDIA GeForce GTX 1650 (Driver `32.0.16.2140`), Intel(R) HD Graphics 4600 (Driver `20.19.15.4531`)
- **Verified baseline tools:** `git 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, `npm 11.19.0`, Oracle `Java 1.8.0_251` (preserved)
- **Verified Stage A tools (`PASS`):** Visual Studio 2022 Build Tools `17.14.45` (`VC\Tools\MSVC\14.44.35207` + Win11 SDK `10.0.26100`; MSVC `cl /nologo` smoke test `probe.c` -> `probe.exe` `PASS`), `rustc 1.100.1` (`stable-x86_64-pc-windows-msvc`), `cargo 1.100.1` + `rustfmt`/`clippy`, `cmake 4.4.4`, `ninja 1.13.2`, `.NET SDK 10.0.404`
- **Verified Stage B tools (`PASS`):** Eclipse Temurin JDK `17.0.21.1+2` (`JAVA_HOME=C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot`), Android Studio `2026.2.2.10`, Android SDK at `D:\Android\Sdk` (`platforms/android-37.0` `ApiLevel=37.0` rev `2`, `ndk/29.0.14206865`, `build-tools/37.0.0`, `platform-tools 37.0.3` / `adb 1.0.41`, `cmdline-tools/latest 23.0.0`)
- **Deferred / missing tools & hardware:** `gh`, `vcpkg`, `flutter`, `MSYS2 UCRT64`, `LLVM/libclang`, `qmake` (`Qt 6.11+`), Mac/Xcode, Android test phone (`adb devices -l` empty), physical game controllers, and virtual HID drivers (`RESEARCH ONLY — NOT INSTALLED`).

Per Phase 2 runbook policy, Stage A/B toolchains and a standalone local-only Sunshine Lite prebuilt binary were verified without installing any Windows services, virtual HID drivers, or scripted firewall rules. Note that interactive Windows Security Alert prompts during `sunshine.exe` startup created two `Query User` `Allow` firewall rules (`Profile: Public`); `sunshine.exe` was stopped cleanly after verification until firewall rules are restricted to `Private`. Actual upstream source builds remain `NOT RUN` (toolchain cleared) or `BLOCKED` (deferred SDKs/hardware).

---

## 1. Existing NexaDesk Upstream (`dollarkillerx/NexaDesk`)
- **URL:** `https://github.com/dollarkillerx/NexaDesk.git`
- **License files:** `LICENSE` (`AGPL-3.0-or-later`), `third_party/dimpl/LICENSE-MIT.txt`, `third_party/dimpl/LICENSE-APACHE.txt`
- **Tested branch / release / commit SHA:** `main` / `v0.1.48` / `1aec0cbb244bdfe7c84bae6a32bf17a304156327`
- **Clone command:** `git clone --depth 1 https://github.com/dollarkillerx/NexaDesk.git .phase2-work/upstream/nexadesk-upstream`
- **Build prerequisites (from `Cargo.toml`, `docs/WINDOWS.md`, `ui/NexaDesk.App/NexaDesk.App.csproj`):** Rust toolchain (Edition 2024), MSVC VS Build Tools + CMake (for `audiopus_sys` / `libopus 1.3.1`), `.NET 10.0 SDK` (for Avalonia `12.1.6` UI).
- **Outcome:**
  - Clean clone: **PASS**
  - Toolchain prerequisites (`rustc` `1.100.1`, `cargo` `1.100.1`, MSVC `14.44.35207`, `cmake` `4.4.4`, `.NET 10.0.404`): **PASS**
  - Configure / Build / Launch / Real stream / Input / Audio: **NOT RUN** (Stage A toolchain gate cleared; source build execution and LAN testing pending)
  - Controller / Rumble: **N/A (not implemented upstream)** — source scan confirmed zero gamepad/XInput/ViGEm/rumble code; `game mode` is mouse pointer lock (`Raw Input + ClipCursor`) + FEC.

## 2. RustDesk (`rustdesk/rustdesk`)
- **URL:** `https://github.com/rustdesk/rustdesk.git`
- **License files:** `LICENCE` (`AGPL-3.0`), `libs/enigo/LICENSE` (`MIT`)
- **Tested branch / release / commit SHA:** `master` / `1.5.3` / `1210eb292c7b91b2435b7f53b5e4ae57a3805cca`
- **Clone command:** `git clone --depth 1 https://github.com/rustdesk/rustdesk.git .phase2-work/upstream/rustdesk`
- **Build prerequisites (from `Cargo.toml`, `vcpkg.json`, `.github/workflows/flutter-build.yml`):** Rust `1.75+` (`1.81` macOS), MSVC VS 2022+, `vcpkg` (`9e593bb1`), LLVM `15.0.6`, CMake, Flutter `3.24.5` (`3.44.9` Win ARM64 / macOS ARM64), Android NDK `r28c` (for Android).
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / Launch / Real stream / Input / Audio: **BLOCKED** (`rustc`/`MSVC`/`cmake` now installed, but `vcpkg`, `Flutter 3.24.5`, and `LLVM/libclang` are intentionally deferred in Stage A/B)
  - Controller / Rumble: **N/A (not implemented upstream)** — source scan found zero gamepad/rumble code.

## 3. RustDesk Server OSS (`rustdesk/rustdesk-server`)
- **URL:** `https://github.com/rustdesk/rustdesk-server.git`
- **License file:** `LICENSE` (`AGPL-3.0`)
- **Tested branch / release / commit SHA:** `master` / `1.1.16` (`Cargo.toml` `1.1.17`) / `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`
- **Clone command:** `git clone --depth 1 https://github.com/rustdesk/rustdesk-server.git .phase2-work/upstream/rustdesk-server`
- **Build prerequisites:** Rust toolchain (`cargo`), C toolchain/OpenSSL for native-tls/reqwest if enabled.
- **Outcome:**
  - Clean clone: **PASS**
  - Toolchain prerequisites (`rustc` `1.100.1`, `cargo` `1.100.1`, MSVC `14.44.35207`): **PASS**
  - Configure / Build / Launch: **NOT RUN** (Stage A Rust/MSVC gate cleared; build execution pending)

## 4. Sunshine (`SunshineStream/Sunshine`)
- **URL:** `https://github.com/LizardByte/Sunshine.git` (redirects to `https://github.com/SunshineStream/Sunshine.git`)
- **License files:** `LICENSE` (`GPL-3.0-only`), `NOTICE` (Valve/Steam trademarks), `package-lock.cmake` (`libvirtualhid` under LizardByte Source-Available License)
- **Tested source checkout:** `master` / `v2026.914.233613` (`v2026.1128.53041` prerelease HEAD) / `738edb646494753fed1a4e4155389ae8e6e11fba`
- **Tested prebuilt Lite binary (separate host smoke artifact):** `v2026.914.233613` (`commit: 63d35f702ee9e362e43263742981836ec0710384`) — `Sunshine-Windows-AMD64-lite.zip` (`38,060,196` bytes, SHA-256 `233008e46f4c0e501a586cbfd6c4fd4a4c0d414a0b5fc7f13c070eb92ec3824b` verified) extracted under `D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\` without installing any service or virtual HID driver. Note: this stable binary is distinct from the pinned `738edb64` prerelease source checkout and does not prove source compilation.
- **Clone command:** `git clone --depth 1 https://github.com/LizardByte/Sunshine.git .phase2-work/upstream/sunshine`
- **Build prerequisites (from `CMakeLists.txt` & `docs/building.md`):** CMake `> 3.25`, Ninja, MSYS2 `UCRT64` GCC/Clang (`MinHook`, `cppwinrt`, `qt6-static`, `openssl`, `opus`, `miniupnpc`, `onevpl`, `nsis`), Node.js (for Web UI), CUDA Toolkit (optional for NVFBC/direct NVENC), submodules + CPM (`package-lock.cmake`).
- **Outcome:**
  - Clean clone: **PASS**
  - Source build: **BLOCKED** (`cmake` `4.4.4` and `ninja` `1.13.2` installed, but `MSYS2 UCRT64` package set intentionally deferred)
  - Prebuilt `v2026.914.233613` AMD64 Lite checksum & local process + Web UI smoke test: **PASS** (launched in current user session, no service added; `dxgi-info` detected `NVIDIA GeForce GTX 1650`; `h264_nvenc` and `hevc_nvenc` probes succeeded; `https://localhost:47990` returned `HTTP 307`; `audio-info` reported `Found 0 audio devices`; `ViGEmBus` absent so gamepad input disabled; temporary process stopped cleanly after verification because unconfigured `0.0.0.0:47990` had `Public`-profile `Query User` Windows Firewall allow rules)
  - Real LAN stream / Input / Audio: **BLOCKED** (no Android client attached; `0` audio output/loopback devices detected; firewall rules must be scoped Private-only first)
  - Controller / Rumble: **BLOCKED / RESEARCH ONLY — NOT INSTALLED** (no virtual HID driver installed per policy)

## 5. Moonlight Android (`moonlight-stream/moonlight-android`)
- **URL:** `https://github.com/moonlight-stream/moonlight-android.git`
- **License file:** `LICENSE.txt` (`GPL-3.0`)
- **Tested branch / release / commit SHA:** `master` / `v12.2` / `b48494cb96bff23d8886c4775cc4f39a1075495d`
- **Clone command:** `git clone --depth 1 https://github.com/moonlight-stream/moonlight-android.git .phase2-work/upstream/moonlight-android`
- **Build prerequisites (from `build.gradle`, `app/build.gradle`, `gradle-wrapper.properties`):** JDK `17`, Android Studio / Android SDK (`compileSdk 37`, `targetSdk 36`, `minSdk 21`), Android NDK `29.0.14206865`, Gradle `9.7.1` / AGP `9.4.0`, `git submodule update --init --recursive` (`moonlight-common-c`), `local.properties`.
- **Outcome:**
  - Clean clone: **PASS**
  - Stage B toolchain & SDK prerequisites (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` with `platforms/android-37.0` `ApiLevel=37.0`, `ndk/29.0.14206865`, `build-tools/37.0.0`, `platform-tools 37.0.3`, `cmdline-tools/latest 23.0.0`, User env vars): **PASS** (note Google installs API 37 under `platforms/android-37.0` rather than `platforms/android-37`; Android Studio GUI Gradle JDK setting not yet opened interactively)
  - Configure / Build / APK: **NOT RUN** (Stage B toolchain gate cleared; `moonlight-common-c` submodule init & `./gradlew assembleNonRootDebug` execution pending)
  - Device install / Stream / Controller / Rumble: **BLOCKED** (`adb devices -l` is empty; no physical Android phone attached)

## 6. Moonlight Qt (`moonlight-stream/moonlight-qt`)
- **URL:** `https://github.com/moonlight-stream/moonlight-qt.git`
- **License files:** `LICENSE` (`GPL-3.0`), `h264bitstream/LICENSE` (`LGPL-2.1`), `wix/MoonlightSetup/license.rtf`
- **Tested branch / release / commit SHA:** `master` / `v6.2.0` + master / `a85f933ed0bcdefd47e70719a3b8d2f98b840897`
- **Clone command:** `git clone --depth 1 https://github.com/moonlight-stream/moonlight-qt.git .phase2-work/upstream/moonlight-qt`
- **Build prerequisites (from `README.md`, `app/app.pro`, `setup-deps.ps1`):** Windows requires Qt `6.11+` MSVC + Visual Studio 2026 + `setup-deps.ps1` (`moonlight-qt-deps` `v22`) + submodules (`moonlight-common-c`, `qmdnsengine`, `SDL_GameControllerDB`); macOS requires Qt `6.11+` + Xcode `15+` + `setup-deps.py`.
- **Outcome:**
  - Clean clone: **PASS**
  - Windows configure / build: **BLOCKED** (MSVC installed, `Qt 6.11+` / `qmake` intentionally deferred in Stage A)
  - macOS configure / build / stream: **NOT RUN — environment unavailable** (no macOS/Xcode host)

## 7. SDL3 (`libsdl-org/SDL`)
- **URL:** `https://github.com/libsdl-org/SDL.git`
- **License files:** `LICENSE.txt` (`Zlib`), `src/hidapi/LICENSE.txt` (choice of GPL-3.0 / BSD / original HIDAPI)
- **Tested branch / release / commit SHA:** `main` / `CMakeLists.txt` `3.5.0` (latest tag `release-3.4.20`) / `b21ee37bbb6eeb37b76202403b7515e787d3a24a`
- **Clone command:** `git clone --depth 1 https://github.com/libsdl-org/SDL.git .phase2-work/upstream/sdl`
- **Build prerequisites (from `CMakeLists.txt`):** CMake `>= 3.16`, MSVC / Clang / MinGW C compiler.
- **Outcome:**
  - Clean clone: **PASS**
  - Stage A toolchain prerequisites (`cmake 4.4.4`, `ninja 1.13.2`, MSVC `14.44.35207`): **PASS**
  - Configure / Build: **NOT RUN** (Stage A build gate cleared; SDL3 probe build pending)
  - Physical gamepad probe test: **BLOCKED** (no physical controller attached)
