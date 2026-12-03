# Phase 3 Gaming Stability & Physical Validation Acceptance Plan

**Overall Validation State:** **`PHYSICAL VALIDATION PENDING`** (`FIX IMPLEMENTED — PENDING USER RUN`)  
**Scope:** Covers all sustained Gaming stutter revalidation gates (`5-min -> 20-min -> 2 x 30-min`) plus physical Desktop/Network/Gamepad user verification items that **cannot** be simulated by automated CI tests.

> [!CAUTION]
> **Integrity Rule:** Do NOT mark Phase 3 closed, mark the recurring 20-minute stutter bug resolved, or create simulated `PASS` entries for any test below until actual human testing produces synchronized `samples.csv`, Moonlight overlay metrics, and screen/audio verification.

---

## 1. Pre-Test Environment Snapshot (Verified Live `2026-11-30 13:51 IST`)

| Signal | Live Observation | Pre-Test Owner Notes |
|---|---|---|
| **Sunshine Gaming Engine** | **Running (`PID 11860`, started `13:21:00`)** via PowerShell Launcher (`0` `tlou-i` process; `0` active soak PIDs) | Ready for G-1 without restarting Sunshine (`virtual_sink = CABLE Input`, `origin_web_ui_allowed = pc`) |
| **GPU / VRAM Baseline (Idle)** | `NVIDIA GeForce GTX 1650`, `51.30°C`, **`13%` GPU**, **`646 / 4096 MB` VRAM** (`nvidia-smi` instantaneous sample) | Monitor live load under `tlou-i` during G-1 (`92%` peak earlier was point-in-time under active workload) |
| **Wi-Fi Adapter (`Wi-Fi`)** | `Realtek RTL8188ETV`, `10.227.248.12/24`, `802.11n` `2.4 GHz` Ch `1`, `72.2 Mbps`, Signal `100%` | Prefer `5 GHz` Wi-Fi or USB/Ethernet if possible; otherwise keep Moonlight bitrate conservative (`6–8 Mbps`, `Audio FX = ON`) |
| **Windows Network Profile & Firewall** | **`Public`** (`Jio fiber 5G 186`); both `NexaDesk Phase2 Sunshine Private` (`Private`) and auto-created `Sunshine` (`Public`) Inbound Allow rules enabled | `Public` is NOT blocking local Sunshine today, though `Private` is safer; do not change automatically mid-validation unless testing controlled remediation |
| **Android ADB Device** | `ZA222JHFMZ` (`moto g34 5G`, `device` attached) | `Start-NexaDesk-Gaming-SoakTest.ps1` will auto-discover `wlan0` IP via ADB (`-ClientIp` optional fallback) |
| **Auto HDR Host State** | Global `AutoHDREnable = 1`, `tlou-i.exe AutoHDREnable = 2097`, Monitor `LEN68F2 AdvancedColorEnabled = 1`, `Display 4125` at `13:23:11` | Keep unmodified for G-1 baseline; compare Auto HDR OFF explicitly only if `NvEnc encode wait timeout` coincides with `Display 4125` |
| **ViGEmBus Driver State** | `ViGEmBus.sys` installed (`System`), PnP `ROOT\SYSTEM\0001 OK`, Service `RUNNING`, NexaDesk `DetectedTestOnly` (`VIIPER = NOT INSTALLED`) | Zero new drivers installed in Phase 3; legacy Phase 2 test driver preserved untouched |
| **Concurrent Clients Guard** | Prior `17e2575` incident had `max_concurrent_sessions = 2` | **Connect ONLY 1 Moonlight client (`moto g34 5G`)**; disconnect any secondary device |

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

---

## 5. Master Evidence Record (Append-Only — Updated After Each Real User Run)

