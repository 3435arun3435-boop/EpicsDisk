# NexaDesk — Phase 5 Milestones

| Milestone | Scope | Key Deliverables | Status |
|---|---|---|---|
| **5.1 Normalized Controller Architecture (`crates/controller-core/`)** | Device identity, capabilities, normalization, dead-zone/saturation, mapping profile v1->v2 migration, hot-plug & haptic fallback | Pure-Rust `controller-core` workspace crate integrated with `client-core` + zero kernel driver coupling + automated unit suite (`4/4` PASS). | **SOFTWARE VERIFIED (Milestone 1 Complete)** |
| **5.2 Platform Discovery & Input Bridges** | Android `InputManager`/`VibratorManager` + macOS `GCController` stub + Windows SDL3 probe contract | `AndroidControllerBridge.kt` (`AndroidControllerBridge` JUnit verified), `platform/macos/NexaDeskMacBridge.swift` `GCController` shim, zero stuck buttons on unplug. | **BRIDGE & TESTS VERIFIED (`PHYSICAL VALIDATION PENDING`)** |
| **5.3 Controller Calibration & Remapping UI** | Live stick/trigger visualizer, dead-zone sliders, per-device remapping & profile persistence | Integrated controller tab in Android Compose (`apps/android`) & macOS shell (`apps/macos`); interactive calibration & custom profile editor pending Milestone 2. | **IN PROGRESS (Next Milestone)** |
| **5.4 Virtual Gamepad Production Path (`V-1`)** | Owner-approved `Alia5/VIIPER` + signed `usbip-win2` vs fallback review | Awaiting explicit owner approval per `VIRTUAL_GAMEPAD_PRODUCTION_PATH.md` (zero automatic driver installs). | **`OWNER APPROVAL REQUIRED`** |
| **5.5 Hardware & Haptics Acceptance** | Real Xbox USB/BT, DualShock/DualSense, Generic HID, Multi-controller, Hot-plug, Rumble verification | Executed only with physical hardware attached; unsupported features cleanly flagged. | **`PHYSICAL VALIDATION PENDING`** |
