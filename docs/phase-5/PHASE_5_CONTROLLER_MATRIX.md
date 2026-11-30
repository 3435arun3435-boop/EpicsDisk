# NexaDesk — Phase 5 Controller Compatibility Matrix

> **Honesty Rule:** Software normalization and mock backend tests pass automatically; physical controller compatibility rows remain **`PHYSICAL VALIDATION PENDING`** or **`NOT TESTED`** until verified on real hardware with recorded OS/transport/firmware details.

| Target Controller Class | Transport | Platform Path | Software Contract (`controller-core` / Android / Host) | Hardware Verification Status |
|---|---|---|---|---|
| **Xbox 360 / One / Series (XInput)** | Windows USB | SDL3 / XInput | `NormalizedControllerState`, radial calibration, `ViGEmBus` test reference | **Phase 2 `PAD-07` SDL3 probe `PASS`** (`0x045e:0x028e`); Phase 5 full remap **`PHYSICAL VALIDATION PENDING`** |
| **Xbox / XInput via Android OTG** | Android USB OTG | `AndroidControllerBridge` -> Moonlight -> Host | Separate `ClientDevice` origin + OTG disconnect zeroing | **Phase 2 `PAD-02` `PASS`** (`ViGEmBus`); Phase 5 profile/calibration **`PHYSICAL VALIDATION PENDING`** |
| **Xbox / Series Controller** | Android Bluetooth | `InputManager` + `VibratorManager` | BT profile + fallback trigger rumble handling | **`NOT TESTED`** (`PAD-01` pending) |
| **PlayStation DualShock 4 / DualSense** | USB / Bluetooth | Android API 31+ / SDL3 / `GCController` | DualSense profile + adaptive trigger graceful fallback | **`NOT TESTED`** (`PAD-04` pending hardware) |
| **Generic USB / Bluetooth HID Gamepad** | USB OTG / BT | Mapping remapper + calibration visualizer | Profile v1/v2 remapper + raw-vs-calibrated preview | **`NOT TESTED`** (`PAD-03`/`PAD-09` pending hardware) |
| **macOS Connected Gamepads** | USB / Bluetooth | `GCController` / SDL3 (`#[cfg(target_os = "macos")]`) | Protocol + normalization shared in `controller-core` | **`BLOCKED`** *(Apple hardware unavailable)* |
| **Android Touchscreen Virtual Overlay** | On-Screen Touch | `VirtualTouch` profile (`Phase 5`) | Shares `NormalizedControllerState` contract cleanly | **Software contract ready; UI playtest `PHYSICAL VALIDATION PENDING`** |
