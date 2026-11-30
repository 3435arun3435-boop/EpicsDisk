# Phase 3 Gaming Stability & Physical Validation Acceptance Plan

**Overall Validation State:** **`PHYSICAL VALIDATION PENDING`** (`FIX IMPLEMENTED — PENDING USER RUN`)  
**Scope:** Covers all sustained Gaming stutter revalidation gates (`5-min -> 20-min -> 2 x 30-min`) plus physical Desktop/Network/Gamepad user verification items that **cannot** be simulated by automated CI tests.

> [!CAUTION]
> **Integrity Rule:** Do NOT mark Phase 3 closed, mark the recurring 20-minute stutter bug resolved, or create simulated `PASS` entries for any test below until actual human testing produces synchronized `samples.csv`, Moonlight overlay metrics, and screen/audio verification.

---

## 1. Pre-Test Environment Snapshot (Observed Live `2026-11-30 13:12 IST`)

| Signal | Live Observation | Pre-Test Owner Action Needed |
|---|---|---|
| **Sunshine Gaming Engine** | **Not running** (`0` active instances) | Start once via **NexaDesk Gaming Launcher** (`1920x1080 @ 60fps`, `Balanced` `6 Mbps` target) before Stage 1 |
| **Wi-Fi Adapter (`Wi-Fi`)** | `Realtek RTL8188ETV`, `10.227.248.12/24`, `2.4 GHz` Ch `1`, `72.2 Mbps`, Signal `100%` | Prefer `5 GHz` Wi-Fi or USB/Ethernet if possible; otherwise keep Moonlight bitrate at **`6–8 Mbps`** |
| **Windows Network Profile** | **`Public`** (`Jio fiber 5G 186`) | **Switch Wi-Fi profile to `Private`** in Windows Settings before streaming |
| **Auto HDR Host State** | Global `AutoHDREnable = 1`, `tlou-i.exe AutoHDREnable = 2097`, Monitor `LEN68F2 AdvancedColorEnabled = 1` | Keep baseline untouched for **Test A / B**, or run explicit controlled **Auto HDR OFF** comparison **only if** `NvEnc encode wait timeout` coincides with `Display 4125` |
| **Concurrent Clients Guard** | Prior `17e2575` incident had `max_concurrent_sessions = 2` | **Connect ONLY 1 Moonlight client (`moto g34 5G`)**; disconnect any secondary device |
| **Soak Collector Fix** | Fixed PS 5.1 `@($stutters)` JSON bug (`($stutters.ToArray())`); `23/23` launcher tests PASS | Ready to capture `1-second` telemetry (`samples.csv`) with zero silent write failures |

---

## 2. Exact Controlled Gaming Test Execution Steps

### Step 1 — Start Controlled Gaming Session
1. Ensure ONLY `moto g34 5G` Moonlight is connected (`1920x1080`, `60 fps`, `HEVC`, `6–8 Mbps`, **Show performance stats while streaming = ON**).
2. Launch **`The Last of Us - Part I`** (`tlou-i.exe`).

### Step 2 — Start Background `1s` Soak Collector (Non-Disruptive)
```powershell
powershell -ExecutionPolicy Bypass -File ".\scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1" -DurationMinutes 30 -IntervalSeconds 1 -GameProcess "tlou-i" -AsBackground
```
*(Adjust `-DurationMinutes 5`, `20`, or `30` per stage below.)*

### Step 3 — Mark Perceived Stutter Immediately During Play
Whenever gameplay stutters, freezes, audio pops, or input lags:
```powershell
.\scripts\windows\Mark-NexaDesk-Incident.ps1 -Note "stutter felt + overlay reading"
```

### Step 4 — Stop Collector Cleanly & Inspect Report
```powershell
.\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1
```
Collect `%LOCALAPPDATA%\NexaDesk\soak-reports\<timestamp>\summary.json`, `samples.csv`, and `incidents.jsonl` (if created).

---

## 3. Master Physical Validation Matrix (9 Pending User Tests)

| ID | Validation Item | Pass Criteria | Current Status |
|---|---|---|---|
| **G-1** | **5-Min Controlled Smoke Check** | `samples.csv` `1s` cadence, `collectionGapCount = 0`, `active_sessions = 1`, `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, ADB RTT healthy | **`PENDING USER RUN`** |
| **G-2** | **20-Min Stutter Comparison Run** | Passes prior `20-min` stutter mark in `tlou-i.exe` (`>= 98%` smooth frame pacing, `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, audio queues normal) | **`PENDING USER RUN`** |
| **G-3** | **30-Min Repeat Run #1** | Zero encoder/socket stall bursts across full 30-min gameplay; Moonlight overlay stable | **`PENDING USER RUN`** |
| **G-4** | **30-Min Repeat Run #2** | Reproducible 30-min stability under identical controlled conditions (confirms non-fluke fix) | **`PENDING USER RUN`** |
| **D-1** | **Desktop HDR Physical Monitor Test** | Toggle Windows `Use HDR` OFF -> ON -> OFF at `1920x1080` ([DESKTOP_HDR_ROOT_CAUSE_REPORT.md](./DESKTOP_HDR_ROOT_CAUSE_REPORT.md)); verify no black `76 Kbps` stream | **`PENDING USER RUN`** |
| **D-2** | **Desktop Audible Audio E2E Test** | Click-to-unmute in mobile Chrome unlocks WebRTC audio with audible host audio playback + mute/unmute sync | **`PENDING USER RUN`** |
| **D-3** | **Android Mobile Trackpad / Touch Ergonomics** | Verify relative trackpad pointer steering, double-tap drag, 2-finger scroll & right-click, fullscreen exit, and disconnect release | **`PENDING USER RUN`** |
| **N-1** | **Offline WAN Disconnect / Reconnect Recovery** | Temporary Wi-Fi drop (`10–15s`) -> restore transitions Host Manager cleanly without crash/hang | **`PENDING USER RUN`** |
| **V-1** | **Virtual Gamepad Production Path Approval** | Owner reviews [VIRTUAL_GAMEPAD_PRODUCTION_PATH.md](./VIRTUAL_GAMEPAD_PRODUCTION_PATH.md) and approves/defers `Alia5/VIIPER + usbip-win2` Phase 4/5 admin installer | **`PENDING OWNER APPROVAL`** |

---

## 4. Verdict Rules (`PASS` / `FAIL` / `INCONCLUSIVE`)

- **`PASS`:** All criteria met across **G-1 -> G-2 -> G-3 -> G-4** with synchronized `samples.csv`, `collectionGapCount = 0`, `active_sessions <= 1`, zero `WSAENOBUFS 10055` bursts, zero NVENC encode timeouts, and smooth perceptual gameplay reported by owner.
- **`FAIL`:** Reproducible stutter during single-client play accompanied by `nvencEncodeTimeoutsDelta > 0`, `wsasendEnobufsDelta > 0`, network packet loss spikes, or owner-marked stutters -> capture report bundle for next root-cause patch before closing bug.
- **`INCONCLUSIVE`:** Missing soak logs, accidental multi-client connection (`active_sessions > 1`), `collectionGapCount > 0`, or insufficient test duration.
