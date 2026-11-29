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

Per Phase 2 runbook policy, Stage A/B toolchains, a standalone local-only Sunshine Lite prebuilt binary, and the 4 clean unmodified upstream builds whose toolchains are present (`SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk`, `moonlight-android`) were executed without modifying upstream source, installing Windows services, adding virtual HID drivers, or adding scripted firewall rules. Note that interactive Windows Security Alert prompts during `sunshine.exe` startup created two `Query User` `Allow` firewall rules (`Profile: Public`); `sunshine.exe` was stopped cleanly after verification until firewall rules are restricted to `Private`. Runtime LAN/hardware POCs and deferred-SDK builds (`rustdesk`, `Sunshine` source, `Moonlight Qt`) remain `BLOCKED` or `NOT RUN`.

---

## 1. Existing NexaDesk Upstream (`dollarkillerx/NexaDesk`)
- **URL:** `https://github.com/dollarkillerx/NexaDesk.git`
- **License files:** `LICENSE` (`AGPL-3.0-or-later`), `third_party/dimpl/LICENSE-MIT.txt`, `third_party/dimpl/LICENSE-APACHE.txt`
- **Tested branch / release / commit SHA:** `main` / `v0.1.48` / `1aec0cbb244bdfe7c84bae6a32bf17a304156327`
- **Clone command:** `git clone --depth 1 https://github.com/dollarkillerx/NexaDesk.git .phase2-work/upstream/nexadesk-upstream`
- **Build prerequisites (from `Cargo.toml`, `docs/WINDOWS.md`, `ui/NexaDesk.App/NexaDesk.App.csproj`):** Rust toolchain (Edition 2024), MSVC VS Build Tools + CMake (for `audiopus_sys` / `libopus 1.3.1`), `.NET 10.0 SDK` (for Avalonia `12.1.6` UI + `PublishAot`).
- **Outcome:**
  - Clean clone & Stage A toolchains: **PASS**
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`exit=0`)
  - Release binaries (`cargo build --release -p nexa-client -p nexa-agent -p nexa-term-host` + `dotnet publish ui/NexaDesk.App -c Release -r win-x64` NativeAOT): **PASS** (`nexa_client.dll` `9,902,080` bytes, `nexa-agent.exe` `16,780,800` bytes, `nexa-term-host.exe` `8,707,072` bytes, `NexaDesk.exe` `30,299,648` bytes; copied into `.phase2-work/builds/bin/nexadesk-dist/`)
  - `cargo test --workspace --lib --no-fail-fast` (`CARGO_PROFILE_TEST_DEBUG=0` for `D:` volume budget): **PASS** (`544` passed, `0` failed, `3` ignored across 17 library targets). Full default-debug integration test build exceeded the `D:` `13.1 GB` volume limit (`LNK1140` / `LNK1318`).
  - `dotnet test ui/NexaDesk.Tests --blame-hang-timeout 10s`: **FAIL / ABORTED** (`374` passed, `1` failed `HeadlessUiTests.The_folded_banner_can_be_hidden_until_someone_new_connects` at `RenderTestsShim.Save`, `2` skipped `CrossLanguageTests`, aborted on 10s hang in `AgentLinkTests.Says_hello_first_and_attaches_on_status` / `SignalSecretTests.Hosting_waits_for_the_key_to_come_out_of_the_Keychain`)
  - Local loopback host agent smoke (`nexa-agent.exe --listen 127.0.0.1:19400 --web 127.0.0.1:19443 --no-lan-discovery`): **PASS** (bound TCP `127.0.0.1` + UDP QUIC `127.0.0.1`, generated `device-key` + `web-selfsigned-cert.pem`, probed Media Foundation encoder: `video encoder: GPU H.264, up to 4096x2304 at 120 fps`, and `https://127.0.0.1:19443/` returned `HTTP 200 OK` `9,402` bytes HTML `<title>NexaDesk</title>`)
  - Full client-to-host LAN stream / Input / Audio: **NOT RUN** (client stream session pending)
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
  - Clean clone & submodule init (`libs/hbb_common` @ `69cea8dafee147848ae88702029f4bf7df7224c3`): **PASS**
  - Clean Release build (`cargo build --release --all-features --target=x86_64-pc-windows-msvc`): **PASS** (`5m 24s`, `libsodium-sys` compiled & linked with MSVC; produced `hbbr.exe` `2,800,640` bytes, `hbbs.exe` `6,670,336` bytes, `rustdesk-utils.exe` `401,920` bytes; archived under `.phase2-work/builds/bin/rustdesk-server/`)
  - Local loopback server smoke (`hbbs.exe` + `hbbr.exe` on `127.0.0.1`): **PASS** (bound `127.0.0.1` TCP `21115`–`21119` & UDP `21116`, generated Ed25519 keys `id_ed25519`/`id_ed25519.pub`)
  - Client-to-server relay stream POC: **NOT RUN** (deferred `RustDesk` client build)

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
  - Prebuilt `v2026.914.233613` AMD64 Lite checksum & local process + Web UI smoke test: **PASS** (user session, `origin_web_ui_allowed = pc`, zero Windows services, zero virtual HID drivers; firewall rules hardened to `Private` + `LocalSubnet`; `https://localhost:47990` `HTTP 307`, `10.227.248.12:47990` `HTTP 403`)
  - Real Windows 11 -> Android LAN stream (Video, Audio & USB OTG Gamepad): **PASS (`2026-11-28`..`2026-11-29`)** — paired `moto g34 5G` (`Android 15`, `10.227.248.32`) over `Private` Wi-Fi (`10.227.248.12`, `Jio fiber 5G 182`); `Desktop` session streamed `1920x1080` via `hevc_nvenc` -> `hevcDLowLat` (`59.54 fps`), **Audio `PASS`** via `VB-CABLE` `virtual_sink = CABLE Input (VB-Audio Virtual Cable)` (`Opus 48 kHz, 2 ch, 96 kbps`), and **USB OTG XInput Gamepad `PASS`** via user-approved `ViGEmBus v1.22.0` (`Gamepad 0 will be Xbox 360 controller`, `USB\VID_045E&PID_028E\01` `Status: OK` under `ROOT\SYSTEM\0001`). *(Security note: cleanup pending for 2 Windows auto-created `Public` `Sunshine` firewall rules + WPA2 hotspot password.)*
  - Bluetooth / DualSense / Generic HID / `PAD-10`: **BLOCKED** (awaiting Bluetooth/PS/Generic HID hardware and explicit mid-session unplug test; `PAD-02` USB OTG Xbox 360 + `PAD-07` Windows USB Xbox 360 are `PASS`).

