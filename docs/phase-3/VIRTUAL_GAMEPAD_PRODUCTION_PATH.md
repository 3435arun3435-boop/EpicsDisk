# Track A (Task D) — Virtual Gamepad Production Path & Owner Approval Proposal

**Date:** 2026-11-30  
**Status:** **DESIGN & FEASIBILITY COMPLETE — ZERO NEW DRIVERS INSTALLED IN PHASE 3 (`ViGEmBus v1.22.0` pre-existing Phase 2 install = `RUNNING` / `DetectedTestOnly`, `Alia5/VIIPER` = `NOT INSTALLED` / `Unavailable`)**  
**Driver Mutation Policy:** **STRICTLY READ-ONLY.** Phase 3 automation downloaded, installed, and removed **zero new drivers** (`0` changes to kernel drivers, UDE drivers, USB/IP filters, or virtual HID services).

---

## 1. Live Host Controller Verification & State Reconciliation (`2026-11-30 13:51 IST`)

Verified read-only on Windows 11 Pro via `sc.exe query ViGEmBus`, `sc.exe qc ViGEmBus`, `Get-PnpDevice`, and `nexadesk-host-manager --gamepad-status`:

| Layer | `nefarius/ViGEmBus v1.22.0` *(Phase 2 Manual Install)* | `Alia5/VIIPER` + `vadimgrn/usbip-win2` *(Production Target)* |
|---|---|---|
| **Installed on OS** | **YES** (`\SystemRoot\System32\drivers\ViGEmBus.sys`, `START_TYPE = SYSTEM_START`) | **NO** (`0` binaries/drivers installed) |
| **Present in Windows PnP** | **YES** (`Status = OK`, `System`, `ROOT\SYSTEM\0001`) | **NO** |
| **Kernel Service State** | **RUNNING** (`TYPE: 1 KERNEL_DRIVER`, `STATE: 4 RUNNING`) | **NOT RUNNING / ABSENT** |
| **NexaDesk Detection (`virtual_gamepad.rs`)** | **DETECTED (`DetectedTestOnly`)** — intentionally marked `production_approved = false`, `eol_driver = true` (EOL `2023-11-02`), `managed_by_nexadesk = false` | **UNAVAILABLE (`Unavailable`)** — never claims `Ready` |

- **Switching Safety Policy (`VirtualGamepadRegistry::validate_switch`):** Blocks switching virtual gamepad backends while an active Gaming or Desktop session is running (`ErrorCode::EngineAlreadyRunning`) and blocks selecting any unverified backend (`ErrorCode::NotImplemented`).

---

## 2. Architecture & Production Candidate Comparison

| Solution | Kernel Driver / Signing | License Boundary | Device Emulation Scope | Sunshine / Desktop Compatibility | Production Viability |
|---|---|---|---|---|---|
| **`nefarius/ViGEmBus v1.22.0`** *(Current Installed)* | Microsoft attestation-signed (`ViGEmBus.sys`), **EOL since `2023-11-02`**, unmaintained | BSD-3-Clause (EOL archive) | Xbox 360 (`XInput`), DualShock 4 | Stock Sunshine (`v2026.914.233613`) uses it directly today; `PAD-02` / `PAD-07` verified in Phase 2 | **NOT FOR PRODUCTION SHIPPING.** Keep strictly for Phase 2/3 reference testing. |
| **`Alia5/VIIPER` + `vadimgrn/usbip-win2`** *(Primary Open-Source Candidate)* | `usbip-win2` UDE host controller + `usbip2_filter` upper filter (requires WHLK / Microsoft attestation-signed Windows 10/11 binaries + **Admin UAC install**) | Standalone `viiper.exe` server + TCP client protocol are **`MIT`**; `libVIIPER` shared C library is **`GPL-3.0`** | Xbox 360, DualShock 4, **DualSense / DualSense Edge** (haptics & trigger effects), HID keyboard/mouse | Requires external `127.0.0.1` loopback TCP feeder bridge or Sunshine/input feeder patch (`SunshineStream/Sunshine` does not natively embed VIIPER) | **RECOMMENDED OPEN-SOURCE PRODUCTION TARGET** (with loopback auth + explicit Phase 4/5 Admin installer). |
| **LizardByte `Virtual HID Broker` (`libvirtualhid`)** | Proprietary/LizardByte commercial driver stack used in newer Sunshine releases | Non-MIT / external proprietary broker boundary | Xbox, DualShock, HID peripherals | Supported directly by recent Sunshine builds, requires separate LizardByte distribution/licensing terms | **NOT PREFERRED** due to proprietary dependency vs NexaDesk open ownership. |
| **`HIDMaestro` / Custom KMDF Virtual HID** | Custom Windows KMDF + WHLK EV code-signing & Microsoft Hardware Dev Center attestation required | Full NexaDesk ownership possible | Configurable XInput / HID descriptors | Requires full driver development, WHLK testing, and ongoing Windows kernel maintenance | **DEFERRED** (excessive kernel signing/maintenance cost compared to `usbip-win2`). |

