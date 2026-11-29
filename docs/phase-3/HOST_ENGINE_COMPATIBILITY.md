# Phase 3 — Host Engine Compatibility Matrix

Fill this matrix only with observed results from the exact upstream tag/commit and target OS. `Planned` is not evidence.

**Current Phase 3 Gate Status (`2026-11-28`):** **BLOCKED at Phase 2 entry gate.** No Phase 2 unmodified engine builds or real LAN host sessions have completed yet.

| Host OS/version | Mode | Engine/version/SHA | Build | Starts/stops | Real session | Capture | System audio | Keyboard/mouse input | Gamepad injection | Limitations | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Windows 11 x64 (`10.0.22621`) | Desktop | Phase 2 provisional: `rustdesk` (`1.5.3` @ `1210eb29`) vs. `dollarkillerx/NexaDesk` (`v0.1.48` @ `1aec0cbb`) — final selection pending Phase 2 | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | Phase 2 builds blocked (missing Rust, MSVC, CMake, `vcpkg`/`.NET 10`/Flutter) | [PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md) |
| Windows 11 x64 (`10.0.22621`) | Gaming | Phase 2 provisional: `SunshineStream/Sunshine` (`v2026.914.233613` / HEAD @ `738edb64`) | `BLOCKED` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `BLOCKED` | Phase 2 build/install blocked; virtual gamepad backend requires paid `Virtual HID Broker` or EOL `ViGEmBus` policy decision | [PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md) |
| macOS exact version | Desktop | Phase 2 provisional (`rustdesk` vs. `dollarkillerx/NexaDesk`) | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | N/A | `NOT RUN — environment unavailable` (no macOS host; TCC permissions untested) | [PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md) |
| macOS exact version | Gaming | Phase 2 provisional: `SunshineStream/Sunshine` (`738edb64`) | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `NOT RUN` | `UNSUPPORTED` without paid broker | `NOT RUN — environment unavailable` (requires macOS `15.0+` for prebuilt DMG + paid `Virtual HID Broker` for gamepads) | [PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md) |

## Status vocabulary
- `PASS`: tested successfully with evidence.
- `FAIL`: test executed and failed.
- `BLOCKED`: prerequisite or hardware unavailable.
- `NOT RUN`: not executed.
- `UNSUPPORTED`: upstream/OS does not provide the capability in the tested configuration.

Never convert `BLOCKED`, `NOT RUN`, or `UNSUPPORTED` into `PASS`.
