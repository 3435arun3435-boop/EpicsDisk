# Upstream Repository Audit — Initial Inventory

**Date checked:** 2026-11-28  
**Verification method:** Read-only GitHub REST API metadata check, root license/notice file inspection, and official upstream README/documentation review. **No upstream code has been cloned, vendored, patched, or compiled in Phase 1.**  
**Audit status:** Phase 1 baseline verified. Reproducible commit pinning, full transitive dependency/license graphs, local builds, and hardware integration tests remain Phase 2 tasks.

## 1. Upstream candidate inventory (verified 2026-11-28)

| Project | Verified Canonical URL | Default Branch | Latest Release Tag | HEAD Commit SHA (on check date) | Declared License & Root Files | Platform Claims & Build Notes | Phase 1 Status |
|---|---|---|---|---|---|---|---|
| Existing NexaDesk project | https://github.com/dollarkillerx/NexaDesk | `main` | `v0.1.48` (2026-11-27) | `1aec0cbb244bdfe7c84bae6a32bf17a304156327` | `AGPL-3.0-or-later` (`LICENSE`, `README.md`); `third_party/dimpl` (`0.9.0`, `MIT OR Apache-2.0`) | Rust workspace (`Cargo.toml`) + Avalonia (`.NET 10`) UI; macOS primary (`scripts/package-macos.sh`), Windows port (`docs/WINDOWS.md`) with noted real-hardware gaps, browser WebRTC viewer, CLI host, MCP server; no native Android client or Xbox/rumble parity established | **High-priority desktop candidate; full source/build/security/license audit required in Phase 2** |
| RustDesk | https://github.com/rustdesk/rustdesk | `master` | `1.5.3` (2026-11-09) | `1210eb292c7b91b2435b7f53b5e4ae57a3805cca` | `AGPL-3.0` (`LICENCE` — note British spelling) | Cross-platform remote desktop; Rust + C++/vcpkg + Flutter GUI (Sciter deprecated); build guide at `https://rustdesk.com/docs/en/dev/build/` | Desktop candidate; Phase 2 build & integration POC required |
| RustDesk Server OSS | https://github.com/rustdesk/rustdesk-server | `master` | `1.1.16` (2026-07-20) | `680b60395ecf99a76f74a1d934e453bb6e5e0aa2` | `AGPL-3.0` (`LICENSE`) | Rust (`Cargo.toml`); desktop rendezvous (`hbbs`) / relay (`hbbr`) | Candidate if RustDesk is selected; Phase 2 self-host POC required |
| Sunshine | https://github.com/SunshineStream/Sunshine (legacy `LizardByte/Sunshine` redirects here) | `master` | `v2026.914.233613` (2026-09-15); rolling tag `v2026.1128.53041` on HEAD | `738edb646494753fed1a4e4155389ae8e6e11fba` | `GPL-3.0` (`LICENSE`) + `NOTICE` (Valve/Steam trademarks); optional `Virtual HID Broker` is separately licensed | CMake (`CMakeLists.txt`, `docs/building.md`); FreeBSD, Linux, macOS 15.0+ (Sequoia), Windows (ARM64 experimental). **Virtual gamepad caveat:** macOS requires paid `Virtual HID Broker` (`libvirtualhid`); Windows supports paid `Virtual HID Broker` or EOL `ViGEmBus` fallback (Xbox 360 / DS4 only) | Gaming host candidate; **manual mixed-license & virtual-driver review flagged** |
| Moonlight Android | https://github.com/moonlight-stream/moonlight-android | `master` | `v12.2` (2026-09-12) | `b48494cb96bff23d8886c4775cc4f39a1075495d` | `GPL-3.0` (`LICENSE.txt`) | Android client; build via Android Studio + NDK + `git submodule update --init --recursive` + Gradle | Android gaming client candidate; Phase 2 build & native integration POC required |
| Moonlight Qt | https://github.com/moonlight-stream/moonlight-qt | `master` | `v6.2.0` (2026-10-04) | `a85f933ed0bcdefd47e70719a3b8d2f98b840897` | `GPL-3.0` (`LICENSE`) | Windows, macOS, Linux/Steam Link; Windows uses Qt 6.11+ MSVC + VS 2026 + `setup-deps.ps1`; macOS uses Qt 6.11+ + Xcode 15+ + `setup-deps.py` | macOS/desktop gaming client candidate; Phase 2 build & integration POC required |
| SDL (SDL3) | https://github.com/libsdl-org/SDL | `main` | `release-3.4.20` (2026-11-03) | `50ce1ed250b1d69a5ad74b4199b4751f4bbc2e73` | `Zlib` (`LICENSE.txt`, 1997–2026 Sam Lantinga) | CMake (`CMakeLists.txt`); desktop cross-platform gamepad discovery, mapping, and runtime rumble/trigger-rumble capability APIs (`SDL_gamepad.h`) | Desktop gamepad abstraction candidate; Phase 2 evaluation required |

