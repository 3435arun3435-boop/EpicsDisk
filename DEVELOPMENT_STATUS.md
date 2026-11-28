# Development Status

**Project:** NexaDesk (working title; active GitHub development remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`; planned public product slug: `nexadesk-personal-control`)  
**Current phase:** Phase 1 — Foundation & repository governance (closed locally and pushed to `origin/main`; transitioning to Phase 2)  
**Status:** Phase 1 documentation, upstream baseline, and push to `origin/main` complete; Phase 2 starting on `phase-2/engine-poc`  
**Last updated:** 2026-11-28

## Completed in Phase 1

- [x] Confirmed Windows 11 and macOS host scope, plus Android and macOS client scope.
- [x] Confirmed open-source hybrid integration strategy with separated Desktop Mode and Gaming Mode engines.
- [x] Defined seven development phases and exit gates.
- [x] Created repository scaffold, PR/issue templates, and governance documentation.
- [x] Documented Desktop Mode (RustDesk vs. `dollarkillerx/NexaDesk` Phase 2 comparison) and Gaming Mode (Sunshine + Moonlight) separation across `README.md`, `FINAL_ARCHITECTURE.md`, `ADR-0001`, `UPSTREAMS.md`, and `engines/README.md`.
- [x] Documented automatic device/session detection precedence and manual override.
- [x] Added Xbox/XInput-compatible, PlayStation-compatible, and generic HID controller discovery, hot-plug, dead-zone, calibration, capability probing, and haptics separation requirements in `controllers/CONTROLLER_AND_HAPTICS_SPEC.md`.
- [x] Verified upstream repository canonical URLs, default branches, latest release tags, HEAD commit SHAs, build documentation links, and root license/notice files as of `2026-11-28` without copying or compiling upstream source.
- [x] Recorded Sunshine's canonical repository move (`LizardByte/Sunshine` -> `SunshineStream/Sunshine`) and its macOS/Windows `Virtual HID Broker` vs. EOL `ViGEmBus` host driver constraints.
- [x] Recorded the existing public `dollarkillerx/NexaDesk` name collision and `nexadesk-personal-control` slug decision.
- [x] Validated all internal Markdown links (0 broken links) and scanned tracked files for secrets/PII (0 findings).
- [x] Preserved original local Git history (`e5eb85f`, `fc0db78`, `190d029`) and recorded Phase 1 audit results in `docs/phase-1/PHASE_1_REPORT.md`.
- [x] Configured user-specified GitHub remote (`https://github.com/3435arun3435-boop/EpicsDisk.git`), merged initial remote commit (`7d074b0`) without rewriting history (`4067a7d`), and pushed `main` via Git Credential Manager.

## Pending / optional setup on the user's Windows machine

- [ ] Optional: install GitHub CLI (`winget install --id GitHub.cli -e --source winget`) and sign in (`gh auth login`) if `gh` automation is desired.
- [ ] Phase 2 toolchain installation (only install required SDKs/compilers for builds you choose to run locally): Rust/Cargo, MSVC C++ Build Tools, CMake, Ninja, .NET SDK, Android Studio + SDK + NDK, Qt 6.11+, and physical Xbox/HID controllers.

## Not implemented (intentionally deferred to Phases 2–7)

- [ ] RustDesk / `dollarkillerx/NexaDesk` / Sunshine / Moonlight build and integration proof-of-concepts.
- [ ] Windows or macOS screen capture, audio capture, or live video streaming.
- [ ] Android or macOS client applications.
- [ ] Gamepad enumeration, input injection, dead-zone processing, and physical controller rumble tests.
- [ ] Internet relay or control-plane deployment.

## Environment limitations

Phase 1 verification was executed on a Windows environment (`git version 2.55.0.windows.5`, PowerShell, Python 3.12, Node.js). GitHub CLI (`gh`), Rust (`cargo`), Qt/MSVC C++ build tools, Android Studio/NDK, macOS Xcode, and physical game controllers were not installed or connected in this Phase 1 session. Native compilation, Windows/macOS/Android runtime APIs, and physical controller vibration remain unverified until Phases 2–5 on target hardware.

## Phase 1 completion gate

Phase 1 exit criteria are complete on `main` and pushed to `https://github.com/3435arun3435-boop/EpicsDisk.git` (with `gh` CLI remaining optional because HTTPS push succeeded via Git Credential Manager). Phase 2 begins on branch `phase-2/engine-poc`.
