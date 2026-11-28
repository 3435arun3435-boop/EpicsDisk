# Development Status

**Project:** NexaDesk (working title; active GitHub development remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`; planned public product slug: `nexadesk-personal-control`)  
**Current phase:** Phase 2 — Open-Source Engine Audit & Proof of Concept (`phase-2/engine-poc` branch; Phase 1 closed on `main`)  
**Status:** Phase 2 preflight, 7 unmodified upstream clones, source/controller/license audits, and manifest SBOM complete; source builds, LAN streaming POCs, and physical controller tests `BLOCKED` / `NOT RUN` pending local toolchains, hardware, and driver approval  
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

## Phase 2 progress & blockers (`2026-11-28`)

- [x] Integrated Phase 2 starter kit (`docs/phase-2/*`, `scripts/phase2_preflight.ps1`, `artifacts/phase-2/.gitkeep`).
- [x] Ran `scripts/phase2_preflight.ps1` on Windows 11 Pro (`i7-4790S`, `GTX 1650`, `15.8 GB` RAM) without modifying system settings.
- [x] Cloned all 7 upstream repositories unmodified into `.phase2-work/upstream/` (gitignored) and recorded tested SHAs in `UPSTREAMS.md`.
- [x] Completed source-level compatibility, controller/haptics, and third-party license/manifest SBOM audits (`docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `CONTROLLER_HAPTICS_TEST_RESULTS.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/upstream-manifests-inventory.json`).
- [x] Created provisional `ENGINE_SELECTION_DECISION.md` and `docs/decisions/ADR-0003-engine-selection.md` (not finalized pending real builds/tests).
- [ ] Unmodified upstream builds (`BLOCKED`: missing Rust/Cargo, MSVC VS Build Tools, CMake/Ninja, `.NET 10`, `vcpkg`, `Flutter`, `Qt 6.11+`, JDK 17 / Android SDK / NDK).
- [ ] Windows Sunshine install + Android Moonlight LAN stream (`BLOCKED`: requires user approval for Sunshine service/firewall/virtual-gamepad policy and physical Android phone).
- [ ] Real controller detection, XInput/HID mapping, rumble, trigger haptics, and phone fallback (`BLOCKED`: no physical controller or Android device attached).
- [ ] macOS host/client POCs (`NOT RUN — environment unavailable`: no Mac host available).

## Environment limitations

Phase 1 and Phase 2 audits were executed on Windows 11 Pro (`Build 22621`, `git version 2.55.0.windows.5`, `Python 3.12.10`, `Node.js v24.20.0`, `Java 1.8.0_251`). GitHub CLI (`gh`), Rust (`rustc`/`cargo`), MSVC Build Tools (`vswhere`), `cmake`, `ninja`, `dotnet`, `vcpkg`, `flutter`, `qmake`, `adb`/Android Studio/SDK/NDK, macOS/Xcode, and physical game controllers are not present in this environment. Native compilation, Android/macOS runtime APIs, and physical controller vibration remain unverified until missing toolchains and hardware are supplied.

## Phase 2 completion gate

Phase 2 remains **IN PROGRESS / BLOCKED** until missing toolchains, user-approved host installers/driver policy, Android/controller hardware (and Mac access if targeted) are available to turn `BLOCKED` / `NOT RUN` rows in `docs/phase-2/ENGINE_POC_MATRIX.md` and `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md` into verified real-hardware evidence. **Phase 3 must not start automatically.**