## 2. Important naming and product overlap

A public repository `dollarkillerx/NexaDesk` already uses the exact `NexaDesk` name for a remote-desktop product. Its current public README describes macOS/Windows screen capture, low-latency HEVC/H.264, QUIC transport, LAN/Tailscale/self-hosted connectivity, browser control on phones, file/clipboard sharing, multi-display, CLI host, MCP server, and a game mode (pointer lock and stronger FEC). It is therefore both a high-priority technical candidate and a material naming-conflict risk. Its README does not establish a native Android app, full Xbox/XInput controller mapping, or end-to-end physical gamepad rumble; those must be verified from source and real hardware in Phase 2.

**Decision for Phase 1:** keep “NexaDesk” as a working product codename; use the distinct GitHub slug `nexadesk-personal-control` unless the owner chooses a different name. Revisit public product branding before a public release.

## 3. Mixed-license and driver flags for Phase 2 manual review

- **AGPL-3.0 / AGPL-3.0-or-later (`dollarkillerx/NexaDesk`, `rustdesk/rustdesk`, `rustdesk/rustdesk-server`):** Network interaction triggers corresponding-source obligations for modified versions. Also inspect `third_party/` subdirectories (such as `dimpl` in `dollarkillerx/NexaDesk`) and nested crate licenses.
- **GPL-3.0 (`Sunshine`, `Moonlight Android`, `Moonlight Qt`):** Incompatible with combining non-GPL-compatible code in a single linked binary; evaluate process/IPC boundaries and retain `NOTICE` files (e.g., Sunshine `NOTICE`).
- **Sunshine virtual gamepad drivers (`libvirtualhid` / `Virtual HID Broker` vs. `ViGEmBus`):** `docs/getting_started.md` documents that full virtual controller emulation (Xbox One/Series, DualSense, Switch Pro, motion, touchpads, adaptive triggers) uses `Virtual HID Broker`, which uses the **LizardByte Source-Available License** and requires a paid machine license on Windows and macOS (`libvirtualhid >= 2026.914.1218.10`). On Windows, `ViGEmBus` remains an end-of-life fallback limited to Xbox 360 and DualShock 4; on macOS, no free virtual gamepad fallback is documented.

## 4. Phase 2 audit requirements

For every upstream project selected for Phase 2 proof-of-concept builds:

1. Pin the exact repository URL, release tag, and commit SHA in `UPSTREAMS.md` and `compliance/`.
2. Inspect the root license (`LICENSE`, `LICENCE`, `LICENSE.txt`) and all nested license/notice files (`NOTICE`, `third_party/`).
3. Inspect transitive dependencies (`Cargo.lock`, `vcpkg`, Gradle, CMake `package-lock.cmake`, `setup-deps`) and bundled binaries/drivers.
4. Confirm target OS support using current official build instructions.
5. Build unmodified upstream before writing integration adapters or patches.
6. Record required SDKs, drivers, privileged helpers, and signing requirements.
7. Test actual features on real hardware.
8. Identify whether integration should use process/IPC isolation, a library boundary, or a separate native client/fork.
9. Document security boundaries and the upstream update/patch strategy.
10. Update `compliance/` with an SPDX inventory, `THIRD_PARTY_NOTICES.md`, and SBOM inputs.

## 5. Verified references (checked 2026-11-28)

- Existing NexaDesk project: https://github.com/dollarkillerx/NexaDesk
- RustDesk: https://github.com/rustdesk/rustdesk (build docs: https://rustdesk.com/docs/en/dev/build/)
- RustDesk Server OSS: https://github.com/rustdesk/rustdesk-server
- Sunshine: https://github.com/SunshineStream/Sunshine (getting started: https://github.com/SunshineStream/Sunshine/blob/master/docs/getting_started.md, building: https://github.com/SunshineStream/Sunshine/blob/master/docs/building.md)
- Moonlight Android: https://github.com/moonlight-stream/moonlight-android (controller handler: https://github.com/moonlight-stream/moonlight-android/blob/master/app/src/main/java/com/limelight/binding/input/ControllerHandler.java)
- Moonlight Qt: https://github.com/moonlight-stream/moonlight-qt
- SDL3 Gamepad API: https://github.com/libsdl-org/SDL/blob/main/include/SDL3/SDL_gamepad.h
- Android Game Controller input: https://developer.android.com/games/sdk/game-controller/controller-input
- Apple GameController: https://developer.apple.com/documentation/gamecontroller

Do not rely on README claims alone. Verify platform requirements against the current source and build pipeline in Phase 2.
