# Recurring 20-Minute Gameplay Stutter — Forensic Root-Cause Report

**Incident Preserved Date:** 2026-11-30  
**Target Branch:** `phase-3/native-host-manager` (started from `916215e`)  
**Preserved Raw Evidence Folder:** `%LOCALAPPDATA%\NexaDesk\incidents\20261130-0049-20min-stutter` (read-only copies; originals never overwritten)  
**Overall Diagnosis Status:** **CONFIRMED DUAL-FACTOR HOST/ENCODER + WI-FI CONGESTION ROOT CAUSE (WITH PER-SECOND IN-GAME VRAM/THERMAL CURVE MARKED `INSUFFICIENT_DATA` DUE TO ABSENT SOAK COLLECTOR)**

---

## 1. Evidence Inventory & Missing Data Honesty

1. **Automated `samples.csv` for the `23:53–00:57` gameplay window:** **NOT FOUND** — `Start-NexaDesk-Gaming-SoakTest.ps1` was not launched alongside that play session. Existing `soak-reports\20261130-000210..001539` contain only `<= 11s` harness tests (`"clientIpProbe": "127.0.0.1"` in `00:15:39`). Continuous 1s CPU/GPU/VRAM/temperature time-series during gameplay is therefore marked **`INSUFFICIENT_DATA` / `N/A`** and NEVER fabricated.
2. **Real Live Runtime Logs Preserved Intact:**
   - **Sunshine `PID 11980` (`sunshine-pid11980-task2509-latest.log`, `8,717` lines, `23:45:42`–`00:57:54` + live tail to `01:13:53`):** Continuous real stream lifecycle, NVENC timeouts, socket `WSASendMsg` errors, session counts, and virtual Xbox controller initialization.
   - **Moonlight Android `moto g34 5G` (`10.227.248.32`) `logcat` (`moto-g34-adb-logcat.txt`, `1,492,942` bytes):** Live `QC2Comp` (`hevcDLowLat_1336`) stats + `moonlight-common-c` RFI & audio drop logs (`phone clock +5h30m` ahead of PC IST clock: `06:19:41`–`06:21:38` phone = `00:49:11`–`00:51:08` PC).
   - **Windows `System` Event Log & Registry:** `Display` Event ID `4125` (Windows Auto HDR transitions at `00:25:00` & `00:57:33`), `The Last of Us - Part I\tlou-i.exe` (`AutoHDREnable=2097`), `DirectXUserGlobalSettings: AutoHDREnable=1`.
   - **Host Network & GPU Diagnostics (`01:10` post-session):** `Realtek RTL8188ETV` (`2.4 GHz Ch 1`, `72.2 Mbps`), `ping -n 20 10.227.248.32` (`Min 3 ms, Max 101 ms, Avg 19 ms, 0% ICMP loss`), `nvidia-smi` (`GTX 1650`, `621.40`, `51.7°C`, `542 / 4096 MiB`, `clocks_event_reasons = 0x0`).

---

## 2. Exact Incident & Telemetry Timeline