## 5. Moonlight Android (`moonlight-stream/moonlight-android`)
- **URL:** `https://github.com/moonlight-stream/moonlight-android.git`
- **License file:** `LICENSE.txt` (`GPL-3.0`)
- **Tested branch / release / commit SHA:** `master` / `v12.2` / `b48494cb96bff23d8886c4775cc4f39a1075495d`
- **Clone command:** `git clone --depth 1 https://github.com/moonlight-stream/moonlight-android.git .phase2-work/upstream/moonlight-android`
- **Build prerequisites (from `build.gradle`, `app/build.gradle`, `gradle-wrapper.properties`):** JDK `17`, Android Studio / Android SDK (`compileSdk 37`, `targetSdk 36`, `minSdk 21`), Android NDK `29.0.14206865`, Gradle `9.7.1` / AGP `9.4.0`, `git submodule update --init --recursive` (`moonlight-common-c`), `local.properties`.
- **Outcome:**
  - Clean clone & submodule init (`moonlight-common-c` `874ac954`, `enet` `aca87840`, `nanors` `b1e3c22c`) + Stage B SDKs: **PASS**
  - Configure / Build / APK (`./gradlew.bat assembleNonRootDebug --no-daemon`, gitignored `local.properties` pointing to `D:\Android\Sdk` + `ndk\29.0.14206865`): **PASS** (`BUILD SUCCESSFUL in 2m 6s`, `48` tasks executed; AGP `9.4.0` + Gradle `9.7.1` resolved `platforms/android-37.0` and NDK `29.0.14206865`; produced `app/build/outputs/apk/nonRoot/debug/app-nonRoot-debug.apk` `17,710,517` bytes)
  - Device install & Live LAN stream (`moto g34 5G`, Android `15`, SDK `35`, Wi-Fi `10.227.248.32`): **PASS** (`adb install -r app-nonRoot-debug.apk` `Success`; mDNS discovered `DESKTOP-IRV97TL`, paired cleanly via PIN, streamed `Desktop` `hevc_nvenc` `1920x1080` via Qualcomm `hevcDLowLat` up to `59.54 fps`, received `VB-CABLE` Opus 48 kHz audio, and passed USB OTG XInput gamepad input to host `ViGEmBus` -> `SDL3` `XInput#0` + gameplay `"working perfect"`)
  - Remaining controller cases on phone: **`PAD-02` (USB OTG Xbox 360) `PASS`**; Bluetooth (`PAD-01`), Generic HID (`PAD-03`), PlayStation (`PAD-04`), and mid-session unplug (`PAD-10`) remain `BLOCKED` pending additional hardware tests.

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
  - Clean clone & Stage A toolchains: **PASS**
  - Out-of-tree CMake/Ninja/MSVC Release build (`-DSDL_TESTS=ON`): **PASS** (`568/568` targets compiled; produced `.phase2-work/builds/sdl/SDL3.dll` `2,822,656` bytes and `test/testcontroller.exe` `162,816` bytes; CRLF-regenerated `test/*.h` restored via `git restore .`)
  - Non-interactive CTest (`ctest -E 'interactive|dialog'`): **PARTIAL** (`23/25` passed, `92%`; `#2 testautomation` and `#24 testautomation-no-simd` failed only on `time_dateTimeConversion`)
  - Virtual Joystick automation (`testautomation.exe --filter joystick` with `SDL_AUDIO_DRIVER=dummy`): **PASS** (`3/3` suites passed: `joystick_testVirtual`, `joystick_testMappings`, `joystick_testMissingAxes`, `exit=0`)
  - Physical gamepad probe test (`scripts/phase2_sdl3_probe.c` vs. USB `Xbox 360 Controller`, `0x045e:0x028e`): **PASS** (`type=xbox360`, resting axes `0`, `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`; `CAP_TRIGGER_RUMBLE=false` / `SDL_RumbleGamepadTriggers=false` unsupported as expected; Bluetooth & HID controllers `BLOCKED` pending attachment)
