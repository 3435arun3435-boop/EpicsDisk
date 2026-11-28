# Phase 2 — Controller, XInput, HID & Haptics Test Results

**Date:** 2026-11-28  
**Hardware & driver status on Windows 11 preflight host:** Stage A (`MSVC 14.44.35207`, `CMake 4.4.4`, `Ninja 1.13.2`) and Stage B (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` with `platforms/android-37.0`, `ndk/29.0.14206865`, `adb 37.0.3`) toolchains are installed, and driver store before/after diff (`pnputil /enum-drivers`: `14` before -> `14` after, `0` changes; `Win32_SystemDriver`: only Windows inbox `mausbip`) confirms **zero virtual HID drivers were installed**. A physical **`Xbox 360 Controller for Windows`** (`vid=0x045e`, `pid=0x028e`, `xusb22` + `HID-compliant game controller`) was tested live on Windows 11 via [phase2_sdl3_probe.c](../../scripts/phase2_sdl3_probe.c); **`moto g34 5G`** (`Android 15`, `com.limelight.debug`) was verified for LAN video, though no controller was connected to the phone via OTG/BT (`PAD-01`..`PAD-04` remain `BLOCKED`), and no Mac host is available (`NOT RUN — environment unavailable`).

Therefore, **no simulated tests are marked PASS** — only directly observed `SDL3` Windows probe results on physical `Xbox 360 Controller` hardware (`PAD-07`) are marked `PASS`, while untested rows remain `BLOCKED` or `NOT RUN`.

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

## 2. Host virtual gamepad driver research (`RESEARCH ONLY — NOT INSTALLED`)

| Candidate | Latest observed release / status | License | Driver / signing model | Security boundary & controller support | Integration status |
|---|---|---|---|---|---|
| `nefarius/ViGEmBus` | Archived / EOL (`archived=True` since `2023-11-02`) | `BSD-3-Clause` | Windows-only KMDF kernel bus driver | Local Windows kernel IOCTL; `x360` + `ds4` only (dual-motor rumble, no trigger haptics) | Research only — NOT installed (EOL) |
| `LizardByte/libvirtualhid` (`Virtual HID Broker`) | Active (Sunshine bundled dependency) | LizardByte Source-Available License (paid machine license) | Windows & macOS licensed virtual HID broker | Commercial/source-available gate; `x360`, `xone`, `xseries`, `ds4`, `ds5`, `switch`, `generic`, trigger rumble | Research only — NOT installed (paid gate) |
| `Alia5/VIIPER` | Active `v0.9.0` (`2026-10-10`, pushed `2026-11-17`) | `GPL-3.0` (server) / `MIT` (client libs) | Windows uses signed `vadimgrn/usbip-win2` (`v0.9.8.1`, `2026-09-27`) kernel USBIP driver | Exposes unauthenticated TCP API (`bus/{busId}/{deviceId}\0`) — must bind `127.0.0.1` only; supports `x360`, `ds4`, `dualsense` (audio/haptics), Switch Pro | Research only — NOT installed; NOT integrated in unmodified `SunshineStream/Sunshine` |
| `hifihedgehog/HIDMaestro` | Active `v2.4.1` (`2026-11-28`) | `MIT License` with custom Christian preamble (GitHub reports `NOASSERTION`) | Windows x64 UMDF2 user-mode drivers (`hidmaestro.inf`, `hidmaestro_xusb.inf`) self-signed at install with a locally trusted machine root certificate (`wintrust.dll`/`mssign32.dll`, Admin required; ARM64/S-mode falls back to `usbip-win2`) | Requires machine root store trust install step; 344 profiles + HID PID 1.0 force feedback (`DirectInput`, `XInput`, `SDL3`, `WGI/GameInput`) | Research only — NOT installed; NOT integrated in unmodified `SunshineStream/Sunshine` |

---

## 3. Hardware test case results (`PAD-01` through `PAD-10`)

| ID | Platform | Controller | Transport | Detection | Mapping/input | Physical controller rumble | Phone haptics fallback | Status & Blocker |
|---|---|---|---|---|---|---|---|---|
| PAD-01 | Android | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — Stage B SDK/NDK installed, but missing Android phone, Moonlight APK build, Xbox controller, and host driver (`Sunshine` `v2026.914.233613` smoke logged `ViGEmBus` missing) |
| PAD-02 | Android | Xbox-compatible | USB OTG | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android phone, Moonlight APK build, USB OTG Xbox controller, and host driver |
| PAD-03 | Android | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android device, generic HID controller, and host driver |
| PAD-04 | Android | DualShock / DualSense | Bluetooth / USB | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — missing Android device, PlayStation controller, and host driver |
| PAD-05 | macOS | Xbox-compatible | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-06 | macOS | DualShock / DualSense | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-07 | Windows | Xbox-compatible (`Xbox 360 Controller`, `0x045e:0x028e`) | USB (`xusb22`) | `PASS` | `PASS` (`LX=LY=RX=RY=LT=RT=0`, `type=xbox360`) | `PASS` (`CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`) | N/A | **SDL3 Probe PASS** (`Cap Trig Rumble=false` / `SDL_RumbleGamepadTriggers=false` unsupported as expected); Sunshine host virtual passthrough remains `BLOCKED` (`RESEARCH ONLY` driver policy) |
| PAD-08 | Windows | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` — CMake/Ninja/MSVC now installed, but no controller connected and no Sunshine host driver approved |
| PAD-09 | Windows / macOS | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` (Windows) / `NOT RUN` (macOS) |
| PAD-10 | Android / macOS | Disconnect while active | All | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — pending live streaming session and physical controller |

---

## 4. Required next actions for real hardware acceptance

1. Connect the physical Xbox/PlayStation/HID controller to the `moto g34 5G` phone via Bluetooth or USB OTG and run Android tests (`PAD-01`..`PAD-04`, `PAD-10`), plus Bluetooth/Generic HID checks on Windows (`PAD-08`, `PAD-09`).
2. Decide policy and license review for Windows virtual gamepad testing (`VIIPER` vs. `HIDMaestro` vs. `ViGEmBus` vs. `libvirtualhid`) — none is approved or installed yet.
3. Re-run [phase2_hardware_check.ps1](../../scripts/phase2_hardware_check.ps1) / [phase2_sdl3_probe.c](../../scripts/phase2_sdl3_probe.c) for Bluetooth & PlayStation/Generic HID controllers once attached.
4. Build and install unmodified `moonlight-android` (`./gradlew assembleNonRootDebug`) on the Android phone and execute `PAD-01`..`PAD-04` and `PAD-10` against a live Sunshine Windows host session (with firewall scoped to `Private`).
