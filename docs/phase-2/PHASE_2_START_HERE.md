# Phase 2 — Start Here

**Phase:** 2 of 7  
**Name:** Open-Source Engine Audit & Proof of Concept (POC)  
**Goal:** Prove which upstream engines can actually build and work on the intended host/client combinations before NexaDesk starts deep integration.

## Before you start

1. Open the existing NexaDesk repository root in Google Antigravity. Do not create a second project folder.
2. Read `DEVELOPMENT_STATUS.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md`, and `docs/phase-1/PHASE_1_ANTIGRAVITY_TASK.md`.
3. Check whether Phase 1 has an accepted `PHASE_1_REPORT.md`, the GitHub remote points to the intended NexaDesk repository, and the latest local commits are pushed.
4. If any Phase 1 exit-gate item is missing, complete only the missing Phase 1 closeout work first. Do not claim Phase 1 is complete without evidence. Do not overwrite or discard local changes.
5. Run `scripts/phase2_preflight.ps1` from PowerShell. This script only inspects the machine; it does not install software or change system settings.

## What you may need on the development machines

- Windows 11 PC with current GPU driver; the user previously reported an Intel Core i7-4790S, GTX 1650 and 16 GB RAM, but the preflight must verify the actual current machine.
- Git for Windows and GitHub CLI (Phase 1 setup).
- Android Studio + Android SDK + Android NDK + a physical Android phone to build/install Moonlight Android. Moonlight upstream documents Android Studio and NDK as build prerequisites.
- A physical Xbox / XInput-compatible controller, preferably USB and Bluetooth capable, plus USB cable or Bluetooth pairing. This is required for real controller acceptance; simulated input is not enough.
- A real Mac with supported macOS and Xcode for macOS builds. If none is available, Mac tests must remain blocked/not run.
- Moonlight Qt current README lists Qt 6.11+ and Visual Studio 2026 for Windows builds, and Qt 6.11+ with Xcode 15+ for macOS builds. Check the exact pinned release before installing these large toolchains.
- Do not install optional virtual gamepad drivers merely to pass a test. Obtain explicit approval first.

## What Phase 2 will prove

- Existing public `dollarkillerx/NexaDesk` vs RustDesk as the Desktop Mode base.
- RustDesk Server OSS build/deployment fit for Desktop Mode.
- Sunshine as the Windows gaming host.
- Moonlight Android as the Android gaming client.
- Moonlight Qt as the macOS gaming client.
- SDL3 / Windows XInput / Android InputDevice / Apple GameController for controller discovery, normalization, rumble and trigger haptics.
- Whether Sunshine's host-side virtual gamepad requirements are compatible with the project's open-source / no-required-paid-component policy.
- Actual Windows, Android and macOS compatibility based on available physical test systems.

## Important machine constraints

- The current project workspace is expected to be developed on Windows 11.
- If the available Mac test machine is an older macOS release, do not assume current Sunshine binaries support it. Check the upstream version's current requirements and report the exact result.
- Sunshine documentation has changed and can be inconsistent across the getting-started, troubleshooting and release documentation. A current getting-started page says macOS gamepads are not supported and describes ViGEmBus for Windows; another current troubleshooting result describes a separately licensed Virtual HID Broker and a limited ViGEmBus fallback. Resolve this against the exact tag/commit being tested. Do not silently install a paid or end-of-life driver as the open-source baseline.
- Moonlight Android has settings for automatic gamepad presence detection and phone-vibration fallback. Phone vibration is not the same as physical controller rumble. Report them separately.
- macOS controller haptics and SDL rumble capabilities must be queried at runtime; do not infer them from a marketing name.

## Execution order

1. Phase 1 gate and environment preflight.
2. Upstream repository and license audit.
3. Clean, unmodified Windows builds / launch tests for available projects.
4. Android Moonlight build / install / controller tests if Android Studio + SDK + NDK + physical device are available.
5. macOS tests only on a real Mac with a supported OS and Xcode; otherwise mark `NOT RUN — environment unavailable`.
6. LAN end-to-end POCs: Windows RustDesk host -> available client; Windows Sunshine host -> Android Moonlight client.
7. Controller and haptics test matrix with real physical hardware.
8. Select desktop engine and gaming engine with evidence; create ADR updates.
9. Update reports, Git commit and push to the configured origin if authentication and remote are correct.

## Do not do in Phase 2

- Do not build the final NexaDesk UI.
- Do not merge upstream engines into the production application.
- Do not alter upstream source before the clean-build baseline is recorded.
- Do not install kernel drivers, virtual HID drivers, services or firewall rules without the user's explicit approval.
- Do not disable Windows Defender, macOS security controls or OS permission protections.
- Do not claim streaming, controller detection, rumble, trigger haptics or a platform is supported unless it was tested and evidenced.
- Do not start Phase 3.

## Expected deliverables

- `docs/phase-2/PHASE_2_REPORT.md`
- `docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`
- `docs/phase-2/UPSTREAM_BUILD_LOG.md`
- `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md`
- `docs/phase-2/ENGINE_SELECTION_DECISION.md`
- `docs/phase-2/PHASE_2_ACCEPTANCE.md`
- `compliance/THIRD_PARTY_LICENSE_AUDIT.md`
- `compliance/SBOM/` or a documented SBOM generation plan
- updated `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `UPSTREAMS.md`

**Exit rule:** Phase 2 is complete only when reproducible build records and real end-to-end evidence exist for every combination being claimed as supported. Everything else must be marked unsupported, blocked or not tested.
