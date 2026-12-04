# NexaDesk — Gaming Telemetry Accuracy & Stability Hardening Report

**Date:** `2026-12-04`  
**Branch:** `phase-6/telemetry-soak-hardening` *(branched from `phase-6/secure-control-plane-mvp` @ `0d61ccd6`)*  
**Status Classification:** **Implemented & Locally Unit/Integration Tested | Physical Hardware Re-validation Pending Owner Run | Not `PRODUCTION READY`**

---

## 1. Status Matrix

| Scope | Classification | Notes |
|---|---|---|
| Soak collector bug fixes (`B1..B4`) | **Implemented / Locally Tested** | Verified via `19/19` Pester suite + `Test-NexaDesk-GamingLauncher.ps1`. |
| Extended host/network/stream/client honesty (`Phase C`) | **Implemented / Locally Tested** | Zero fabrication when ADB or external FPS collectors are unavailable. |
| NVENC/Sunshine 8-class diagnostics + GTX 1650 profiles (`Phase D`) | **Implemented / Locally Tested** | Read-only recommendations validated against installed Sunshine `v2026.914.233613` schema; zero `sunshine.conf` mutations. |
| 16 GB RAM / 4 GB VRAM pressure & correlation analyzer (`Phase E`) | **Implemented / Locally Tested** | Read-only analysis with co-occurrence caveats (`INFERRED`, not causal proof). |
| Network Profile A/B/C honest hardware comparison (`Phase F`) | **Implemented / Locally Tested** | Distinguishes SSID (`Jio fiber 5G`), actual band (`2.4 GHz`), `RTL8188ETV 802.11n`, and disconnected `Realtek PCIe GbE`. |
| GitHub Actions CI parity (`Phase G/J`) | **Pending CI Push Verification** | Executed locally; CI job status reported after push completion. |
| Post-hardening live gaming benchmark | **Hardware Test Pending** | No new post-fix 30-min gameplay soak run executed yet; performance improvement is **NOT YET MEASURED**. |
| Active OS / Sunshine / Registry mutations | **Pending Owner Approval** | Requires explicit owner sign-off and single-variable A/B testing ([GAMING_AB_TEST_PROTOCOL.md](GAMING_AB_TEST_PROTOCOL.md)). |

---

## 2. Bugs Fixed in `Start-NexaDesk-Gaming-SoakTest.ps1` & `NexaDesk-Gaming-Common.ps1`

### Bug B1 — Double Sampling Frequency (`~2 samples/sec` vs `1 sample/sec`)
- **Measured Defect (`20261204-*` session captures):** Line-order calculation computed `$sleepMs` *before* advancing `$nextTickAt`. Whenever a sample iteration took > `~200 ms`, the next tick computed a negative sleep, executed immediately inside the same second (`N.0` and `N.2`), and doubled row output (`3,679` rows in `1,845.6s`; `6,412` rows across `~55.6m`).
- **Fix Implemented:** Added monotonic `New-NexaDeskSampleScheduler` and `Step-NexaDeskSampleScheduler` (`System.Diagnostics.Stopwatch`) with strictly unique slot indices (`SlotIndex`), drift-free interval sleeping, `sample_seq`, `scheduled_elapsed_s`, `scheduling_delay_ms`, and explicit `missed_intervals_delta`.
- **Before vs After Sample Accuracy:**
  - *Before (observed `20261204-051107`):* `3,679` samples in `1,845.6s` (`1.99 samples/sec`).
  - *After (measured local `DurationSeconds=2 -IntervalSeconds 1 -SkipHardwareProbes` dry run):* Exact **`2` samples (`sample_seq = 0, 1`) in `~2.0s` (`1.00 sample/sec`, `missedIntervals = 0`)**.

### Bug B2 — Missing `XnaComposite` Virtual Xbox 360 Controllers
- **Measured Defect:** `Get-PnpDevice` filtered only `HIDClass,System,Xbox360Peripherals`. Windows 11 places ViGEm/Xbox 360 controllers (`USB\VID_045E&PID_028E`) under PnP class `XnaComposite`, yielding `controller_present_count = 0` throughout active gameplay even while Sunshine logged active Xbox 360 gamepad input.
- **Fix Implemented:** Added `Resolve-NexaDeskControllersFromDevices` and `Get-NexaDeskControllers` querying `XnaComposite,Xbox360Peripherals,HIDClass,System,Bluetooth`, deduplicating duplicate `VID_045E&PID_028E` child HID nodes, rejecting unrelated system/audio/keyboard/storage/network controllers, separating virtual bus drivers (`BusDevices`), and tracking `controller_present_count` separately from `controller_connected_count` (`Status = OK`).

