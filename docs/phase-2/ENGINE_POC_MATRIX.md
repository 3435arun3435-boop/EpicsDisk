# Phase 2 Engine Compatibility & POC Matrix

Use this file as the evidence ledger. Replace `TBD` only with verified data.

## Repository candidates (verified `2026-11-28` from `.phase2-work/upstream/`)

| Candidate | Repository | Intended role | Tested release/tag | Commit SHA | Exact license | Clean build | Runtime POC | Decision |
|---|---|---|---|---|---|---|---|---|
| Existing NexaDesk | https://github.com/dollarkillerx/NexaDesk | Desktop control candidate / name collision | `v0.1.48` | `1aec0cbb244bdfe7c84bae6a32bf17a304156327` | `AGPL-3.0-or-later` (`LICENSE`); `third_party/dimpl` (`MIT OR Apache-2.0`) | `PASS` (Clippy `0`, Rust Release + NativeAOT `NexaDesk.exe` `PASS`, `cargo test --lib` `544/544` w/ `DEBUG=0`; `dotnet test` `374` pass / `1` fail / hang abort) | `PARTIAL` (2026-11-29: LAN TLS `10.227.248.12:19443` + Chrome WebRTC SDR `2.2-194.6 Mbps @ ~58 fps` `PASS`; fails Windows HDR black screen `76.0 Kbps`, no browser audio, hard mobile mouse) | Conditional desktop candidate; requires Phase 3 HDR tone-mapping, desktop audio & mobile touch-mouse overhaul |
| RustDesk | https://github.com/rustdesk/rustdesk | Desktop control candidate | `1.5.3` | `1210eb292c7b91b2435b7f53b5e4ae57a3805cca` | `AGPL-3.0` (`LICENCE`); `enigo` (`MIT`); 61 git forks | `BLOCKED` (`vcpkg`, `Flutter 3.24.5`, `LLVM` deferred) | `BLOCKED` | Provisional desktop candidate; requires deferred SDKs + build/LAN test |
| RustDesk Server OSS | https://github.com/rustdesk/rustdesk-server | Desktop ID/relay infrastructure | `1.1.16` (`Cargo.toml` `1.1.17`) | `680b60395ecf99a76f74a1d934e453bb6e5e0aa2` | `AGPL-3.0` (`LICENSE`) | `PASS` (`hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe` Release MSVC) | `PASS` (loopback `127.0.0.1` `21115`–`21119` + Ed25519 keygen) | Paired with RustDesk if selected |
| Sunshine | https://github.com/SunshineStream/Sunshine (`LizardByte/Sunshine` redirects) | Gaming host | Source HEAD `v2026.1128.53041`; prebuilt Lite binary `v2026.914.233613` (`63d35f70`) | `738edb646494753fed1a4e4155389ae8e6e11fba` (checkout) | `GPL-3.0-only` (`LICENSE`) + `NOTICE`; `Virtual HID Broker` separately licensed | `BLOCKED` (source build needs deferred `MSYS2 UCRT64`; prebuilt Lite ZIP SHA-256 verified) | `PASS` (Video `1080p hevc_nvenc` + `VB-CABLE` Opus 48 kHz audio + `ViGEmBus v1.22.0` USB OTG XInput gamepad `PASS` on `moto g34 5G`) | Provisional gaming host (video/KB/mouse/audio free; `ViGEmBus` Phase 2 test-only; Phase 3/5 target `Alia5/VIIPER`) |
| Moonlight Android | https://github.com/moonlight-stream/moonlight-android | Android gaming client | `v12.2` | `b48494cb96bff23d8886c4775cc4f39a1075495d` | `GPL-3.0` (`LICENSE.txt`) | `PASS` (`assembleNonRootDebug` `BUILD SUCCESSFUL` `app-nonRoot-debug.apk` `17.7 MB`) | `PASS` (`moto g34 5G` paired + `hevcDLowLat` `59.54 fps` + audio + USB OTG Xbox 360 gamepad `PASS`) | Provisional Android gaming client |
| Moonlight Qt | https://github.com/moonlight-stream/moonlight-qt | Desktop/macOS gaming client | `v6.2.0` + master | `a85f933ed0bcdefd47e70719a3b8d2f98b840897` | `GPL-3.0` (`LICENSE`); `h264bitstream` (`LGPL-2.1`) | `BLOCKED` (Win: `Qt 6.11` deferred; Mac: `NOT RUN`) | `NOT RUN` | Provisional macOS/desktop gaming client |
| SDL (SDL3) | https://github.com/libsdl-org/SDL | Controller discovery/input/rumble abstraction | `release-3.4.20` (`3.5.0` dev) | `b21ee37bbb6eeb37b76202403b7515e787d3a24a` | `Zlib` (`LICENSE.txt`); HIDAPI triple-licensed | `PASS` (CMake/Ninja/MSVC `568/568` targets; `ctest` `23/25`; Joystick `3/3`) | `PASS` (USB `Xbox 360 Controller` `0x045e:0x028e` probe + rumble `true`, trig `false`) | Recommended desktop gamepad capability layer |

