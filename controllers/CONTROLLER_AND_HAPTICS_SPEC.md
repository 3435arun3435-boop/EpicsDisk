# Controller Detection, Xbox Compatibility & Haptics Specification

> **Phase 1 Status:** Documentation-only specification. No gamepad enumeration, input injection, or rumble code is implemented in Phase 1, and **no end-to-end vibration or real-hardware controller tests have been executed yet**.

## 1. Objective

When a supported game controller is connected to the client device, NexaDesk must discover it automatically, identify its available controls, expose a normalized gamepad layout, apply safe mapping and dead-zone rules, and route supported input through the active game-streaming engine. When the host game produces rumble/haptic output, NexaDesk must return that feedback to the connected physical controller whenever the client OS, controller hardware/firmware, host virtual gamepad backend, and selected engine support it.

**Important:** Detection, input, basic rumble, and trigger haptics are separate capabilities. A controller (including third-party XInput clones or certain Bluetooth modes) can provide buttons and sticks without exposing rumble or trigger haptics to the app. The UI must probe and show the actual detected capabilities at runtime rather than infer them from a product name or Xbox branding.

## 2. Target controller classes

Priority compatibility targets:

1. Xbox 360 / Xbox One / Xbox Series controllers and other XInput-compatible devices.
2. Generic USB and Bluetooth HID gamepads.
3. PlayStation DualShock / DualSense controllers where supported by the OS and selected client engine.
4. Other SDL- or OS-recognized game controllers.
5. Touchscreen virtual controller overlay when no physical controller is connected.

Do not label every Bluetooth gamepad as Xbox/XInput. Identify the actual OS driver/profile and normalize it to NexaDesk's common layout.

## 3. Platform adapters

### Windows desktop client

- Use SDL3 Gamepad as the initial cross-vendor discovery, mapping, and runtime capability abstraction.
- Support Xbox/XInput-compatible devices where XInput / Windows.Gaming.Input / Raw Input / HID backends are exposed by Windows and SDL3, without limiting NexaDesk to the legacy XInput 4-controller ceiling or excluding generic HID devices.
- Probe capabilities at runtime using SDL3 gamepad property APIs (`SDL_GetGamepadProperties()` checking `SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN`, `SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN`) and `SDL_GetRealGamepadType()` rather than assuming every Xbox-labeled controller exposes identical actuators.
- Test USB and Bluetooth transports separately (for example, Xbox Series/One trigger rumble and battery telemetry can differ by transport, Windows driver, and firmware).

### macOS client

- Evaluate SDL3 Gamepad for common enumeration, mapping, and runtime rumble/trigger-rumble capability probing.
- Evaluate Apple's `GameController` framework (`GCController`, `GCController.haptics`, actuator localities) where native connection notifications, controller profiles, or Core Haptics integration are required.
- Respect macOS Bluetooth pairing and input/privacy permission behavior.

### Android client

- Use Android native input-device discovery (`InputManager` device-added/removed/changed listeners and `InputDevice` inspection of device sources, key layout, and `MotionRange` axes).
- For Moonlight-based streaming, prefer the upstream client's tested controller mapping and rumble path (`ControllerHandler.java`) rather than building a competing low-level input implementation. Inspection of `moonlight-android` `ControllerHandler.java` shows it checks `InputDevice.getVibratorManager()` (API 31+, quad/dual amplitude-controlled rumble) and `InputDevice.getVibrator()`, while falling back to the device/phone `Vibrator`/`VibratorManager` only under specific conditions (such as internal controllers or configured fallback). Verify the pinned release behavior in Phase 2.
- Test Bluetooth and USB OTG independently.
- Strictly distinguish **physical controller rumble** from **optional phone-vibration fallback**. Phone vibration is a separate user preference and must never be reported as controller hardware rumble.

### Host side

