# NexaDesk — Gaming Stability Recommendations & Owner Approval Proposal

**Rule:** None of the OS/Hardware/Sunshine/Network recommendations below have been applied automatically. Review and approve one change at a time cleanly before running the clean 60-minute baseline / A/B follow-up.

---

## 1. Software-Safe Improvements (Will Be Implemented & Tested in Step F/G — Zero OS Side Effects)
1. Teach `Get-NexaDeskAdbClientIp` to detect active `rndis0` / `usb0` interfaces alongside `wlan0` and prefer `USB-RNDIS` when host `Ethernet 3 (Remote NDIS)` is `Up`.
2. Separate live ADB connection state from explicit `-ClientIp` in `Start-NexaDesk-Gaming-SoakTest.ps1` + add periodic `summary_checkpoint.json` saving so unexpected OS reboots never lose summary metadata.
3. Add Sunshine `Ping Timeout` and `WSASendMsg 10022` parsing + equal-metric dual-route (`USB-RNDIS + Wi-Fi`) warning checks across PowerShell diagnostics and `crates/host-manager`.
4. Continue Android (`apps/android`) & Desktop (`apps/desktop`) Control Plane API integration + real local server E2E tests.

---

## 2. System / Network / Hardware Actions Requiring Owner Approval

| Proposal ID | Change (Reversible) | Target Problem | Suggested Procedure (Owner Action) |
|---|---|---|---|
| **PROP-01** | Choose **ONE** clean transport (do NOT run `USB-RNDIS` + `2.4 GHz Wi-Fi` + Mac hotspot traffic at the same time) | `ISSUE-01` (`572` RNDIS timeouts + `6` `Ping Timeout`s) | **Option A (Best):** Plug a real **RJ45 Cat5e/Cat6 Ethernet cable** into the PC `Realtek PCIe GbE` port.<br>**Option B (USB Cable):** Disable **PC Wi-Fi** (`Disconnect`), keep only Phone **USB Tethering** (`10.163.36.196`), add `10.163.36.196` manually in Moonlight, and switch Android `Network 27x` profile to `Private`.<br>**Option C (Clean Wi-Fi):** Turn OFF USB Tethering and disconnect Mac/extra devices from the Moto G34 hotspot during play. |
| **PROP-02** | Clear TLOU shader build + drop VRAM/CPU pressure | `ISSUE-02` (`100%` CPU, `9.77 GB` RAM, `93.4%` VRAM, `0–4%` NVENC) | Wait for **The Last of Us Part I** `"Building Shaders"` to reach `100%` in main menu BEFORE streaming active gameplay; close `msedge` tabs; lower Textures (`High -> Medium`) and lock FPS to `40–45` so CPU stays `< 85%` and VRAM stays `< 82%`. |
| **PROP-03** | Toggle Windows Auto HDR OFF for `tlou-i.exe` (`EXP-B`) | `Event 4125` + `R16G16B16A16_FLOAT` DXGI transitions & NvEnc stalls | Backup `UserGpuPreferences` (`reg export`), toggle Auto HDR OFF for `tlou-i.exe` in Windows Graphics settings. |
| **PROP-04** | Apply Sunshine GTX 1650 Low-Latency profile (`EXP-C`) | `NvEnc encode wait timeout` & `hevc_nvenc` teardown pauses | Backup `sunshine.conf`, set `nvenc_twopass = disabled`, `nvenc_spatial_aq = disabled`, restart Sunshine. |
| **PROP-05** | Verify host monitor refresh (`200Hz -> 60/120Hz` optional test) & investigate OS Event `1074` | `ISSUE-03` (`sunshine.exe` crash / `RuntimeBroker` reboot) | Check Windows Update reboot prompts / background schedulers (`Taskmgr`) before starting a 60-minute soak so Windows does not trigger an unattended restart mid-game. |
