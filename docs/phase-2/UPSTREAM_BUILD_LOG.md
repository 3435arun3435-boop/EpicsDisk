# Phase 2 Upstream Build Log

**Date:** 2026-11-28  
**Host environment (from `artifacts/phase-2/phase2-preflight.txt`):**
- **OS:** Microsoft Windows 11 Pro (`10.0.22621`, Build `22621`, 64-bit)
- **CPU / RAM:** Intel(R) Core(TM) i7-4790S CPU @ 3.20GHz, 15.8 GB RAM
- **GPUs:** NVIDIA GeForce GTX 1650 (Driver `32.0.16.2140`), Intel(R) HD Graphics 4600 (Driver `20.19.15.4531`)
- **Installed tools:** `git 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, `npm 11.19.0`, `Java 1.8.0_251`
- **Missing tools / hardware:** `gh`, `rustc`, `cargo`, `cmake`, `ninja`, `dotnet`, `vswhere` (MSVC Build Tools), `vcpkg`, `flutter`, `qmake` (Qt), `adb` / Android SDK / NDK, Mac/Xcode, and physical game controllers.

Per Phase 2 policy, no missing SDKs, compilers, drivers, services, or firewall rules were installed automatically. Source builds are recorded as `BLOCKED` or `NOT RUN` with exact missing prerequisites.

---

## 1. Existing NexaDesk Upstream (`dollarkillerx/NexaDesk`)
- **URL:** `https://github.com/dollarkillerx/NexaDesk.git`
- **License files:** `LICENSE` (`AGPL-3.0-or-later`), `third_party/dimpl/LICENSE-MIT.txt`, `third_party/dimpl/LICENSE-APACHE.txt`
- **Tested branch / release / commit SHA:** `main` / `v0.1.48` / `1aec0cbb244bdfe7c84bae6a32bf17a304156327`
- **Clone command:** `git clone --depth 1 https://github.com/dollarkillerx/NexaDesk.git .phase2-work/upstream/nexadesk-upstream`
- **Build prerequisites (from `Cargo.toml`, `docs/WINDOWS.md`, `ui/NexaDesk.App/NexaDesk.App.csproj`):** Rust toolchain (Edition 2024), MSVC VS Build Tools + CMake (for `audiopus_sys` / `libopus 1.3.1`), `.NET 10.0 SDK` (for Avalonia `12.1.6` UI).
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / Launch / Real stream / Input / Audio: **BLOCKED** (`rustc`, `cargo`, `cmake`, `vswhere`, `dotnet` all `NOT FOUND`)
  - Controller / Rumble: **N/A (not implemented upstream)** — source scan confirmed zero gamepad/XInput/ViGEm/rumble code; `game mode` is mouse pointer lock (`Raw Input + ClipCursor`) + FEC.

## 2. RustDesk (`rustdesk/rustdesk`)
- **URL:** `https://github.com/rustdesk/rustdesk.git`
- **License files:** `LICENCE` (`AGPL-3.0`), `libs/enigo/LICENSE` (`MIT`)
- **Tested branch / release / commit SHA:** `master` / `1.5.3` / `1210eb292c7b91b2435b7f53b5e4ae57a3805cca`
- **Clone command:** `git clone --depth 1 https://github.com/rustdesk/rustdesk.git .phase2-work/upstream/rustdesk`
- **Build prerequisites (from `Cargo.toml`, `vcpkg.json`, `.github/workflows/flutter-build.yml`):** Rust `1.75+` (`1.81` macOS), MSVC VS 2022+, `vcpkg` (`9e593bb1`), LLVM `15.0.6`, CMake, Flutter `3.24.5` (`3.44.9` Win ARM64 / macOS ARM64), Android NDK `r28c` (for Android).
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / Launch / Real stream / Input / Audio: **BLOCKED** (`rustc`, `cargo`, `vcpkg`, `vswhere`, `cmake`, `flutter` all `NOT FOUND`)
  - Controller / Rumble: **N/A (not implemented upstream)** — source scan found zero gamepad/rumble code.

## 3. RustDesk Server OSS (`rustdesk/rustdesk-server`)
- **URL:** `https://github.com/rustdesk/rustdesk-server.git`
- **License file:** `LICENSE` (`AGPL-3.0`)
- **Tested branch / release / commit SHA:** `master` / `1.1.16` (`Cargo.toml` `1.1.17`) / `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`
- **Clone command:** `git clone --depth 1 https://github.com/rustdesk/rustdesk-server.git .phase2-work/upstream/rustdesk-server`
- **Build prerequisites:** Rust toolchain (`cargo`), C toolchain/OpenSSL for native-tls/reqwest if enabled.
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / Launch: **BLOCKED** (`rustc`, `cargo` `NOT FOUND`)