## Host/client POC matrix

Legend: `PASS` = real test evidence; `PARTIAL` = subset verified cleanly with explicit remaining gaps; `FAIL` = attempted and failed; `BLOCKED` = missing dependency/permission/hardware; `NOT RUN` = not attempted. Never use PASS for a simulated test.

| Host | Client | Mode / engine | Build status | Real stream | Input | Audio | Controller | Rumble | Result / evidence |
|---|---|---|---|---|---|---|---|---|---|
| Windows 11 | Android | Gaming / Sunshine + Moonlight | `PARTIAL` (Sunshine Lite `v2026.914.233613` verified & Moonlight Android APK `PASS`; Sunshine source `BLOCKED` on MSYS2) | `PASS` (`1920x1080` `hevc_nvenc` + HDR->SDR tone-map -> `hevcDLowLat` `57-71 fps`) | `PASS` (pairing + active desktop session) | **`PARTIAL`** (`VB-CABLE` zero host errors; `Audio FX OFF` `10ms` = `290` drops vs `Audio FX ON` `80ms` = `57` drops @ `10 Mbps`; 3 reconnects OK; **20-min listen pending**) | **`PASS` (USB OTG XInput)** (`ViGEmBus v1.22.0` EOL user-approved; `Gamepad 0 will be Xbox 360 controller`; `USB\VID_045E&PID_028E\01` `Status: OK`; `SDL3` `XInput#0` + user gameplay `"working perfect"`; BT/DualSense/Generic HID `BLOCKED`) | `PARTIAL / PASS` (`SDL_RumbleGamepad` `Rumble Pulse: true` + `"working perfect"`; `CAP_TRIGGER_RUMBLE: false`) | Verified live LAN stream (`Private` `Jio fiber 5G 182` WPA2-Personal, `Public` Sunshine firewall rules removed) between Win11 `10.227.248.12` and `moto g34 5G` (`10.227.248.32`) |
| Windows 11 | Android | Desktop / RustDesk vs. NexaDesk QUIC | `PASS` / `BLOCKED` (`NexaDesk` Release + NativeAOT `PASS`; `RustDesk` blocked on `vcpkg`/`Flutter`) | `PARTIAL` (Chrome WebRTC SDR `2.2-194.6 Mbps @ ~58 fps`; **HDR FAIL** `76 Kbps` black screen) | `PARTIAL` (touch mouse awkward; `DESK-05..06` `NOT RUN`) | `FAIL` (browser viewer `<video muted>`, no audio upstream) | N/A | N/A | Live `nexa-agent.exe` (`10.227.248.12:19443` `LocalSubnet`, TLS SHA-256 verified) POC exposed HDR `gpu.rs` format bug, missing audio & hard mobile mouse UX |
| Windows 11 | macOS | Desktop / RustDesk vs. NexaDesk QUIC | `PASS` / `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | N/A | `NexaDesk` Windows host built cleanly; no macOS client available (`environment unavailable`) |
| Windows 11 | macOS | Gaming / Sunshine + Moonlight Qt | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | Qt `6.11` deferred + no macOS client available |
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
| Build reproducibility | `PARTIAL` (`cargo`/`NativeAOT` `PASS`; `.NET` test hang) | `BLOCKED` (deferred SDKs) | `PARTIAL` (`moonlight-android` `PASS`; Sunshine MSYS2 deferred) |
| Maintenance/update burden | Audited: self-contained workspace (`0` git forks) | Audited: high (`61` git forks + custom Flutter/vcpkg pins) | Audited: moderate (`package-lock.cmake` / Gradle / `setup-deps`) |

## Decision rule

- Prefer proven end-to-end behavior over repository popularity.
- Prefer maintained, reproducible, secure and license-compatible options.
- Keep Desktop Mode and Gaming Mode engines separate if that is the simplest reliable design.
- Do not select a paid or end-of-life host driver as a mandatory part of the open-source baseline.
- Explicitly document platform limitations.
