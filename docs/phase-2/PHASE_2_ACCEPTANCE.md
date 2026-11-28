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
- [ ] Windows -> Android gaming LAN stream tested on real devices if available (`PARTIAL / PASS for video` — live `1080p hevc_nvenc` -> `moto g34 5G` `hevcDLowLat` up to `59.54 fps` verified; audio `BLOCKED` (`0` PC output devices) and gamepad passthrough `BLOCKED` (no controller/driver)).
- [ ] Desktop remote-control stream and actual input tested on available devices (`BLOCKED` — missing client device).
- [ ] macOS rows are tested on real supported macOS or explicitly marked not run/blocked (marked `NOT RUN — environment unavailable` in `ENGINE_POC_MATRIX.md`).

## Controller and haptics
- [x] Windows XInput-compatible detection checked (USB `Xbox 360 Controller` `0x045e:0x028e` verified via `scripts/phase2_sdl3_probe.c`: `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false` / `unsupported`; Sunshine host virtual controller passthrough still unapproved/`RESEARCH ONLY`).
- [ ] Generic HID mapping checked (**`BLOCKED`** — no hardware controller).
- [ ] Android USB controller checked (**`BLOCKED`** — no Android device / no controller).
- [ ] Android Bluetooth controller checked (**`BLOCKED`** — no Android device / no controller).
- [ ] macOS controller discovery checked where Mac exists (`NOT RUN — environment unavailable`).
- [ ] Hotplug/disconnect and stuck-input recovery tested (**`BLOCKED`**).
- [ ] Physical controller rumble tested end-to-end where supported (**`BLOCKED`**).
- [ ] Trigger haptics recorded separately (source-verified in SDL3/Moonlight/Sunshine; **hardware test `BLOCKED`**).
- [ ] Android phone-vibration fallback recorded separately (source-verified in `ControllerHandler.java`; **hardware test `BLOCKED`**).
- [x] Host-side virtual controller backend and license blockers documented (`Virtual HID Broker` paid/source-available vs. Windows EOL `ViGEmBus`, plus `Alia5/VIIPER` `v0.9.0` and `hifihedgehog/HIDMaestro` `v2.4.1` research — none installed; `pnputil` diff confirms 0 added drivers).

## Reporting and Git
- [x] `ENGINE_COMPATIBILITY_REPORT.md` complete (source/toolchain audit; hardware runtime `BLOCKED`/`NOT RUN`).
- [x] `UPSTREAM_BUILD_LOG.md` complete (clean clones `PASS`; builds `BLOCKED`/`NOT RUN` with exact prerequisites).
- [x] `CONTROLLER_HAPTICS_TEST_RESULTS.md` complete (source findings + `PAD-01`..`PAD-10` honestly marked `BLOCKED`/`NOT RUN`).
- [x] `ENGINE_SELECTION_DECISION.md` complete (provisional analysis only; final selection blocked on real builds/streams).
- [x] `PHASE_2_REPORT.md` complete.
- [x] `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `UPSTREAMS.md` updated.
- [x] Changes committed to Phase 2 feature branch (`phase-2/engine-poc`).
- [x] Changes pushed to correct `origin` if authenticated (`phase-2/engine-poc` pushed to `https://github.com/3435arun3435-boop/EpicsDisk.git`).
- [x] Remaining blockers clearly listed.
- [x] Phase 3 not started.

**Phase 2 status:** IN PROGRESS / BLOCKED (audit, license/SBOM inventory, preflight, and source analysis complete; unmodified builds, LAN streams, and physical controller tests blocked on missing toolchains, device hardware, and driver approval)