- Use the selected game-streaming engine's documented virtual gamepad/input backend.
- Verified against `SunshineStream/Sunshine` `docs/getting_started.md` (checked `2026-11-28`):
  - **macOS host:** Prebuilt Sunshine DMG requires **macOS 15.0 (Sequoia) or newer**, and virtual gamepads **require** the separately installed, machine-licensed `Virtual HID Broker` (`libvirtualhid`, LizardByte Source-Available License) plus macOS Privacy & Security permissions (`/Applications/VirtualHIDBroker.app`). No free macOS virtual gamepad fallback is documented.
  - **Windows host:** Sunshine supports the separately installed, paid `Virtual HID Broker` (`libvirtualhid >= 2026.914.1218.10`) for Xbox One, Xbox Series, DualSense, Switch Pro, generic gamepads, motion, touchpads, LEDs, and adaptive triggers, OR `ViGEmBus` as a legacy **end-of-life** fallback limited to Xbox 360 and DualShock 4 emulation.
  - **Linux host (reference note):** Uses `libvirtualhid`'s `uinput` backend where descriptor-driven features (motion, touchpad, battery, RGB LEDs, adaptive triggers) are unavailable.
- Do not hardcode a deprecated virtual gamepad driver or silently install a paid component.
- Phase 2 must either define an acceptable free/open-source minimum host baseline or explicitly disclose which host/controller features depend on optional paid/source-available drivers.
- If virtual gamepad creation fails, show a clear diagnostic error and offer supported keyboard/mouse fallback.

## 4. Normalized controller model

```text
ControllerDescriptor
  id: stable session-scoped identifier
  displayName: OS-reported display name
  vendorId: optional numeric VID
  productId: optional numeric PID
  connection: usb | bluetooth | built-in | unknown
  profile: xinput | standard_gamepad | dualshock | dualsense | generic_hid | unknown
  buttons: supported button set
  axes: supported axis set and ranges
  triggers: analog | digital | unavailable
  rumble: none | basic | dual_motor | advanced
  triggerHaptics: supported | unsupported | unknown
  gyro: supported | unsupported | unknown
  battery: available | unavailable | unknown
  mappingId: mapping database identity
```

Do not persist hardware serial numbers unless a compelling user-approved use case exists. Use session-scoped IDs and non-sensitive VID/PID/name metadata.

## 5. Button, axis, trigger, dead-zone, and mapping profiles

- **Standard layout normalization:** Normalize physical buttons (A/B/X/Y or Cross/Circle/Square/Triangle, bumpers, stick clicks, Start/Back/Guide, D-pad), dual analog thumbsticks (`[-1.0, 1.0]`), and triggers (`[0.0, 1.0]` analog or digital fallback) into NexaDesk's common layout before dispatching to the active engine.
- **Mapping profiles:** Load SDL community / OS standard mappings automatically when matched by VID/PID/GUID, store per-controller user overrides keyed safely without serial numbers, and provide an interactive remapping and calibration UI for unrecognized HID layouts.
- **Dead-zone and saturation rules:**
  - **Inner dead-zone (anti-drift):** Support configurable per-profile inner dead-zone for left and right analog sticks (defaulting to a conservative radial dead-zone only when calibration or user configuration requests client-side filtering; default **pass-through / minimal hardware noise floor** when streaming to host games that already apply their own dead-zones, to avoid **double dead-zoning**).
  - **Radial vs. axial:** Prefer scaled radial dead-zone normalization (`clamp((mag - inner) / (outer - inner), 0, 1)`) for analog sticks so diagonal response stays smooth rather than snapping to cardinal axes.
  - **Outer saturation / anti-dead-zone:** Allow optional outer-range scaling for worn sticks that cannot reach full magnitude.
  - **Trigger threshold & curve:** Distinguish analog triggers from digital shoulder triggers; configure a light actuation threshold (for example, noise floor at rest) and digital-threshold behavior only when mapping analog triggers to digital inputs.
  - **Calibration screen:** Visualize raw vs. dead-zone-adjusted stick/trigger coordinates so users can verify drift, asymmetry, and saturation locally before streaming.

## 6. Automatic lifecycle

- Detect controllers present at app launch.
- Listen for hot-plug connect/disconnect events over USB and Bluetooth.
- Identify controller profile and runtime capabilities.
- Load a matching standard mapping and per-controller dead-zone/mapping preference.
- Offer a calibration/test screen for unknown layouts.
- Recover cleanly when a controller disconnects mid-session.
- Prevent stuck buttons/axes by emitting neutral/released state on disconnect or focus loss where appropriate.
- Support multiple connected controllers where the streaming engine allows it.

## 7. Haptics / vibration flow

Expected remote game rumble flow:

`Host game -> Host virtual gamepad/input backend -> Game-stream protocol -> Moonlight client -> Client OS/controller output API -> Physical controller actuators`

