# Phase 2 — Controller Detection, XInput, Mapping & Haptics Test Plan

## 1. Objective

Prove end-to-end physical controller input and feedback. Detection, mapping, host virtual gamepad support, protocol rumble feedback and client actuator output are separate test gates.

## 2. Client platform implementation candidates

| Platform | Candidate API | What to verify |
|---|---|---|
| Windows | SDL3 Gamepad; Windows XInput where relevant | XInput-compatible mapping, generic HID, hotplug, rumble and trigger-rumble capability |
| macOS | SDL3 Gamepad + Apple GameController | Controller discovery, connect/disconnect notifications, mapping, haptics actuator availability and rumble |
| Android | Android InputDevice / KeyEvent / MotionEvent; Moonlight implementation | USB/Bluetooth devices, device sources, axes, mapping, controller rumble output and separate phone-vibration fallback |
| Gaming host | Sunshine virtual input backend / verified alternative | Virtual controller creation, profile, game-visible input, license and driver dependency |

## 3. Controller classes

- Xbox 360 / Xbox One / Xbox Series X|S compatible controllers.
- Other XInput-compatible controllers.
- Generic USB HID gamepads.
- Generic Bluetooth HID gamepads.
- PlayStation DualShock / DualSense where supported.
- No-controller touchscreen fallback.

Do not label all HID controllers as XInput. Use the actual OS-reported profile, SDL mapping or device capabilities.

## 4. Capability data model

`ControllerDescriptor` must record:

- session-scoped id
- OS-reported display name
- VID/PID if available
- connection transport: USB / Bluetooth / built-in / unknown
- detected mapping profile: XInput-compatible / standard / DualShock / DualSense / generic HID / unknown
- buttons and axes actually exposed
- trigger type and range
- rumble capability: none / basic dual-motor / other supported
- trigger rumble capability
- gyro / touchpad / battery only if reported by API
- mapping database/version

Do not store device serial numbers or unnecessary identifiers.

## 5. Test cases

| ID | Platform | Controller | Transport | Detection | Mapping/input | Physical controller rumble | Phone haptics fallback | Notes |
|---|---|---|---|---|---|---|---|---|
| PAD-01 | Android | Xbox-compatible | Bluetooth | TBD | TBD | TBD | TBD | TBD |
| PAD-02 | Android | Xbox-compatible | USB OTG | TBD | TBD | TBD | TBD | TBD |
| PAD-03 | Android | Generic HID | USB/Bluetooth | TBD | TBD | TBD | TBD | TBD |
| PAD-04 | Android | DualShock/DualSense | Bluetooth/USB | TBD | TBD | TBD | TBD | TBD |
| PAD-05 | macOS | Xbox-compatible | Bluetooth/USB | TBD | TBD | TBD | N/A | TBD |
| PAD-06 | macOS | DualShock/DualSense | Bluetooth/USB | TBD | TBD | TBD | N/A | TBD |
| PAD-07 | Windows | Xbox-compatible | USB | TBD | TBD | TBD | N/A | TBD |
| PAD-08 | Windows | Xbox-compatible | Bluetooth | TBD | TBD | TBD | N/A | TBD |
| PAD-09 | Windows/macOS | Generic HID | USB/Bluetooth | TBD | TBD | TBD | N/A | TBD |
| PAD-10 | Android/macOS | Disconnect while active | All | Reconnect cleanup | No stuck input | Stop rumble | Stop phone vibration | TBD |

## 6. End-to-end rumble proof

Test this entire path when available:

`Host game -> host virtual gamepad/backend -> GameStream protocol -> Moonlight client -> OS controller output -> physical controller motor`

Record the result at every boundary. If the host virtual gamepad driver or license prevents the test, report the blocker. Do not substitute a local vibration pulse and call it game rumble.

## 7. Safety and user experience

- No driver install without explicit user approval.
- No test vibration without an explicit Test button.
- Limit test pulse duration and intensity.
- Stop vibration on disconnect, session end, app background/termination as required.
- Report actual capabilities. Do not infer trigger haptics from brand/model alone.
- Expose optional phone vibration fallback separately from physical controller rumble.
- Allow the user to disable all haptics.

## 8. Evidence requirements

For each case record OS build, controller model/firmware where available, transport, engine version, mapping profile, capability API output, host driver/backend, observed game input, observed rumble, logs and result. Screenshots/video may be used if the user consents. Do not store controller serial numbers.