### Bug B3 — Missing Automatic Game Process Detection
- **Measured Defect:** Omitting `-GameProcess` left `game_alive = False` even while `D:\Games\The Last of Us - Part I\tlou-i.exe` (`PID 1968`) consumed `~6.2 GB` RAM and `~98%` GPU.
- **Fix Implemented:** Added `Resolve-NexaDeskGameProcessStatus` and `Update-NexaDeskGameLifecycle` supporting case-insensitive explicit overrides (including `.exe` normalization and comma-separated lists), a configurable multi-game candidate list (`$script:NexaDeskDefaultGameCandidates` + `-GameCandidates`), library path discovery (`\Steam\steamapps\common\`, `\Epic Games\`, `\Games\`, `\XboxGames\`, `\GOG Galaxy\Games\`), and `Started` / `Restarted` / `Exited` transition tracking.

### Bug B4 — CSV File-Lock Crash on Concurrent External Reads
- **Measured Defect:** At `30m43s` into capture `20261204-051107`, external `Import-Csv` inspection caused `Add-Content` in `Start-NexaDesk-Gaming-SoakTest.ps1` to abort with `IOException: The process cannot access the file ... because it is being used by another process`. Also avoided PowerShell 5.1's `PSToObjectArrayBinder` `@($List)` exception.
- **Fix Implemented:** Added `New-NexaDeskSafeCsvWriter`, `Format-NexaDeskCsvField`, and `Write-NexaDeskCsvLineSafe` using `[System.IO.File]::Open(..., FileMode::Append, FileAccess::Write, FileShare::ReadWrite)`, UTF-8 without BOM, explicit `.Flush()`, RFC 4180 quoting/escaping, bounded retry backoff, zero-loss pending line buffering (`PendingLines`), and tracked `writerStats` (`attemptCount`, `successCount`, `retryCount`, `failureCount`, `errors`).

---

## 3. Diagnostic Capabilities Added (`Get-NexaDeskGamingDiagnostics.ps1`)
1. **8-Class Diagnostic Engine (`Resolve-NexaDeskDiagnosticEvents`):** `NVENC_TIMEOUT`, `VRAM_PRESSURE`, `NETWORK_JITTER`, `NETWORK_TIMEOUT`, `SUNSHINE_PROCESS_FAILURE`, `GPU_RESOURCE_PRESSURE`, `COLLECTION_GAP`, and `UNKNOWN`, each carrying `timestamp_utc`, `confidence`, `epistemic_status` (`MEASURED` | `INFERRED` | `SUSPECTED`), `evidence`, and `supporting_telemetry`.
2. **GTX 1650 Sunshine Profile Generator (`Get-NexaDeskSunshineProfileRecommendations`):** Validates `hevc_mode`, `nvenc_preset`, `nvenc_twopass`, `nvenc_spatial_aq`, `nvenc_realtime_hags`, `nvenc_split_encode`, `nvenc_latency_over_power`, `nvenc_vbv_increase`, `nvenc_h264_cavlc`, and `fec_percentage` against installed `Sunshine v2026.914.233613` schema (`sunshineConfMutated = false`, `requiresOwnerApproval = true`) with backup & rollback commands.
3. **16 GB RAM / 4 GB VRAM Report (`Get-NexaDeskMemoryPressureReport`):** Threshold checks, game & Sunshine memory tracking, Windows `Memory Compression` footprint, and correlation notes.
4. **Honest Network Comparison (`Resolve-NexaDeskNetworkProfileComparison`):** Compares Profile A (current Wi-Fi), Profile B (Wired Ethernet — `UNAVAILABLE_NOT_CONNECTED` when unplugged), and Profile C (`5 GHz` Wi-Fi — `UNAVAILABLE_HARDWARE` on `2.4 GHz` `RTL8188ETV`).

---

## 4. Verification & Known Limitations
- **Commands Executed Locally:**
  - `Invoke-Pester -Path '.\tests\powershell\Start-NexaDesk-Gaming-SoakTest.Tests.ps1' -PassThru` -> `19/19 PASSED` (`0` failed).
  - `powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Test-NexaDesk-GamingLauncher.ps1"` -> see latest run counts recorded cleanly.
  - `powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Get-NexaDeskGamingDiagnostics.ps1" -SoakReportDir "...\20261204-051107"` -> `exit 0`.
  - `python compliance/SBOM/generate_workspace_sbom.py --check` & `Check-NexaDesk-ReleaseHygiene.ps1` -> verified clean.
- **Remaining Limitations:**
  - Moonlight Android client overlay (`Avg FPS`, decode latency, drops, skin temperature) requires USB/Wireless ADB or owner visual logging; when ADB is absent, fields remain explicit `UNAVAILABLE` (`null`).
  - Game rendered FPS remains `EXTERNAL_FPS_COLLECTOR_NOT_ATTACHED` (`NOT_MEASURED`) until an external GPU frame-time/PresentMon collector is integrated and owner-approved.
  - Post-hardening real gameplay soak benchmarks and hardware profile A/B experiments remain **Pending Owner Execution**.
