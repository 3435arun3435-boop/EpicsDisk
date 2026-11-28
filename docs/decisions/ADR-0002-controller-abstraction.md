# ADR-0002: Capability-Driven Gamepad and Haptics Architecture

- **Status:** Accepted as architecture baseline; real-device validation pending.
- **Date:** 2026-11-28

## Context

The user expects automatic detection of Xbox-style controllers (including XInput-compatible devices), other supported gamepads, and vibration during compatible games. Controller support differs by OS, driver, engine and hardware.

## Decision

Create a common controller descriptor and lifecycle contract, with platform-specific providers:

- SDL3 Gamepad as the initial desktop cross-vendor input/mapping layer.
- Apple GameController framework where macOS-native discovery/haptics are required.
- Android native input-device discovery plus Moonlight's existing tested controller path.
- Sunshine/Moonlight's host-to-client rumble path for gaming sessions, subject to capability verification.

Always probe rumble/haptics at runtime. Do not claim rumble merely because a device is an Xbox controller. Treat phone vibration and controller rumble as different capabilities.

## Consequences

- Hot-plug and disconnect cleanup are required.
- Unknown devices need a mapping/calibration fallback.
- Test results must be recorded per OS + controller + transport + engine.
- A controller may support input but not rumble.
- macOS trigger haptics and advanced actuator features are optional, not universal requirements.
