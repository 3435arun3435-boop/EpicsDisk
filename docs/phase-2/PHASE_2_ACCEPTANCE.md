# Phase 2 Acceptance Checklist

Phase 2 must not be marked complete until evidence is attached to every applicable item.

## Governance and safety
- [x] Phase 1 report and acceptance gate verified (`docs/phase-1/PHASE_1_REPORT.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md`).
- [x] Correct GitHub origin verified (`https://github.com/3435arun3435-boop/EpicsDisk.git`); no duplicate repository created.
- [x] No force-push, reset, clean or destructive history rewrite.
- [x] All 7 upstream clones are separate under `.phase2-work/upstream/` (gitignored) and pinned to inspected SHAs.
- [ ] Upstream source was built unmodified before modifications (`PARTIAL` — `SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk` Release + NativeAOT, and `moonlight-android` APK built clean; `rustdesk`, `Sunshine` source, and `Moonlight Qt` blocked on deferred SDKs).
- [x] No paid/EOL driver installed without explicit approval.
- [x] Third-party license and notices inventory updated (`compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/`).

## Engine POCs
- [x] Existing NexaDesk project audited and clean-build outcome recorded (`cargo clippy` `PASS`, Rust Release + NativeAOT `NexaDesk.exe` `PASS`, `cargo test --lib` `544/544` w/ `CARGO_PROFILE_TEST_DEBUG=0`; `dotnet test` `374` pass / `1` fail / hang abort).
- [ ] RustDesk audited and clean-build outcome recorded (source/license/deps audited; **clean build `BLOCKED`**, `vcpkg`/`Flutter`/`LLVM` deferred).
- [x] RustDesk Server OSS audited; local POC result recorded (`cargo build --release --all-features` MSVC + `127.0.0.1` loopback `hbbs`/`hbbr` smoke **PASS**; relay stream `NOT RUN`).
- [x] Sunshine Windows build/run outcome recorded (prebuilt `v2026.914.233613` Lite SHA-256 + `localhost:47990` smoke + Windows->Android `1080p hevc_nvenc` video stream `PASS`; **source build `BLOCKED`** on deferred MSYS2 UCRT64; audio/gamepad `BLOCKED`).
- [x] Moonlight Android clean-build outcome recorded (`assembleNonRootDebug` **PASS**: `app-nonRoot-debug.apk` `17,710,517` bytes via AGP `9.4.0` + `platforms/android-37.0` + `ndk/29.0.14206865`; installed & streamed on `moto g34 5G` Android `15`).
- [ ] Moonlight Qt build outcome recorded where toolchain exists (source audited; **Win `BLOCKED`**, `Qt 6.11` deferred; **Mac `NOT RUN`**).
- [x] Windows -> Android gaming LAN stream tested on real devices if available (`PARTIAL / PASS` — live `1080p hevc_nvenc` -> `moto g34 5G` `hevcDLowLat` `57-71 fps`, `VB-CABLE` `virtual_sink` Opus 48 kHz audio + Audio FX A/B diagnostic (`290` drops `10ms` lowLatency vs `57` drops `Audio FX ON` at `10 Mbps`) + 3 reconnects + USB OTG XInput gamepad via `ViGEmBus v1.22.0` + `SDL3` + gameplay `PASS`; **20-minute continuous audible stability check remains `PARTIAL` / pending user listen**)
- [ ] Desktop remote-control stream and actual input tested on available devices (`PARTIAL` — `dollarkillerx/NexaDesk` LAN Chrome WebRTC connected to `10.227.248.12:19443`, TLS SHA-256 verified, SDR streamed `2.2-194.6 Mbps @ ~58 fps`; failed Windows HDR black screen `76.0 Kbps` due to `gpu.rs` format mismatch, no browser audio upstream, poor mobile touch-mouse UX; `DESK-05..06` `NOT RUN`)
- [ ] macOS rows are tested on real supported macOS or explicitly marked not run/blocked (`DEFERRED` — macOS Host & MacBook Client formally deferred due to unavailable Apple hardware; marked `NOT RUN — environment unavailable` in `ENGINE_POC_MATRIX.md`)

