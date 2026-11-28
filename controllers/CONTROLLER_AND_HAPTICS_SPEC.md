# Controller Detection, Xbox Compatibility & Haptics Specification

## 1. Objective

When a supported game controller is connected to the client device, NexaDesk must discover it automatically, identify its available controls, expose a normalized gamepad layout and route supported input through the active game-streaming engine. When the host game produces rumble/haptic output, NexaDesk must return that feedback to the connected controller whenever the client OS, controller and selected engine support it.

**Important:** Detection, input and vibration are separate capabilities. A controller can provide buttons and sticks but not expose rumble to the app. The UI must show the actual detected capabilities rather than infer them from a product name.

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

- Use SDL3 Gamepad as the initial cross-vendor discovery and mapping abstraction.
- Verify XInput-compatible devices and SDL mapping database behavior.
- Detect rumble support at runtime using SDL gamepad capability APIs.
- Test USB and Bluetooth separately.
- Do not require the legacy XInput API for every controller; generic HID devices must remain supported.

### macOS client

- Evaluate SDL3 Gamepad for common enumeration/input and runtime rumble capability detection.
- Use Apple's GameController framework when native connection notifications, controller profiles or native haptics are required.
- Check `GCController.haptics` / available actuator localities before offering controller haptics.
- Respect macOS controller pairing and privacy/permission behavior.

### Android client

- Use Android input-device enumeration and device-added/removed notifications for physical controllers.
- Inspect device sources, key layout, motion ranges and supported axes.
- For Moonlight-based streaming, prefer the upstream client's tested controller mapping and rumble path rather than creating a competing low-level input implementation. Moonlight Android currently exposes automatic gamepad presence detection and a configurable device-vibration fallback for controllers without rumble; verify the exact pinned release before adopting it.
- Test Bluetooth and USB OTG independently.
- Distinguish physical controller rumble from optional phone-vibration fallback. The latter can emulate rumble but is not vibration produced by the controller itself.

### Host side

- Use the selected game-streaming engine's documented virtual gamepad/input backend.
- Verify the driver/backend required by the current Sunshine release and target OS.
- Current Sunshine documentation describes a separately licensed Virtual HID Broker for full modern controller emulation; its Windows documentation also describes ViGEmBus as a limited end-of-life fallback. macOS gamepad support has additional broker/permission requirements. These are material Phase 2 blockers for a completely free, fully open-source controller path.
- Do not hardcode a deprecated virtual gamepad driver or silently install a paid driver.
- The Phase 2 POC must find a viable free/open-source baseline or record which host/controller features require an optional paid component.
- If virtual gamepad creation fails, show a clear error and offer supported keyboard/mouse fallback.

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

## 5. Automatic lifecycle

- Detect controllers present at app launch.
- Listen for hot-plug connect/disconnect events.
- Identify controller profile and capabilities.
- Load a matching standard mapping.
- Offer a calibration/test screen for unknown layouts.
- Recover cleanly when a controller disconnects mid-session.
- Prevent stuck buttons/axes after disconnect.
- Preserve per-controller user mapping preferences.
- Support multiple connected controllers where the streaming engine allows it.

## 6. Haptics / vibration flow

Expected game rumble flow:

`Host game → Host virtual gamepad/input backend → Game-stream protocol → Moonlight client → Client OS/controller output API → Physical controller actuators`

The actual route and feature set must be verified for each engine/platform pairing.

NexaDesk must:

- Detect rumble support independently for each controller.
- Distinguish basic/dual-motor rumble from advanced/trigger haptics.
- Expose a user-controlled vibration enable/disable setting.
- Provide a short test pulse and strength adjustment.
- Apply safe duration/intensity limits to test effects.
- Stop active rumble immediately on disconnect/session end.
- Not synthesize game rumble if the upstream engine does not send it.
- Keep optional phone haptics separate from controller rumble.

## 7. Desktop-mode feedback

Full Desktop Mode is not assumed to carry game rumble. Optional NexaDesk UI haptics (for example, a short phone vibration on connection/disconnection) may be provided, but they must not be represented as game-controller vibration.

## 8. Required test matrix

| Client | Controller connection | Detection/input | Rumble test |
|---|---|---|---|
| Android phone | Xbox controller over Bluetooth | Required | Required if OS + client expose output |
| Android phone | Xbox controller over USB OTG | Required | Required if supported |
| Android phone | Generic HID gamepad | Required | Capability-dependent |
| Android phone | DualShock/DualSense | Required where supported | Capability-dependent |
| MacBook | Xbox controller over Bluetooth/USB | Required | Runtime capability-dependent |
| MacBook | DualShock/DualSense | Required where supported | Runtime capability-dependent |
| Windows | Xbox/XInput controller | Required | SDL/native capability-dependent |
| Windows | Generic HID controller | Required | Capability-dependent |

Each test records OS build, controller model/firmware, transport, engine version, input profile, rumble capability, and observed result.

## 9. Official API and implementation references

- SDL3 Gamepad API and runtime rumble capability: https://github.com/libsdl-org/SDL/blob/main/include/SDL3/SDL_gamepad.h
- Apple GameController framework discovery and controller feedback: https://developer.apple.com/documentation/gamecontroller
- Android controller input, KeyEvent/MotionEvent and device sources: https://developer.android.com/games/sdk/game-controller/controller-input
- Moonlight Android controller rumble path: https://github.com/moonlight-stream/moonlight-android/blob/master/app/src/main/java/com/limelight/binding/input/ControllerHandler.java
- Sunshine host virtual gamepad requirements: https://github.com/LizardByte/Sunshine/blob/master/docs/getting_started.md

## 10. User experience

The controller panel must show:

- Controller connected/disconnected.
- Display name and connection type.
- Battery only if genuinely available.
- Button/axis mapping profile.
- Rumble available/unavailable.
- Trigger haptics available/unavailable.
- Test vibration button only when output is supported.
- Manual remapping and calibration.

If an Xbox controller is detected, show an Xbox-style layout only when its mapping/profile is actually compatible. Allow remapping for other controller layouts.
