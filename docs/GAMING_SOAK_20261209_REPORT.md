# NexaDesk — Post-Fix 60-Minute Gaming Soak Report (`20261209-202011`)

**Report Date:** `2026-12-09`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Local Raw Capture Folder *(excluded from Git)*:** `%LOCALAPPDATA%\NexaDesk\soak-reports\20261209-202011`  
**Pre-Test Snapshot *(local)*:** `%LOCALAPPDATA%\NexaDesk\soak-preflight\20261209-201725\pretest-snapshot.json`  
**Capture Status:** **FULL 60-MINUTE LOCAL SOAK PASS (`3,605.1s` / `60m 05s`, `3,576` samples, `0` crashes, `0` disconnects)**  
**System Integrity:** Zero system, Windows Firewall, Tailscale (`PeerCount=0`), route/metric, Auto HDR, Sunshine (`sunshine.conf`), driver, power-plan, or router settings were mutated before or during this capture.

---

## 1. Pre-Test Snapshot & Environment (`20:17:34 IST`)

| Subsystem | Verified Pre-Test State (Read-Only) |
|---|---|
| **OS & Power** | Windows 11 Pro (`10.0.22621`), `uptime 0.16h`, `High performance` plan, `pending_reboot: false`, free space `C: 12.9 GB` / `D: 8.82 GB` |
| **GPU (`GTX 1650`)** | Driver `621.40`, idle temp `42.10°C`, VRAM `735 / 4,096 MB`, core clock `1,410 MHz`, board power `29.30 W` |
| **Network** | `AIC8800D80 USB WiFi` (`802.11ac 5 GHz Ch 40`, `433 Mbps`, `100%` signal), `Ethernet Disconnected`, single active default route |
| **Streaming Host** | `sunshine.exe` (`PID 13380`, ports `47984, 47989, 47990, 48010`), `sunshine.conf` unmodified |
| **Android / Tailscale** | Moto G34 5G connected over ADB (`10.173.x.x` via `adb-wlan0-autodiscovered`); Tailscale v`1.106.4` `Running` (`PeerCount = 0`, not carrying local LAN traffic) |

---

## 2. Capture Integrity & Collector Validation

| Verification Check | Observed Result | Measured Evidence |
|---|---|---|
| **Actual Duration** | **60m 05.1s (`3,605.1s`)** | `2026-12-09T14:50:12.500Z` -> `15:50:17.641Z` (`20:20:12`–`21:20:17 IST`) |
| **Sample Count & Cadence** | **`3,576` samples (`~0.99/s`)** | `missedIntervals = 24` (`0.67%`), `maxSchedulingDelayMs = 990.7 ms` (`avg 51.26 ms`, `med 13.9 ms`, `p95 367.9 ms`) |
| **Severe Gaps (`> 2,500 ms`)** | **`0` collection gaps** | `collectionGapCount = 0`, `maxSampleGapMs = 2,164.2 ms` (`avgLoopOverheadMs = 604.9 ms`) |
| **Concurrent-Safe CSV Writer** | **`0` failures / `0` retries** | `attempt = 3,576`, `success = 3,576`, `retry = 0`, `failure = 0`, `pending = 0` (`1,114,583` bytes) |
| **Clean Session Artifacts** | **COMPLETE** | `samples.csv`, `stutter_events.json`, `summary.json`, `summary_checkpoint.json`, `pretest-snapshot.json` |
| **Owner Manual Incident Markers** | `0` in-session markers | Zero manual hotkeys triggered during `20:20–21:20 IST` |
| **Honesty Policy (Client/FPS)** | **STRICTLY PRESERVED** | Game FPS = `NOT_MEASURED`; Android Moonlight overlay = `OVERLAY_CAPTURE_UNAVAILABLE` (recorded as `null`, never `0`) |

---

## 3. Quantitative Host, GPU, Network & Streaming Metrics

### A. Gameplay Workload (`tlou-i.exe`, `PID 11560`)
- **Active Game Samples:** `2,926 / 3,576` rows (`~48.8 min` continuous gameplay + `650` idle/menu rows; `0` crashes or PID restarts).
- **Game Working Set (`game_memory_mb`):** `min 43.9 MB`, `avg 8,729.53 MB`, `med 8,488.8 MB`, `p95 11,220.5 MB`, `p99 11,482.5 MB`, `max 11,600.1 MB`.