| Test ID | Date/Time & Environment | Commit | Duration | Evidence Files | Diagnostics Summary | Actual Observed Result | Status | Remaining Issue / Notes |
|---|---|---|---|---|---|---|---|---|
| **G-1** | `2026-11-30 14:02 IST` *(Preflight audit: Win11 GTX1650 + Sunshine PID 11860; Moto G34 ADB connected)* | `bc8fdbb` | `0s` *(no G-1 run executed)* | None created after `13:55 IST` *(newest on disk: `20261130-131341` pre-fix 1.5s sample; `sunshine.log` last line `13:23:35`)* | No `summary.json`, `samples.csv (>=300s)`, `stutter_events.json`, or Moonlight overlay notes submitted | Submitted review checked disk; G-1 physical gameplay test has **not yet run** | **`INCONCLUSIVE`** | Superseded by 14:16 run below |
| **G-1 (Run 2)** | `2026-11-30 14:16–14:21 IST` *(`Win11 GTX1650 + Sunshine PID 11860 + Moto G34 10.227.248.32`)* | `c71f920` | `300.9s` (`294` samples) | `%LOCALAPPDATA%\NexaDesk\soak-reports\20261130-141612\` (`samples.csv`, `summary.json`, `stutter_events.json`) | `gapCount=0`, `avgRtt=4.79ms`, `jitter=3.47ms`, `loss=0%`, `nvencDelta=0`, `enobufsDelta=0`, `4125Delta=0`; VRAM peak `89.2%` (`3655MB`) while alive | **`tlou-i` alive only `5/294` samples (`~5.5s`)**, exited `14:16:19`; `289/294` samples idle desktop (`GPU avg 7.9%`); `0` user overlay readings | **`INCONCLUSIVE`** | Repeat 5m G-1 with `tlou-i` active continuously + user overlay stats before G-2 |
| **G-1 / Diagnostic Run 3** | `2026-12-03 05:47–06:08 IST` *(`Win11 GTX1650 + Sunshine PID 14784 + Moto G34 10.89.21.104 Wireless ADB`)* | `b0a758e` | `1251.7s` (`1191` samples; `tlou-i` active `1039` samples / `~17.3m`) | `%LOCALAPPDATA%\NexaDesk\game-session-reports\20261203-054750\` (`samples.csv`, `summary.json`, `stutter_events.json`, `metrics.json`, `GAME_SESSION_DIAGNOSTIC_REPORT.md`, `android-device-summary.txt`, `android-app-logcat-redacted.txt`, `-bundle.zip`) | `avgRtt=5.97ms` (`p95=11ms`, `max=265ms`, `0.76%` loss), `active_sessions=1`, `wsasendEnobufsDelta=0`, `vb_cable_ok=True`, VRAM peak `91.5%` (`3747MB`); `5` startup `NvEnc` timeouts (`00:20:01–00:20:09Z`) before `Display 4125` HDR (`00:20:12Z`), then `0` for remaining `~18m`; `collectionGapCount=4` (`WMI/EventLog` stalls); Moto G34 post-session battery `18%`, cached skin `42.995C` (vs `43.0C` threshold), logcat audio `40–130ms` & `21–27 fps` bursts | Real sustained `tlou-i.exe` play (`1039` active rows), zero mid-game `NvEnc`/`WSAENOBUFS` drops, exposed soak collector WMI gap/VRAM spam/cold-ADB bugs & Moto G34 thermal/audio stress; no user overlay FPS notes (`game_rendered_fps=NOT_MEASURED`) | **`INCONCLUSIVE / DIAGNOSTIC PASS-PARTIAL`** | Soak collector & Rust stutter classifier patched via TDD; re-run G-1/G-2 with clean collector (`gapCount=0`) + overlay readings before closing |
| **G-2** | *Pending* | — | `20 min` | — | Pending G-1 completion | Not yet executed | **`PENDING OWNER ACTION`** | Blocked on G-1 |
| **G-3** | *Pending* | — | `30 min` | — | Pending G-2 completion | Not yet executed | **`PENDING OWNER ACTION`** | Blocked on G-2 |
| **G-4** | *Pending* | — | `30 min` | — | Pending G-3 completion | Not yet executed | **`PENDING OWNER ACTION`** | Blocked on G-3 |
| **D-1** | *Pending (`HDR monitor toggle`)* | `ae12eb4`+ | Manual | WebRTC stats / screenshots | Reference unit tests only (`desktop_pipeline_tests`) | Not yet executed live | **`PENDING OWNER ACTION`** | Requires HDR display check |
| **D-2** | *Pending (`Desktop browser audio`)* | `ae12eb4`+ | Manual | Audio state / recording | State machine unit-tested (`desktop_audio.rs`) | Not yet executed live | **`PENDING OWNER ACTION`** | Upstream `<video muted>` browser track unimplemented |
| **D-3** | *Pending (`Android Chrome touch`)* | `ae12eb4`+ | Manual | Touch gesture / stuck-key notes | Unit-tested (`desktopInputController.test.ts`) | Not yet executed live | **`PENDING OWNER ACTION`** | Verify relative trackpad & teardown |
| **N-1** | *Pending (`Wi-Fi drop -> restore`)* | `ae12eb4`+ | Manual | `--network-paths` + session logs | Unit-tested (`network_recovery_tests`) | Not yet executed live | **`PENDING OWNER ACTION`** | Verify disconnect -> recovery cleanly |
| **V-1** | *Pending (`Driver strategy review`)* | `ae12eb4`+ | Review | [VIRTUAL_GAMEPAD_PRODUCTION_PATH.md](./VIRTUAL_GAMEPAD_PRODUCTION_PATH.md) | `ViGEmBus` `RUNNING`/`DetectedTestOnly`; `VIIPER` `NOT INSTALLED` | Owner approval pending | **`PENDING OWNER ACTION`** | Zero new drivers installed in Phase 3 |
