# Phase 2 — Open-Source Engine Audit & Proof of Concept

Start with [PHASE_2_START_HERE.md](PHASE_2_START_HERE.md), then give Google Antigravity [PHASE_2_ANTIGRAVITY_TASK.md](PHASE_2_ANTIGRAVITY_TASK.md).

Evidence templates:
- [Engine POC Matrix](ENGINE_POC_MATRIX.md)
- [Controller & Haptics Test Plan](CONTROLLER_HAPTICS_TEST_PLAN.md)
- [Upstream Build Log Template](UPSTREAM_BUILD_LOG_TEMPLATE.md)
- [Phase 2 Acceptance](PHASE_2_ACCEPTANCE.md)

## Objective
Prove which upstream projects build and work on the target OS/device combinations before deeper NexaDesk integration is designed.

## Initial upstream shortlist
- Existing project/name overlap candidate: https://github.com/dollarkillerx/NexaDesk
- RustDesk: https://github.com/rustdesk/rustdesk
- RustDesk Server OSS: https://github.com/rustdesk/rustdesk-server
- Sunshine: https://github.com/LizardByte/Sunshine
- Moonlight Android: https://github.com/moonlight-stream/moonlight-android
- Moonlight Qt: https://github.com/moonlight-stream/moonlight-qt
- SDL: https://github.com/libsdl-org/SDL

## Non-negotiable constraints
- Build unmodified upstream first.
- Pin exact commit SHAs.
- Keep upstream clones outside the production source tree during the POC.
- Do not install drivers, services or firewall rules without explicit user approval.
- No mandatory paid driver in the open-source baseline.
- Report physical controller rumble separately from phone haptic fallback.
- No Phase 3 work until Phase 2 acceptance is reviewed.

## Current upstream build notes (verify again at the tested tag)

- Moonlight Android's current README requires Android Studio and the Android NDK, submodules and an NDK path in `local.properties`.
- Moonlight Qt's current README lists Qt 6.11+ and Visual Studio 2026 for Windows; Qt 6.11+ and Xcode 15+ for macOS. Treat these as current upstream requirements, not timeless requirements.
- Sunshine's current getting-started page reports that macOS gamepads are not currently supported and describes ViGEmBus for Windows virtual gamepads. Its troubleshooting docs also describe other virtual-HID backend/licensing information. Resolve documentation differences at the exact tested tag and do not install a driver without approval.
- SDL3's current Gamepad API exposes runtime properties for basic rumble and trigger-rumble support. Query capabilities rather than guessing.
- Moonlight Android exposes automatic gamepad-presence detection and an optional device-vibration fallback. Report physical controller rumble separately from phone vibration.