### B. Host CPU & System Memory (`16,209 MB` Total RAM)
- **CPU (Full 60m):** `min 1.0%`, `avg 24.93%`, `med 22.5%`, `p95 54.0%`, `p99 80.7%`, `max 100.0%` (`>= 90%`: `19` rows).
- **CPU (Active `tlou-i.exe`):** `avg 28.98%`, `med 28.35%`, `p95 56.3%`, `p99 84.2%`, `max 100.0%` (`1` peak sample `>= 99.5%`, vs sustained `100%` starvation on `2026-12-05`).
- **RAM Used (Active `tlou-i.exe`):** `avg 15,037.39 MB` (`avg avail 1,171.27 MB`, `min avail 252.0 MB`, full-session peak `15,957.0 MB` / `98.4%`).
- **Windows Memory Compression:** `avg 527.84 MB`, `max 1,179.0 MB`.

### C. NVIDIA GTX 1650 (GPU / VRAM / NVENC)
- **GPU Utilization:** All `avg 80.0%` (`med 98.0%`, `max 99.0%`); Active `tlou-i.exe` `avg 95.43%` (`med 98.0%`, `max 99.0%`).
- **GPU Thermal, Clock & Power:** Gameplay temp `avg 69.73°C`, `max 71.5°C` *(zero thermal throttling)*; core clock `avg 1,766.43 MHz`, `max 1,905.0 MHz`; board power `avg 76.96 W`, `max 93.38 W`.
- **Dedicated VRAM (`4,096 MB`):** All `avg 3,046.44 MB` (`74.38%`); Active `tlou-i.exe` **`avg 3,556.57 MB` (`86.83%`)**, **peak `3,859.0 MB` (`94.2%`)**, with **`385` samples `>= 90%`**.
- **NVENC Encoder Utilization:** All `avg 5.33%` (`max 13.0%`); Active `tlou-i.exe` **`avg 5.01%` (`max 13.0%`)** *(healthy steady encode utilization vs `1.75%` starved on `2026-12-05`)*.

### D. Network & Transport (`AIC8800D80 USB WiFi` `5 GHz 802.11ac`)
- **Active Transport:** `Wi-Fi` `5 GHz` `802.11ac`, constant `433 Mbps` link speed, `100%` signal (`Ethernet Disconnected`, zero route flapping).
- **ICMP RTT to Moto G34 (`10.173.x.x`, `n = 3,570`):** `min 0 ms`, **`avg 3.39 ms`**, **`med 2 ms`**, `p95 9 ms`, `p99 13 ms`, `max 61 ms`, `jitter 2.4 ms`.
- **Loss & Timeouts:** `packetLossPct = 0.17%` (`6` single non-consecutive timeouts, `maxConsecutiveTimeouts = 1`, `0` multi-second dropouts).

### E. Sunshine Streaming, Controllers, Audio & Stutters
- **Sunshine Health (`PID 13380`):** Alive across all `3,576` samples (`avg 101.25 MB`, `max 148.9 MB`, `0` crashes, `0` `CLIENT DISCONNECTED`, `0` `Ping Timeout`, `0` `WSASend` errors).
- **Controllers & Audio:** `ctrl_present = 4` (`3,572` rows), `ctrl_connected = 1` (`2,882` rows), `vb_cable_ok = True` (`3,572` rows).
- **Stutter Classifier (`37` unique events, `698` sustained duplicates suppressed via `30s` cooldown):**
  - `VRAM_PRESSURE`: `27` *(high VRAM pressure `>= 88%` during gameplay)*
  - `NVENC_ENCODING_BOTTLENECK`: `9` *(`NvEnc encode wait timeout` in `sunshine.log`)*
  - `NETWORK_JITTER`: `1` *(`max RTT 61 ms`)*

---

## 4. Cross-Session Comparison (`2026-12-04` vs `2026-12-05` vs `2026-12-09`)

| Metric | `2026-12-04` (`55.6m` combined, `2.4 GHz`) | `2026-12-05` (`17.2m` partial, `USB-RNDIS + 2.4 GHz`) | `2026-12-09` (`60.1m` full, `5 GHz 802.11ac`) | Observed Shift |
|---|---|---|---|---|
| **Sample Cadence / Gaps** | `~2.0/s` (pre-B1 bug), `2` gaps | `1.0/s` (`0` gaps `> 2.5s`, Event `1074` cut short) | **`1.0/s` (`3,576` rows, `0` gaps `> 2.5s`, clean `summary.json`)** | Full 60m integrity proven |
| **Network Path** | `2.4 GHz` `71.2 Mbps` (`27` timeouts, `218 ms` max) | Dual gateway conflict -> `572` RNDIS timeouts + `6` `Ping Timeout`s | **`5 GHz 433 Mbps` (`3.39 ms` avg, `0.17%` loss, `0` disconnects)** | Network drops eliminated |
| **Sunshine Crashes** | `0` crashes | **`sunshine.exe` crash (`0xc0000005`) + OS reboot** | **`0` crashes / `0` disconnects** | Host session completely stable |
| **CPU (Active Game)** | `22–31%` avg | **`78.94%` avg / sustained `100%`** | **`28.98%` avg (`1` peak `100%`)** | CPU starvation resolved |
| **VRAM Peak / NVENC** | `91.4%` (`~7%` NVENC), `12` timeouts (`051107`) | `93.4%` (`1.75%` starved NVENC), `4` timeouts | `94.2%` peak (`3,859 MB`), **`5.01%` steady NVENC**, `9` timeouts | VRAM headroom remains tight (`4 GB`) |

