# ADR-0003: Phase 2 Engine Selection, Live POC Findings & Integration Boundaries

- **Status:** **Conditional** — Gaming Stack (`Sunshine` + `Moonlight`) Accepted; Desktop Engine (`dollarkillerx/NexaDesk` vs. `RustDesk`) **Conditional / Deferred to Phase 3 Design Fixes**
- **Date:** 2026-11-29
- **Related:** `ADR-0001`, `ADR-0002`, `docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/phase-2/AUDIO_STABILITY_REPORT.md`, `docs/phase-2/DESKTOP_VIEWER_POC_REPORT.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`

## Context

Phase 2 cloned, audited, built (where toolchains/SDKs exist), and executed live Windows 11 Pro -> `moto g34 5G` (Android 15) tests across the Gaming and Desktop POC stacks. `macOS` Host and `MacBook` Client hardware remain unavailable and are formally **DEFERRED**. Live testing exposed key operational evidence:

1. **Gaming Mode (`Sunshine v2026.914.233613` + `moonlight-android v12.2` + `VB-CABLE` + Phase 2 test-only `ViGEmBus v1.22.0` + `SDL3`):**
   - Verified live `1080p @ 60 fps` `hevc_nvenc` streaming (including automatic tone-mapping when Windows HDR `DXGI_FORMAT_R16G16B16A16_FLOAT` is enabled to SDR Rec. 709 for non-HDR mobile displays), Opus 48 kHz stereo audio over `VB-CABLE` virtual sink, and USB OTG XInput gamepad passthrough (`PAD-02` PASS).
   - Diagnosed intermittent Wi-Fi audio drops: Moonlight Android's default `Audio FX = OFF` sets `PERFORMANCE_MODE_LOW_LATENCY` (`1920` bytes = `10 ms`), triggering `290` buffer drops in ~20s against `40-299 ms` 2.4 GHz Wi-Fi jitter. Enabling `Audio FX = ON` disables low-latency (`1920 false`, `AudioFlinger` `FrmCnt=3848` = `80 ms`) and reduced drops (`57` mostly during startup/bursts at `10 Mbps`), though a continuous 20-minute human listening confirmation (`AUDIO STABILITY`) remains `PARTIAL` / pending user sign-off.
2. **Desktop Mode (`dollarkillerx/NexaDesk v0.1.48` vs. `RustDesk`):**
   - `dollarkillerx/NexaDesk` built cleanly in Rust (`NexaDesk.exe` NativeAOT + `nexa-agent.exe`) and connected over LAN TLS (`10.227.248.12:19443`) to `moto g34 5G` Chrome WebRTC (`2.2-194.6 Mbps @ ~58 fps` in SDR), but **failed on Windows HDR** (`capture.rs:205` captures `R16G16B16A16_FLOAT` while `gpu.rs:326-390` allocates `DXGI_FORMAT_B8G8R8A8_UNORM`, causing D3D11 `CopyResource` to encode `76.0 Kbps` solid black frames), has **no browser audio** (`<video muted>`), and offers **poor mobile touch-mouse ergonomics**.
   - `rustdesk/rustdesk` clean build stayed `BLOCKED` on deferred `vcpkg` / `Flutter` / `LLVM` SDKs (`rustdesk-server` OSS built & passed loopback smoke).

## Decision

1. **Maintain strict engine separation & process/IPC boundaries:**
   - Because Desktop candidates use `AGPL-3.0` / `AGPL-3.0-or-later` and Gaming engines use `GPL-3.0`, NexaDesk will keep engines isolated behind process/IPC boundaries and separate runtime processes rather than statically linking incompatible copyleft code.
2. **Gaming Mode — Accepted (`Sunshine` + `Moonlight` + `SDL3`, with `Alia5/VIIPER` target for Phase 3/5):**
   - Retain `SunshineStream/Sunshine` (`GPL-3.0-only`) + `moonlight-stream/moonlight-android` / `moonlight-qt` (`GPL-3.0`) + `libsdl-org/SDL` (`Zlib`) as the Gaming Mode foundation.
   - Recommend `Audio FX = ON`, `Balanced` pacing, `1080p`, and `10 Mbps` on 2.4 GHz Wi-Fi for Android clients.
   - Keep `ViGEmBus v1.22.0` (`BSD-3-Clause`, EOL) strictly as a Phase 2 test-only driver; migrate production virtual gamepad support to `Alia5/VIIPER` (`v0.9.0`, loopback-only `127.0.0.1`) in Phase 3/5 without making paid `Virtual HID Broker` (`libvirtualhid`) a silent dependency.
3. **Desktop Mode — Conditional (DO NOT stamp full acceptance without Phase 3 fixes):**
   - Browser-only `dollarkillerx/NexaDesk` cannot ship unmodified as the final Desktop client until Phase 3 resolves: (a) DXGI HDR `R16G16B16A16_FLOAT` -> BGRA tone-mapping/conversion in `gpu.rs`, (b) host->client desktop audio transport, and (c) usable touch/relative/trackpad mobile controls (or re-evaluates native `RustDesk` / dedicated Flutter/native viewer once disk/SDK budget is allocated).
4. **Controller Abstraction & macOS Deferral:**
   - Adopt `SDL3` (`Zlib`) + runtime capability probing on desktop; `macOS` Host and `MacBook` Client remain formally **DEFERRED** until Apple hardware is available.

## Consequences

- Phase 2 closeout records real hardware & network diagnostics honestly (`Gaming: PASS`, `Audio 20-min sustain: PARTIAL`, `Desktop LAN Viewer: PARTIAL / UX+HDR gaps documented`, `Firewall/Wi-Fi Security: PASS`, `macOS: DEFERRED`).
- Phase 3 architecture (`phase-3/native-host-manager` branched from `phase-2-frozen-2026-11-29`, implementing `crates/host-manager/`) operates under this conditional ADR boundary: Gaming (`Sunshine` + `Moonlight`) stays **Accepted** behind `GamingSunshineAdapter`, while Desktop (`dollarkillerx/NexaDesk` vs. `RustDesk`) remains **Conditional** behind `DesktopNexaAdapter` until HDR tone-mapping, desktop audio, and mobile input fixes are implemented and verified.
