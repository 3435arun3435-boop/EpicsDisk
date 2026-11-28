# NexaDesk Phase 2 — Engine Audit & Proof-of-Concept Report

**Date:** 2026-11-28  
**Branch:** `phase-2/engine-poc` (branched from closed Phase 1 `main` @ `6af6d4e`)  
**Remote:** `https://github.com/3435arun3435-boop/EpicsDisk.git` (`origin`)  
**Phase 2 status:** **IN PROGRESS / BLOCKED** — Phase 1 closeout, Windows preflight, all 7 unmodified upstream clones, source-level architecture/controller/license audits, and manifest SBOM generation are **complete**. Unmodified compilation, LAN streaming POCs, and physical controller/rumble tests remain **`BLOCKED` / `NOT RUN`** due to absent local build toolchains, absent Android/macOS/controller hardware, and unapproved installer/driver steps. **Phase 3 has not started.**

---

## 1. Phase 1 Gate & GitHub Remote Verification

- Verified `docs/phase-1/PHASE_1_REPORT.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md`, and `DEVELOPMENT_STATUS.md`.
- Configured `origin` to the user-designated GitHub repository `https://github.com/3435arun3435-boop/EpicsDisk.git`.
- Merged initial remote commit `7d074b0` (`# EpicsDisk`) cleanly (`4067a7d`, `--allow-unrelated-histories -s ours`) without force-pushing or rewriting history, recorded Phase 1 closeout (`6af6d4e`), and pushed `main` to `origin/main` via Windows Git Credential Manager. (`gh` CLI remains `NOT FOUND`.)
- Integrated `NexaDesk-Phase2-STARTER-KIT.zip` cleanly onto branch `phase-2/engine-poc` (`88bafbf`) while preserving all Phase 1 updates, recorded the Phase 2 source/license/SBOM/controller audit (`48f8bfd`), and pushed `phase-2/engine-poc` to `origin` (`https://github.com/3435arun3435-boop/EpicsDisk.git`).

---

## 2. Windows 11 Preflight Summary (`artifacts/phase-2/phase2-preflight.txt`)

