# Phase 2 Engine Selection Decision (Gaming Accepted; Desktop Conditional on Phase 3 Fixes)

**Date:** 2026-11-29  
**Status:** **CONDITIONAL / CLOSEOUT RECORDED.** Gaming Mode (`Sunshine` + `Moonlight` + `SDL3` + `VB-CABLE` + Phase 3/5 `Alia5/VIIPER`) is **Accepted**. Desktop Mode (`dollarkillerx/NexaDesk` POC vs. `rustdesk/rustdesk`) remains **Conditional** after live LAN Chrome WebRTC testing exposed HDR black screen (`gpu.rs`), missing browser audio, and poor mobile touch-mouse ergonomics (`macOS` formally **Deferred**).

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

## 3. Closeout Decisions & Verified Constraints (`2026-11-29`)

With live Windows 11 -> `moto g34 5G` streams, firewall hardening, and Desktop Chrome WebRTC POC completed:

1. **Windows Audio Endpoint & Android Buffering (`Sunshine` + `VB-CABLE`):** WHQL-signed freeware `VB-CABLE` (`CABLE Input`, `virtual_sink`) captures audio with zero Windows errors (`Opus 48 kHz 2ch`). On 2.4 GHz Wi-Fi (`40-299 ms` jitter spikes), Moonlight Android requires **`Audio FX = ON`** (disables `10 ms` `lowLatency` `AudioTrack`, reducing queue drops from `290` to `57` @ `10 Mbps`), though a 20-minute sustained listening run stays `PARTIAL` pending user confirmation.
2. **Virtual Gamepad Driver Policy (`ViGEmBus` Phase 2 Test-Only vs. `Alia5/VIIPER` Production Target):** User-approved EOL `ViGEmBus v1.22.0` proved end-to-end Android USB OTG gamepad passthrough (`PAD-02` `PASS`). Production target remains **`Alia5/VIIPER`** (`v0.9.0`, `GPL-3.0`/`MIT`, `127.0.0.1` loopback-only) for Phase 3/5.
3. **Desktop Mode Outcome (`dollarkillerx/NexaDesk` vs. `RustDesk`):** Live `nexa-agent.exe` Chrome WebRTC POC (`10.227.248.12:19443`) confirmed clean SDR streaming (`2.2-194.6 Mbps @ ~58 fps`) and TLS security, **but failed on Windows HDR** (`R16G16B16A16_FLOAT` vs `gpu.rs` `B8G8R8A8_UNORM` -> `76 Kbps` black screen), lacks browser audio (`<video muted>`), and has difficult mobile touch-mouse control (`DESK-05..06` `NOT RUN`). Phase 3 must either patch `nexa-media`/`nexa-web` (HDR tone-map + audio + touch trackpad) or evaluate native `RustDesk` behind the same IPC boundary.
4. **macOS Scope:** Formally **DEFERRED** (`Hardware unavailable`) until Mac access exists.
5. **Security & ADR Status:** Public `Sunshine` firewall rules removed, `Jio fiber 5G` hotspot secured with WPA2-Personal, and [ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md) updated to **`Conditional`**.
