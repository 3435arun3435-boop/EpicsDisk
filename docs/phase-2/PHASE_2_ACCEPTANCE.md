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
- [x] Windows -> Android gaming LAN stream tested on real devices if available (`PASS` — live `1080p hevc_nvenc` -> `moto g34 5G` `hevcDLowLat` up to `59.54 fps`, `VB-CABLE` `virtual_sink` Opus 48 kHz audio `PASS`, and USB OTG XInput gamepad via `ViGEmBus v1.22.0` + `SDL3` + gameplay `PASS`).
- [ ] Desktop remote-control stream and actual input tested on available devices (`NOT RUN` — `dollarkillerx/NexaDesk` Release + loopback `nexa-agent.exe` `GPU H.264 4K120` verified; client-to-host LAN/web viewer session next).
- [ ] macOS rows are tested on real supported macOS or explicitly marked not run/blocked (`Hardware unavailable — Deferred`; marked `NOT RUN — environment unavailable` in `ENGINE_POC_MATRIX.md`).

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
- [ ] `ENGINE_SELECTION_DECISION.md` complete (provisional analysis complete; final acceptance gated on live `dollarkillerx/NexaDesk` viewer session & `ADR-0003` finalization).
- [x] `PHASE_2_REPORT.md` complete.
- [x] `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `UPSTREAMS.md` updated.
- [x] Changes committed to Phase 2 feature branch (`phase-2/engine-poc`).
- [x] Changes pushed to correct `origin` if authenticated (`phase-2/engine-poc` pushed to `https://github.com/3435arun3435-boop/EpicsDisk.git`).
- [x] Remaining blockers clearly listed.
- [x] Phase 3 not started.

**Phase 2 status:** IN PROGRESS (~84%) — Gaming LAN video + VB-CABLE audio + Android USB OTG XInput gamepad (`ViGEmBus` + `SDL3` + live game) verified `PASS`; live `dollarkillerx/NexaDesk` desktop viewer session, remaining controller cases (`PAD-01`, `PAD-03`, `PAD-04`, `PAD-08`..`PAD-10`), `Public` firewall rule cleanup, formal `ADR-0003` sign-off, and macOS formal deferral closeout remain.
