# Phase 2 Engine Compatibility & POC Matrix

Use this file as the evidence ledger. Replace `TBD` only with verified data.

## Repository candidates (verified `2026-11-28` from `.phase2-work/upstream/`)

| Candidate | Repository | Intended role | Tested release/tag | Commit SHA | Exact license | Clean build | Runtime POC | Decision |
|---|---|---|---|---|---|---|---|---|
| Existing NexaDesk | https://github.com/dollarkillerx/NexaDesk | Desktop control candidate / name collision | `v0.1.48` | `1aec0cbb244bdfe7c84bae6a32bf17a304156327` | `AGPL-3.0-or-later` (`LICENSE`); `third_party/dimpl` (`MIT OR Apache-2.0`) | `BLOCKED` (missing `cargo`, `cmake`, `vswhere`, `dotnet`) | `BLOCKED` | Provisional desktop candidate; requires Phase 2 build/LAN test |
| RustDesk | https://github.com/rustdesk/rustdesk | Desktop control candidate | `1.5.3` | `1210eb292c7b91b2435b7f53b5e4ae57a3805cca` | `AGPL-3.0` (`LICENCE`); `enigo` (`MIT`); 61 git forks | `BLOCKED` (missing `cargo`, `vcpkg`, `vswhere`, `cmake`, `flutter`) | `BLOCKED` | Provisional desktop candidate; requires Phase 2 build/LAN test |
| RustDesk Server OSS | https://github.com/rustdesk/rustdesk-server | Desktop ID/relay infrastructure | `1.1.16` (`Cargo.toml` `1.1.17`) | `680b60395ecf99a76f74a1d934e453bb6e5e0aa2` | `AGPL-3.0` (`LICENSE`) | `BLOCKED` (missing `cargo`) | `NOT RUN` | Paired with RustDesk if selected |
| Sunshine | https://github.com/SunshineStream/Sunshine (`LizardByte/Sunshine` redirects) | Gaming host | `v2026.914.233613` (HEAD tag `v2026.1128.53041`) | `738edb646494753fed1a4e4155389ae8e6e11fba` | `GPL-3.0-only` (`LICENSE`) + `NOTICE`; `Virtual HID Broker` separately licensed | `BLOCKED` (missing `cmake`, `ninja`, MSYS2 UCRT64; installer requires approval) | `NOT RUN` | Provisional gaming host (video/KB/mouse free; gamepad driver blocker noted) |
| Moonlight Android | https://github.com/moonlight-stream/moonlight-android | Android gaming client | `v12.2` | `b48494cb96bff23d8886c4775cc4f39a1075495d` | `GPL-3.0` (`LICENSE.txt`) | `BLOCKED` (missing JDK 17, Android SDK 37, NDK `29.0.14206865`) | `BLOCKED` (no `adb` / device) | Provisional Android gaming client |
| Moonlight Qt | https://github.com/moonlight-stream/moonlight-qt | Desktop/macOS gaming client | `v6.2.0` + master | `a85f933ed0bcdefd47e70719a3b8d2f98b840897` | `GPL-3.0` (`LICENSE`); `h264bitstream` (`LGPL-2.1`) | `BLOCKED` (Win: missing Qt 6.11/MSVC; Mac: `NOT RUN`) | `NOT RUN` | Provisional macOS/desktop gaming client |
| SDL (SDL3) | https://github.com/libsdl-org/SDL | Controller discovery/input/rumble abstraction | `release-3.4.20` (`3.5.0` dev) | `b21ee37bbb6eeb37b76202403b7515e787d3a24a` | `Zlib` (`LICENSE.txt`); HIDAPI triple-licensed | `BLOCKED` (missing `cmake`, MSVC/Clang) | `BLOCKED` (no controller connected) | Recommended desktop gamepad capability layer |

## Host/client POC matrix

Legend: `PASS` = real test evidence; `FAIL` = attempted and failed; `BLOCKED` = missing dependency/permission/hardware; `NOT RUN` = not attempted. Never use PASS for a simulated test.

