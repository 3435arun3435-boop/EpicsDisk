# Phase 2 — Controller, XInput, HID & Haptics Test Results

**Date:** 2026-11-29  
**Hardware & driver status on Windows 11 preflight host:** Stage A (`MSVC 14.44.35207`, `CMake 4.4.4`, `Ninja 1.13.2`) and Stage B (`Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, `D:\Android\Sdk` with `platforms/android-37.0`, `ndk/29.0.14206865`, `adb 37.0.3`) toolchains are installed. **Audio fix (2026-11-28, verified live 2026-11-29):** VB-CABLE Virtual Audio Driver (`CABLE Input (VB-Audio Virtual Cable)`, `CABLE In 16ch`) installed (`Status: OK`); `sunshine.conf` sets `virtual_sink = CABLE Input (VB-Audio Virtual Cable)`; Sunshine live stream log confirmed `Capturing audio from sink [virtual-Stereo{...}]`, `Opus initialized: 48 kHz, 2 channels, 96 kbps (total), LOWDELAY` — phone audio **PASS**. **ViGEmBus install (2026-11-28, user-approved EOL test driver, verified live 2026-11-29):** `ViGEmBus.sys` (`249400` bytes, `2022-08-30`), `Win32_SystemDriver` `ViGEmBus` `Running`, `Nefarius Virtual Gamepad Emulation Bus` (`ROOT\SYSTEM\0001`) `Status: OK`; Sunshine startup logs zero `ViGEmBus is not installed` warnings. **Live Mobile OTG Gamepad Test (2026-11-29):** User connected physical XInput gamepad to `moto g34 5G` (`Android 15`, `com.limelight.debug`) via **USB OTG adapter** over Wi-Fi (`10.227.248.32` -> `10.227.248.12`, `Private`); Sunshine allocated virtual `Xbox 360 Controller for Windows` (`USB\VID_045E&PID_028E\01`, parent `ROOT\SYSTEM\0001`, `Status: OK`), `phase2_sdl3_probe.exe` & `testcontroller.exe` verified `Xbox 360 Controller` (`XInput#0`, resting axes `0`, `Cap Rumble=true`, `Rumble Pulse=true`), and user verified live controls & PC gameplay (`"working perfect"`). No Mac host is available (`NOT RUN — environment unavailable`).

Therefore, **no simulated tests are marked PASS** — only directly observed `SDL3` Windows probe results on physical `Xbox 360 Controller` hardware (`PAD-07`) and live end-to-end Android USB OTG -> Moonlight -> Sunshine `ViGEmBus` -> Windows `SDL3`/game execution (`PAD-02`) are marked verified, while untested controller classes remain `BLOCKED` or `NOT RUN`.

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
| `nefarius/ViGEmBus` | Archived / EOL (`archived=True` since `2023-11-02`) | `BSD-3-Clause` | Windows-only KMDF kernel bus driver | Local Windows kernel IOCTL; `x360` + `ds4` only (dual-motor rumble, no trigger haptics) | **Installed for Phase 2 testing (EOL; user-approved 2026-11-28; NOT for production)** — `pnputil` count `15` -> `16`; `ViGEmBus.sys` `249400` bytes; `Nefarius Virtual Gamepad Emulation Bus` `Status: OK` |
| `LizardByte/libvirtualhid` (`Virtual HID Broker`) | Active (Sunshine bundled dependency) | LizardByte Source-Available License (paid machine license) | Windows & macOS licensed virtual HID broker | Commercial/source-available gate; `x360`, `xone`, `xseries`, `ds4`, `ds5`, `switch`, `generic`, trigger rumble | Research only — NOT installed (paid gate) |
| `Alia5/VIIPER` | Active `v0.9.0` (`2026-10-10`, pushed `2026-11-17`) | `GPL-3.0` (server) / `MIT` (client libs) | Windows uses signed `vadimgrn/usbip-win2` (`v0.9.8.1`, `2026-09-27`) kernel USBIP driver | Exposes unauthenticated TCP API (`bus/{busId}/{deviceId}\0`) — must bind `127.0.0.1` only; supports `x360`, `ds4`, `dualsense` (audio/haptics), Switch Pro | Research only — NOT installed; NOT integrated in unmodified `SunshineStream/Sunshine` |
| `hifihedgehog/HIDMaestro` | Active `v2.4.1` (`2026-11-28`) | `MIT License` with custom Christian preamble (GitHub reports `NOASSERTION`) | Windows x64 UMDF2 user-mode drivers (`hidmaestro.inf`, `hidmaestro_xusb.inf`) self-signed at install with a locally trusted machine root certificate (`wintrust.dll`/`mssign32.dll`, Admin required; ARM64/S-mode falls back to `usbip-win2`) | Requires machine root store trust install step; 344 profiles + HID PID 1.0 force feedback (`DirectInput`, `XInput`, `SDL3`, `WGI/GameInput`) | Research only — NOT installed; NOT integrated in unmodified `SunshineStream/Sunshine` |

---

## 3. Hardware test case results (`PAD-01` through `PAD-10`)

| ID | Platform | Controller | Transport | Detection | Mapping/input | Physical controller rumble | Phone haptics fallback | Status & Blocker |
|---|---|---|---|---|---|---|---|---|
| PAD-01 | Android | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — Android phone + `ViGEmBus` host path now live, but physical controller has not been paired to phone via Bluetooth yet (`USB OTG` tested in `PAD-02`) |
| PAD-02 | Android (`moto g34 5G`, Android `15`, `com.limelight.debug`) | XInput / Xbox 360-compatible (`0x045e:0x028e` virtualized) | USB OTG | `PASS` (Sunshine logged `Gamepad 0 will be Xbox 360 controller`; `ViGEmBus` created `USB\VID_045E&PID_028E\01` `Status: OK`) | `PASS` (`SDL3` `phase2_sdl3_probe.exe` + `testcontroller.exe` `XInput#0`, resting axes `LX=LY=RX=RY=LT=RT=0`; user tested controls + PC gameplay `"working perfect"`) | `PARTIAL / PASS` (`SDL_RumbleGamepad` `Rumble Pulse: true` on host virtual PDO during active stream + user confirmed `"working perfect"`; `Trigger Rumble: false` expected on `x360`) | `NOT RUN` (not triggered separately from physical controller) | **END-TO-END USB OTG PASS (`2026-11-29`)** via `Moonlight Android` -> `Sunshine` `v2026.914.233613` -> EOL `ViGEmBus v1.22.0` (`ROOT\SYSTEM\0001`). Phase 3/5 production target remains `Alia5/VIIPER`. |
| PAD-03 | Android | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — phone + `ViGEmBus` ready, awaiting non-XInput generic HID controller test |
| PAD-04 | Android | DualShock / DualSense | Bluetooth / USB | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — phone + `ViGEmBus` ready, awaiting PlayStation controller hardware |
| PAD-05 | macOS | Xbox-compatible | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-06 | macOS | DualShock / DualSense | Bluetooth / USB | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS machine or controller) |
| PAD-07 | Windows | Xbox-compatible (`Xbox 360 Controller`, `0x045e:0x028e`) | USB (`xusb22`) | `PASS` | `PASS` (`LX=LY=RX=RY=LT=RT=0`, `type=xbox360`) | `PASS` (`CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`) | N/A | **SDL3 Probe PASS** (`Cap Trig Rumble=false` / `SDL_RumbleGamepadTriggers=false` unsupported as expected); Sunshine host virtual passthrough: `ViGEmBus v1.22.0` **installed** (EOL, user-approved 2026-11-28); `Nefarius Virtual Gamepad Emulation Bus` `Status: OK`; Sunshine startup: no `ViGEmBus is not installed` warning |
| PAD-08 | Windows | Xbox-compatible | Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` — CMake/Ninja/MSVC & `ViGEmBus` installed, awaiting Bluetooth controller pairing test on Windows |
| PAD-09 | Windows / macOS | Generic HID | USB / Bluetooth | `BLOCKED` | `BLOCKED` | `BLOCKED` | N/A | `BLOCKED` (Windows) / `NOT RUN` (macOS) |
| PAD-10 | Android / macOS | Disconnect while active | All | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` | `BLOCKED` — OTG stream active (`PAD-02` PASS), explicit mid-session hot-unplug anti-stuck-button check (`PAD-10`) pending |

