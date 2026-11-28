# Phase 5 — Controller & Gaming Experience

## Objective
Make physical controllers a first-class input method and deliver reliable gamepad mappings and supported vibration feedback.

## Workstreams
- Xbox 360 / Xbox One / Xbox Series and XInput-compatible controller validation.
- Generic USB/Bluetooth HID and supported PlayStation controller validation.
- Hot-plug detection, device profile identification and mapping normalization.
- Android native input discovery and Moonlight event routing.
- Desktop SDL3 Gamepad / Apple GameController adapters.
- Virtual touch controls with customizable profiles.
- Host-side virtual gamepad backend validation, including current Sunshine requirements. Do not assume the host-side driver is free or open source; verify cost and license.
- Preserve a no-paid-driver minimum baseline where feasible; otherwise document paid optional support and a clearly marked fallback.
- Rumble and haptics capability probing; test pulse, intensity setting and stop-on-disconnect.
- Trigger haptics/advanced actuators only when supported by controller, OS and engine.

## Deliverables
- Controller Manager.
- Mapping database and calibration UI.
- Gamepad test panel.
- Controller compatibility report.
- Rumble/haptics results for each tested device combination.

## Exit gate
At least one Xbox-compatible controller works over Android Bluetooth and/or USB in a tested gaming session, input mapping is correct, and rumble is verified where all layers support it. Host-side virtual gamepad driver cost/license constraints must be disclosed before recommending installation. Unsupported vibration combinations show a clear capability state and still allow input.
