# Phase 3 — Milestone 3: Windows System Tray & Native Host Control Dashboard Report

**Date:** 2026-11-29  
**Branch:** `phase-3/native-host-manager`  
**Milestone 2 Baseline:** `8b282bf`  
**Frozen Phase 2 Baseline:** `phase-2/final-poc-closeout` @ `10bcb2c`, tag `phase-2-frozen-2026-11-29`

---

## 1. Architecture Summary

`apps/desktop/` implements the Phase 3 **Windows System Tray + Native Host Control Dashboard** built on **Tauri 2 + React 19 + TypeScript + Rust**, communicating exclusively with `nexadesk-host-manager --serve` (`crates/host-manager`) over the local authenticated Windows Named Pipe `\\.\pipe\nexadesk-host-manager`.

- **Zero Direct Sunshine Spawning in UI:** All Gaming, Desktop, Capabilities, Session, and Emergency Disconnect calls traverse `HostManagerBridge` (`apps/desktop/src-tauri/src/bridge.rs`) -> `\\.\pipe\nexadesk-host-manager`.
- **Non-Blocking Async IPC Layer:** Every Tauri command (`src-tauri/src/lib.rs`) executes on `tauri::async_runtime::spawn_blocking` alongside a client-side `LOCAL_PIPE_SERIALIZER` mutex so the WebView2 UI loop and System Tray never freeze during hardware capability probes.
- **Fast HostStatus Optimization (`crates/host-manager`):** Added `CapabilityProbe::probe_fast_network` (5s cached `detect_active_lan_and_profile()` + live PID/TCP/UDP probing) and patient `ERROR_PIPE_BUSY` (`WaitNamedPipeW`) retries in `ipc.rs` so status polls stay responsive alongside heavy `--capabilities` probes.

## 2. Implemented UI & Tray Components

- **Windows System Tray ([tray.rs](../../apps/desktop/src-tauri/src/tray.rs)):**
  - Dynamic 32x32 RGBA status icon (`RunningHealthy`, `RunningIdle`, `Attention`, `Stopped`, `Error`) rendered natively in memory.
  - All 8 required menu entries: `Open NexaDesk`, live `Gaming Host Status: ...`, `Start Gaming`, `Stop Gaming`, `Emergency Disconnect`, `Desktop Status: CONDITIONAL_NOT_IMPLEMENTED`, `Open Diagnostics`, and `Exit UI`.
  - Left-clicking the tray icon restores and focuses the dashboard window; clicking window Close (`X`) minimizes to System Tray without terminating `nexadesk-host-manager` or active Sunshine streaming.
- **Tauri Bridge & Executable Locator ([bridge.rs](../../apps/desktop/src-tauri/src/bridge.rs)):**
  - Discovers sibling `nexadesk-host-manager.exe` strictly by fixed filename, detects if `--serve` is already running (preventing duplicate launches), or starts `--serve` with `CREATE_NO_WINDOW` and bounded Named Pipe readiness wait (`6s`).
  - Enforces redacted `BridgeError` outputs (`pin=`, `token=`, `password=`, user home paths stripped).
  - Least-privilege [capabilities/default.json](../../apps/desktop/src-tauri/capabilities/default.json) + CSP (`default-src 'self'`), zero `plugin-shell`, zero `plugin-fs`, and zero HTTP/TCP management endpoints.
- **React 19 + TypeScript Dashboard (`apps/desktop/src/`):**
  - 7 navigation views: **Overview**, **Gaming**, **Desktop**, **Hardware**, **Diagnostics**, **Settings**, and **About**, with Dark / Light theme switching.
  - **Gaming Card:** Live PID, ownership (`MANAGED_BY_NATIVE` vs `POWERSHELL_LAUNCHER` vs `EXTERNAL_UNMANAGED`), TCP port pills (`47984`, `47989`, `47990`, `48010`), UDP ports, encoder/audio/controller summary, `START GAMING`, `STOP GAMING`, `RESTART / RECOVER`, and `CHECK HEALTH`.
  - **Desktop Card:** Explicitly renders `CONDITIONAL_NOT_IMPLEMENTED`, lists HDR `R16G16B16A16_FLOAT` and `<video muted>` limitations, and keeps `Start Desktop` / `Stop Desktop` buttons disabled.
  - **Hardware Card:** Full `--capabilities` display distinguishing `SUPPORTED`, `AVAILABLE`, `DETECTED`, `UNSUPPORTED`, `NOT_TESTED`, `UNAVAILABLE`, and `ERROR`.
  - **Settings & Diagnostics:** Explicit lifecycle matrix distinguishing `Close Window (X)`, `Exit UI`, `Shutdown Host Manager`, `Stop Gaming`, and `Emergency Disconnect`, plus sanitized live diagnostics JSON and Safe Refresh.

## 3. Build, Static & Automated Test Results

