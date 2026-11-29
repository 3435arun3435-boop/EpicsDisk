# NexaDesk Phase 3 — Gaming Stability & Adaptive Network Implementation Report

**Date:** 2026-11-29 / 2026-11-30  
**Branch:** `phase-3/native-host-manager`  
**Preserved Frozen Phase 2 Tag:** `phase-2-frozen-2026-11-29` (`10bcb2c`)  
**Hardware Baseline:** Intel Core `i7-4790S`, NVIDIA `GeForce GTX 1650` (`4 GB` VRAM), `16 GB` DDR3, Windows 11 Pro, Realtek `RTL8188ETV` (`2.4 GHz` Wi-Fi, `72.2 Mbps` PHY), `VB-CABLE`, Sunshine + Moonlight Android debug (`moto g34 5G` Android 15 + USB OTG XInput gamepad).

---

## 1. Summary of Implemented Capabilities

1. **Host Gaming Telemetry ([telemetry.rs](../../crates/host-manager/src/telemetry.rs)):**
   - Captures Win32 `GetSystemTimes` CPU utilization, RAM used/total, NVIDIA `nvidia-smi` GPU temp, GPU util %, VRAM used/total/pressure %, **NVENC encoder utilization %**, graphics clock MHz, power W, Sunshine TCP/UDP stream state (`47998-48000`), `VB-CABLE` sink health, and controller backend metadata.
   - Explicitly separates `game_rendered_fps` (`None` / `NOT_MEASURED` unless verified by a local RTSS/PresentMon collector) from `stream_target_fps`, and marks external Moonlight phone overlay metrics `CLIENT_TELEMETRY_UNAVAILABLE` rather than fabricating them.
2. **Stutter Root-Cause Classification Engine ([stutter.rs](../../crates/host-manager/src/stutter.rs)):**
   - Implements all 14 root-cause classes (`GAME_RENDERING_BOTTLENECK`, `CPU_BOTTLENECK`, `GPU_BOTTLENECK`, `VRAM_PRESSURE`, `NVENC_ENCODING_BOTTLENECK`, `NETWORK_PACKET_LOSS`, `NETWORK_JITTER`, `NETWORK_CONGESTION`, `CLIENT_DECODER_BOTTLENECK`, `CLIENT_RENDER_BOTTLENECK`, `AUDIO_BUFFER_UNDERRUN`, `CONTROLLER_DISCONNECT`, `THERMAL_OR_POWER_THROTTLING`, `UNKNOWN`) with confidence levels, observed metric strings, non-destructive correction advice, and bounded JSON/CSV history export.
3. **Adaptive Gaming Profile Recommender ([gaming_profiles.rs](../../crates/host-manager/src/gaming_profiles.rs)):**
   - Evaluates `Quality`, `Balanced`, `SmoothGameplay`, and `LowLatency` presets tailored to GTX 1650 `4 GB` VRAM and `2.4 GHz` Wi-Fi capacity.
   - Verified live on `2.4 GHz`: `--recommend-profile quality` cleanly downgraded `1440p` to sustainable `1920x1080` (`10,000 kbps`, `hevc_nvenc`, `balanced`, Audio FX `ON`, HDR `OFF`) with `sunshine_conf_mutated: false` and `requires_user_approval: true`.
4. **Intelligent LAN / Ethernet / Trusted VPN Path Discovery & Failover ([network_failover.rs](../../crates/host-manager/src/network_failover.rs)):**
   - Distinguishes Direct LAN Wi-Fi, Wired Ethernet, and Trusted VPN/Overlay adapters (`Tailscale`, `WireGuard`, `ZeroTier`, `100.x`) without conflating VPN with LAN.
   - Implements full state machine (`DISCOVERING` -> `LAN_AVAILABLE` / `LAN_CONNECTED` / `LAN_DEGRADED` -> `VPN_AVAILABLE` / `FAILING_OVER` -> `RECOVERED` / `CONNECTION_FAILED`), 3-window poor-health hysteresis, 45s cooldown, score delta threshold, and explicit `moonlight_reconnect_required: true` notice (no false claim of zero-drop external Moonlight roaming).
