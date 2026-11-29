# Phase 3 — Host Permission Test Results

**Date:** 2026-11-28  
**Status:** **BLOCKED / NOT RUN** — Native Phase 3 host implementation stopped at the Phase 2 entry gate ([PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md)). No permissions were modified, requested, or bypassed.

## Windows 11 x64 (`10.0.22621`, Build `22621`)

| Capability | Expected Behavior | Status | Blocker / Notes |
|---|---|---|---|
| Screen capture (Desktop / Gaming) | Explain capture target; reflect engine status accurately | `BLOCKED` | Phase 2 engine builds and selection incomplete; no Rust/MSVC toolchain installed |
| Audio loopback (WASAPI / engine) | Detect rendering endpoint; report protected/unsupported states | `BLOCKED` | Phase 2 engine builds incomplete |
| Keyboard / mouse input | User-session input; detect UIPI/elevated target boundaries without bypass | `BLOCKED` | Phase 2 engine builds incomplete |
| Virtual gamepad | Report backend (`Virtual HID Broker` vs. `ViGEmBus` EOL vs. none), license, and install state | `BLOCKED` | Driver policy unresolved; no driver approved or installed |
| Startup at login | Explicit user opt-in toggle, off by default | `NOT RUN` | Host manager implementation stopped at Phase 2 gate |

## macOS

| Capability | Expected Behavior | Status | Blocker / Notes |
|---|---|---|---|
| Screen Recording (TCC / ScreenCaptureKit) | Detect `not_determined`/`denied`/`granted`; guide to System Settings; recheck | `NOT RUN` | `NOT RUN — environment unavailable` (no macOS machine available) |
| Accessibility / Input Monitoring | Detect state; guide and recheck; no TCC bypass | `NOT RUN` | `NOT RUN — environment unavailable` |
| Microphone vs. System Audio | Gate system audio by OS (`macOS 14+` Audio Tap) and engine; never conflate mic | `NOT RUN` | `NOT RUN — environment unavailable` |
| Local Network / Firewall | Explain requirements; no silent firewall changes | `NOT RUN` | `NOT RUN — environment unavailable` |
| Virtual gamepad (`Virtual HID Broker`) | Report license/permission status without silent install | `NOT RUN` | `NOT RUN — environment unavailable` (also requires paid `Virtual HID Broker`) |
| Startup helper / Launch Agent | Off by default; no hidden daemon | `NOT RUN` | `NOT RUN — environment unavailable` |
