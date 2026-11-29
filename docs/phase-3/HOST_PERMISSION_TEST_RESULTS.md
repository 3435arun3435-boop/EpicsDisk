# Phase 3 — Host Permission Test Results

**Date:** 2026-11-29  
**Status:** **IN PROGRESS (Windows 11 Read-Only Probes `PASS` / macOS `DEFERRED`)** — `nexadesk-host-manager --capabilities` verified live Windows 11 permissions & capability discovery without altering drivers, firewall, or HDR settings.

## Windows 11 x64 (`10.0.22621.4317`, Build `22621`)

| Capability | Expected Behavior | Status | Measured Result / Notes |
|---|---|---|---|
| Screen capture (Desktop / Gaming) | Explain capture target; report HDR/engine state accurately | **`PASS`** | `--capabilities` detected `NVIDIA GeForce GTX 1650`, `nvenc_status: SUPPORTED`, `dxgi_hdr_support: AVAILABLE`, `display_hdr_active: DETECTED`, `display_count: 1` |
| Audio loopback (WASAPI / VB-CABLE) | Detect rendering endpoint without claiming untested audio | **`PASS`** | Detected `vb_cable_status: AVAILABLE` (`CABLE In 16ch`, `CABLE Input (VB-Audio Virtual Cable)`) |
| Keyboard / mouse input & permissions | Enforce or honestly report `Unsupported`/`Partial` toggles | **`PASS`** | `HostManager::set_session_permissions` rejects unsupported `view=false` (`UnsupportedEngineCapability`); unit-tested (`test_session_permissions_honesty_and_failure_backoff`) |
| Virtual gamepad | Report backend, license, and install state without silent installs | **`PASS`** | Detected `ViGEmBus v1.22.0 (EOL Phase 2/3 test-only)` (`DETECTED`), production target `Alia5/VIIPER v0.9.0` |
| Network / Firewall profile awareness | Detect `Public` vs `Private` without silent firewall edits | **`PASS`** | Detected active `Wi-Fi` `10.227.248.12`, `Public` profile warning & `Public` rule warning accurately |
| Startup at login | Off by default | **`PASS`** | Desktop shortcuts remain manual one-click (`Install-NexaDesk-Shortcuts.ps1`) |

## macOS

| Capability | Expected Behavior | Status | Blocker / Notes |
|---|---|---|---|
| Screen Recording (TCC / ScreenCaptureKit) | Detect `not_determined`/`denied`/`granted`; guide to System Settings; recheck | `NOT RUN` | `NOT RUN — environment unavailable` (no macOS machine available) |
| Accessibility / Input Monitoring | Detect state; guide and recheck; no TCC bypass | `NOT RUN` | `NOT RUN — environment unavailable` |
| Microphone vs. System Audio | Gate system audio by OS (`macOS 14+` Audio Tap) and engine; never conflate mic | `NOT RUN` | `NOT RUN — environment unavailable` |
| Local Network / Firewall | Explain requirements; no silent firewall changes | `NOT RUN` | `NOT RUN — environment unavailable` |
| Virtual gamepad (`Virtual HID Broker`) | Report license/permission status without silent install | `NOT RUN` | `NOT RUN — environment unavailable` (also requires paid `Virtual HID Broker`) |
| Startup helper / Launch Agent | Off by default; no hidden daemon | `NOT RUN` | `NOT RUN — environment unavailable` |
