# G-1 Run 2 Sanitized Evidence Summary (`20261130-141612`)

**Verdict:** **`INCONCLUSIVE`** *(NEVER change historical result to PASS)*  
**Collector Window:** `2026-11-30 14:16:13` -> `14:21:13 IST` (`actualDurationSec = 300.9s`, `294` samples at `1s` interval, `collectionGapCount = 0`)  
**Preserve Note:** Raw original files were left untouched locally in `%LOCALAPPDATA%\NexaDesk\soak-reports\20261130-141612\`. User profile path in `summary.json` was redacted to `%LOCALAPPDATA%\NexaDesk\...`. `incident_markers.jsonl` did **not** exist (`incidentMarkersCount = 0`).

---

## Why Result Is `INCONCLUSIVE`
- **Collector & Network Checks Passed:** `300.9s >= 300s`, `294` 1-second samples, `collectionGapCount = 0`, `nvencEncodeTimeoutsDelta = 0`, `wsasendEnobufsDelta = 0`, `displayHdr4125Events = 0`, `packetLossPct = 0%`, `avgRttMs = 4.79 ms` (`median 3 ms`, `p95 15 ms`, `jitter 3.47 ms`).
- **Gameplay Execution Failed Criteria:** `tlou-i.exe` (`PID 14452`) was alive for only **`5 / 294` samples (`~5.5s`)**, exiting cleanly at `14:16:19 IST` (`VRAM 3655/4096 MB = 89.2%`, `RAM 15286/16209 MB = 94.3%`). The remaining **`289 / 294` samples** captured **idle desktop** (`GPU min 1% / avg 7.9%`), and zero owner Moonlight Android overlay readings were recorded.

---

## Sanitized `sunshine.log` Context Around G-1 (`2026-11-30`)
- **`13:21:00`:** `Sunshine v2026.914.233613` started (`origin_web_ui_allowed = pc`, `virtual_sink = CABLE Input (VB-Audio Virtual Cable)`).
- **`13:23:01.905`–`13:23:02.701`:** `260` `Warning: WSASendMsg() failed: 10022` (`WSAEINVAL`) warnings occurred strictly **before** `Info: CLIENT CONNECTED` (`13:23:02.701`), then dropped to **`0`**.
- **`13:23:04`–`13:23:21`:** `3` startup `NvEnc` encode wait timeouts during `[Desktop]` session startup alongside `DXGI_FORMAT_R16G16B16A16_FLOAT` HDR capture and Windows `Display Event 4125` (`13:23:11`).
- **`14:09:19`–`14:09:30`:** `4` `NvEnc` encode wait timeouts right as `tlou-i.exe` launched (`14:09:04`) and `Display Event 4125` fired (`14:09:24`), followed by steady streaming.
- **`14:13:28`:** `1` `NvEnc` timeout + teardown complete (`14:13:29.164`).
- **`14:16:13`–`14:21:13` (G-1 Run 2 window):** **`0`** `NvEnc` timeouts, **`0`** `WSASendMsg 10055`, **`0`** `WSASendMsg 10022`, **`0`** `Display 4125` transitions.
