# Phase 2 Third-Party License & Dependency Audit

**Audit date:** 2026-11-28  
**Audit scope:** Cloned unmodified upstream trees under `.phase2-work/upstream/` (external to the product source tree).  
**Status:** Source-level and manifest-level audit complete; **crate/library-level transitive SPDX resolution (`cargo-license` / `syft`) remains pending build toolchain installation**.

---

## 1. Upstream license inventory (directly inspected files)

| Project | Commit SHA | Root License File & Declared License | Nested Notices / Submodules / Special Components | Integration & Distribution Risk |
|---|---|---|---|---|
| `dollarkillerx/NexaDesk` | `1aec0cbb244bdfe7c84bae6a32bf17a304156327` | `LICENSE` (`GNU AFFERO GENERAL PUBLIC LICENSE`, Version 3); `Cargo.toml` & `README.md` declare `AGPL-3.0-or-later` | `third_party/dimpl` (`0.9.0`, `MIT OR Apache-2.0` — `LICENSE-MIT.txt`, `LICENSE-APACHE.txt`); UI uses Avalonia + `TKCode.Arc.Core` (MIT) + `Velopack`; `Cargo.lock` lists **372** packages (21 local workspace crates, 0 git forks) | **AGPL-3.0-or-later:** network users of modified server/host/web components require corresponding source offer |
| `rustdesk/rustdesk` | `1210eb292c7b91b2435b7f53b5e4ae57a3805cca` | `LICENCE` (note British spelling; `AGPL-3.0`) | `libs/enigo/LICENSE` (`MIT`); `Cargo.lock` lists **1,026** packages (**61** git-sourced forks/revs under `rustdesk-org/*` and peers); `vcpkg.json` requires `aom`, `libjpeg-turbo`, `libsodium`, `opus`, `libvpx`, `libyuv`, `mfx-dispatch`, `ffmpeg` | **AGPL-3.0** + heavy C/C++ codec/vcpkg licensing review required before binary redistribution |
| `rustdesk/rustdesk-server` | `680b60395ecf99a76f74a1d934e453bb6e5e0aa2` | `LICENSE` (`AGPL-3.0`) | `Cargo.lock` lists **574** packages (9 git-sourced forks) | **AGPL-3.0** network-service obligations apply if modified |
| `SunshineStream/Sunshine` (`LizardByte/Sunshine`) | `738edb646494753fed1a4e4155389ae8e6e11fba` | `LICENSE` (`GPL-3.0-only` in `CMakeLists.txt`) + `NOTICE` (`©2018 Valve Corporation` Steam trademarks) | `package-lock.cmake` declares 14 CPM packages including `libvirtualhid` (`dd8153df`, **LizardByte Source-Available License** + paid machine license for `Virtual HID Broker` >= `2026.914.1218.10`), `ViGEmClient` (`8d71f674`), `moonlight-common-c` (`b4ee1cea`), `Boost`, `NVAPI`, `build_deps` (FFmpeg), `libdisplaydevice`, `Simple-Web-Server`, `tray` | **Critical policy blocker:** `Virtual HID Broker` is source-available / paid (not free/open-source baseline); `ViGEmBus` is Windows-only EOL; `GPL-3.0` prohibits linking non-GPL code |
| `moonlight-stream/moonlight-android` | `b48494cb96bff23d8886c4775cc4f39a1075495d` | `LICENSE.txt` (`GPL-3.0`) | Submodule `moonlight-common-c`; `app/build.gradle` uses `bouncycastle`, `jcodec`, `okhttp`, `jmdns`, `ShieldControllerExtensions`, `desugar_jdk_libs`; `build.gradle` explicitly forbids reusing `com.limelight` application ID in release builds | **GPL-3.0**; changing `applicationId` and preserving upstream attribution required |
| `moonlight-stream/moonlight-qt` | `a85f933ed0bcdefd47e70719a3b8d2f98b840897` | `LICENSE` (`GPL-3.0`) | Submodules `moonlight-common-c`, `qmdnsengine`, `SDL_GameControllerDB`; `h264bitstream/LICENSE` (`LGPL-2.1`); `wix/MoonlightSetup/license.rtf`; prebuilt `moonlight-qt-deps` (`v22`) bundles Qt/SDL2/FFmpeg/OpenSSL | **GPL-3.0**; `moonlight-qt-deps` archive contents must be audited for LGPL/GPL/OpenSSL notices before bundling |
| `libsdl-org/SDL` | `b21ee37bbb6eeb37b76202403b7515e787d3a24a` | `LICENSE.txt` (`Zlib`, 1997–2026 Sam Lantinga) | `src/hidapi/LICENSE.txt` notes HIDAPI is triple-licensed (`GPL-3.0`, `BSD-style`, or `original HIDAPI license`) at the user's discretion; test suite has separate `test/COPYING` / `LICENSE.txt` | **Zlib** — permissive and compatible with GPL-3.0 / AGPL-3.0 / proprietary shells; keep HIDAPI BSD/orig selection documented |

---

## 2. Architecture & compliance conclusions from Phase 2 source audit

1. **Why process/IPC isolation is mandatory for NexaDesk:**
   - Desktop Mode candidates (`dollarkillerx/NexaDesk` / `rustdesk`) are `AGPL-3.0` (or `AGPL-3.0-or-later`).
   - Gaming Mode engines (`Sunshine`, `Moonlight Android`, `Moonlight Qt`) are `GPL-3.0`.
   - Combining `AGPL-3.0` and `GPL-3.0` in a single linked executable or combined derivative work creates severe licensing friction unless kept behind clean process/IPC boundaries or aligned under compatible terms with full corresponding-source distribution.
2. **Sunshine virtual gamepad driver disclosure (resolved from source):**
   - `SunshineStream/Sunshine` at commit `738edb64` uses `libvirtualhid` (`Virtual HID Broker`, LizardByte Source-Available License, paid machine license) as its primary gamepad driver on Windows and its **only** virtual gamepad driver on macOS (`src/platform/macos/input.cpp` gates `supported_gamepads()` on `lvh::get_license_status().license.licensed()`).
   - On Windows (`src/platform/windows/input.cpp`), if `Virtual HID Broker` is unlicensed/absent, Sunshine falls back to `ViGEmBus` (end-of-life, limited to Xbox 360 and DualShock 4).
   - Neither paid `Virtual HID Broker` nor EOL `ViGEmBus` may be treated as a mandatory silently-installed dependency of NexaDesk's free open-source baseline.
3. **Top-level NexaDesk license decision:** Remains **PENDING** Phase 2 build completion and explicit architecture/process-boundary confirmation.
4. **SBOM artifact:** Machine-readable manifest inventory generated at [SBOM/upstream-manifests-inventory.json](SBOM/upstream-manifests-inventory.json) via [SBOM/generate_upstream_sbom.py](SBOM/generate_upstream_sbom.py).
