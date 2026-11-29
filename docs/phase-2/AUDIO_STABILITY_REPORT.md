# Phase 2 Audio Stability Diagnostic & A/B Report

- **Date:** 2026-11-29
- **Status:** `PARTIAL` (Root cause isolated and verified via live Windows/Android A/B telemetry + 3 connect/reconnect cycles; **20-minute sustained audible confirmation NOT YET COMPLETED**)
- **Host:** Windows 11 Pro (`DESKTOP-IRV97TL`, i7-4790S, NVIDIA GTX 1650), `Sunshine v2026.914.233613`, `VB-CABLE` (`VBAudioVACMME`)
- **Client:** `moto g34 5G` (Android 15), Moonlight Android debug client

---

## 1. Host & Virtual Audio Path Inspection

- `sunshine.conf` unmodified vs `.phase2-work/backups/sunshine.conf.bak-2026-11-29` (`virtual_sink = CABLE Input (VB-Audio Virtual Cable)`, `origin_web_ui_allowed = pc`).
- Windows playback/capture defaults:
  - Default Render (Console & Communications): `CABLE Input` (`48000 Hz`, Stereo, 24-bit; virtual sink `virtual-Stereo{0.0.0.00000000}.{a9fc1d20-44ec-4754-babf-c2f9de53288e}`, `[S24 48000 2.0]`)
  - Default Capture (Console & Communications): `CABLE Output` (`F32 48000 2.0`)
  - Driver status: `VBAudioVACMME` Running.
- Across `sunshine.log.3` through `sunshine.log`, **0 WASAPI / Opus capture errors** occurred on the Windows host.

---

## 2. Root Causes Identified

1. **Android Client Low-Latency `10 ms` Audio Buffer (`AndroidAudioRenderer.java:104-199`):**
   - When `checkbox_enable_audiofx=false`, Moonlight initializes `AudioTrack` with `PERFORMANCE_MODE_LOW_LATENCY` (`1920` bytes = `480` frames = **`10 ms`** at 48 kHz stereo) and drops frames whenever `MoonBridge.getPendingAudioDuration() >= 40 ms`.
   - When `checkbox_enable_audiofx=true`, Moonlight disables `lowLatency` (`Audio track configuration: 1920 false`), expanding Android `AudioFlinger` buffering to **`FrmCnt=3848` (`80 ms`)**.
2. **2.4 GHz Wi-Fi Jitter vs `10 ms` Buffer:**
   - PC Wi-Fi (`RTL8188ETV`, `Jio fiber 5G`, 2.4 GHz `72.2 Mbps`, Signal `100%`) measured:
     - Initial 20-ping check: `Min=3 ms, Max=299 ms, Avg=40 ms` (`0%` loss)
     - After disabling Windows USB selective suspend + `MSPower_DeviceEnable=$false` on `USB\VID_0BDA&PID_0179`: `Min=3 ms, Max=269 ms, Avg=56 ms` (recent 4-ping check during stream: `Min=3 ms, Max=32 ms, Avg=18 ms`)
     - USB RNDIS (`Ethernet 3`) baseline for comparison: `Min=1 ms, Max=3 ms, Avg=2 ms` (`0%` loss).
   - Wi-Fi spikes of `40-299 ms` overrun a `10 ms` client buffer immediately.
3. **Default Client Resolution & Quality Gap Observed:**
   - Initial phone preferences used `1280x720` with `frame_pacing = latency`, producing lower visual quality; updated to `1920x1080`, `10-15 Mbps`, `balanced`, `hevcDLowLat`.

---

## 3. Live A/B & Reconnect Telemetry (48 kHz Stereo Continuous Loop on `CABLE Input`)

| Run | Profile / Settings | Sunshine Audio Init | Moonlight `AudioTrack` Config | Android `AudioFlinger` Track Stats | `Too much pending audio data` Drops | Video Codec & Rate |
| --- | --- | --- | --- | --- | --- | --- |
| **Profile A** | `Audio FX = OFF`, `1920x1080`, `10 Mbps`, `balanced`, `HDR = OFF` (~22s) | `48 kHz`, `2 ch`, `96 kbps`, `LOWDELAY` | `1920 true` (`10 ms` low-latency) | `FrmCnt=480`, `FrmRdy=288`, `Latency=27.00`, `Underruns=101664` | **`290` drops** in ~20s (`40-70 ms` queued) | `hevcDLowLat` `57-71 fps` |
| **Profile B** | `Audio FX = ON`, `1920x1080`, `10 Mbps`, `balanced`, `HDR = OFF` (~25s) | `48 kHz`, `2 ch`, `LOWDELAY` (captured cleanly) | `1920 false` (low-latency OFF) | `FrmCnt=3848`, `FrmRdy=2640`, `Latency=194.22`, `Underruns=12000`, `Normal mixer empty=0`, `Fifo underruns: none` | **`57` drops** (mostly initial `19:30:40-46` + 4 isolated `40-45 ms` events; **0 drops** across sustained bursts afterward) | `hevcDLowLat` `57-62 fps` (`7.0 Mbps`) |
| **Reconnect #3 + HDR ON** | `Audio FX = ON`, `1920x1080`, `15 Mbps`, `balanced`, `HDR = ON` (~20s) | `48 kHz`, `2 ch`, `512 kbps`, `LOWDELAY` | `1920 false` (low-latency OFF) | `FrmCnt=3848`, `FrmRdy=3600`, `Latency=215.82`, `Underruns=39600`, `Normal mixer empty=0` | **`170` drops** in ~18s (higher 15 Mbps 2.4 GHz video competition vs audio bursts) | `R16G16B16A16_FLOAT` -> Sunshine tone-mapped to `8-bit Rec. 709 HEVC` `57-62 fps` (`6.2 Mbps` observed) |

---

## 4. Conclusions & Remaining Gate

- **Verified Operating Profile for Phase 2 Gaming (`Sunshine` + `Moonlight`):**
  - Keep `Audio FX = ON` (`checkbox_enable_audiofx=true`), `1920x1080`, `Balanced` frame pacing, and **`10 Mbps`** on `2.4 GHz` Wi-Fi (`15 Mbps` caused more Wi-Fi contention drops: `170` vs `57`).
  - Even with Windows HDR ON (`DXGI_FORMAT_R16G16B16A16_FLOAT`), Sunshine cleanly tone-maps to crisp 8-bit Rec. 709 `1080p @ 60 fps` for non-HDR `moto g34 5G` LCD (`Display HDR mode: disabled`).
- **Remaining Gap:** A continuous **20-minute sustained audible listening test** (`PASS` criterion) was not run in this session; `AUDIO STABILITY` remains **`PARTIAL`** until verified with human/continuous 20-minute playback.
