# NexaDesk — Gaming Issue Analysis (`2026-12-05` Session & Software Defects)

**Scope:** Root-cause forensic analysis of why streaming worked cleanly for `~55.6 min` on `2026-12-04` yet suffered **`1–2 FPS`**, **`Ping Timeout` disconnects (`18–47s`)**, a `sunshine.exe` crash (`0xc0000005`), and an unplanned Windows restart (`Event 1074`) on `2026-12-05`.

---

## 1. System / Environment & Streaming Issues

### ISSUE-01 — USB-RNDIS Drop + Dual Default Gateway Route Conflict Causing `Ping Timeout` Disconnects
- **Evidence:** Host `Ethernet 3` (`Remote NDIS Compatible Device #3`, `10.163.36.196`) and `Wi-Fi` (`10.179.80.12`) both carried default gateway `0.0.0.0/0 Metric 0` on `Public` networks (`Network 275 -> 276 -> 277`, `Jio fiber 5G 194 -> 195`). At `t = 268.5s` (`05:45:09`), USB RNDIS (`10.163.36.27`) stopped answering ICMP for all remaining `572` rows (`UsbFfs: connection terminated` also observed in ADB). Meanwhile Moonlight polled/connected over Wi-Fi IP `10.179.80.12` / `10.179.80.30` and disconnected `6` times (`10.179.80.30: Ping Timeout`) within `18–47s` of connecting, while Moto G34 hotspot (`SoftApManager[wlan0]`) also served other Wi-Fi devices (`60:f8:1d:cc:d4:c6`, `12:7b:91:2b:ae:84`).
- **Severity:** **HIGH / BLOCKER**
- **Reproduction Status:** Reproducible whenever USB Tethering + PC Wi-Fi are both connected without manual PC selection or stable wired Ethernet.
- **Root Cause Confidence:** **HIGH** *(measured `572` RNDIS ping timeouts + `6` Sunshine `Ping Timeout`s + ADB `LimeLog` choosing `10.179.80.12`; symmetric dual-route flapping is strongly inferred from Windows recreating `Network 275->277` simultaneously).*
- **Recommended Fix:** Disconnect either PC Wi-Fi (and manually add/stream `10.163.36.196` cleanly) OR disable phone USB Tethering and plug a real RJ45 Ethernet cable into `Realtek PCIe GbE`; pause extra hotspot clients (`Mac`) during gameplay; mark the chosen home LAN interface `Private`. *(Pending owner approval.)*
- **Risk of Fix:** Low (completely reversible network toggle).
- **Validation Method:** `Check-NexaDesk-Gaming.ps1`, single active `Get-NetRoute` default path, and a clean 60-min soak with `0` `Ping Timeout` events.

### ISSUE-02 — Host CPU `100%` + `9.77 GB` Game RAM + `93.4%` VRAM Starving NVENC (`0–4%`) -> `1–2 FPS`
- **Evidence:** During all `195` active `tlou-i.exe` samples in `20261205-054041`, CPU hit **`78.94%` avg / `100.0%` sustained**, `tlou-i.exe` reached **`9,774.2 MB` RAM** (vs `6,213.9 MB` on `2026-12-04`), total RAM hit `14,809 MB`, GPU hit `98–100%`, VRAM reached **`93.4%`**, Display Event `4125` (Auto HDR) fired twice (`05:44:55`, `05:56:58`), and `4` `NvEnc encode wait timeout` errors logged (`05:44:51–58`), dropping NVENC utilization to **`0–4%` (`1.75%` avg)**! *(Additionally, while idle on a static Windows desktop with no game running, Sunshine intentionally sends `2.47–12.22 fps`, confirmed via Android `QC2Comp Pending(0)`.)*
- **Severity:** **HIGH / BLOCKER**
- **Reproduction Status:** Observed repeatedly across `t = 260..356s` and `t = 972..1034s`.
- **Root Cause Confidence:** **HIGH** *(measured `100%` CPU + `93.4%` VRAM + `0–4%` NVENC; whether TLOU shader compilation, background apps, or in-game settings triggered the `+3.5 GB` RAM jump requires checking TLOU shader/graphics state).*
- **Recommended Fix:** Let TLOU shader compilation finish 100% in the main menu before streaming gameplay; close `msedge` / `CrewVerifier` / background apps; test `EXP-F` (Medium textures) and `EXP-B` (per-game Auto HDR OFF) one at a time per [GAMING_AB_TEST_PROTOCOL.md](GAMING_AB_TEST_PROTOCOL.md).
- **Risk of Fix:** Low (reversible in-game / per-app settings).
- **Validation Method:** 20–60 min soak with CPU `< 85%`, VRAM `< 85%`, and steady NVENC `>= 6%` at `45–60 FPS`.