5. **Typed IPC & CLI Surface ([ipc.rs](../../crates/host-manager/src/ipc.rs), [main.rs](../../crates/host-manager/src/main.rs)):**
   - Added allowlisted commands `GetGamingTelemetry` (`--telemetry`), `GetNetworkPaths` (`--network-paths`), and `RecommendGamingProfile` (`--recommend-profile quality|balanced|smooth|low-latency`) over `\\.\pipe\nexadesk-host-manager`.
6. **30-Minute Real-Gameplay Soak Diagnostic Workflow:**
   - Added [Start-NexaDesk-Gaming-SoakTest.ps1](../../scripts/windows/Start-NexaDesk-Gaming-SoakTest.ps1) and [Stop-NexaDesk-Gaming-SoakTest.ps1](../../scripts/windows/Stop-NexaDesk-Gaming-SoakTest.ps1) outputting `samples.csv`, `stutter_events.json`, and `summary.json` under `%LOCALAPPDATA%\NexaDesk\soak-reports\`.
7. **One-Click Sunshine Web UI Automation ([Start-NexaDesk-Gaming.ps1](../../scripts/windows/Start-NexaDesk-Gaming.ps1), [NexaDesk-Gaming-Common.ps1](../../scripts/windows/NexaDesk-Gaming-Common.ps1)):**
   - Reads configured Web UI port (`47990`) and `origin_web_ui_allowed = pc` strictly read-only without exposing Web UI to LAN/WAN, launches `https://127.0.0.1:47990` automatically in the user's default browser after host/port readiness (both cold start and existing instance reuse), and debounces repeated retries (`20s`).

---

## 2. Live Verification Evidence

- **Active Sunshine Stream Preserved (`PID 11980`):** Live `nexadesk-host-manager --telemetry` observed real gameplay encoding (`nvenc_encoder_util_pct: 13%`, `gpu_temp_c: 45.5°C`, `vram_used_mb: 761 / 4096 MB`, `stream_active_udp: true` on UDP `47998-48000`).
- **Live `--network-paths`:** Detected `Wi-Fi:10.227.248.12`, `is_wifi_24ghz: true`, `Public`, `score: 68.0`, `state: LAN_AVAILABLE`.
- **Short Live Soak Verification (`20261130-001533` & `20261130-001539`):** Foreground and background `-AsBackground` runs stopped cleanly via `Stop-NexaDesk-Gaming-SoakTest.ps1`, flushing `samples.csv`, `stutter_events.json`, and `summary.json` (`vramPeakPct: 20.4%`, `gpuTempMaxC: 45.9°C`, `nvencMaxPct: 11%`, `cpuAvgPct: 10.25%`).
- **Launcher Web UI & Debounce:** Run 1 logged `Opened Sunshine Web UI at https://127.0.0.1:47990`; immediate Run 2 logged `Skipped duplicate browser launch (opened 5s ago)`.
- **Physical 30-Minute User Gameplay Soak & Incident Revalidation:** **`FIX IMPLEMENTED — PHYSICAL RETEST PENDING`** *(Forensic investigation of the owner's recurring ~20+ minute session preserved `sunshine PID 11980` logs + `moto g34 5G` `logcat`, proving dual concurrent sessions + Auto HDR `Display 4125` NVENC `encode wait timeout` stalls and `2.4 GHz` `WSAENOBUFS 10055`/RFI congestion; added log anomaly correlation, gradual drift detection, `1s` low-overhead soak collector, and `Mark-NexaDesk-Incident.ps1`. See [STUTTER_INCIDENT_20MIN_ROOT_CAUSE_REPORT.md](STUTTER_INCIDENT_20MIN_ROOT_CAUSE_REPORT.md) and [STUTTER_PHYSICAL_REVALIDATION_PLAN.md](STUTTER_PHYSICAL_REVALIDATION_PLAN.md).)*