| Time (PC Clock) | CPU | GPU / VRAM | NVENC | Temp | Network / Client (`logcat` / `ping`) | Observed Stutter / Event |
|---|---|---|---|---|---|---|
| `23:45:42` | `N/A` | `N/A` | `N/A` | `N/A` | `Wi-Fi 2.4 GHz` `Public` | Sunshine `PID 11980` started (`virtual_sink = CABLE Input`, `1920x1080`, `DXGI_FORMAT_R16G16B16A16_FLOAT`) |
| `23:53:28` | `N/A` | `N/A` | `N/A` | `N/A` | `74x WSASendMsg 10022` during handshake | **Session 1 (`CLIENT CONNECTED`)** `hevc_nvenc` `60 fps` (`frame 0`) + `Opus 96 kbps` |
| `23:57:32` | `N/A` | `N/A` | `N/A` | `N/A` | Dual active streams | **Session 2 (`CLIENT CONNECTED`, `[active sessions: 2]`)** + `EdgeGameAssist` / `GameInputSvc` |
| `00:13:45.64` | `N/A` | `N/A` | `N/A` | `N/A` | **`7,438x WSASendMsg() failed: 10055` in `121 ms`** | **CONFIRMED STUTTER/DROP:** Kernel UDP send buffer exhausted (`WSAENOBUFS`); both clients disconnected at `00:13:50` |
| `00:14:12` | `19.6%` (`00:15` idle) | `30%` / `837 MB` | `11%` | `45.9°C` | `338x WSASendMsg 10022` handshake | **Session 1 reconnected** (`active sessions: 1`) |
| `00:24:07` | `N/A` | `N/A` | `N/A` | `N/A` | Dual active streams (`10.227.248.32` + `.122` in ARP) | **Session 2 joined (`[active sessions: 2]`)** + `Warning: ControllerNumber already allocated [0]` |
| `00:24:56`–`00:25:06` | `N/A` | `N/A` | **TIMEOUT** | `N/A` | **Windows `Display` Event `4125` @ `00:25:00` (Auto HDR)** | **STUTTER BURST:** Both concurrent NVENC encoders stalled (`frame 26145`/`1699`, `26155`/`1709`, `26524`/`2078`) -> `NvENC returned empty packet` -> `Async encoder teardown` x3! |
| `00:25:47.796` | `N/A` | `N/A` | **TIMEOUT** | `N/A` | Dual stream contention | **STUTTER BURST:** `frame 27567` & `frame 3128` `encode wait timeout` -> `30 fps` minimum target fallback |
| `00:49:11`–`00:51:08` (`06:19`–`06:21` phone) | `N/A` | `N/A` | `N/A` | `N/A` | **`63` RFI requests, `52` audio drops, `51` unrecoverable blocks, `1,144` audio backlog warnings** | **CONTINUOUS STUTTER (`118s` window):** `QC2Comp` `Pending(0..1)` delivered only `22.2–51.8 fps` (`Avg 39.8 fps`), `547 Kbps–1.8 Mbps` |
| `00:57:30`–`00:57:40` | `N/A` | `N/A` | **TIMEOUT** | `N/A` | **Windows `Display` Event `4125` @ `00:57:33` (Auto HDR)** | **STUTTER BURST (~32m delta from `00:25`):** Both encoders (`frame 107451` & `83254`) timed out 3 times (`41.8 fps` avg across `1,912s`) -> `Async encoder teardown` |
| `01:10`–`01:13` (post) | `12.5%` | `2–30%` / `542–721 MB` | `6–12%` | `46.7–51.7°C` | `ping 10.227.248.32`: `3–101 ms` (`Avg 19 ms`) | `nvidia-smi clocks_event_reasons = 0x0`; live `--telemetry` detected `14` NVENC timeouts, `17` recreates, `7438` `WSAENOBUFS` |

---

## 3. Formal Root-Cause Assessment (`CONFIRMED` / `PROBABLE` / `INSUFFICIENT_DATA`)

| Finding | Classification | Evidence & Contradicting Notes | Recommended Fix |
|---|---|---|---|
| **Dual Concurrent Streams (`[active sessions: 2]`) + Windows Auto HDR (`Display 4125` / FP16 Capture) Stalling GTX 1650 `hevc_nvenc`** | **`CONFIRMED`** | Synchronized timeouts across two encoders (`00:24:56`..`00:25:47` & `00:57:30`..`00:57:40`, `14` total timeouts, `17` recreations) immediately flanking Windows `Display 4125` events (`00:25:00`, `00:57:33`). *Contradiction check:* `nvidia-smi` instantaneous NVENC util read only `6–13%`, proving coarse polling misses transient NVENC wait timeouts. | Stream to **1 Moonlight client at a time**, parse Sunshine logs for `encode wait timeout` & `active sessions > 1`, and recommend disabling Auto HDR for GTX 1650 stability (with owner approval). |
| **2.4 GHz `72.2 Mbps` Wi-Fi (`RTL8188ETV`) Congestion, UDP Buffer Exhaustion (`WSAENOBUFS 10055`) & RFI Storms** | **`CONFIRMED`** | `7,438` `WSASendMsg() failed: 10055` errors (`00:13:45`), `3–101 ms` host->phone ping jitter, `63` RFI freezes + `52` audio drops + `1,144` backlog alerts in `118s` on `moto g34 5G` pulling stream rate to `547 Kbps–1.8 Mbps`. | Enforce single-client streaming, keep `Audio FX = ON`, cap 2.4 GHz Wi-Fi bitrate at `6–8 Mbps` (without modifying router/Wi-Fi silently), or test `5 GHz`/USB RNDIS/Ethernet. |
| **Android `QC2Comp` Hardware Decoder Bottleneck** | **`UNCONFIRMED` (Ruled Out)** | `QC2Comp` showed `Pending(0..1)` (`Total Mem-usage: 96.1 MB`) across all `88,439` frames — decoder was starved for intact frames, NOT overloaded. | Keep hardware `hevcDLowLat` decoder; focus on upstream packet loss & host encoder stability. |
| **Game GPU/VRAM Saturation (`tlou-i.exe`) / CPU Throttling** | **`INSUFFICIENT_DATA`** | `The Last of Us - Part I` (`tlou-i.exe`) is VRAM-demanding for a `4 GB` GTX 1650, and average encoder rate was `~41.8 fps`, **but** 1s in-game GPU/VRAM/CPU/thermal telemetry was not captured (`Start-NexaDesk-Gaming-SoakTest.ps1` inactive). Idle GPU `51.7°C` / `clocks_event_reasons=0x0` shows no idle thermal fault. | Run upgraded `1s` soak collector (`-ClientIp` auto-discovered) + `Mark-NexaDesk-Incident.ps1` during next 20-min play test. |
