# Stutter Root-Cause Fix & Instrumentation Implementation Report

**Date:** 2026-11-30  
**Branch:** `phase-3/native-host-manager`  
**Scope:** Smallest evidence-backed improvements across Rust Host Manager telemetry/classifier/profiles and Windows soak diagnostics (`sunshine_conf_mutated: false`, `requires_user_approval: true`, zero OS/network/Sunshine config mutation).

---

## 1. Classifier & Telemetry Flaws Identified

Reviewing `telemetry.rs`, `stutter.rs`, `gaming_profiles.rs`, and `Start-NexaDesk-Gaming-SoakTest.ps1` against the preserved 20-minute incident revealed 6 concrete flaws:
1. **Invisible NVENC timeouts & dual-session stalls:** Coarse 5-second `nvidia-smi` polling saw `12–13%` encoder usage while Sunshine suffered `14` `NvEnc: frame ... encode wait timeout` crashes and `17` async encoder teardowns with `[active sessions: 2]`.
2. **Invisible kernel UDP exhaustion (`WSAENOBUFS 10055`):** `7,438` `WSASendMsg() failed: 10055` packet drops went completely unflagged when no active ICMP probe was running.
3. **Loopback probe bug in soak collector:** `Start-NexaDesk-Gaming-SoakTest.ps1` fell back to checking `127.0.0.1` (reporting `0 ms` RTT / `0%` loss in `summary.json` `20261130-001539`).
4. **Blocking 1s `Get-Counter` + repeated `Get-PnpDevice` WMI overhead:** Slowed sampling intervals (`845–1000+ ms` per poll) and prevented lightweight 1-second soak capture.
5. **Missing `Unknown / InsufficientData` & gradual drift handling:** Degraded client FPS with missing triggers returned empty `[]`, while idle hosts without a stream emitted false `AudioBufferUnderrun` on `!vb_cable_available`.
6. **No non-intrusive owner incident marker:** Users lacked a zero-disruption trigger to timestamp exact perceived stutters in-game.

---

## 2. Actual Code Changes Applied

- **`crates/host-manager/src/telemetry.rs`:**
  - Added `SunshineStreamDiagnostics`, `parse_sunshine_log_diagnostics`, and read-only `read_live_sunshine_log_diagnostics` detecting `NvEnc: frame ... encode wait timeout`, `Starting async encoder teardown`, `WSASendMsg() failed: 10055/10022`, `[active sessions: N]`, `ControllerNumber already allocated`, and `DXGI_FORMAT_R16G16B16A16_FLOAT`.
  - Added `IncidentMarker` and `record_incident_marker` writing timestamped entries cleanly to `%LOCALAPPDATA%\NexaDesk\incident-markers.jsonl` and any active soak report directory.
- **`crates/host-manager/src/stutter.rs`:**
  - Added `classify_session_stutter_events` integrating `SunshineStreamDiagnostics` (`NVENC_ENCODING_BOTTLENECK` on encode timeouts / concurrent encoder teardown; `NETWORK_CONGESTION` on `WSAENOBUFS 10055`).
  - Guarded `!vb_cable_available` with `(host.stream_active_udp || client.is_some())` to prevent idle false positives.
  - Added explicit `StutterCause::Unknown` (`ConfidenceLevel::InsufficientData`) when stream FPS is degraded (`< 45 fps`) without a concrete cause or when core telemetry is missing.
  - Added `detect_gradual_degradation(host_samples, net_samples)` comparing early vs late session thirds for thermal creep (`+10°C -> >= 78°C`), VRAM creep (`+15% -> >= 82%`), and jitter drift (`+12ms -> >= 18ms`).
- **`crates/host-manager/src/gaming_profiles.rs`:**
  - Added `recommend_gaming_profile_with_diagnostics` warning explicitly against dual concurrent sessions (`max_concurrent_sessions > 1`) on `2.4 GHz` Wi-Fi / GTX 1650 (`6,000 kbps` conservative Balanced cap) and Auto-HDR (`Display 4125`) FP16 capture transitions, preserving `sunshine_conf_mutated: false` and `requires_user_approval: true`.
- **`crates/host-manager/src/manager.rs`, `ipc.rs`, `main.rs`, `lib.rs`:**
  - Wired `GamingTelemetryReport.sunshine_diagnostics`, `HostManager::mark_incident`, `IpcCommand::MarkIncident`, and CLI `--mark-incident [note]`.
- **`scripts/windows/Start-NexaDesk-Gaming-SoakTest.ps1` & `Mark-NexaDesk-Incident.ps1`:**
  - Upgraded soak default to `1s` low-overhead sampling using zero-wait Win32 `GetSystemTimes` / `GlobalMemoryStatusEx` P/Invoke, throttled `Get-PnpDevice` checks (`15s`), never-loopback client discovery (`NOT_SUPPLIED` vs ADB `wlan0` peer IP), live Sunshine log anomaly tailing, Windows `Display 4125` counting, `COLLECTION_GAP` detection, and non-blocking `Mark-NexaDesk-Incident.ps1`.

---

## 3. Performance Impact & Unchanged System Settings

- **Measured Probe Overhead:** `nvidia-smi`: `~50 ms`, `netsh wlan show interfaces`: `~54 ms`, Win32 `GetSystemTimes`/`GlobalMemoryStatusEx`: `< 1 ms`, vs avoided `Get-NetAdapterStatistics` (`845 ms`) and `Get-Counter` (`~1000 ms`). Total `1s` soak test verified cleanly in automated tests (`Start-NexaDesk-Gaming-SoakTest.ps1 -DurationSeconds 2 -IntervalSeconds 1`).
- **System Preserved Untouched:** `sunshine.conf`, `PID 11980`, Windows Display/Auto-HDR settings, Audio endpoints/volumes, Firewall rules, and Wi-Fi profile were not mutated.