## Controller and haptics
- [x] Windows XInput-compatible detection checked (USB `Xbox 360 Controller` `0x045e:0x028e` verified locally via `scripts/phase2_sdl3_probe.c` `PAD-07`, plus `ViGEmBus v1.22.0` virtual `USB\VID_045E&PID_028E\01` verified live in `PAD-02`).
- [ ] Generic HID mapping checked (**`BLOCKED`** — awaiting physical Generic HID controller).
- [x] Android USB controller checked (**`PASS` (`PAD-02`, `2026-11-29`)** — physical XInput controller connected to `moto g34 5G` via USB OTG -> `Moonlight` -> `Sunshine` -> `ViGEmBus v1.22.0` -> `USB\VID_045E&PID_028E\01` `Status: OK` -> `SDL3` `testcontroller.exe` `XInput#0` + user gameplay `"working perfect"`).
- [ ] Android Bluetooth controller checked (**`BLOCKED`** — awaiting Bluetooth controller pairing test on `moto g34 5G`).
- [ ] macOS controller discovery checked where Mac exists (`NOT RUN — environment unavailable`).
- [ ] Hotplug/disconnect and stuck-input recovery tested (**`BLOCKED`** — explicit mid-session unplug test `PAD-10` pending).
- [ ] Physical controller rumble tested end-to-end where supported (**`PARTIAL / PASS`** — `SDL_RumbleGamepad` `Rumble Pulse: true` verified on PC `ViGEmBus` target during active stream and user confirmed `"working perfect"` in gameplay; trigger haptics `false` for `x360`; full DualSense/Xbox Series rumble matrix still open).
- [ ] Trigger haptics recorded separately (source-verified in SDL3/Moonlight/Sunshine; hardware check returned `Cap Trig Rumble=false` / `unsupported` on Xbox 360 `0x045e:0x028e`; Xbox One/Series & DualSense hardware triggers `BLOCKED`).
- [ ] Android phone-vibration fallback recorded separately (source-verified in `ControllerHandler.java`; **hardware test `NOT RUN`**).
- [x] Host-side virtual controller backend and license blockers documented (`Virtual HID Broker` paid/source-available vs. EOL `ViGEmBus`, `Alia5/VIIPER` `v0.9.0`, `HIDMaestro` `v2.4.1`; `ViGEmBus v1.22.0` explicitly user-approved & installed `2026-11-28` for Phase 2 testing only, while `Alia5/VIIPER` remains Phase 3/5 open-source target).

## Reporting and Git
- [x] `ENGINE_COMPATIBILITY_REPORT.md` complete (source/toolchain audit complete).
- [x] `UPSTREAM_BUILD_LOG.md` complete (clean builds `SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk`, `moonlight-android` `PASS`; deferred SDK builds marked `BLOCKED`).
- [x] `CONTROLLER_HAPTICS_TEST_RESULTS.md` complete (source findings + `PAD-02` & `PAD-07` `PASS`, remaining rows honestly `BLOCKED`/`NOT RUN`).
- [x] `ENGINE_SELECTION_DECISION.md` complete (`Gaming`: Accepted `Sunshine`+`Moonlight`; `Desktop`: Conditional/Deferred with HDR, browser audio & mobile UX blockers recorded; `ADR-0003` updated to `Conditional`).
- [x] `PHASE_2_REPORT.md`, `AUDIO_STABILITY_REPORT.md`, `DESKTOP_VIEWER_POC_REPORT.md`, `SECURITY_AUDIT_2026-11-29.md` complete.
- [x] `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `UPSTREAMS.md` updated.
- [x] Changes committed to Phase 2 closeout branch (`phase-2/final-poc-closeout`, branched from `phase-2/engine-poc` `0145b3a`).
- [x] Changes pushed to correct `origin` (`https://github.com/3435arun3435-boop/EpicsDisk.git`).
- [x] Remaining blockers clearly listed (20-min audio listening confirmation, `DESK-05..06`, Windows HDR/audio desktop fixes, Bluetooth/DualSense/Generic HID controller matrix `PAD-01/03/04/08/09/10`, macOS deferred).
- [x] Phase 3 not started (placeholder directories untouched; 10-point Phase 3 readiness plan prepared).

**Phase 2 status:** CLOSEOUT (`PARTIAL` on Desktop Viewer & 20-min Audio Sustain; Security Hardening & Gaming LAN Video/Controller POC `PASS`; Ready for Phase 3 Planning with documented conditional Desktop & Audio carry-overs)
