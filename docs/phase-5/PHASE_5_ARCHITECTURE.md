# NexaDesk — Phase 5 Controller & Gaming Ecosystem Architecture

**Scope:** Unified, capability-driven controller discovery, normalization, radial dead-zone/calibration math, versioned remapping profiles, haptics/rumble fallback, and clean Phase 4/Host Manager integration **without requiring unmaintained or silent kernel drivers**.

---

## 1. End-to-End Input Pipeline

```text
Physical Controller (Xbox / PlayStation / USB HID / BT HID / Android Gamepad / macOS GCController)
       |
       v
Platform Input Backend
  - Android: InputManager / KeyEvent / MotionEvent / VibratorManager (client-attached)
  - macOS:   GCController / IOKit HID / SDL3 (client-attached)
  - Windows: SDL3 / XInput / WGI (host-direct vs client-routed strictly separated)
       |
       v
Normalized Controller Model (`crates/controller-core`)
  - InputOrigin::ClientDevice vs InputOrigin::HostDirect (never conflated!)
  - Buttons, Clamped Sticks [-1.0, 1.0], Triggers [0.0, 1.0], D-Pad
  - Scaled Radial Dead-Zone + Outer Saturation Calibration (no double dead-zone default)
       |
       v
Mapping & Per-Device Versioned Profile (`Schema v2`, VID/PID/Layout keyed)
       |
       v
Authenticated Phase 4 Client Session (`SessionPermissions.input == true`)
       |
       v
Windows Host Input Manager -> VirtualGamepadBackend (`ViGEmBus` DetectedTestOnly / `VIIPER` Unavailable)
```

---

## 2. Core Design Guarantees
1. **Strict Origin Separation:** Controllers attached to an Android phone (`USB OTG` / `Bluetooth`) carry `InputOrigin::ClientDevice { device_id }`; controllers plugged directly into the Windows PC carry `InputOrigin::HostDirect`. The UI and mapper never mix their slots or overwrite one another.
2. **Runtime Capability Discovery (No Product-Name Guessing):** Every controller exposes explicit `ControllerCapabilities` (`dual_rumble`, `trigger_rumble`, `gyro`, `battery_pct`, `analog_triggers`). Missing trigger rumble still allows full button/stick input and basic rumble fallback.
3. **Anti-Stuck Disconnect & Teardown Safety:** Controller unplug, Bluetooth drop, app background, View-Only downgrade, or session termination emits neutral all-zero `NormalizedControllerState` (`buttons = 0`, axes `0.0`, triggers `0.0`) AND zero rumble (`stop_haptics()`).
4. **Haptics vs Phone Vibration Separation:** Host game rumble only drives physical controller motors when `ControllerCapabilities.dual_rumble == true`. Optional phone vibration fallback requires explicit opt-in and never poses as controller hardware rumble.
5. **Virtual Gamepad Driver Policy:** `crates/controller-core` has **zero kernel-driver dependency**. `VirtualGamepadBackend` (`crates/host-manager/src/virtual_gamepad.rs`) keeps `ViGEmBus` `DetectedTestOnly` (EOL `2023-11-02`) and `Alia5/VIIPER` `Unavailable` until explicit owner UAC/signing approval (`V-1`).
