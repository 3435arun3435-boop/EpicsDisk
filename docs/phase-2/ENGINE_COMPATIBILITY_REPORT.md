# Phase 2 Engine Compatibility Report

**Date:** 2026-11-28  
**Audit basis:** Unmodified shallow source clones in `.phase2-work/upstream/` plus Windows 11 Pro preflight (`artifacts/phase-2/phase2-preflight.txt`). No binaries were compiled or executed due to missing local build toolchains and absence of driver/installer approval.

---

## 1. Desktop Mode candidates: `dollarkillerx/NexaDesk` vs. `rustdesk/rustdesk`

### 1.1 Existing NexaDesk (`dollarkillerx/NexaDesk` @ `1aec0cbb244bdfe7c84bae6a32bf17a304156327`)
- **Architecture & integration boundary:** Clean 21-crate Rust workspace (`edition = "2024"`) paired with an Avalonia `.NET 10` (`PublishAot=true`) desktop UI. `crates/nexa-client/src/abi.rs` exposes a clean, panic-safe C ABI (`NexaClient` / `NexaSession` handles, protobuf events, native `HWND` / `NSView` / `CAMetalLayer` video view attachment). Host daemon `nexa-agent` communicates over user-scoped named pipes on Windows (`\\.\pipe\nexadesk-...`) and Unix sockets on macOS.
- **Media, input & networking:** QUIC datagrams with Reed-Solomon FEC (`nexa-net`), mDNS LAN discovery, Tailscale detection, optional `nexa-signal` server (signaling/STUN/relay), `nexa-web` host-served WebRTC browser viewer (`str0m`), `nexa-term` ConPTY/PTY shell, clipboard sync (text + PNG/WIC), file transfer, and MCP agent server (`nexa-mcp`).
- **Windows vs. macOS maturity (`docs/WINDOWS.md`):**
  - macOS is the primary mature target (`ScreenCaptureKit`, `VideoToolbox` H.264/HEVC with LTR, `Metal`, `AudioToolbox`).
  - Windows (`DXGI Desktop Duplication` / `WGC` fallback, `Media Foundation` H.264 HW/SW + DXVA decode, `D3D11` swapchain, `SendInput`, `WH_KEYBOARD_LL`, `WASAPI` loopback + `libopus 1.3.1`) is newly implemented in v0.1.48 and **explicitly flags unresolved real-hardware limitations**: no HEVC decode on Windows viewer yet, no Windows service (`SYSTEM`) mode yet for UAC/lock-screen secure desktop, unsigned installer (SmartScreen prompt), and Windows real-hardware testing still marked incomplete in upstream docs.
- **Android & Gaming gaps (verified from source):**
  - **No native Android app.** Phone access is browser-only (`nexa-web`), and `docs/WINDOWS.md` line 87 explicitly states browser sessions have **no audio on any platform**.
  - **No gamepad/rumble path.** Source scan across all 20+ crates found **0** matches for gamepad/XInput/ViGEm/rumble. Its "game mode" (`Raw Input + ClipCursor`) locks mouse movement and increases FEC only.
- **Dependencies & license:** `372` `Cargo.lock` packages, `0` git-sourced crate forks (one local patch `third_party/dimpl` under `MIT OR Apache-2.0`), `AGPL-3.0-or-later`.

### 1.2 RustDesk (`rustdesk/rustdesk` @ `1210eb292c7b91b2435b7f53b5e4ae57a3805cca` + `rustdesk-server` @ `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`)
- **Architecture & integration boundary:** Rust core (`librustdesk` `cdylib`/`staticlib`/`rlib`, `flutter_rust_bridge` `=1.80`) coupled with a Flutter GUI (`flutter/`) or deprecated Sciter UI (`sciter-rs`). Supports Windows service/elevated secure desktop (`impersonate_system`, `windows-service`), `virtual_display`, `remote_printer`, file transfer, clipboard, TCP/KCP/WebRTC transport, and self-hosted `rustdesk-server` (`hbbs` + `hbbr`).
- **Platform parity:** Supports Windows, macOS (`10.14+`, `screencapturekit`), Linux, and **native Android** (built via `flutter-build.yml` + NDK `r28c`).
- **Gaming / gamepad support:** **None** (source search confirmed zero gamepad/rumble support).
- **Build & dependency weight:** Heavy toolchain (`Rust 1.75/1.81`, `vcpkg` pinned commit `9e593bb1`, `Flutter 3.24.5` / `3.44.9`, `LLVM 15.0.6`, MSVC, Android NDK `r28c`), `1,026` `Cargo.lock` packages including **61 git-sourced dependency forks**, plus `vcpkg` C/C++ codecs (`aom`, `libvpx`, `ffmpeg`, `opus`, `libsodium`, `libjpeg-turbo`, `libyuv`, `mfx-dispatch`).
- **License:** `AGPL-3.0` (`LICENCE`), `libs/enigo` (`MIT`).

---

## 2. Gaming Mode stack: `Sunshine` + `Moonlight Android` + `Moonlight Qt` + `SDL3`