### ISSUE-03 — `sunshine.exe` Access Violation (`0xc0000005`) & Unplanned Windows Restart (`Event 1074`)
- **Evidence:** `Application Event 1000` (`05:48:50`): `sunshine.exe` crashed (`0xc0000005` @ `0x0000000000033680`) right after `Ping Timeout` + `R16G16B16A16_FLOAT` `200Hz` teardown; `nvprefs` also detected improper terminations at `05:47:03` & `05:52:03`; Windows Event `1074` (`05:57:57`) recorded an unplanned restart (`RuntimeBroker.exe`) during peak CPU `100%` / `93.4%` VRAM, leaving `summary.json` unwritten in `20261205-054041`.
- **Severity:** **HIGH**
- **Reproduction Status:** Intermittent under simultaneous network flapping + `100%` host load + `DXGI_FORMAT_R16G16B16A16_FLOAT` capture.
- **Root Cause Confidence:** **MEDIUM** *(exact crash address observed; correlation with HDR DXGI teardown / `100%` load is inferred).*
- **Recommended Fix:** Avoid unplugging/flapping network interfaces mid-stream; test single-pass `nvenc_twopass=disabled` (`EXP-C`) and SDR desktop/per-game Auto HDR OFF (`EXP-B`); add periodic soak summary checkpointing in NexaDesk software.
- **Risk of Fix:** Low (config backup + rollback prepared).
- **Validation Method:** Zero `Event 1000` Sunshine crashes across sustained soak.

---

## 2. Confirmed NexaDesk Software Defects (To Fix in Step F)

### SW-BUG-01 — `Get-NexaDeskAdbClientIp` Ignores Active `rndis0` When USB Tethering Is Enabled
- **Evidence:** At `05:40:10`, Moto G34 had both `wlan0` (`10.179.80.30`) and active `rndis0` (`10.163.36.27`). `Get-NexaDeskAdbClientIp` queried only `ip -4 addr show wlan0` and returned `10.179.80.30` even though PC Wi-Fi was `Disconnected`.
- **Severity:** **MEDIUM** | **Confidence:** **HIGH (Code Verified)** | **Fix Risk:** Low | **Validation:** Pester unit test with mocked `rndis0` + `wlan0` outputs.

### SW-BUG-02 — Explicit `-ClientIp` Masks Live ADB Presence in `clientTelemetry`
- **Evidence:** In `Start-NexaDesk-Gaming-SoakTest.ps1`, passing `-ClientIp 10.163.36.27` caused `$clientIpSource = 'explicit'`, setting `$adbConnected = $false` and labeling `clientTelemetry` `ADB_NOT_CONNECTED` even while `ZA222JHFMZ` was physically attached over USB ADB.
- **Severity:** **LOW** | **Confidence:** **HIGH (Code Verified)** | **Fix Risk:** Low | **Validation:** Pester test with mocked ADB check / isolated dry run.

### SW-BUG-03 — Slow-Probe Stale `connection_type` + Missing Periodic Soak Checkpoint + Missing `Ping Timeout` Counter
- **Evidence:** In `20261205-054041`, rows `634..640` showed `connection_type = USB-RNDIS` even while active `wifi_band = 2.4 GHz` returned (12s slow-probe lag); OS crash at `05:57:57` left zero `summary.json` on disk; Sunshine `Ping Timeout` & `WSASendMsg 10022` counts were not parsed in soak logs or `crates/host-manager/src/stutter.rs`.
- **Severity:** **MEDIUM** | **Confidence:** **HIGH (Observed in `20261205-054041`)** | **Fix Risk:** Low | **Validation:** Pester + `cargo test --workspace` tests parsing `Ping Timeout` & `WSASendMsg 10022` and verifying checkpoint file writes.
