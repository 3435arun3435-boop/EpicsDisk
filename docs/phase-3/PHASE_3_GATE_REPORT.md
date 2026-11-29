# Phase 3 Entry-Gate Report

**Date:** 2026-11-29  
**Gate verdict:** **CLEARED FOR PHASE 3 NATIVE HOST MANAGER IMPLEMENTATION** (Gaming Accepted; Desktop Conditional; macOS Formally Deferred)  
**Branch:** `phase-3/native-host-manager` (branched from frozen Phase 2 tag `phase-2-frozen-2026-11-29` @ `10bcb2c`)  
**Policy basis:** `docs/phase-3/PHASE_3_ANTIGRAVITY_TASK.md`, `docs/phase-3/PHASE_3_START_HERE.md`, and [PHASE_2_FINAL_FREEZE.md](../releases/PHASE_2_FINAL_FREEZE.md).

---

## 1. Gate verification results (`2026-11-29`)

| Prerequisite | Source Checked | Observed State | Result |
|---|---|---|---|
| Phase 1 completion report & acceptance | `docs/phase-1/PHASE_1_REPORT.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md` | Closed on `main` (`6af6d4e`) and pushed to `origin` | **PASS** |
| Phase 2 Freeze Baseline | `docs/releases/PHASE_2_FINAL_FREEZE.md` | Frozen on `phase-2/final-poc-closeout` @ `10bcb2c`, tagged `phase-2-frozen-2026-11-29` | **PASS** |
| Gaming Stack Selection & LAN Proof | `docs/phase-2/PHASE_2_REPORT.md`, `docs/diagnostics/LAN_DIRECT_STREAMING_REPORT.md` | `Sunshine v2026.914.233613` + `Moonlight Android v12.2` + `VB-CABLE` + `PAD-02`/`PAD-07` + One-Click launcher verified | **PASS** (Audio 20-min sustain & WAN-disconnect remain `PARTIAL`/`NOT TESTED`) |
| Desktop Stack Selection & POC | `docs/phase-2/DESKTOP_VIEWER_POC_REPORT.md`, `docs/decisions/ADR-0003-engine-selection.md` | `ADR-0003` updated to **`Conditional`** (SDR WebRTC works; HDR `gpu.rs` black screen, browser audio, and mobile touch UX remain Phase 3 targets) | **CONDITIONAL** |
| Windows 11 Build & Runtime Toolchain | `cargo 1.100.1`, `rustc 1.100.1`, `MSVC 14.44.35207`, `Android SDK 37.0` | Installed & verified (`crates/host-manager` compiles & passes `6/6` tests cleanly) | **PASS** |
| macOS Host & Client Scope | `docs/releases/PHASE_2_FINAL_FREEZE.md` | Apple hardware unavailable | **DEFERRED** |

Because Phase 2 has **not passed**, NexaDesk **stopped native Phase 3 host engine integration** (`crates/host-manager`, `crates/host-protocol`, Windows/macOS adapters, services, and drivers were **not** created or integrated).

---

## 2. Missing prerequisites & failed/blocked items

### 2.1 Missing Windows 11 development toolchains (confirmed by `scripts/phase3_host_preflight.ps1` & `phase2_preflight.ps1`)
- **Rust / MSVC C++:** `rustc`, `cargo`, `cmake`, `ninja`, `vswhere` / Visual Studio 2022–2026 C++ Build Tools — **NOT FOUND**
- **Desktop engine extra tools:** `.NET 10 SDK` (for `dollarkillerx/NexaDesk`), `vcpkg` + `Flutter 3.24.5` + `LLVM 15.0.6` (for `rustdesk`) — **NOT FOUND**
- **Gaming client/host build tools:** JDK `17` (host currently has Java `1.8.0_251`), Android Studio + Android SDK `37` + Android NDK `29.0.14206865` + `adb` (for `moonlight-android`), `Qt 6.11+` MSVC (for `moonlight-qt`), `ffmpeg` / MSYS2 `UCRT64` (if building Sunshine from source) — **NOT FOUND**
- **Optional CLI:** `gh` (`GitHub CLI`) — **NOT FOUND** (HTTPS Git push works via Git Credential Manager)

### 2.2 Missing user approvals & policy decisions
- Explicit approval to install/run the official Sunshine Windows build (including Windows service/firewall rules if tested).
- Policy decision for Gaming Mode host virtual gamepads: Sunshine at `738edb64` requires paid `Virtual HID Broker` (`libvirtualhid`) on macOS (mandatory) and Windows (full controller features), or Windows-only end-of-life `ViGEmBus` (`x360` + `ds4` only).

### 2.3 Missing test devices & target environments
- Physical Android phone with USB debugging (`adb`) for Moonlight Android and Desktop Mode LAN tests.
- Physical Xbox 360/One/Series (USB + Bluetooth), PlayStation, or generic HID controllers for `PAD-01`..`PAD-10`.
- Real macOS host/client machine (`macOS 15.0+` + `Xcode 15+` for Sunshine DMG / Moonlight Qt) — currently **environment unavailable**.

---

## 3. Exact user actions required to unblock Phase 2 and proceed to Phase 3

1. **Install required build toolchains on Windows 11** for the engines you intend to build and test:
   - Rust (`rustup` MSVC toolchain) + Visual Studio Build Tools (C++ desktop workload, Windows SDK, CMake, Ninja)
   - `.NET 10 SDK` (for `dollarkillerx/NexaDesk`) and/or `vcpkg` + `Flutter 3.24.5` + `LLVM 15.0.6` (for `rustdesk`)
   - JDK `17`, Android Studio / SDK `37` / NDK `29.0.14206865` + `adb` (for `moonlight-android`)
2. **Return to branch `phase-2/engine-poc`**, run unmodified Phase 2 builds and Windows -> Android LAN stream tests for `rustdesk/rustdesk` vs. `dollarkillerx/NexaDesk` and `SunshineStream/Sunshine` + `moonlight-android`.
3. **Connect a physical controller and Android phone**, execute `PAD-01`..`PAD-10`, and explicitly approve (or reject) testing `ViGEmBus` / `Virtual HID Broker` on Windows.
4. **Run `scripts/phase3_host_preflight.sh` on a real Mac** (if macOS remains in Phase 3 scope) or formally defer macOS host support for Phase 3.
5. **Finalize `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/decisions/ADR-0003-engine-selection.md`, and `docs/phase-2/PHASE_2_ACCEPTANCE.md`**, then resume Phase 3 native implementation against those exact pinned commits.