Executed `scripts/phase2_preflight.ps1` (read-only; zero tools or drivers installed):
- **OS:** Microsoft Windows 11 Pro (`10.0.22621`, Build `22621`, 64-bit)
- **Hardware:** Intel Core i7-4790S @ 3.20 GHz, 15.8 GB RAM, NVIDIA GeForce GTX 1650 (Driver `32.0.16.2140`), Intel HD Graphics 4600 (Driver `20.19.15.4531`)
- **Present:** `git 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, `npm 11.19.0`, `Java 1.8.0_251`
- **Missing:** `gh`, `rustc`/`cargo`, `cmake`, `ninja`, `dotnet`, `vswhere`/VS C++ Build Tools, `vcpkg`, `flutter`, `qmake` (Qt), `adb`/Android SDK/NDK, macOS/Xcode, and physical game controllers.

---

## 3. Upstream Clones & Source/License Audit Summary

All 7 repositories were cloned unmodified (`--depth 1`) into gitignored `.phase2-work/upstream/`:

1. **`dollarkillerx/NexaDesk`** (`main` @ `1aec0cbb244bdfe7c84bae6a32bf17a304156327`, `v0.1.48`, `AGPL-3.0-or-later`, `372` `Cargo.lock` packages, `0` git forks) — Clean C ABI (`crates/nexa-client/src/abi.rs`), QUIC/FEC, named-pipe `nexa-agent`, Avalonia `.NET 10` UI; **no native Android app (browser WebRTC has no audio)**, **no Windows `SYSTEM` UAC service yet**, **no gamepad/rumble code**. Clean build `BLOCKED` (missing Rust, MSVC, CMake, `.NET 10`).
2. **`rustdesk/rustdesk`** (`master` @ `1210eb292c7b91b2435b7f53b5e4ae57a3805cca`, `1.5.3`, `AGPL-3.0` `LICENCE`, `1,026` `Cargo.lock` packages including `61` git forks + `vcpkg`) — Mature Windows service/UAC + native Flutter Android/macOS clients; **no gamepad/rumble code**. Clean build `BLOCKED` (missing Rust, MSVC, `vcpkg`, CMake, Flutter).
3. **`rustdesk/rustdesk-server`** (`master` @ `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`, `1.1.16` / `1.1.17`, `AGPL-3.0`, `574` `Cargo.lock` packages) — Clean build `BLOCKED` (missing Rust).
4. **`SunshineStream/Sunshine`** (`master` @ `738edb646494753fed1a4e4155389ae8e6e11fba`, `v2026.914.233613` / HEAD tag `v2026.1128.53041`, `GPL-3.0-only` + `NOTICE`) — Source confirms `libvirtualhid` (`Virtual HID Broker`, LizardByte Source-Available License, paid machine license) is mandatory for macOS gamepads and primary on Windows, with Windows-only **EOL `ViGEmBus`** fallback (`x360` + `ds4` only, no trigger rumble). Source build `BLOCKED` (missing MSYS2/CMake/Ninja); installer `BLOCKED` (requires user approval).
5. **`moonlight-stream/moonlight-android`** (`master` @ `b48494cb96bff23d8886c4775cc4f39a1075495d`, `v12.2`, `GPL-3.0`) — Requires JDK 17, Android SDK `37`, NDK `29.0.14206865`, Gradle `9.7.1`, submodule `moonlight-common-c`. `ControllerHandler.java` verified for hot-plug, Xbox One S BT fixes, API 31+ quad/dual `VibratorManager`, and separate `deviceVibrator` phone fallback. Build/run `BLOCKED`.
6. **`moonlight-stream/moonlight-qt`** (`master` @ `a85f933ed0bcdefd47e70719a3b8d2f98b840897`, `v6.2.0`+, `GPL-3.0`, `h264bitstream` `LGPL-2.1`) — Currently links **SDL2** upstream (`app/app.pro`, `gamepad.cpp`) via `moonlight-qt-deps` `v22`. Windows build `BLOCKED` (missing Qt 6.11+/MSVC); macOS `NOT RUN — environment unavailable`.
7. **`libsdl-org/SDL`** (`main` @ `b21ee37bbb6eeb37b76202403b7515e787d3a24a`, `3.5.0` dev / tag `release-3.4.20`, `Zlib`) — Verified `SDL_xinputjoystick.c` sets `RumbleTriggers = NULL` and hardcodes `CAP_RUMBLE_BOOLEAN = true`, whereas `SDL_hidapi_xboxone.c`, `SDL_hidapi_ps5.c`, and `SDL_mfijoystick.m` (`GCController.haptics`) expose richer runtime rumble/trigger-rumble capabilities. Build/probe `BLOCKED` (missing CMake/MSVC and physical controller).

---

## 4. Phase 2 Deliverables Created / Updated

- [ENGINE_COMPATIBILITY_REPORT.md](ENGINE_COMPATIBILITY_REPORT.md)
- [ENGINE_POC_MATRIX.md](ENGINE_POC_MATRIX.md)
- [UPSTREAM_BUILD_LOG.md](UPSTREAM_BUILD_LOG.md)
- [CONTROLLER_HAPTICS_TEST_RESULTS.md](CONTROLLER_HAPTICS_TEST_RESULTS.md)
- [ENGINE_SELECTION_DECISION.md](ENGINE_SELECTION_DECISION.md)
- [PHASE_2_ACCEPTANCE.md](PHASE_2_ACCEPTANCE.md)
- [ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md) (Proposed/Provisional)
- [THIRD_PARTY_LICENSE_AUDIT.md](../../compliance/THIRD_PARTY_LICENSE_AUDIT.md)
- [compliance/SBOM/README.md](../../compliance/SBOM/README.md), [generate_upstream_sbom.py](../../compliance/SBOM/generate_upstream_sbom.py), [upstream-manifests-inventory.json](../../compliance/SBOM/upstream-manifests-inventory.json)
- Updated [UPSTREAMS.md](../../UPSTREAMS.md), [DEVELOPMENT_STATUS.md](../../DEVELOPMENT_STATUS.md), [CHANGELOG.md](../../CHANGELOG.md)

---

## 5. Exact Remaining Blockers & Next Actions to Close Phase 2

1. **Install required local toolchains (user-approved):** Rust (`rustup` MSVC), VS 2022/2026 C++ Build Tools + CMake/Ninja, `.NET 10 SDK` (for `dollarkillerx/NexaDesk`), `vcpkg` + `Flutter 3.24.5` (for `rustdesk`), JDK `17` + Android Studio/SDK `37`/NDK `29.0.14206865` (for `moonlight-android`), and optionally Qt `6.11+` MSVC / MSYS2 `UCRT64`.
2. **Approve & install/run Sunshine on Windows 11** and decide virtual gamepad driver policy (`ViGEmBus` EOL test vs. paid `Virtual HID Broker` vs. alternative).
3. **Connect physical test devices:** Android phone (ADB debugging enabled) and physical Xbox (USB + Bluetooth) / PlayStation / generic HID controllers; run `PAD-01`..`PAD-04`, `PAD-07`..`PAD-10`, and Windows -> Android Gaming + Desktop LAN stream tests.
4. **macOS hardware access (or formal exclusion):** Run Mac POCs on a real Apple Silicon/Intel Mac (`macOS 15.0+` for Sunshine DMG, `Xcode 15+` for Moonlight Qt) or formally defer macOS host/client validation with documented limitation.
5. Finalize [ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md) and close [PHASE_2_ACCEPTANCE.md](PHASE_2_ACCEPTANCE.md) **before** starting Phase 3.
