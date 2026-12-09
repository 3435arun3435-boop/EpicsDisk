# NexaDesk — Gaming Baseline Report (`20261205-054041` & Historical Cross-Session Comparison)

**Report Date:** `2026-12-05`  
**Branch:** `phase-7/gaming-baseline-and-client-integration` *(from `phase-6/telemetry-soak-hardening` @ `44a19e9e`)*  
**Primary Capture Folder:** `C:\Users\Arun PC\AppData\Local\NexaDesk\soak-reports\20261205-054041`  
**Capture Status:** **PARTIAL BASELINE (`17.2 minutes` / `1,034` samples — truncated cleanly by OS Event `1074` unplanned Windows restart at `05:57:57 IST`)**  
**System Integrity:** Zero system, registry, Auto HDR, firewall, Sunshine, driver, or network changes were performed during capture.

---

## 1. Capture Verification & Validity

| Check | Result | Evidence |
|---|---|---|
| Capture directory exists | **PASS** | `...\soak-reports\20261205-054041` (`samples.csv` + `pretest-snapshot.json`) |
| CSV readability & format | **PASS** | UTF-8 `FileShare.ReadWrite`, `1,034` valid rows parsed by `Import-Csv` |
| Sample rate accuracy | **PASS** | `1.00 sample/sec` (`0` gaps `> 2500 ms`, `MaxGapMs = 2372.6`, `MissedIntervals = 1`) |
| Actual capture window | **MEASURED** | `2026-12-05T00:10:42.023Z` -> `00:27:55.988Z` (`1,034.0s` / `17m 14s`) |
| Active cable verified | **MEASURED** | **`Ethernet 3` = `Remote NDIS Compatible Device #3` (Android USB Tethering `rndis`, `426.0 Mbps`)**, NOT Gigabit PCIe Ethernet (`Realtek PCIe GbE` stayed `Disconnected`). PC `Wi-Fi` (`RTL8188ETV`) reconnected mid-session creating dual default routes (`Metric 0`). |
| Missing values policy | **HONEST** | Game `FPS` = `NOT_MEASURED`; Android client overlay stats = `UNAVAILABLE` / `UNAVAILABLE` (`0` fabricated zeros). |
| Why `summary.json` absent in `054041` | **MEASURED** | Windows Event `1074` (`RuntimeBroker.exe` unplanned restart at `05:57:57`) terminated PowerShell `PID 7924` before `finally {}` block ran (`samples.csv` already safely flushed row-by-row!). |

---

## 2. Metrics Summary (`20261205-054041`)

### Full Capture (`1,034` rows, `0..1034s`)
- **CPU Usage:** Avg `20.83%`, Min `0.2%`, Max `100.0%`
- **Host RAM (`16,209 MB`):** Avg `7,266.26 MB`, Min `4,846.0 MB`, Max `14,809.0 MB` (`91.4%`)
- **Memory Compression:** Avg `67.53 MB`, Min `6.0 MB`, Max `263.4 MB`
- **GPU Utilization (`GTX 1650`):** Avg `19.92%`, Min `0.0%`, Max `100.0%`
- **GPU Temp:** Avg `44.00°C`, Min `37.5°C`, Max `61.6°C`
- **VRAM (`4,096 MB`):** Avg `26.02%`, Min `9.9%`, Max `93.4%`
- **NVENC Util:** Avg `1.45%`, Min `0.0%`, Max `10.0%`
- **ICMP RTT (`10.163.36.27` USB-RNDIS):** `462` replies (`2 ms` median, `4.36 ms` avg, `4 ms` P95, `65 ms` P99, `327 ms` max) and **`572` timeouts** starting abruptly at `t = 268.5s` (`55.3%` post-drop loss!).

