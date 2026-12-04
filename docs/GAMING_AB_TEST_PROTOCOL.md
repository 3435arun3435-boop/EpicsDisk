# NexaDesk — Controlled A/B Performance Experiment Protocol

**Purpose:** Isolate individual root causes of NVENC encode wait timeouts, VRAM/RAM contention, and `2.4 GHz` Wi-Fi jitter on NexaDesk (`i7-4790S`, `GTX 1650 4 GB`, `16 GB DDR3`, `Sunshine`, `Moto G34 5G` Moonlight) without mutating system settings automatically.

---

## 1. Ground Rules & Safety Guardrails
1. **One Variable Per Run:** Change strictly **one** setting between runs; never combine Auto HDR + encoder + texture + network edits simultaneously.
2. **Owner Approval Required:** No script applies registry, Auto HDR, `sunshine.conf`, firewall, service, or router changes automatically. Every experiment requires explicit owner action and pre-run backup.
3. **Minimum Run Window:** Run each arm for at least **`20` minutes** (`Start-NexaDesk-Gaming-SoakTest.ps1 -DurationMinutes 20 -IntervalSeconds 1 -ClientIp <phone-ip>`) using the same game area/scene (`The Last of Us Part I`).
4. **Mobile Evidence Pairing:** When possible, attach `Moto G34 5G` over USB/Wireless ADB (or photograph Moonlight overlay stats) — if unavailable, record `clientTelemetry.status = UNAVAILABLE` honestly.
5. **Pre-Experiment Backups:**
   ```powershell
   # Backup Sunshine config before testing C or D
   $ts = Get-Date -Format 'yyyyMMdd-HHmmss'
   Copy-Item "D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\config\sunshine.conf" "D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\config\sunshine.conf.bak-$ts"

   # Export DirectX UserGpuPreferences registry key before testing B (read-only export)
   reg export "HKCU\Software\Microsoft\DirectX\UserGpuPreferences" "$env:LOCALAPPDATA\NexaDesk\UserGpuPreferences-$ts.reg"
   ```

---

## 2. Experiment Matrix (A–F)

| Arm ID | Controlled Variable Under Test | Exact Setup (Owner Executed) | Rollback Procedure | Primary Success Metrics |
|---|---|---|---|---|
| **EXP-A** | **Baseline (`sunshine.conf` default)** | Unchanged config, hardened 1s soak collector | None (reference arm) | Establish clean `1.0 sample/sec` baseline with `0` collector CSV lock errors |
| **EXP-B** | **Per-Game Auto HDR OFF (`tlou-i.exe` only)** | Toggle Windows Auto HDR OFF for `tlou-i.exe` only (keep global setting noted; do not alter unrelated apps) | Restore exported `UserGpuPreferences-*.reg` or re-enable in Windows Display Graphics UI | Compare Display Event `4125` count (`1 -> 0`) and launch-minute `NvEnc` timeouts (`4 -> ?`) |
| **EXP-C** | **Conservative Encoder Profile (`nvenc_twopass=disabled`)** | Apply `nvenc_preset = 1`, `nvenc_twopass = disabled`, `nvenc_spatial_aq = disabled`, `nvenc_split_encode = disabled` in `sunshine.conf`; restart Sunshine | Restore `sunshine.conf.bak-*` + restart Sunshine | Compare mid-game `NvEnc: frame encode wait timeout` and teardown counts |
| **EXP-D** | **Codec: H.264 vs HEVC (`hevc_mode=1` vs `2`)** | Run `hevc_mode = 1` (H.264 Low-Latency) vs `hevc_mode = 2` (HEVC Low-Latency) with `nvenc_twopass = disabled` | Restore `sunshine.conf.bak-*` | Compare `NvEnc` timeouts, Sunshine CPU/GPU overhead, and Moonlight decode latency (if ADB connected) |
| **EXP-E** | **Wired Ethernet (`Realtek PCIe GbE`) vs `RTL8188ETV 2.4 GHz Wi-Fi`** | Plug Cat5e/Cat6 Ethernet cable between host PC and router (keeping router/PC IP config DHCP untouched) | Unplug Ethernet cable cleanly | Compare Ping RTT `P95/P99/Max` (`218 ms`), timeouts (`27`), and `NETWORK_JITTER`/`NETWORK_TIMEOUT` events |
| **EXP-F** | **Reduced In-Game Texture Quality** | Lower `The Last of Us Part I` Textures High -> Medium cleanly inside in-game menu (`1080p` target) | Revert Texture Quality inside game menu | Measure peak VRAM % (`91.4%` vs `< 80%`), peak RAM (`16,081 MB`), and mid-game `NvEnc` timeout correlation |

---

## 3. Required Per-Run Record Template

Capture one structured block per run inside `%LOCALAPPDATA%\NexaDesk\soak-reports\<stamp>\ab_record.json` or markdown log:

```markdown
- Config ID: EXP-<X> (Variable changed: <...>)
- Report Dir: C:\Users\Arun PC\AppData\Local\NexaDesk\soak-reports\<yyyyMMdd-HHmmss>
- Start / End (UTC): <...> to <...>
- Game & Stream Settings: <resolution, FPS, bitrate, codec, texture preset>
- Host Metrics: CPU avg/max, RAM avg/peak MB, GPU load/temp, VRAM avg/peak %, NVENC %
- Encode Errors: NvEnc wait timeouts delta, Encoder restarts delta, Display Event 4125 delta
- Network Metrics: Adapter, Band/Status, RTT Avg / Med / P95 / P99 / Max, Packet timeouts & max consecutive
- Stutter Count by Class: NVENC_TIMEOUT, VRAM_PRESSURE, NETWORK_JITTER, NETWORK_TIMEOUT, etc.
- Client Metrics / FPS: <Actual observed via ADB/overlay OR explicit UNAVAILABLE + reason>
```
