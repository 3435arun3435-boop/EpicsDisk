# Phase 2 — Controller, XInput, HID & Haptics Test Results

**Date:** 2026-11-28  
**Hardware status on Windows 11 preflight host:** **No physical Xbox, PlayStation, or generic HID game controllers detected** (`Win32_PnPEntity` scan found only system controllers); **no Android ADB device** (`adb: NOT FOUND`); **no Mac host available** (`NOT RUN — environment unavailable`); **no C++/CMake/Android NDK/Sunshine driver installed**.

Therefore, **no simulated tests are marked PASS**. All hardware test cases remain `BLOCKED` or `NOT RUN`, while source-level verification of the 4 client/host controller layers is recorded below.

---

## 1. Source-level controller & haptics findings (verified from cloned upstream source)

| Layer | Upstream Source Inspected | Key Source Findings |
|---|---|---|
| Windows client (SDL3) | `libsdl-org/SDL` (`b21ee37b`) `include/SDL3/SDL_gamepad.h`, `src/joystick/windows/SDL_xinputjoystick.c`, `src/joystick/hidapi/SDL_hidapi_xboxone.c` | `SDL_xinputjoystick.c` (`XInputSetState`) sets `RumbleTriggers = NULL` and hardcodes `CAP_RUMBLE_BOOLEAN = true` without probing physical motors. `SDL_hidapi_xboxone.c` and `SDL_hidapi_ps5.c` handle richer HID reports and trigger rumble (`has_trigger_rumble`). |
| macOS client (SDL3 + GameController) | `libsdl-org/SDL` (`b21ee37b`) `src/joystick/apple/SDL_mfijoystick.m` | Uses `GCController` + `CoreHaptics` (`CHHapticEngine`); checks `controller.haptics.supportedLocalities` for `GCHapticsLocalityHandles` (`CAP_RUMBLE`) and `GCHapticsLocalityTriggers` (`CAP_TRIGGER_RUMBLE`). |
| Android client (Moonlight Android) | `moonlight-stream/moonlight-android` (`b48494cb`) `ControllerHandler.java` | Uses `InputManager` hot-plug callbacks (`onInputDeviceAdded`/`Removed`/`Changed`), handles Xbox One S BT quirk (`isNonStandardXboxBtController`), API 31+ `VibratorManager` quad (4-motor incl. triggers) and dual rumble, legacy single `Vibrator` PWM fallback, and strictly separate `deviceVibrator` phone fallback (`vibrateOsc` / `vibrateFallbackToDevice`). |
| Gaming host (Sunshine) | `SunshineStream/Sunshine` (`738edb64`) `src/platform/windows/input.cpp`, `src/platform/macos/input.cpp`, `src/platform/virtualhid_input.cpp` | **macOS:** virtual gamepads require licensed `Virtual HID Broker` (`libvirtualhid`, paid machine license; no free fallback). **Windows:** prefers paid `Virtual HID Broker` (`x360`, `xone`, `xseries`, `ds4`, `ds5`, `switch`, `generic`, trigger rumble, motion, touchpad, LED); falls back to **EOL `ViGEmBus`** limited to `x360` + `ds4` (basic dual-motor rumble + DS4 LED only; no trigger rumble). Without any driver, keyboard/mouse/video stream works, gamepad passthrough is disabled. |
| Desktop Mode engines | `dollarkillerx/NexaDesk` (`1aec0cbb`), `rustdesk/rustdesk` (`1210eb29`) | **Neither** implements virtual gamepad passthrough or controller rumble. (`dollarkillerx/NexaDesk` "game mode" uses `Raw Input + ClipCursor` mouse lock only.) |

---

## 2. Hardware test case results (`PAD-01` through `PAD-10`)

| ID | Platform | Controller | Transport | Detection | Mapping/input | Physical controller rumble | Phone haptics fallback | Status & Blocker |
|---|---|---|---|---|---|---|---|---|
| PAD-01 | Android | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android phone, `adb`, JDK 17 / Android SDK / NDK, and Xbox controller |
| PAD-02 | Android | Xbox-compatible | USB OTG | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android phone, USB OTG Xbox controller, and Android build |
| PAD-03 | Android | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android device and generic HID controller |
| PAD-04 | Android | DualShock / DualSense | Bluetooth / USB | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android device and PlayStation controller |
| PAD-05 | macOS | Xbox-compatible | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-06 | macOS | DualShock / DualSense | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-07 | Windows | Xbox-compatible | USB | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` — no controller connected; `cmake`/MSVC missing for SDL3 probe; no Sunshine host driver approved |
| PAD-08 | Windows | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` — no controller connected; `cmake`/MSVC missing for SDL3 probe; no Sunshine host driver approved |
| PAD-09 | Windows / macOS | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` (Windows) / `NOT RUN` (macOS) |
| PAD-10 | Android / macOS | Disconnect while active | All | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — pending live streaming session and physical controller |

---

## 3. Required next actions for real hardware acceptance

1. Connect a physical Xbox (USB + Bluetooth) controller and Android test phone to the Windows 11 machine.
2. Decide policy for Sunshine Windows virtual gamepad testing: test explicitly with user-approved `ViGEmBus` (acknowledging EOL status and `x360`/`ds4` limits) or research/build an open-source non-EOL alternative before recommending installation to users.
3. Build or run an SDL3 Windows controller probe binary (`SDL_GetGamepadProperties()`, `SDL_RumbleGamepad()`, `SDL_RumbleGamepadTriggers()`) against the connected controller over both USB and Bluetooth.
4. Build and install unmodified `moonlight-android` on the Android phone and execute `PAD-01`..`PAD-04` and `PAD-10` against a live Sunshine Windows host session.