| Check | Status | Measured Output |
|---|---|---|
| `npm test` (`statusHelpers.test.ts`) | **`PASS`** | `4/4` TypeScript unit tests passed (`node --experimental-strip-types --test`) |
| `npm run build` (`tsc --noEmit && vite build`) | **`PASS`** | Built cleanly (`dist/index.html`, `270.11 kB` JS, `6.92 kB` CSS in `~290 ms`) |
| `cargo fmt --all -- --check` | **`PASS`** | Exit `0` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **`PASS`** | Exit `0` across `nexadesk-host-manager` + `nexadesk-desktop` |
| `cargo test --workspace` (`host_manager_tests`) | **`PASS`** | `10/10` passed (`0.15s`) |
| `cargo test --workspace` (`bridge_tests`) | **`PASS`** | `5/5` passed (`0.35s`), including `test_real_windows_named_pipe_bridge_roundtrip` |
| `cargo build --release -p nexadesk-host-manager` | **`PASS`** | Built `target/release/nexadesk-host-manager.exe` |
| `npx tauri build --no-bundle` | **`PASS`** | Built `target/release/nexadesk-desktop.exe` (Windows GUI + System Tray + embedded WebView2 UI) |

## 4. Live Windows 11 Verification Results (Section 12)

Executed directly against `target/release/nexadesk-desktop.exe` and `target/release/nexadesk-host-manager.exe` using Windows `UIAutomationClient` & Win32 window inspection:

| Live Scenario | Status | Measured Evidence |
|---|---|---|
| App startup & tray registration | **`PASS`** | `1_UI_OPENED=True VIS=True`, window `NexaDesk — Native Host Control`, tray icon & tooltip created |
| Initial `NOT_RUNNING` detection | **`PASS`** | `2_INITIAL_MANAGER_STATE=NOT_RUNNING`; UI showed Start Host Manager banner without silent autostart |
| UI `Start Host Manager` -> Named Pipe connect | **`PASS`** | `3_MANAGER_STARTED_BY_UI=True`, `PIPE_STATE=READY`, `LAN=10.227.248.12`, `NET=Public`, `CONN=CONNECTION_NEEDS_ATTENTION` |
| Gaming start, duplicate check, TCP health (`--serve` + UI) | **`PASS`** | Started `PID 2376` (`MANAGED_BY_NATIVE`), repeated start kept `COUNT=1`, UI rendered `[47984, 47989, 47990, 48010]` `OPEN` & encoders/VB-CABLE/ViGEmBus |
| Close (`WM_CLOSE`) minimizes to Tray preserving active Gaming | **`PASS`** | `5_CLOSE_TO_TRAY UI_ALIVE=True WIN_HIDDEN=True MANAGER_ALIVE=True SUNSHINE_ALIVE=True` |
| UI `STOP GAMING` stops Native-managed Sunshine | **`PASS`** | `6_STOP_MANAGED_FROM_UI SUNSHINE_LEFT=0` |
| UI `Emergency Disconnect` clears active managed session | **`PASS`** | `REOPEN_AND_EMERGENCY_VERIFIED BEFORE=1 AFTER=0` |
| External unmanaged Sunshine protection in UI | **`PASS`** | External Sunshine `PID 7316` surfaced as `EXTERNAL_UNMANAGED`; UI `STOP GAMING` left `EXT_STILL_ALIVE=True` |
| Desktop disabled state (`NOT_IMPLEMENTED`) | **`PASS`** | `9_DESKTOP_DISABLED START_ENABLED=False STOP_ENABLED=False` |
| Hardware & Diagnostics views | **`PASS`** | Real `--capabilities` & redacted diagnostics verified on live UI screenshots |
| UI `Shutdown Host Manager` -> clean stop & reopen reconnect | **`PASS`** | `10_SHUTDOWN_FROM_UI MANAGER_ALIVE=False PIPE_STATE=NOT_RUNNING` (`SHUT_EXIT=0`); reopening reconnected automatically (`REOPEN_RECONNECTED=True`) |
| Security boundary check (Public Wi-Fi, firewall, drivers) | **`PASS`** | `Wi-Fi` remained `Public`; zero firewall rules altered, zero drivers/services/startup entries added |
| PowerShell fallback check (`Check-NexaDesk-Gaming.ps1`) | **`PASS`** | `"State": "SUNSHINE NOT RUNNING"`, `"SunshineFound": true` |
| Physical Android Moonlight stream driven from UI | **`NOT TESTED`** | Active Windows `Wi-Fi` profile is `Public`; no firewall/profile policy bypass performed |

## 5. Known Limitations & Next Step

- Active Wi-Fi profile (`Jio fiber 5G 185`) is currently `Public` (correctly triggering `CONNECTION_NEEDS_ATTENTION` until the user switches it to `Private` in Windows Network Settings for physical Android LAN streaming tests).
- Desktop Mode HDR `R16G16B16A16_FLOAT` tone-mapping / browser audio and `Alia5/VIIPER` virtual controller integration remain intentionally outside Milestone 3 and queued for the next Phase 3 milestone.
