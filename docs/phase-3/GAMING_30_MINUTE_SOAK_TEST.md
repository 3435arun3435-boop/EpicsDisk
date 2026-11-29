# NexaDesk — 30-Minute Real-Gameplay Gaming Stability Soak Test Runbook

**Status:** **`FIX IMPLEMENTED — PHYSICAL RETEST PENDING`** *(Host collector [Start-NexaDesk-Gaming-SoakTest.ps1](../../scripts/windows/Start-NexaDesk-Gaming-SoakTest.ps1) upgraded to low-overhead `1s` sampling with live Sunshine log anomaly tailing, ADB `wlan0` peer auto-discovery, `COLLECTION_GAP` detection, and non-blocking [Mark-NexaDesk-Incident.ps1](../../scripts/windows/Mark-NexaDesk-Incident.ps1); follow [STUTTER_PHYSICAL_REVALIDATION_PLAN.md](STUTTER_PHYSICAL_REVALIDATION_PLAN.md) for 5-min, 20-min, and repeat 30-min validation.)*

---

## 1. Prerequisites Before Starting

1. Ensure Windows Wi-Fi (`Jio fiber 5G`) is set to **`Private`** in Windows Network Settings (do **not** bypass `Public` firewall rules).
2. Double-click **`START NEXADESK GAMING`** (verifies Sunshine + `VB-CABLE` + opens `https://127.0.0.1:47990` if pairing is needed).
3. On your `moto g34 5G` (Android 15), enable Moonlight's **Show performance stats while streaming** overlay and connect your USB OTG Xbox/XInput controller.
4. Note your phone's Wi-Fi IPv4 address (for example `10.227.248.x` in Android Wi-Fi details) for live RTT/jitter/loss telemetry.

---

## 2. Running the 30-Minute Soak Collector

Start the host diagnostic logger before launching your game:

```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1" -DurationMinutes 30 -IntervalSeconds 1 -GameProcess "<game_exe_name>" -AsBackground
```

Tap anytime during play if a stutter occurs (does not interrupt Sunshine):

```powershell
.\scripts\windows\Mark-NexaDesk-Incident.ps1 -Note "stutter observed"
```

Outputs are written continuously to `%LOCALAPPDATA%\NexaDesk\soak-reports\<timestamp>\`:
- `samples.csv` — continuous CPU, RAM, GPU temp/clock/power, VRAM pressure, NVENC %, Sunshine UDP state, Wi-Fi signal/Mbps, and phone RTT.
- `stutter_events.json` — timestamped stutter & threshold alerts (`VRAM_PRESSURE`, `NVENC_ENCODING_BOTTLENECK`, `NETWORK_JITTER`, `THERMAL_OR_POWER_THROTTLING`).
- `summary.json` — final P95/median/avg RTT, jitter, packet loss %, peak VRAM, max GPU temp, max NVENC %.

Stop early anytime via `Ctrl+C` or `.\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1`.

---

## 3. Moonlight Android Overlay → NexaDesk Classification Mapping

Record these metrics directly from Moonlight's on-screen performance overlay after each test (`CLIENT_TELEMETRY_UNAVAILABLE` automatically on host until future native Android client):

| Moonlight Overlay Metric | Diagnostic Meaning | NexaDesk Cause Classification |
|---|---|---|
| **Host processing latency** spikes (`> 10–15 ms`) | NVENC or GPU capture contention on GTX 1650 | `NVENC_ENCODING_BOTTLENECK` / `GPU_BOTTLENECK` |
| **Network latency & variance** spikes (`> 20 ms` variance) | 2.4 GHz Wi-Fi contention or interference | `NETWORK_JITTER` / `NETWORK_CONGESTION` |
| **Frames dropped by network** (`> 1%`) | Packet loss on RF or congested bitrate | `NETWORK_PACKET_LOSS` |
| **Average decode time** (`> 12–16 ms` at 60 fps) | Mobile SoC MediaCodec limit at high res/FPS | `CLIENT_DECODER_BOTTLENECK` |
| **Frame queue / Render time** high | Android display compositor buffering | `CLIENT_RENDER_BOTTLENECK` |
| **Audio drops / clicks** | `AudioTrack` underrun under Wi-Fi jitter | `AUDIO_BUFFER_UNDERRUN` |

---

## 4. Test Matrix (Execute with Physical Controller)

| Test ID | Scenario | Target Outcome / Pass Check | Current Status |
|---|---|---|---|
| **TEST A** | Current LAN baseline (`1080p`, `8-10 Mbps`, `Audio FX ON`, `HDR OFF`) | Smooth frame pacing; measure P95 RTT & drops | **`PENDING USER RUN`** |
| **TEST B** | Optimized LAN (close background GPU apps; verify `Private` profile & `5 GHz`/Ethernet if available) | Lower jitter & VRAM headroom than Test A | **`PENDING USER RUN`** |
| **TEST C** | Controlled network degradation or 2K `1440p` check (`40-50 FPS` GTX 1650 test) | Verify bitrate/jitter response & stutter classifier | **`PENDING USER RUN`** |
| **TEST D** | Trusted VPN path (Tailscale/WireGuard if pre-configured) | Verify `TrustedVpnOverlay` scoring & reconnect | **`PENDING USER RUN`** *(only if VPN active)* |
| **TEST E** | Controlled Wi-Fi toggle / reconnect recovery | Controller anti-stuck buttons & stream recovery | **`PENDING USER RUN`** |
| **TEST F** | **30-Minute Sustained Gameplay & Audio Stability** | < 1% stalls, continuous VB-CABLE audio, cool thermals | **`PENDING USER RUN`** |
| **TEST G** | **Second Android Phone Pairing & Stream** | Paired via `https://127.0.0.1:47990` & streamed | **`PENDING USER RUN`** |
