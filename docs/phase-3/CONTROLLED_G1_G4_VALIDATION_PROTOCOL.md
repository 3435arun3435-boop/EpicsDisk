# NexaDesk Controlled G-1 to G-4 Physical Validation Protocol

**Scope:** Controlled physical validation procedure for Windows 11 GTX 1650 (`Sunshine`) -> Android (`Moto G34 5G`, `com.limelight.debug` / `dev.nexadesk.client`) after resolving Android CI plugin resolution reliability and hardening the Windows soak collector.  
**Safety Gate:** Do NOT start any G-1..G-4 run until GitHub Actions CI is green across all required jobs and `Test-NexaDesk-GamingLauncher.ps1` (`collectionGapCount = 0` + cooldown tests) passes. Never modify Windows Firewall, Wi-Fi router settings, drivers, registry, Windows services, or phone OS settings automatically.

---

## 1. Pre-Test Controlled Environment Checklist

Record **every** field below before launching the game:

| Field | Required Condition / Recording |
| --- | --- |
| **Git Branch & Commit SHA** | Record exact verified branch (`phase-4/ci-gradle-and-g1-validation` or later green CI SHA) |
| **Sunshine Version** | Record live installed version (e.g. `v2026.914.233613`) |
| **Moonlight Version** | Record exact package + `versionName` / `versionCode` (e.g. `com.limelight.debug v12.2 / 315`) |
| **Android Version** | Record device model & Android OS/API level (e.g. `moto g34 5G`, Android `15` / SDK `35`) |
| **Wi-Fi Band** | Prefer `5 GHz` if router/AP offers it without altering router config; if only `2.4 GHz` is available, record `"2.4 GHz"` and set stream bitrate `<= 8 Mbps` |
| **Stream Profile** | Record Resolution, Target FPS, Codec (`HEVC`/`H.264`), Bitrate (`<= 8 Mbps` on 2.4 GHz), Frame Pacing, `Audio FX = ON` |
| **Moonlight Client Count** | Strictly **`1` client only** (`maxConcurrentSessions <= 1`) |
| **Phone Battery & Thermal Baseline** | Start between **`20%–80%`** battery; do **not** fast-charge or thermally insulate the phone during the session |
| **Windows Auto HDR State** | Record current setting (`ON` or `OFF`) before starting; owner may manually set Auto HDR `OFF` for a **separate diagnostic comparison run** (never toggle automatically; never mix Auto HDR `OFF` diagnostic runs with baseline runs without labeling) |
| **Target Game Process** | e.g. `tlou-i` (`The Last of Us Part I`); keep running continuously inside active window |
| **Moonlight Performance Overlay** | Enable Moonlight Performance Overlay ON and record manual readings (Average FPS, Network latency, Decode latency, Dropped-frame %). If unrecorded, explicitly mark `NOT MEASURED`. |

---

## 2. Exact Execution Order (Strict Gate Progression)

### Step A — Formal G-1 (`>= 5` Minutes Continuous Active Gameplay)
Pass criteria: `tlou-i` stays active for **`>= 300 s`** continuously, `collectionGapCount = 0`, `active_sessions <= 1`, `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, and Moonlight Performance Overlay evidence is recorded.

1. Run read-only physical preflight:
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Test-NexaDesk-Android-Physical.ps1" -MaestroScope none
   ```
2. Start the hardened 1s background collector (let ADB auto-discover client IP, or pass `-ClientIp "<LAN_CLIENT_IP>"`):
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1" -DurationMinutes 10 -IntervalSeconds 1 -GameProcess "tlou-i" -AsBackground
   ```
3. Launch *The Last of Us Part I* and play continuously for **>= 6 minutes** on **1 Moonlight client** with Performance Overlay ON. Mark any noticed stutter immediately from a second PowerShell window:
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Mark-NexaDesk-Incident.ps1" -Note "felt stutter + overlay fps/decode/drops"
   ```
4. Stop cleanly:
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1"
   ```
5. Do **NOT** proceed to G-2 unless G-1 passes (`collectionGapCount = 0`, `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, `tlou-i` active >= 300s, overlay evidence present).

### Step B — G-2 (`20` Minutes Continuous Active Gameplay)
- Repeat Step A with `-DurationMinutes 25`, maintaining identical labeled Auto HDR (`ON` vs separate `OFF` diagnostic run) and bitrate settings (`<= 8 Mbps` on 2.4 GHz).

### Step C — G-3 & G-4 (Two Independent `30`-Minute Repeats)
- Execute G-3 (`-DurationMinutes 35`) and G-4 (`-DurationMinutes 35`) only after **G-2 passes**. Record separate report directories, Moonlight overlay summaries, and post-session `adb shell dumpsys battery` / `thermalservice` snapshots.

---

## 3. Evidence Checklist Before Closing Any Gate

- [ ] `samples.csv` (verify `game_alive=True` duration matches target, `collectionGapCount = 0`, `game_rendered_fps = NOT_MEASURED` unless RTSS/PresentMon is explicitly attached)
- [ ] `summary.json` (`nexadesk.soak.v2`, `suppressedDuplicateEvents` inspected alongside raw acute events)
- [ ] `stutter_events.json` (confirm zero acute `NVENC_ENCODING_BOTTLENECK` timeouts & zero `NETWORK_CONGESTION` `10055`)
- [ ] Filtered Sunshine log (`<= 1` concurrent session, zero startup/mid-game `NvEnc` timeouts)
- [ ] Redacted Android summary + PID-scoped `logcat` (zero secrets/PINs/tokens/personal IDs)
- [ ] Manual Moonlight Performance Overlay readings (Average FPS, Decode ms, Network ms, Dropped %)