### 2.1 Sunshine (`SunshineStream/Sunshine` @ `738edb646494753fed1a4e4155389ae8e6e11fba`)
- **Host capabilities:** Supports Windows (DXGI/DDAPI, NVENC/AMF/Quick Sync, WASAPI), macOS `15.0+` (Sequoia prebuilt DMG requirement per `docs/getting_started.md`), Linux (X11/Wayland/KMS), and experimental FreeBSD/Windows ARM64.
- **Virtual gamepad documentation conflict resolved from source:**
  - `CMakeLists.txt` sets `LIBVIRTUALHID_MINIMUM_VERSION "2026.914.1218.10"` and `package-lock.cmake` pins `LizardByte/libvirtualhid` (`dd8153df`) + `LizardByte/Virtual-Gamepad-Emulation-Client` (`ViGEmClient`, `8d71f674`).
  - `src/platform/macos/input.cpp` gates macOS gamepad capability strictly on `lvh::get_license_status().license.licensed()` — meaning **macOS gamepads require purchasing/licensing `Virtual HID Broker`**, with no free fallback.
  - `src/platform/windows/input.cpp` tries licensed `Virtual HID Broker` first (Xbox One, Xbox Series, DualSense, Switch Pro, generic, motion, touchpad, LED, adaptive triggers), and otherwise falls back to **end-of-life `ViGEmBus`** limited to **`x360` and `ds4`** (supporting dual-motor rumble and DS4 RGB LED, **without** Xbox One/Series trigger rumble or DualSense adaptive triggers).
  - Without either driver installed, keyboard, mouse, video, and audio streaming continue working; only virtual gamepad emulation is disabled.
- **Security / ports:** Exposes HTTPS Web UI for configuration/pairing and GameStream RTSP/RTP/control ports on LAN; requires firewall allowance when running on Windows.

### 2.2 Moonlight Android (`moonlight-stream/moonlight-android` @ `b48494cb96bff23d8886c4775cc4f39a1075495d`)
- **Build & integration:** Java/NDK Android app (`minSdk 21`, `targetSdk 36`, `compileSdk 37`, `ndkVersion 29.0.14206865`, Gradle `9.7.1`, Java `17`) wrapping `moonlight-common-c`. `app/build.gradle` explicitly instructs forks to change `applicationId` away from `com.limelight`.
- **Controller & rumble path (`ControllerHandler.java`):** Mature USB/Bluetooth `InputDevice` hot-plug (`onInputDeviceAdded`/`Removed`/`Changed`), Xbox One S BT quirk workarounds, DualSense/DS4/Shield/Xbox paddle handling, API 31+ quad/dual `VibratorManager` (`rumbleQuadVibrators`, `rumbleDualVibrators`), legacy single `Vibrator` PWM fallback, and strictly separate `deviceVibrator` phone fallback (`onscreenController` / `vibrateFallbackToDevice`).

### 2.3 Moonlight Qt (`moonlight-stream/moonlight-qt` @ `a85f933ed0bcdefd47e70719a3b8d2f98b840897`)
- **Build & integration:** Qt 6 (`6.11+` recommended) + QML + `moonlight-common-c` + `qmdnsengine` + `SDL_GameControllerDB`. Note from `app/app.pro` and `app/streaming/input/gamepad.cpp`: **upstream Moonlight Qt currently links against SDL2** (`SDL_GameControllerOpen`, `SDL_GameControllerHasRumble`, `SDL_GameControllerHasRumbleTriggers`), bundled via `moonlight-qt-deps` `v22`, whereas NexaDesk targets SDL3 for its unified desktop controller layer.

### 2.4 SDL3 (`libsdl-org/SDL` @ `b21ee37bbb6eeb37b76202403b7515e787d3a24a`, `3.5.0` dev)
- **Controller capability layer (`include/SDL3/SDL_gamepad.h`, `src/joystick/`):** Provides runtime capability properties (`SDL_GetGamepadProperties()` -> `SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN`), `SDL_GetRealGamepadType()`, `SDL_RumbleGamepad()`, `SDL_RumbleGamepadTriggers()`, dedicated HIDAPI drivers (`xbox360`, `xboxone`, `gip`, `ps3`, `ps4`, `ps5`, `switch`, `8bitdo`, `gamesir`, etc.), and Apple `GCController` + `CHHapticEngine` (`SDL_mfijoystick.m`).
- **Critical Windows XInput discovery (`src/joystick/windows/SDL_xinputjoystick.c`):** Legacy XInput backend (`XInputSetState`) sets `RumbleTriggers = NULL` (no trigger rumble) and unconditionally advertises `SDL_PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN = true` even for XInput devices without physical rumble motors — confirming why real hardware validation and HIDAPI/WGI probing are mandatory.

---

## 3. Missing local toolchain setup list (required before builds can pass)

To execute local Windows/Android POC builds in Phase 2 completion (without installing anything automatically):
1. **Rust + MSVC + CMake (for `dollarkillerx/NexaDesk`, `rustdesk`, `rustdesk-server`, `SDL3`):**
   - Visual Studio 2022/2026 Build Tools (`Desktop development with C++`, Windows 10/11 SDK, CMake)
   - Rust (`rustup`, MSVC target `x86_64-pc-windows-msvc`)
   - `.NET 10 SDK` (for `dollarkillerx/NexaDesk` Avalonia UI)
   - `vcpkg` + `Flutter 3.24.5` + `LLVM 15.0.6` (for `rustdesk` full build)
2. **Android (for `moonlight-android` and `rustdesk` Android):**
   - JDK `17`, Android Studio / SDK (`compileSdk 37`), Android NDK `29.0.14206865` (Moonlight) / `r28c` (RustDesk), USB debugging-enabled Android phone (`adb`).
3. **Gaming Host & Client (Windows / macOS):**
   - Official Sunshine Windows binary (with explicit user approval for service/firewall) + optional decision on virtual gamepad driver (`ViGEmBus` EOL vs. `Virtual HID Broker` vs. alternative), plus Qt `6.11+` MSVC (for `moonlight-qt` Windows).
   - Real Apple Silicon/Intel Mac running macOS `15.0+` with Xcode `15+` for macOS host/client POCs.
4. **Physical hardware:** Xbox 360/One/Series controller (USB + Bluetooth), generic HID gamepad, and/or DualShock/DualSense controller.