The actual route and feature set must be verified end-to-end for each engine/platform/controller pairing. **Do not claim end-to-end vibration works until a real game, host, network, client, and physical controller pass an observed hardware test.**

NexaDesk must:

- Detect rumble and trigger-haptic support independently for each controller at runtime.
- Distinguish basic/dual-motor rumble (`SDL_RumbleGamepad` / `low_frequency` + `high_frequency`) from trigger haptics (`SDL_RumbleGamepadTriggers`) or advanced platform actuators.
- Expose a user-controlled vibration enable/disable toggle and strength scaling.
- Provide a short, bounded test-pulse button **only when rumble output is detected as supported**.
- Apply safe duration/intensity caps to test pulses.
- Stop active rumble immediately (`0, 0` / `cancel()`) on disconnect, stream pause, or session end.
- Never synthesize fake game rumble when the upstream engine has not sent feedback.
- Keep optional phone/UI haptics separate from controller rumble.

## 8. Desktop-mode feedback

Full Desktop Mode is not assumed to carry game rumble. Optional NexaDesk UI haptics (for example, a short phone vibration on connection/disconnection) may be provided, but they must not be represented as game-controller vibration.

## 9. Required real-hardware test matrix

All rows below are **unverified in Phase 1** and require real hardware execution in Phases 2 and 5:

| Client | Controller & Transport | Detection / Mapping Scope | Rumble / Haptics Scope | Current Status |
|---|---|---|---|---|
| Android phone | Xbox controller (Bluetooth) | Required (USB/BT hot-plug, XInput-style layout, dead-zone) | Required if Android + Moonlight expose actuator output | Unverified (hardware pending) |
| Android phone | Xbox controller (USB OTG) | Required | Required if supported | Unverified (hardware pending) |
| Android phone | Generic HID gamepad (BT / OTG) | Required (mapping fallback + calibration) | Capability-dependent; optional phone fallback clearly labeled | Unverified (hardware pending) |
| Android phone | DualShock / DualSense | Required where Android OS supports | Capability-dependent | Unverified (hardware pending) |
| MacBook | Xbox controller (Bluetooth / USB) | Required (SDL3 / GameController) | Runtime capability-dependent | Unverified (hardware pending) |
| MacBook | DualShock / DualSense | Required where supported | Runtime capability-dependent (`GCController.haptics` / SDL3) | Unverified (hardware pending) |
| Windows | Xbox / XInput-compatible controller (USB / BT) | Required (SDL3 / XInput / WGI) | Runtime capability-dependent (`CAP_RUMBLE` / `CAP_TRIGGER_RUMBLE`) | Unverified (hardware pending) |
| Windows | Generic HID controller | Required | Capability-dependent | Unverified (hardware pending) |

Each test run must record: OS build, controller model and firmware, transport (`USB` / `Bluetooth` / `OTG`), host engine and driver (`Virtual HID Broker` vs. `ViGEmBus`), client engine/API version, detected input profile, detected rumble/trigger capabilities, dead-zone preset, and observed physical result.

## 10. Official API and implementation references

- SDL3 Gamepad API and runtime rumble capability: https://github.com/libsdl-org/SDL/blob/main/include/SDL3/SDL_gamepad.h
- Apple GameController framework discovery and controller feedback: https://developer.apple.com/documentation/gamecontroller
- Android controller input, KeyEvent/MotionEvent and device sources: https://developer.android.com/games/sdk/game-controller/controller-input
- Moonlight Android controller rumble path: https://github.com/moonlight-stream/moonlight-android/blob/master/app/src/main/java/com/limelight/binding/input/ControllerHandler.java
- Sunshine host virtual gamepad requirements: https://github.com/SunshineStream/Sunshine/blob/master/docs/getting_started.md

## 11. User experience

The controller panel must show:

- Controller connected/disconnected state.
- Display name and connection type (`USB`, `Bluetooth`, `Built-in`, `Unknown`).
- Battery level only when genuinely reported by the OS/driver.
- Button/axis mapping profile and dead-zone/calibration controls.
- Rumble capability (`available` / `unavailable` / `unknown`).
- Trigger haptics capability (`available` / `unavailable` / `unknown`).
- Test vibration button only when physical output is supported.
- Manual remapping and live stick/trigger calibration visualizer.

If an Xbox controller is detected, show an Xbox-style layout only when its mapping/profile is actually compatible. Allow remapping for other controller layouts.