## 4. Sunshine (`SunshineStream/Sunshine`)
- **URL:** `https://github.com/LizardByte/Sunshine.git` (redirects to `https://github.com/SunshineStream/Sunshine.git`)
- **License files:** `LICENSE` (`GPL-3.0-only`), `NOTICE` (Valve/Steam trademarks), `package-lock.cmake` (`libvirtualhid` under LizardByte Source-Available License)
- **Tested branch / tag / commit SHA:** `master` / `v2026.914.233613` (`v2026.1128.53041` on HEAD) / `738edb646494753fed1a4e4155389ae8e6e11fba`
- **Clone command:** `git clone --depth 1 https://github.com/LizardByte/Sunshine.git .phase2-work/upstream/sunshine`
- **Build prerequisites (from `CMakeLists.txt` & `docs/building.md`):** CMake `> 3.25`, Ninja, MSYS2 `UCRT64` GCC/Clang (`MinHook`, `cppwinrt`, `qt6-static`, `openssl`, `opus`, `miniupnpc`, `onevpl`, `nsis`), Node.js (for Web UI), CUDA Toolkit (optional for NVFBC/direct NVENC), submodules + CPM (`package-lock.cmake`). Prebuilt Windows installer/zip requires user approval (installer modifies system services/drivers/firewall).
- **Outcome:**
  - Clean clone: **PASS**
  - Source build: **BLOCKED** (`cmake`, `ninja`, MSYS2 `UCRT64` toolchain `NOT FOUND`)
  - Official Windows build install/launch: **BLOCKED** (requires explicit user approval before installing services/firewall rules or virtual gamepad drivers)
  - Real stream / Input / Audio / Controller / Rumble: **NOT RUN** (pending approved Windows Sunshine install + Android Moonlight device)

## 5. Moonlight Android (`moonlight-stream/moonlight-android`)
- **URL:** `https://github.com/moonlight-stream/moonlight-android.git`
- **License file:** `LICENSE.txt` (`GPL-3.0`)
- **Tested branch / release / commit SHA:** `master` / `v12.2` / `b48494cb96bff23d8886c4775cc4f39a1075495d`
- **Clone command:** `git clone --depth 1 https://github.com/moonlight-stream/moonlight-android.git .phase2-work/upstream/moonlight-android`
- **Build prerequisites (from `build.gradle`, `app/build.gradle`, `gradle-wrapper.properties`):** JDK `17` (host has Java `1.8.0_251`), Android Studio / Android SDK (`compileSdk 37`, `targetSdk 36`, `minSdk 21`), Android NDK `29.0.14206865`, Gradle `9.7.1` / AGP `9.4.0`, `git submodule update --init --recursive` (`moonlight-common-c`), `local.properties` (`ndk.dir=...`).
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / APK: **BLOCKED** (`ANDROID_HOME`, `ANDROID_SDK_ROOT`, `ANDROID_NDK_HOME` unset; JDK `17` missing; `adb` `NOT FOUND`)
  - Device install / Stream / Controller / Rumble: **BLOCKED** (no ADB/Android phone connected)

## 6. Moonlight Qt (`moonlight-stream/moonlight-qt`)
- **URL:** `https://github.com/moonlight-stream/moonlight-qt.git`
- **License files:** `LICENSE` (`GPL-3.0`), `h264bitstream/LICENSE` (`LGPL-2.1`), `wix/MoonlightSetup/license.rtf`
- **Tested branch / release / commit SHA:** `master` / `v6.2.0` + master / `a85f933ed0bcdefd47e70719a3b8d2f98b840897`
- **Clone command:** `git clone --depth 1 https://github.com/moonlight-stream/moonlight-qt.git .phase2-work/upstream/moonlight-qt`
- **Build prerequisites (from `README.md`, `app/app.pro`, `setup-deps.ps1`):** Windows requires Qt `6.11+` MSVC + Visual Studio 2026 + `setup-deps.ps1` (`moonlight-qt-deps` `v22`) + submodules (`moonlight-common-c`, `qmdnsengine`, `SDL_GameControllerDB`); macOS requires Qt `6.11+` + Xcode `15+` + `setup-deps.py`.
- **Outcome:**
  - Clean clone: **PASS**
  - Windows configure / build: **BLOCKED** (`qmake` and `vswhere`/VS C++ tools `NOT FOUND`)
  - macOS configure / build / stream: **NOT RUN — environment unavailable** (no macOS/Xcode host)

## 7. SDL3 (`libsdl-org/SDL`)
- **URL:** `https://github.com/libsdl-org/SDL.git`
- **License files:** `LICENSE.txt` (`Zlib`), `src/hidapi/LICENSE.txt` (choice of GPL-3.0 / BSD / original HIDAPI)
- **Tested branch / release / commit SHA:** `main` / `CMakeLists.txt` `3.5.0` (latest tag `release-3.4.20`) / `b21ee37bbb6eeb37b76202403b7515e787d3a24a`
- **Clone command:** `git clone --depth 1 https://github.com/libsdl-org/SDL.git .phase2-work/upstream/sdl`
- **Build prerequisites (from `CMakeLists.txt`):** CMake `>= 3.16`, MSVC / Clang / MinGW C compiler.
- **Outcome:**
  - Clean clone: **PASS**
  - Configure / Build / Gamepad probe test: **BLOCKED** (`cmake`, `ninja`, `vswhere` `NOT FOUND`; no physical controller attached)
