# Track A — `Alia5/VIIPER` Virtual Gamepad Feasibility & Abstraction Design

**Date:** 2026-11-30  
**Target Status:** **RESEARCH + DESIGN + `VirtualGamepadBackend` ABSTRACTION IMPLEMENTED (`NOT INSTALLED` / `NOT LIVE-TESTED` on Windows 11)**

> [!IMPORTANT]
> Per Milestone 4A rules, neither `Alia5/VIIPER`, `vadimgrn/usbip-win2`, nor any third-party driver or filter was downloaded or installed on this host. Live VIIPER hardware/game validation remains **`NOT TESTED` / `UNAVAILABLE`**.

---

## 1. Upstream Architecture & Technical Evaluation (`Alia5/VIIPER`)

| Dimension | Verified Findings (`Alia5/VIIPER` & `usbip-win2`) | Impact on NexaDesk |
|---|---|---|
| **Repository & Maintainer** | `https://github.com/Alia5/VIIPER` (written in Go); observed `v0.9.0` tag in prior audit & current docs | Active open-source successor to EOL `ViGEmBus` |
| **Windows Kernel Dependency** | Requires Windows USB/IP client driver **`vadimgrn/usbip-win2`** (UDE host controller + `usbip2_filter` upper filter communicating over Winsock Kernel) | Modern Windows 10 (1903+) & Windows 11 compatibility relies on WHLK/Microsoft attestation-signed `usbip-win2` drivers; cannot run without kernel driver setup |
| **Privilege / UAC Boundary** | Installing `usbip-win2` UDE/filter drivers modifies kernel driver store and requires **Administrator (UAC) elevation** | NexaDesk unprivileged Host Manager must NEVER elevate silently or install drivers automatically; installation must be a user-approved explicit installer step (Phase 4/5/7) |
| **Licensing Split** | **Standalone `viiper.exe` server + TCP client libraries:** `MIT` license. **`libVIIPER` shared library (`libVIIPER.dll` / `.so`):** **`GPL-3.0`** | **CRITICAL:** Linking `libVIIPER.dll` directly in-process imposes `GPL-3.0` obligations across the host binary. Integrating via localhost TCP API to a separate `viiper` executable avoids in-process GPL contamination (MIT client boundary + external process) |
| **Emulated Devices & Haptics** | Xbox 360 (`x360`), DualShock 4 (`ds4`), DualSense / DualSense Edge (including audio/haptics/trigger capabilities), HID keyboard/mouse | Solves EOL `ViGEmBus` gap (DualSense + adaptive/trigger rumble support) |
| **Network & Security Model** | Exposes USBIP + lightweight TCP feeder API (auto-attach intended for `localhost` / `127.0.0.1` loopback); current VIIPER docs also generate `viiper.key.txt` (`%APPDATA%\VIIPER\viiper.key.txt`) requiring authentication for non-localhost access | NexaDesk policy **MUST** bind VIIPER strictly to `127.0.0.1` loopback (never LAN/WAN interfaces) and pass/validate auth tokens if connecting out-of-process |
| **Sunshine Integration Gap** | Stock `Sunshine v2026.914.233613` (`SunshineStream/Sunshine`) supports paid `Virtual HID Broker` (`libvirtualhid`) and EOL `ViGEmBus`, **not** native `Alia5/VIIPER` | Using VIIPER requires either an external feeder/bridge translating controller events or a patched/custom fork; unmodified Gaming Mode retains EOL `ViGEmBus` strictly for test reference today |

---

## 2. Implemented Abstraction (`crates/host-manager/src/virtual_gamepad.rs`)

Milestone 4A introduces an inspectable, policy-strict abstraction without altering active `ViGEmBus` or touching kernel drivers:

- **`GamepadBackendKind`:**
  - `LegacyVigemTestOnly` — read-only observer for pre-existing EOL `ViGEmBus` (`sc query ViGEmBus` = `RUNNING` -> `DetectedTestOnly` / `CapabilityStatus::Detected`)
  - `ViiperPrototype` — models `Alia5/VIIPER` + `usbip-win2` requirements (`Unavailable` / `CapabilityStatus::Unavailable`; never claims `Ready`)
  - `FutureWindowsSupported` — reserved signed production Windows slot (`Unsupported`)
  - `Mock` — unit-test-only in-memory backend (`MockGamepadBackend`) with simulated slot count, `reset_all_inputs()` tracking, and error injection
- **Trait `VirtualGamepadBackend: Send + Sync`:**
  - `kind()`, `display_name()`, `status()`, `capabilities()`, `ownership()`, `probe()`, `reset_all_inputs()`
- **`VirtualGamepadRegistry`:**
  - `production_read_only()` builds `{LegacyVigemTestOnly, ViiperPrototype, FutureWindowsSupported}` without injecting mock backends.
  - `validate_switch(target, session_active)` refuses switching while a streaming session is active (`ErrorCode::EngineAlreadyRunning`) and refuses promoting any backend that is not verified `Ready` (`ErrorCode::NotImplemented`), preventing silent driver swaps.
- **IPC & CLI Exposure:**
  - `IpcCommand::GetVirtualGamepadStatus` + `HostManager::get_virtual_gamepad_status()` + `nexadesk-host-manager --gamepad-status`.
  - `capabilities.rs::detect_controller_backend()` delegates directly to `virtual_gamepad::detect_legacy_vigem_summary()`, removing duplicated status logic.

---

## 3. Honest Readiness Summary

| Backend | Status in Milestone 4A | Verified Evidence | Production Decision |
|---|---|---|---|
| `ViGEmBus v1.22.0` | `DetectedTestOnly` (`DETECTED`) | Phase 2 live Android USB OTG `PAD-02` & Windows `PAD-07` | **Test-only (EOL upstream 2023-11-02)** — NOT for production shipping |
| `Alia5/VIIPER` + `usbip-win2` | `Unavailable` (`UNAVAILABLE`) | Architecture/licensing/driver research + `ViiperPrototypeBackend` unit tests | **Target candidate** via `MIT` TCP API subprocess (`127.0.0.1`), pending explicit Phase 4/5 admin installer & live Windows 11 tests |
| `MockGamepadBackend` | `Ready` (tests only) | `milestone4a_tests.rs` automated pass | Unit tests only — excluded from `production_read_only()` |