### Active Game Window Only (`tlou-i.exe` running: `195` rows, `t = 235..1034s` across two segments)
- **CPU Usage:** Avg `78.94%`, Max **`100.0%`** *(sustained 100% saturation throughout active 3D/load stretches!)*
- **Host RAM Used:** Avg `13,360.76 MB`, Max **`14,809.0 MB`** (`tlou-i.exe` alone avg `8,294.24 MB`, peak **`9,774.2 MB`**!)
- **GPU Utilization:** Avg `74.27%`, Max **`100.0%`** (sustained `95–100%`)
- **GPU Temp:** Avg `52.02°C`, Max `61.6°C` *(zero thermal throttling)*
- **VRAM Usage:** Avg `80.74%`, Peak **`93.4%`** (`~3,825 / 4,096 MB`)
- **NVENC Utilization:** Avg **`1.75%`** (stuck at **`0–4%`** during `100%` CPU / `99%` GPU saturation -> corresponds to the owner's **`1–2 FPS`** symptom!)
- **Stream vs Game Overlap:** `138` rows streaming+game (`Wi-Fi`), `57` rows game-alive/stream-dropped (`Wi-Fi`), **`0`** game+stream rows over `USB-RNDIS` (Moonlight actually streamed over `10.179.80.12` / `10.179.80.30` Wi-Fi!).

---

## 3. Historical Comparison (`2026-12-04` vs `2026-12-05`)

> **Sampling Caveat:** Previous `20261204-*` runs recorded **`~2.0 samples/sec`** due to the pre-fix scheduler bug (`B1`), whereas `20261205-054041` used the hardened **`1.0 sample/sec`** monotonic scheduler. Row counts are therefore not directly comparable 1:1; percentages, averages, peaks, and log event counts are compared instead.

| Metric | `20261204-051107` (Wi-Fi) | `20261204-054231` (Wi-Fi) | `20261204-060318` (Wi-Fi) | `20261205-054041` Active Game (`195`s) | Key Delta |
|---|---|---|---|---|---|
| Sample cadence | `~2.0/s` (`3,679` / `1845.6s`) | `~2.0/s` (`2,379` / `1200.6s`) | `~2.0/s` (`1,972` / `990.3s`) | **`1.0/s`** (`1,034` / `1034.0s`) | Accurate `1s` intervals |
| Collection gaps | `0` | `2` (`max 4729.5ms`) | `0` | **`0`** | Zero collector stalls |
| Game RAM (`tlou-i.exe`) | `~6,214 MB` | — | — | **`9,774 MB` peak (`8,294 MB` avg)** | `+57%` higher game footprint |
| Host CPU | `31.12%` avg | `22.27%` avg | `28.39%` avg | **`78.94%` avg / `100%` sustained** | Extreme CPU starvation |
| GPU Temp Peak | `69.1°C` | `69.7°C` | `69.5°C` | `61.6°C` | Thermal OK across all runs |
| VRAM Peak | `91.4%` | `86.8%` | `88.4%` | **`93.4%`** | Worse VRAM contention |
| NVENC Util | `~7%` avg (`12%` max) | `~7%` (`10%` max) | `~7%` (`10%` max) | **`1.75%` avg (often `0–4%`)** | Encoder starved under load |
| Network Stability | Avg `4.29ms` (`0.16%` loss) | Avg `4.07ms` (`0%` loss) | Avg `5.58ms` (`1.06%` loss) | `4.36ms` ok, **`572/1034` timeouts** (`USB-RNDIS` dead after `t=268.5s`) | USB RNDIS dropped; Moonlight fell onto dual-routed `2.4 GHz` Wi-Fi |
| Sunshine Stability | `8` NvEnc timeouts, `0` crashes | `1` NvEnc timeout, `0` crashes | `2` NvEnc timeouts, `0` crashes | **`6` `Ping Timeout`s, `4` NvEnc timeouts, `sunshine.exe` crash (`0xc0000005`), OS reboot** | Severe session instability |

---

## 4. Measured vs. Inferred Separation
- **Confirmed Measured Facts:** `100%` CPU, `9.77 GB` `tlou-i` RAM, `93.4%` VRAM, `0–4%` NVENC during game load, `USB-RNDIS` ping dying after `t=268.5s`, dual `0.0.0.0/0 Metric 0` routes, `Network 275->277` churn, Phone hotspot serving extra clients (`60:f8:1d:cc:d4:c6`), `QC2Comp` showing `2.47–12.22 fps` (`Pending=0`) on idle desktop, `sunshine.exe 0xc0000005` (`05:48:50`), OS Event `1074` (`05:57:57`).
- **Inferred / Correlated:** Host `100%` CPU + `93.4%` VRAM + DXGI HDR capture (`DXGI_FORMAT_R16G16B16A16_FLOAT` @ `200Hz`) likely starved Desktop Duplication / NVENC (`1–2 FPS`); dual-homed `Wi-Fi` + unstable `USB-RNDIS` likely drove repeated `Ping Timeout` disconnects (`18–47s` after connect). Neither correlation alone proves single-cause causation without isolated A/B re-runs.

---

## 5. Post-Fix 60-Minute Local Soak Verification (`20261209-202011`)

Full clean 60-minute capture completed (`2026-12-09 20:20:12`–`21:20:17 IST`, `3,605.1s`, `3,576` samples, `0` CSV write failures, `0` collection gaps `> 2.5s`) over `AIC8800D80 USB WiFi` (`5 GHz 802.11ac`, `433 Mbps` constant):

| Subsystem | `20261205-054041` (`17.2m` Partial) | `20261209-202011` (`60.1m` Full Soak) | Delta |
|---|---|---|---|
| **Streaming Stability** | `6` `Ping Timeout` drops, `sunshine.exe` crash (`0xc0000005`) | **`0` disconnects, `0` `Ping Timeout`, `0` crashes (`3,576` healthy samples)** | Network & Sunshine stable |
| **Network Latency** | `572/1,034` RNDIS timeouts + `Wi-Fi` dual-route conflict | **`3.39 ms` avg (`2 ms` med, `9 ms` P95, `61 ms` max), `0.17%` loss (`6` isolated drops)** | Clean single-route `5 GHz` path |
| **Host CPU / RAM** | `78.94%` avg / sustained `100%` | **`28.98%` avg gameplay (`1` sample `>= 99.5%`), RAM max `15,957 MB` (`252 MB` avail min)** | CPU starvation resolved; RAM tight |
| **VRAM & NVENC** | `93.4%` peak VRAM, `1.75%` starved NVENC, `4` timeouts | `94.2%` peak VRAM (`3,859 MB`), **`5.01%` steady NVENC**, `9` timeouts (`5` near `Event 4125` HDR) | See `PROP-02/03/04` |

See the dedicated sanitized analysis and `SW-BUG-04` (`encoder_restarts_delta` double-count) fix report in [GAMING_SOAK_20261209_REPORT.md](GAMING_SOAK_20261209_REPORT.md).