| Host | Client | Mode / engine | Build status | Real stream | Input | Audio | Controller | Rumble | Result / evidence |
|---|---|---|---|---|---|---|---|---|---|
| Windows 11 | Android | Gaming / Sunshine + Moonlight | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `BLOCKED` | `BLOCKED` | Missing Sunshine approval/install, Android SDK/NDK, Android phone, and controller |
| Windows 11 | Android | Desktop / RustDesk vs. NexaDesk QUIC | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | N/A | Missing Rust/MSVC/vcpkg/Flutter/Android SDK toolchains |
| Windows 11 | macOS | Desktop / RustDesk vs. NexaDesk QUIC | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | N/A | Missing toolchains + no macOS client available (`environment unavailable`) |
| Windows 11 | macOS | Gaming / Sunshine + Moonlight Qt | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | Missing toolchains + no macOS host/client available |
| macOS supported version | Android | Desktop / RustDesk vs. NexaDesk QUIC | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | N/A | `NOT RUN — environment unavailable` (no Mac available) |
| macOS supported version | Android | Gaming / Sunshine + Moonlight | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN — environment unavailable` (also requires paid `Virtual HID Broker` for gamepads on macOS 15+) |
| macOS supported version | macOS | Desktop / RustDesk vs. NexaDesk QUIC | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | N/A | `NOT RUN — environment unavailable` |
| macOS supported version | macOS | Gaming / Sunshine + Moonlight Qt | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN — environment unavailable` |

## Comparison criteria

Per matrix rule (`Score 0–5 only after evidence exists`), runtime/build performance criteria remain `TBD` until real builds and streams run; source-audited architectural observations are summarized in [ENGINE_COMPATIBILITY_REPORT.md](ENGINE_COMPATIBILITY_REPORT.md) and [ENGINE_SELECTION_DECISION.md](ENGINE_SELECTION_DECISION.md).

| Criterion | Existing NexaDesk | RustDesk | Sunshine + Moonlight |
|---|---:|---:|---:|
| Windows host maturity | TBD (source present; unbuilt) | TBD (source present; unbuilt) | TBD (unbuilt; official binaries exist) |
| macOS host maturity | TBD (no Mac available) | TBD (no Mac available) | TBD (no Mac; macOS 15+ & paid HID broker for gamepads) |
| Android client maturity | N/A (browser-only, no native Android app, no browser audio) | TBD (Flutter Android source present) | TBD (native Java/NDK Android source present) |
| macOS client maturity | TBD (no Mac available) | TBD (no Mac available) | TBD (no Mac available) |
| Desktop control completeness | TBD | TBD | N/A (gaming-first; desktop cursor mode secondary) |
| Gaming latency/quality | TBD (mouse lock + FEC only; no gamepad) | N/A | TBD |
| File transfer / clipboard | TBD | TBD | N/A |
| Gamepad passthrough | 0 (not implemented in source) | 0 (not implemented in source) | TBD (blocked by host HID driver policy/testing) |
| Rumble feedback | 0 (not implemented in source) | 0 (not implemented in source) | TBD (source supports dual motor + trigger rumble; host driver gated) |
| Self-hosted connectivity | TBD (`nexa-signal`) | TBD (`rustdesk-server`) | TBD (LAN / private VPN first) |
| Integration boundary quality | Audited: clean C ABI + named pipe IPC (`crates/nexa-client/src/abi.rs`) | Audited: heavy Flutter/Rust bridge + 61 git forks; prefer process/IPC boundary | Audited: native protocols (`moonlight-common-c` + Sunshine Web UI/IPC) |
| License / dependency compliance | Audited (`AGPL-3.0-or-later`; 372 crates) | Audited (`AGPL-3.0`; 1,026 crates + vcpkg) | Audited (`GPL-3.0`; `Virtual HID Broker` paid/source-available) |
| Build reproducibility | `BLOCKED` (toolchains absent) | `BLOCKED` (toolchains absent) | `BLOCKED` (toolchains absent) |
| Maintenance/update burden | Audited: self-contained workspace (`0` git forks) | Audited: high (`61` git forks + custom Flutter/vcpkg pins) | Audited: moderate (`package-lock.cmake` / Gradle / `setup-deps`) |

## Decision rule

- Prefer proven end-to-end behavior over repository popularity.
- Prefer maintained, reproducible, secure and license-compatible options.
- Keep Desktop Mode and Gaming Mode engines separate if that is the simplest reliable design.
- Do not select a paid or end-of-life host driver as a mandatory part of the open-source baseline.
- Explicitly document platform limitations.