---

## 4. Required next actions for real hardware acceptance

1. Run remaining Android/Windows controller cases with live `ViGEmBus` host: Bluetooth (`PAD-01`, `PAD-08`), Generic HID (`PAD-03`, `PAD-09`), DualShock/DualSense (`PAD-04`), mid-session unplug cleanup (`PAD-10`), and explicit physical-motor vs. phone-fallback rumble logging.
2. ~~Decide policy for Windows virtual gamepad driver~~ **DONE** — `ViGEmBus v1.22.0` installed (user-approved 2026-11-28, EOL, Phase 2 testing only). Production driver (Phase 3/5): `Alia5/VIIPER v0.9.0` (GPL-3.0/MIT).
3. Re-run [phase2_hardware_check.ps1](../../scripts/phase2_hardware_check.ps1) / [phase2_sdl3_probe.c](../../scripts/phase2_sdl3_probe.c) for Bluetooth & PlayStation/Generic HID controllers once attached.
4. *(Completed for `PAD-02` & firewall cleanup)* `moonlight-android` (`app-nonRoot-debug.apk`) verified end-to-end against live `Sunshine` Windows 11 host session (`PAD-02` `PASS`) and temporary `Public` `Sunshine` firewall rules removed (`SECURITY_AUDIT_2026-11-29.md`); remaining hardware checks (`PAD-01`/`PAD-03`/`PAD-04`/`PAD-08`..`PAD-10`) remain honestly `BLOCKED`.
