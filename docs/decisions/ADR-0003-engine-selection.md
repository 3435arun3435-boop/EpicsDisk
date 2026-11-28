# ADR-0003: Phase 2 Provisional Engine Selection & Integration Boundaries

- **Status:** **Proposed (Provisional)** — Final approval blocked pending Phase 2 clean builds, LAN stream tests, physical controller tests, and Sunshine virtual-gamepad driver resolution.
- **Date:** 2026-11-28
- **Related:** `ADR-0001`, `ADR-0002`, `docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`

## Context

Phase 2 cloned and audited all 7 unmodified upstream candidates (`dollarkillerx/NexaDesk`, `rustdesk/rustdesk`, `rustdesk/rustdesk-server`, `SunshineStream/Sunshine`, `moonlight-stream/moonlight-android`, `moonlight-stream/moonlight-qt`, `libsdl-org/SDL`) at exact commits. Local clean builds and live device streaming tests are currently `BLOCKED` on this Windows 11 host due to missing compilers/SDKs, absent physical test hardware (Android phone, Mac, physical controllers), and unapproved host driver installation.

## Provisional Decision

1. **Maintain strict engine separation & process/IPC boundaries:**
   - Because Desktop Mode candidates use `AGPL-3.0` / `AGPL-3.0-or-later` and Gaming Mode engines use `GPL-3.0`, NexaDesk will integrate upstream engines behind process/IPC boundaries or separate native client packages rather than statically linking incompatible copyleft engines into one monolithic binary.
2. **Desktop Mode (Final selection deferred until build & LAN proof):**
   - Compare unmodified `rustdesk/rustdesk` (`1210eb29`) vs. `dollarkillerx/NexaDesk` (`1aec0cbb`) on live Windows 11 + Android/macOS hardware once toolchains are installed.
   - `dollarkillerx/NexaDesk` offers a clean Rust + C ABI (`crates/nexa-client/src/abi.rs`) and QUIC/FEC architecture, but currently lacks a native Android client (browser-only without audio) and Windows `SYSTEM` service / HEVC decode maturity. `rustdesk/rustdesk` provides Windows service/UAC support and native Android Flutter parity, at the cost of a heavier build graph (`61` git forks + `vcpkg` + Flutter).
3. **Gaming Mode (Provisional, subject to virtual gamepad driver policy):**
   - Retain `SunshineStream/Sunshine` (`738edb64`) + `moonlight-android` (`b48494cb`) + `moonlight-qt` (`a85f933e`) as the provisional Gaming Mode baseline.
   - Do **not** make paid `Virtual HID Broker` (`libvirtualhid`, LizardByte Source-Available License) or end-of-life `ViGEmBus` a silent/mandatory dependency. Require explicit user disclosure and policy resolution before claiming Gaming Mode controller passthrough as supported.
4. **Controller Abstraction:**
   - Adopt `SDL3` (`Zlib`) + runtime capability probing (`SDL_GetGamepadProperties()`, `SDL_GetRealGamepadType()`) on desktop clients alongside Android `InputDevice` / `VibratorManager` (Moonlight path) and Apple `GameController` / `CoreHaptics` (`GCController.haptics`) on macOS.

## Consequences

- Phase 2 remains open (`BLOCKED`) until real builds and LAN/hardware tests populate `ENGINE_POC_MATRIX.md` and `CONTROLLER_HAPTICS_TEST_RESULTS.md`.
- Once verified, this ADR must be updated to `Accepted` (or revised if real builds expose blockers in either candidate).
- Phase 3 host integration must **not** begin until this ADR is finalized.