---

## 5. Forensic Diagnosis: Verified Facts vs. Correlations vs. Unknowns

### Verified Measured Facts
1. **Local Transport & Sunshine Stability Achieved (`0` Drops / `0` Crashes):** On clean single-route `5 GHz` `802.11ac` (`433 Mbps`), `sunshine.exe` (`PID 13380`) maintained the stream for all `60` minutes with `0` `CLIENT DISCONNECTED` and `0` `Ping Timeout` errors.
2. **RAM & VRAM Saturation Remaining During Gameplay:** `tlou-i.exe` alone consumed up to **`11,600.1 MB`** working set (`15,957 MB / 16,209 MB` total host RAM used, dipping to **`252 MB` available**) and drove GTX 1650 VRAM up to **`3,859 / 4,096 MB` (`94.2%`)** (`385` samples `>= 90%`).
3. **NVENC Timeout Cluster Coinciding With Auto HDR (`Event 4125`) + VRAM Ramp:** Across the `236`-line `20:17–21:21` session slice in `sunshine.log`, exactly `9` `NvEnc encode wait timeout` events occurred:
   - **Startup Burst (`5` timeouts):** `20:31:17.699`, `18.777`, `19.497`, `26.136`, and `30.617` directly bracketed **Display `Event ID 4125` (Auto HDR) at `20:31:20`** while `tlou-i.exe` ramped VRAM allocation from `567 MB` to `3,859 MB (94.2%)`.
   - **Mid/Late Single Events (`4` timeouts):** Isolated single-frame timeouts at `20:35:36`, `20:40:53`, `21:02:43`, and `21:05:11`. Each recovered inside `~0.62s` (`Starting async encoder teardown` -> `created encoder v1301`) with `0` stream disconnects.

### Verified Collector Software Defect Discovered & Fixed (`SW-BUG-04`)
- **Defect:** `summary.json` reported `encoderRestartsDelta = 18` even though `nvencEncodeTimeoutsDelta = 9` and real `sunshine.log` contained exactly `9` `Starting async encoder teardown` events.
- **Root Cause (`Start-NexaDesk-Gaming-SoakTest.ps1`):** Each timeout emits `NvEnc: frame ... encode wait timeout`, `Info: Creating encoder`, and `Info: Starting async encoder teardown` in sequence; the loop matched *both* teardown and timeout-prefixed `Creating encoder`, double-counting `1` restart as `2`.
- **Fix Verified:** Extracted stateful `New-NexaDeskSunshineLogState` + `Step-NexaDeskSunshineEncoderLogLine` in `scripts/windows/NexaDesk-Gaming-Common.ps1`, wired into `Start-NexaDesk-Gaming-SoakTest.ps1`, and added Pester (`Test #21`) and `Test-NexaDesk-GamingLauncher.ps1` (`7b`) regression assertions verifying `9` timeouts = `9` restarts even across chunk splits.

### Strongly Correlated & Inferred Hypotheses (Require Controlled A/B Testing)
- The `20:31:17–20:31:30` burst (`5/9` timeouts) strongly correlates with simultaneous Display `Event 4125` SDR->HDR swapchain transition plus `94.2%` VRAM pressure; the `4` later single timeouts occurred without `Event 4125` while VRAM remained `>= 88%` (`90–94.2%`). Isolating **`PROP-03`** (per-game Auto HDR OFF) vs **`PROP-02`** (Medium textures) vs **`PROP-04`** (single-pass NVENC preset) requires explicit owner approval before changing any setting.

### Remaining Unknowns
- **Android Client Decode Latency / Frame Drops / Rendered FPS:** ADB showed Moto G34 connected cleanly, but Moonlight Android does not expose its live on-screen stats overlay over unrooted shell metrics; values remain honestly unmarked (`OVERLAY_CAPTURE_UNAVAILABLE` / `NOT_MEASURED`).

---

## 6. How to Capture Android Moonlight Stats Overlay Separately (Optional User Step)
To pair PC telemetry with client-side FPS and decode latency in any future test (`PROP-02/03/04` A/B run):
1. In Moonlight Android -> **Settings** -> enable **Show performance stats while streaming**.
2. During gameplay or at `t = 30m` / `t = 60m`, take a screenshot or note: **Incoming / Rendering FPS**, **Average decoding time (ms)**, **Frames dropped by network (%)**, and **Host processing latency (ms)**.
