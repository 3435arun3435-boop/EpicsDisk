# Phase 2 Engine Selection Decision (Provisional — Build & Hardware Verification Pending)

**Date:** 2026-11-28  
**Status:** **PROVISIONAL / NOT FINALIZED.** Per Phase 2 exit rule (`No required engine has been selected on unverified assumptions`), final engine sign-off is deferred until unmodified builds and real LAN stream tests succeed on Windows 11, Android, and available macOS hardware.

---

## 1. Desktop Mode decision analysis: `dollarkillerx/NexaDesk` vs. `rustdesk/rustdesk`

| Dimension | `dollarkillerx/NexaDesk` (`1aec0cbb`) | `rustdesk/rustdesk` (`1210eb29`) | Phase 2 Source Assessment |
|---|---|---|---|
| Architecture & embedding | 21 clean Rust crates + `crates/nexa-client/src/abi.rs` C ABI + named pipe / Unix socket IPC (`nexa-agent`) | Monolithic Rust + `flutter_rust_bridge` `=1.80` + `61` git-sourced forks + `vcpkg` | `dollarkillerx/NexaDesk` has a far cleaner embedding/IPC architecture; RustDesk should only be integrated as an external managed process if selected |
| Windows maturity | Newly ported in v0.1.48; DXGI/WGC + MF H.264 + WASAPI; **no HEVC decode on Windows viewer, no `SYSTEM` UAC/lock-screen service yet**, real-hardware Windows parity incomplete | Mature Windows host/viewer, `impersonate_system` Windows service for UAC/lock-screen, `virtual_display`, `remote_printer` | RustDesk currently leads on Windows service/UAC maturity (must verify via live builds) |
| Android Desktop Mode | **No native Android app**; phone uses `nexa-web` browser WebRTC viewer (**no audio in browser sessions** per `docs/WINDOWS.md`) | Native Android Flutter client + audio/input/file support | RustDesk leads if native Android Desktop Mode is required without building an Android WebRTC/QUIC viewer |
| macOS host/client | Mature (`ScreenCaptureKit`, `VideoToolbox` H.264/HEVC LTR, `Metal`) | Mature (`ScreenCaptureKit`, Flutter) | Both credible on macOS; unverified on hardware here |
| License | `AGPL-3.0-or-later` (`third_party/dimpl` `MIT OR Apache-2.0`) | `AGPL-3.0` (`LICENCE`, `libs/enigo` `MIT`) | Both trigger AGPL network corresponding-source obligations |
| Naming conflict | Uses exact `NexaDesk` brand | Distinct brand (`RustDesk`) | Reusing `dollarkillerx/NexaDesk` requires clear attribution/fork distinction or product rename |

**Provisional Desktop Mode recommendation (to be validated by Phase 2 builds/tests):**
1. **Test both unmodified** once MSVC + Rust + `.NET 10` + `vcpkg` + Flutter are available.
2. **Primary practical candidate for multi-platform parity (Windows UAC + Android + macOS):** `rustdesk/rustdesk` + `rustdesk/rustdesk-server`, isolated strictly as separate managed processes (never deeply forked into NexaDesk's core UI), **unless** Windows/Android tests of `dollarkillerx/NexaDesk` prove `nexa-client` + `nexa-agent` meet Windows UAC/reliability requirements and NexaDesk builds its own native Android `nexa-client` consumer.
3. **Final choice remains `UNDECIDED` until real builds & LAN sessions run.**

---

## 2. Gaming Mode & Controller stack analysis

- **Host:** `SunshineStream/Sunshine` (`738edb64`, `GPL-3.0-only`) — **Provisional primary gaming host.**
  - **Resolved policy conflict:** Video/audio/keyboard/mouse streaming works without paid or EOL drivers. However, **virtual gamepad passthrough** depends on `Virtual HID Broker` (`libvirtualhid`, LizardByte Source-Available License, **paid machine license**) on macOS (mandatory) and Windows (full features), or Windows-only **EOL `ViGEmBus`** (`x360` + `ds4` basic rumble only).
  - **Policy condition:** NexaDesk will **not** bundle or silently install `Virtual HID Broker` or EOL `ViGEmBus`. Phase 2 live tests must evaluate whether an open-source non-EOL virtual gamepad path or explicit user opt-in disclosure is acceptable before finalizing Gaming Mode gamepad acceptance.
- **Android client:** `moonlight-stream/moonlight-android` (`b48494cb`, `GPL-3.0`) — **Provisional primary Android gaming client** (`applicationId` must be changed from `com.limelight` per upstream `build.gradle`; provides mature `ControllerHandler.java` USB/BT hot-plug, quad/dual `VibratorManager`, and separate phone fallback).
- **macOS / desktop gaming client:** `moonlight-stream/moonlight-qt` (`a85f933e`, `GPL-3.0`) — **Provisional macOS gaming client** (note: currently uses **SDL2** upstream, whereas NexaDesk's controller layer uses **SDL3**).
- **Desktop controller abstraction:** `libsdl-org/SDL` SDL3 (`b21ee37b`, `Zlib`) — **Provisional desktop controller discovery/rumble capability layer**, paired with runtime probing (`SDL_GetGamepadProperties()`, `SDL_GetRealGamepadType()`) because legacy XInput (`SDL_xinputjoystick.c`) lacks trigger rumble and does not probe motor hardware.

---

## 3. Blockers preventing final selection today

1. Missing Windows build toolchains (`rustc`/`cargo`, MSVC, `cmake`, `ninja`, `.NET 10`, `vcpkg`, `flutter`, `Qt 6.11`, JDK 17 + Android SDK/NDK).
2. Missing explicit user approval to install Sunshine Windows service/firewall/virtual gamepad driver.
3. Missing physical Android phone, Mac host/client, and physical Xbox/PlayStation/HID controllers.
