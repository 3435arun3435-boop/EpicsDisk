# Phase 3 — Host Engine Compatibility Matrix

Fill this matrix only with observed results from the exact upstream tag/commit and target OS. `Planned` is not evidence.

**Current Phase 3 Gate Status (`2026-11-29` on `phase-3/native-host-manager`):** **CLEARED FOR NATIVE IMPLEMENTATION** from frozen Phase 2 tag `phase-2-frozen-2026-11-29` (`10bcb2c`).

| Host OS/version | Mode | Engine/version/SHA | Build | Starts/stops | Real session | Capture | System audio | Keyboard/mouse input | Gamepad injection | Limitations | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Windows 11 x64 (`10.0.22621`) | Desktop | Conditional: `dollarkillerx/NexaDesk` (`v0.1.48` @ `1aec0cbb`) vs. `rustdesk` (`1.5.3` @ `1210eb29`) | `PASS` (`NexaDesk` Release + NativeAOT; `RustDesk` `BLOCKED`) | `PARTIAL` (`DesktopNexaAdapter` unit-tested for private LAN bind & `0.0.0.0` reject) | `PARTIAL` (`nexa-agent` WebRTC SDR live; HDR black screen & UX issues) | `PARTIAL` (SDR works; HDR `R16G16B16A16_FLOAT` broken upstream) | `UNSUPPORTED` (browser `<video muted>`) | `PARTIAL` (`DESK-05..06` `NOT RUN`) | N/A | Desktop stack remains `Conditional` until Phase 3 HDR, audio & touch fixes complete | [DESKTOP_VIEWER_POC_REPORT.md](../phase-2/DESKTOP_VIEWER_POC_REPORT.md), [HOST_SESSION_TEST_RESULTS.md](HOST_SESSION_TEST_RESULTS.md) |
| Windows 11 x64 (`10.0.22621`) | Gaming | Accepted: `SunshineStream/Sunshine` (`v2026.914.233613` Lite @ `63d35f70` / src `738edb64`) | `PARTIAL` (Lite binary verified; source `BLOCKED` on MSYS2) | **`PASS`** (`GamingSunshineAdapter` + PowerShell launcher & `PID 9624` check) | **`PASS`** (`1080p60 @ 10 Mbps` LAN -> `moto g34 5G` verified) | **`PASS`** (`hevc_nvenc`, HDR->SDR tone-map) | `PARTIAL` (`VB-CABLE` `48 kHz` works; 20-min sustain listen pending) | **`PASS`** | `PARTIAL` (`PAD-02`/`07` `PASS` w/ EOL `ViGEmBus`; `Alia5/VIIPER` target pending) | `2.4 GHz` Wi-Fi cap (`<= 10 Mbps`), `Wi-Fi 24 Public` profile churn | [PHASE_3_REPORT.md](PHASE_3_REPORT.md), [LAN_DIRECT_STREAMING_REPORT.md](../diagnostics/LAN_DIRECT_STREAMING_REPORT.md) |
| macOS exact version | Desktop | Deferred (`rustdesk` vs. `dollarkillerx/NexaDesk`) | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | N/A | `DEFERRED — environment unavailable` (no Apple hardware) | [PHASE_2_FINAL_FREEZE.md](../releases/PHASE_2_FINAL_FREEZE.md) |
| macOS exact version | Gaming | Deferred: `SunshineStream/Sunshine` (`738edb64`) | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | `DEFERRED` | `UNSUPPORTED` without paid broker | `DEFERRED — environment unavailable` (no Apple hardware) | [PHASE_2_FINAL_FREEZE.md](../releases/PHASE_2_FINAL_FREEZE.md) |

## Status vocabulary
- `PASS`: tested successfully with evidence.
- `FAIL`: test executed and failed.
- `BLOCKED`: prerequisite or hardware unavailable.
- `NOT RUN`: not executed.
- `UNSUPPORTED`: upstream/OS does not provide the capability in the tested configuration.

Never convert `BLOCKED`, `NOT RUN`, or `UNSUPPORTED` into `PASS`.