---

## 3. Recommended Production Architecture (`Alia5/VIIPER` Subprocess Model)

If approved for Phase 4/5, NexaDesk should integrate `Alia5/VIIPER` strictly under these security and architectural guardrails:

1. **Out-of-Process MIT Client Boundary:**
   - Launch `viiper.exe` (installed via explicit Phase 4/5 MSI/UAC installer) as an isolated local subprocess rather than dynamically linking `libVIIPER.dll` (`GPL-3.0`) directly into unprivileged IPC components.
   - Communicate exclusively over **`127.0.0.1` loopback TCP** (never bound to `0.0.0.0`, Wi-Fi, Ethernet, or VPN addresses).
2. **Authentication & Key Handling:**
   - Honor VIIPER's local `viiper.key.txt` authentication secret with strict user-only ACLs; fail closed if any non-loopback bind attempt is configured.
3. **Explicit Privilege Boundary (Least Privilege):**
   - `usbip-win2` driver setup runs **only** inside a signed Windows installer (`MSI` / elevation prompt initiated explicitly by the user), NEVER silently from `nexadesk-host-manager` or the Tauri tray UI.
   - `VirtualGamepadBackend::reset_all_inputs()` sends all-zero neutral reports immediately on WebRTC/Moonlight disconnect, session stop, or view-only permission downgrade so held triggers/sticks cannot get stuck.
4. **Coexistence With Active Sunshine (`ViGEmBus`):**
   - Never attach or detach `ViGEmBus` vs `VIIPER` while a session is live (`VirtualGamepadRegistry::validate_switch`).
   - Retain `ViGEmBus` only until VIIPER passes parity testing on Windows 11 with **The Last of Us - Part I** + Moto G34 5G USB OTG / Bluetooth gamepad tests.

---

## 4. Explicit Owner Decision & Approval Required Before Any Installation

> [!IMPORTANT]
> **No kernel driver will be downloaded or installed without explicit owner sign-off on all four items below:**

| Approval Item | Question for Project Owner | Recommended Decision | Status |
|---|---|---|---|
| **1. Production Driver Choice** | Approve `Alia5/VIIPER` + signed `vadimgrn/usbip-win2` over EOL `ViGEmBus` / Virtual HID Broker? | **Approve `VIIPER + usbip-win2`** | **`PENDING OWNER APPROVAL`** |
| **2. Admin UAC Timing** | When should the manual UAC driver install happen? | **Defer to Phase 4/5 Controlled Driver Milestone (NOT during Phase 3 Gaming Stutter validation)** | **`PENDING OWNER APPROVAL`** |
| **3. Legacy `ViGEmBus` Policy** | Keep existing `ViGEmBus v1.22.0` untouched during Phase 3 soak retests, then mark `TestOnly` before removal? | **Keep untouched now; deprecate after VIIPER parity pass** | **`PENDING OWNER APPROVAL`** |
| **4. Gamepad Test Scope** | Which games + controller modes must pass (`USB OTG` + `Bluetooth`, DualSense/Xbox 360 rumble, zero disconnect stuck inputs)? | **`tlou-i.exe` + Windows `joy.cpl` verify** | **`PENDING OWNER APPROVAL`** |
