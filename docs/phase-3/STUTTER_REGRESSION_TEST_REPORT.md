# Stutter Regression Test & Build Report

**Date:** 2026-11-30  
**Branch:** `phase-3/native-host-manager`  
**Honesty Note:** Automated regression tests and live read-only host CLI checks **PASS**, proving classifier, profile, marker, and soak-collector correctness. Physical sustained gameplay revalidation remains **`PENDING USER RUN`** — unit tests alone never prove live stutter resolution.

---

## 1. Automated Test Suite Results (`stutter_incident_tests.rs` & Workspace)

| Suite / Command | Scope Covered | Result |
|---|---|---|
| `cargo fmt --all -- --check` | Full Rust workspace formatting | **`PASS`** (`exit 0`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | All targets & new test binaries | **`PASS`** (`0` warnings) |
| `cargo test --workspace` (`29/29`) | `bridge_tests` (`5/5`), `host_manager_tests` (`10/10`), `milestone4a_tests` (`5/5`), `stability_and_failover_tests` (`5/5`), `stutter_incident_tests` (`4/4`) | **`PASS` (`29/29`)** |
| `cargo build --release -p nexadesk-host-manager` | Native Host Manager CLI/IPC binary | **`PASS`** (`11.88s`) |
| `Test-NexaDesk-GamingLauncher.ps1` | All 9 PS1 scripts AST + config safety + `Mark-NexaDesk-Incident.ps1` + 2s `1s`-interval `nexadesk.soak.v2` collector run | **`PASS` (`23/23`)** |
| `npm test` & `npm run build` (`apps/desktop`) | Frontend helper tests (`4/4`) & TypeScript/Vite production build | **`PASS`** |
| `npx tauri build --no-bundle` | Tauri 2 Release desktop executable (`nexadesk-desktop.exe`) | **`PASS`** |

### Verified Cases in `crates/host-manager/tests/stutter_incident_tests.rs`
1. `parses_real_20min_sunshine_log_anomalies_and_classifies_nvenc_and_enobufs`: Reproduces the original blind spot (`13%` NVENC util appearing healthy), proves fixed classification of `NVENC_ENCODING_BOTTLENECK` + `NETWORK_CONGESTION` (`10055`), and verifies safe dual-session warning with `sunshine_conf_mutated == false`.
2. `handles_missing_telemetry_boundaries_and_conflicting_client_vs_network_metrics`: Verifies `Unknown / InsufficientData` on empty metrics, prevents false `AudioBufferUnderrun` on idle hosts without active UDP streams, verifies `Unknown` on unexplained low `stream_fps`, and confirms healthy Android decode (`4 ms`) + degraded Wi-Fi blames network, never client decoder.
3. `detects_gradual_long_session_thermal_vram_and_jitter_degradation`: Verifies sliding-window detection of thermal drift (`60°C -> 81°C`), VRAM creep (`65% -> 86%`), and jitter drift across multi-minute sequences.
4. `incident_marker_writes_timestamp_non_intrusively_and_works_over_ipc`: Verifies JSONL persistence and live IPC `IpcCommand::MarkIncident`.

---

## 2. Live Non-Destructive Windows Verification (`sunshine PID 11980` Intact)

Executed `nexadesk-host-manager.exe --serve` -> `--telemetry` -> `--mark-incident` -> `--shutdown-manager`:
- **`--telemetry` Live Output:** Automatically parsed live Sunshine logs (`last_event_timestamp: "2026-11-30 01:13:53.346"`) showing `nvenc_encode_timeout_count: 14`, `encoder_recreate_count: 17`, `wsasend_enobufs_count: 7438`, `max_concurrent_sessions: 2`, `hdr_capture_format_detected: true`; emitted `HIGH`-confidence `NVENC_ENCODING_BOTTLENECK` + `NETWORK_CONGESTION` events and `6000 kbps` single-client advisory while `sunshine.conf` remained untouched and `PID 11980` (`StartTime: 29-11-2026 23:45:42`) continued running uninterrupted.
- **`--mark-incident` Live Output:** Returned `{"active_soak_report_dir":null,"note":"Post-fix non-destructive CLI verification marker","timestamp_epoch_ms":1795981688673}` without stopping or restarting Sunshine.
