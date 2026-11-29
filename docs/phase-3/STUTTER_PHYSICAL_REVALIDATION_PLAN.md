# Sustained Gameplay Physical Revalidation Plan

**Status:** **`PENDING USER RUN`** *(Do NOT mark resolved until Tests 1–3 below pass repeatedly during actual human gameplay with synchronized `1s` host soak logs + Moonlight Android overlay evidence.)*

---

## 1. Controlled Baseline Variables (Keep Comparable Across Runs)

- **Game:** Same game as the incident (**`The Last of Us - Part I` (`tlou-i.exe`)**) with comparable graphics settings.
- **Stream Baseline:** `1920x1080`, `60 fps` target, `hevc_nvenc`, `Balanced` frame pacing, `Audio FX = ON`.
- **Intentional Fixes to Test Explicit-Approval Only:**
  1. **Single Active Client Only:** Ensure ONLY **1 Moonlight phone** (`moto g34 5G`) is connected (`max_concurrent_sessions = 1` — disconnect any secondary paired device first!).
  2. **2.4 GHz Bitrate Cap:** Set Moonlight video bitrate conservatively to **`6–8 Mbps`** (unless connected via `5 GHz` Wi-Fi or USB RNDIS/Ethernet).
  3. **Optional A/B Check on Auto HDR (`requires_user_approval: true`):** If NVENC `encode wait timeout` coincides with `Display 4125`, test toggling Windows **Auto HDR OFF** manually in Settings and record the change explicitly.
  4. **Network Firewall Profile:** Confirm Wi-Fi is `Private` in Windows Network Settings before launching Moonlight.

---

## 2. Synchronized Capture Setup (Start Before Playing)

Run in PowerShell without restarting active Sunshine:
```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1" -DurationMinutes 30 -IntervalSeconds 1 -GameProcess "tlou-i" -AsBackground
```
- The upgraded collector automatically discovers your phone's `wlan0` LAN IP via ADB (`10.227.248.32`) if connected, samples host CPU/GPU/VRAM/NVENC/temp/Wi-Fi at **1-second resolution**, and tails Sunshine logs for `NvEnc` timeouts, `10055` socket drops, and `Display 4125` events.
- **Whenever you feel a stutter**, tap this non-blocking marker command (does not stop Sunshine or your game):
  ```powershell
  .\scripts\windows\Mark-NexaDesk-Incident.ps1 -Note "stutter felt in-game"
  ```
- Keep **Moonlight -> Settings -> Show performance stats while streaming** enabled on Android so you can read `Network latency / variance`, `Dropped by network`, `Average decode time`, `Rendering time`, and `Actual FPS` whenever a marker is tapped.

---

## 3. Sequenced Physical Revalidation Gates

| Stage | Minimum Duration | Objective & Pass Criteria | Status |
|---|---|---|---|
| **Stage 1 — Smoke Check** | `5 minutes` | Verify `samples.csv` (`1s` cadence, `collectionGapCount = 0`), `active_sessions = 1`, zero `WSAENOBUFS 10055`, zero `NvEnc encode wait timeout`. | **`PENDING USER RUN`** |
| **Stage 2 — 20-Minute Comparison Run** | `>= 20 minutes` | Repeat same game & settings through the prior `20-min` stutter window. Must complete with `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, and smooth perceptual pacing + `>= 98%` Moonlight frame delivery. | **`PENDING USER RUN`** |
| **Stage 3 — 30-Minute Repeat Runs (x2)** | `2 x 30 minutes` | Two independent 30-minute sessions demonstrating reproducible stability (single passing run does not close reliability permanently). | **`PENDING USER RUN`** |

Stop collector cleanly after each run via `.\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1` and share the `%LOCALAPPDATA%\NexaDesk\soak-reports\<timestamp>\` folder + any Moonlight overlay notes.
