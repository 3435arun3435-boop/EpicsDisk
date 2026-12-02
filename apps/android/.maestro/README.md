# NexaDesk Android Maestro UI Automation Flows

These declarative [Maestro](https://github.com/mobile-dev-inc/Maestro) (`Apache-2.0`) E2E UI flows automate Jetpack Compose screens on a physical Android device (such as `Moto G34 5G`) or Android Emulator via ADB.

## Scope & Honesty Boundary (CRITICAL)

**What Maestro validates here:**
- App launch, tab navigation (`Hosts`, `Dashboard`, `Desktop`, `Gaming`, `Gamepad`), and theme toggle
- `HostAddressValidator` client-side IPv4 validation errors (`0.0.0.0`, `127.0.0.1`, `8.8.8.8`, empty)
- Offline host probe (`OFFLINE` status + disabled `Generate PIN & Pair`)
- Pairing PIN banner lifecycle, wrong-PIN error recovery, and trusted Vault credential UI states
- Session state indicator transitions (`DISCONNECTED`, `DISCOVERING`, `PAIRING`, `READY`, `STARTING_GAMING`, `ERROR`) and honest `Moonlight missing` diagnostic gating
- Desktop UI Start/Stop gating (`CONDITIONAL_NOT_IMPLEMENTED` honesty)

**What Maestro does NOT validate (and must never be claimed as validating):**
- Real Sunshine H.264/HEVC `NVENC` capture or Android `MediaCodec` video decode/frame pacing
- Real `Opus 48 kHz` `AudioTrack` or `VB-CABLE` host audio streaming
- Real physical USB OTG / Bluetooth controller `InputManager` polling, `ViGEmBus`/`VIIPER` host injection, or `VibratorManager` hardware rumble
- Actual in-stream rendering inside the separate-process GPL-3.0 `com.limelight` APK (`ADR-0004`)

## Compose `testTag` Mapping

`NexaDeskAppScreens.kt` sets `Modifier.semantics { testTagsAsResourceId = true }` on the root `Scaffold` so every `Modifier.testTag(...)` is exposed to Maestro via Android `resource-id` (`id:` selector).

## Emulator vs Physical Device Usage

- **Android Emulator:** `127.0.0.1` is intentionally blocked by `HostAddressValidator`. Use `10.0.2.2` (RFC1918 emulator host alias) with a local Sunshine mock/test server on port `47989`/`47984` to run flows `03`–`06` deterministically without physical hardware.
- **Physical Moto G34 5G:** Override `HOST_IP` with your Windows 11 host's Private LAN IP (`-e HOST_IP=10.227.248.12`) for flow `03+`:
  ```bash
  maestro test apps/android/.maestro/01_app_launch_and_navigation.yaml
  maestro test apps/android/.maestro/02_manual_ip_validation_and_error_states.yaml
  maestro test -e HOST_IP=10.0.2.2 apps/android/.maestro/03_host_discovery_and_manual_probe.yaml
  ```
