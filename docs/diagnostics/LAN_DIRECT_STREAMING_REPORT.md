# NexaDesk — LAN-Direct Game Streaming & Low-FPS Root-Cause Diagnostic Report

- **Date:** 2026-11-29
- **Branch:** `phase-2/final-poc-closeout` (no Phase 3 code added; Sunshine + Moonlight stack preserved)
- **Overall Result:** **`PARTIAL / ROOT CAUSE FIXED FOR TESTED HARDWARE`** — Direct LAN IPv4 routing (`10.227.248.12` <-> `10.227.248.32` over `Wi-Fi`) proven (`0.00%` drops, `4–13 ms` latency, `56.1–60.1 FPS` in 5-min `1080p60 @ 10 Mbps` pure Wi-Fi test); `2–10 FPS` root cause proven (`The Last of Us - Part I` `GamePresentFPS = 8.7–9.8 FPS` caused by `~6.0 GB` VRAM + DDR3 shared memory spillover on `4 GB` `GTX 1650`, `100%` `i7-4790S` CPU, `98%+` RAM pressure, HDR swapchain overhead, and `GPU 100% + HAGS` capture contention); reversible fixes improved settled game render FPS from **`9.0–9.8 FPS` to `33.3 FPS`** (`46.65 FPS` Moonlight stream) over pure 2.4 GHz Wi-Fi.

---

## 1. Initial Network Topology

```text
Windows 11 Gaming PC (DESKTOP-IRV97TL)
  ├─ Wi-Fi (Realtek RTL8188ETV, 802.11n 2.4 GHz, Ch 1, 72.2 Mbps PHY, Signal 100%)
  │    IPv4: 10.227.248.12/24 -> Gateway: 10.227.248.32 (Metric 55)
  │    Initially reset to NetworkCategory = Public (BSSID rotation -> Jio fiber 5G 183)
  ├─ Ethernet 3 (Remote NDIS Compatible Device #3, USB Tethering, 426.0 Mbps)
  │    IPv4: 10.55.247.194/24 -> Gateway: 10.55.247.175 (Metric 25, Public Network 255)
  └─ Ethernet (Realtek PCIe GbE): Disconnected (no router cable)
         │
         │  Direct Local LAN IPv4 (No Cloud Relay / No External Streaming Server)
         ▼
Android Smartphone (moto g34 5G, Android 15, ADB: ZA222JHFMZ)
  ├─ wlan0 (SoftAP Hotspot SSID "Jio fiber 5G", WPA2-Personal CCMP, BSSID fa:08:d6:35:e2:d6)
  │    IPv4: 10.227.248.32/24
  ├─ rndis0 (USB Tethering): 10.55.247.175/24
  └─ rmnet_data3 (Mobile 5G jionet): 192.0.0.2/27 (Cellular WAN uplink; NOT in streaming route)
```

---

## 2. Windows Network Configuration

- **Active Adapters & Routes (`Get-NetAdapter`, `Get-NetRoute`):**
  - `Wi-Fi` (`Realtek RTL8188ETV`): `10.227.248.12/24`, route `10.227.248.0/24 -> 0.0.0.0`, `InterfaceMetric 55`, `802.11n` `2.4 GHz`, `72.2 Mbps` Rx/Tx.
  - `Ethernet 3` (`Remote NDIS #3`): `10.55.247.194/24`, route `10.55.247.0/24 -> 0.0.0.0`, `InterfaceMetric 25`, `426.0 Mbps`.
- **Firewall Findings & Security Remediation:**
  - Initially `Jio fiber 5G 183` (`Wi-Fi`) reverted to `Public` when Android SoftAP rotated its BSSID to `fa:08:d6:35:e2:d6`, and Windows Firewall had two auto-created `Public` rules named `Sunshine` (`TCP Query User{AF2BC86A-...}`, `UDP Query User{6503D459-...}`, `RemoteAddress: Any`).
  - Both `Public` `Sunshine` rules were removed and `Wi-Fi` (`Jio fiber 5G 183`) was restored to `Private`. Only `NexaDesk Phase2 Sunshine Private (TCP/UDP)` (`Private`, `LocalSubnet`) and `NexaDesk Phase2 NexaAgent Private (TCP/UDP)` (`Private`, `LocalSubnet`) remain active for streaming.
- **Sunshine Binding & Logs (`Sunshine v2026.914.233613`):**
  - Listening sockets: TCP `47984`, `47989`, `47990` (`origin_web_ui_allowed = pc`), `48010`; UDP `47998`, `47999`, `48000`.
  - Earlier `sunshine.log` (`14:12:30`, `16:44:45`) logged `Warning: WSASendMsg() failed: 10022` bursts during interface/profile transitions immediately before `CLIENT CONNECTED`.

---

## 3. Android Network Configuration

- **Device:** `moto g34 5G` (`Android 15`), Moonlight debug (`com.limelight.debug`).
- **Interfaces (`ip -4 addr show`):** `wlan0 10.227.248.32/24`, `rndis0 10.55.247.175/24`, `rmnet_data3 192.0.0.2/27`.
- **Verified Kernel Route (`ip route get 10.227.248.12`):**
  `10.227.248.12 dev wlan0 table 1024 src 10.227.248.32 uid 2000` (strictly local `wlan0`, not cellular `rmnet_data3` or VPN).
- **Hardware Capability Note:** `dumpsys wifi` shows `moto g34 5G` SoftAP supports 5 GHz (`SupportedChannelListIn5g[36, 40, 44, 48, 149, 153, 157, 161]`), whereas the PC `Realtek RTL8188ETV` USB adapter is hardware-limited to **2.4 GHz 802.11n (`72.2 Mbps`)**.

---

## 4. Confirmed Local IPv4 Addresses & Subnet

- **Windows PC Wi-Fi:** `10.227.248.12/24`
- **Android Client Wi-Fi (`wlan0`):** `10.227.248.32/24`
- **Shared Subnet:** `10.227.248.0/24`
- **Dual-Homed Anomaly Observed:** When USB tethering (`Ethernet 3` / `10.55.247.194/24` <-> `10.55.247.175/24`) was also active (`Test 1` & `Test 2`), Moonlight mDNS NSD switched `computers4.db` `"local"` to `10.55.247.194` (USB RNDIS). For pure Wi-Fi testing (`Test 3` and final game tests), `Ethernet 3` Sunshine traffic was temporarily isolated via Windows Firewall rules (`Temp Isolate Wi-Fi Only`, removed in `finally`) so 100% of streaming traffic traversed `Wi-Fi` (`10.227.248.12` <-> `10.227.248.32`).

---

## 5. Verified Moonlight-to-Sunshine Peer Address

- **`computers4.db`:** `local = 10.227.248.12:47989`, `manual = 10.227.248.12:47989`, `remote = null` (during pure Wi-Fi tests and baseline).
- **`LimeLog`:** `Parallel poll for DESKTOP-IRV97TL returned address: 10.227.248.12:47989`.
- **`netstat -ano` & Adapter Byte Counters:** Confirmed `10.227.248.12 <-> 10.227.248.32` (`WiFi_Tx = 5,804–6,226 kbps` in Test 3; `3,540–4,314 kbps` in final game test).

---

## 6. Local Network Path Verification

- **`PASS`:** All game video, audio, and control traffic traversed direct local LAN IPv4 (`10.227.248.12` <-> `10.227.248.32` over `Wi-Fi`, or `10.55.247.194` <-> `10.55.247.175` when USB RNDIS was active). Zero external relays, cloud servers, or VPNs were used.

---

## 7. WAN-Disconnected Offline Streaming Test

- **`NOT TESTED` (Physical WAN Disconnect):** There is no external Wi-Fi router in this setup; `moto g34 5G` simultaneously provides cellular WAN (`MOBILE[NR]` `jionet`) and the `Jio fiber 5G` SoftAP (`wlan0`). Disabling cellular data on an active non-root mobile hotspot risks tearing down SoftAP (`Section 2` safety restriction). Local-only dependency is nonetheless evidenced by `ip route get 10.227.248.12 dev wlan0`, `computers4.db` having no remote address, and `0.00%` drops over direct LAN sockets.

---

## 8. Initial `2–10 FPS` Reproduction Evidence

- Reproduced live with `D:\Games\The Last of Us - Part I\tlou-i.exe`:
  - **Unmodified Baseline (`task-1810`, `T+30s`, `1920x1061`, `HDREnabled=1`, `ScalingQuality=2`, `GraphicsPreset=1`):**
    - **`GamePresentFPS` (`DXGI Event ID 42`) = `9.8 FPS`** (`SunshineAcqFPS = 19.8` mixed desktop/DWM).
    - `GameVRAM`: **`3,255.5 MB` Dedicated + `2,695.7 MB` Shared (`DDR3`) = `5,951.2 MB`** on a `3,935 MiB` GPU.
    - `TotalVRAM_Ded`: `4,071.4 MB / 4,096 MB`, `CPU = 100%`, `FreeRAM = 1,090 MB`, `GPU3D = 89%` (`nvidia-smi 98%`).
  - **Foregrounded Saturation (`task-1912`, `tlou-i.exe` `PID 5288`):**
    - Even with **Moonlight idle on `AppView` (zero streaming)**, `tlou-i.exe` itself ran at **`9.0–9.7 FPS`** (`CPU = 99–100%`, `GPU = 100%`, `GameVRAM = 3,442–3,450 MB Ded + 2,532–2,537 MB Shr`).
  - **Capture Contention Under 100% GPU + HAGS (`task-1899`, `T+90s`):**
    - `NV = (100% GPU, 3,640 MiB VRAM, 0 NVENC FPS)`, **`SunshineAcqFPS = 0.0 FPS`** over a 3-second DXGI sample while `Active GPU has HAGS enabled`.
  - **Historical Crash Record (`user-data.txt`, `2026-11-07`):** `vram-over-budget: true` (`4,257 MB`), `memory-used-percent: 98%`, `E_FAIL 0x80004005`.

---

## 9. Host Game FPS Measurements (`Microsoft-Windows-DXGI` `Event ID 42`)

- Unmodified `tlou-i.exe` baseline (`T+30s`): **`9.8 FPS`**.
- Unmodified `tlou-i.exe` foregrounded (`T+20s..T+80s`): **`9.0–9.7 FPS`**.
- After reversible VRAM/HDR tuning (`1280x720`, `HDREnabled=0`, `GraphicsPreset=0`, `ScalingQuality=0` FSR Performance, `FramerateCap=60`):
  - Initial 30s asset/CPU load (`task-1919` `T+30s`): `8.7 FPS`
  - Settled 60s foreground (`task-1919` `T+60s`): **`33.3 FPS`** (`43.3 FPS` unfocused at `T+105s` in `task-1899`).

---

## 10. Sunshine Capture & Encoding Results

- Sunshine `v2026.914.233613` (`DXGI` Desktop Duplication + `hevc_nvenc v1301 P1 async two-pass rfi`):
  - Lightweight 60 Hz motion (`Test 3`, pure Wi-Fi): `56–61 FPS`, `Host processing latency avg 3.3–3.4 ms`.
  - Settled `tlou-i.exe` (`task-1919 T+60s`): `SunshineAcqFPS = 30.0 FPS`, `Host processing latency 2.5/16.3/3.7 ms`.
  - When Windows desktop HDR is on (`R16G16B16A16_FLOAT`), Sunshine automatically tone-maps to `SDR (Rec. 709) 8-bit`, consuming `~396 MB` VRAM even on desktop.

---

## 11. NVIDIA NVENC Verification (`NVIDIA GeForce GTX 1650`, Driver `621.40`)

- **`PASS`:** Hardware `hevc_nvenc` verified active (`nvidia-smi encoder.stats.sessionCount = 1`, `GPUEnc = 5.4–11.2%`, `averageLatency = 87–405 µs` (`0.09–0.41 ms`)). Software encoding was **not** used.

---

## 12. Android Decoding Results (`moto g34 5G`, Android `15`)

- **`PASS`:** Qualcomm hardware low-latency HEVC decoder **`c2.qti.hevc.decoder.low_latency`** active across all tests.
- Average decode time: `0.09–0.77 ms` (earlier `1080p60` HDR/game sessions), `4.16–4.69 ms` (`720p30`), `10.35–11.68 ms` (`1080p30`), `8.25–8.73 ms` (`1080p60`), `7.17–7.36 ms` (final game test). Zero decoder initialization errors.

---

## 13. Moonlight Performance Statistics Summary

Captured directly from Moonlight's Performance Overlay (`uiautomator dump`) across full timed runs:
- **Desktop Idle (`1080p60 @ 15 Mbps`):** `38.73 FPS` in / `35.75 FPS` render (Sunshine min-FPS idle floor `~30 fps`), `0.00%` dropped, `8 ms` net latency (`var 8 ms`), Host `3.5 ms`, Decode `0.40 ms`.
- **Test 3 Pure 2.4 GHz Wi-Fi (`1080p60 @ 10 Mbps`, 5 min):** `56.10–60.10 FPS` in / `52.20–55.67 FPS` render, `0.00%` dropped, `8–13 ms` net latency (`var 7–11 ms`), Host `3.3–3.4 ms`, Decode `8.25–8.73 ms`.
- **Final Settled Game (`tlou-i.exe` @ `10 Mbps` Pure Wi-Fi, `T+60s`):** `46.65 FPS` in / `45.66 FPS` render, `0.00%` dropped, `4 ms` net latency (`var 0 ms`), Host `3.7 ms`, Decode `7.36 ms`.

---

## 14. Network Latency & Packet-Loss Measurements

| Path / Direction | Protocol | Packet Loss | Min | Avg | Max | Variance / Notes |
| --- | --- | --- | --- | --- | --- | --- |
| Windows -> Android `Wi-Fi` (`10.227.248.32`) | ICMP (`Test 3` post) | `0%` (10/10) | `3 ms` | `13 ms` | `37 ms` | Pure `Wi-Fi` (`RTL8188ETV`, `72.2 Mbps`) |
| Windows -> Android `Wi-Fi` (`10.227.248.32`) | ICMP (`Fix 1` post) | `0%` (6/6) | `3 ms` | `12 ms` | `33 ms` | After `Wi-Fi` set `Private` |
| Windows -> Android `RNDIS` (`10.55.247.175`) | ICMP (baseline) | `0%` (10/10) | `2 ms` | `2 ms` | `5 ms` | USB tethering baseline |
| Android -> Windows `Wi-Fi` (`10.227.248.12`) | ICMP | `100%` (0/6) | — | — | — | Blocked by Win Firewall default inbound ICMP rule; RTSP/UDP stream unaffected (`0.00%` frame drop) |

---

## 15. Identified Root Causes

1. **Primary Root Cause (`Case B` — Host Game Rendering, VRAM Spillover & CPU/RAM Saturation):**
   `The Last of Us - Part I` on a `3,935 MiB` (4 GB) `GTX 1650` + `4C/8T i7-4790S` + `16 GB DDR3` exceeded physical VRAM by **~2.0 GB** (`3,255–3,450 MB` Dedicated + **`2,532–2,836 MB` Shared DDR3 spillover**), pinned CPU to `99–100%`, and squeezed Free RAM to `621–1,090 MB` (while `msedge` consumed `2.03 GB` RAM / `109 MB` VRAM / `30 FPS` YouTube decode and `Antigravity` used `1.05 GB` RAM). This reduced native `GamePresentFPS` to **`8.7–9.8 FPS`**, and at `100%` GPU with `HAGS` enabled caused brief **`SunshineAcqFPS = 0.0` / `NVENC = 0`** capture stalls (`task-1899 T+90s`).
2. **Secondary Network / Configuration Causes (`Case A/E` minor):**
   - Android SoftAP BSSID rotation reset Windows `Wi-Fi` (`Jio fiber 5G 183`) to `Public` and triggered 2 auto `Public` `Sunshine` firewall rules.
   - Dual-homed USB tethering (`Ethernet 3`, metric `25`) caused Moonlight NSD to overwrite `"local"` to `10.55.247.194`.
   - `Realtek RTL8188ETV` (`2.4 GHz 802.11n 72.2 Mbps`) constrains stable Wi-Fi streaming to `<= 10 Mbps` (`33` audio pending drops in 5 min @ `10 Mbps` vs `170` in 18s @ `15 Mbps`).
   - Windows/Game HDR + Moonlight `checkbox_enable_hdr=true` wasted FP16 VRAM and tone-map GPU work on a non-HDR `moto g34 5G` LCD.

---

## 16. Changes Made (Reversible & Backed Up)

| Change | Backup / Before | After | Scope |
| --- | --- | --- | --- |
| Windows `Wi-Fi` profile (`Jio fiber 5G 183`) | `Public` | `Private` | Host network security |
| Auto-created `Public` `Sunshine` rules (`{AF2BC86A}`, `{6503D459}`) | `Allow Any` on `Public` | Removed (`Private + LocalSubnet` only) | Host firewall |
| `tlou` `screeninfo.cfg` (`users\6144\screeninfo.cfg`) | `.phase2-work/backups/tlou_screeninfo.cfg.bak-2026-11-29` (`1920x1061`, `HDREnabled=1`, `Preset=1`, `ScalingQuality=2`, `UserVsync=1`, `Uncapped=1`) | `1280x720`, `HDREnabled=0`, `GraphicsPreset=0`, `ScalingQuality=0` (FSR Perf), `FramerateCap=60`, `UserVsync=0`, `Uncapped=0` | Reversible game VRAM reduction |
| Moonlight `com.limelight.debug_preferences.xml` | `15000 kbps`, `checkbox_enable_hdr=true` | `10000 kbps`, `1920x1080`, `60 fps`, `checkbox_enable_hdr=false`, `checkbox_enable_audiofx=true`, `balanced` | Reversible client tuning |

*(Note: Windows `HwSchMode` HAGS was NOT modified because disabling HAGS requires a system reboot.)*

---

## 17. Before-and-After Benchmark Table

| Test Case | Transport | Config / Target | Duration | Host Game FPS (`DXGI`) | Moonlight In / Render FPS | Drops / Net Latency | NVENC (`avgFPS` / `µs`) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Desktop Baseline** | Pure `Wi-Fi` | `1080p60 @ 15 Mbps`, `HDR ON` | ~30s | `30.2` (Edge/DWM) | `38.73` / `35.75` | `0.00%` / `8 ms` (`var 8`) | `57` / `250 µs` | `PASS` (idle floor) |
| **Game Baseline (`tlou-i`)** | Pure `Wi-Fi` | `1920x1061`, `HDR=1`, `Preset=1`, `FSR Qual` | 60s | **`9.8 FPS`** (`T+30s`) | `44.10` / `42.62` (DWM) | `0.00%` / `16 ms` (`var 7`) | `57` / `261 µs` | **`FAIL` (2–10 FPS Game Bottleneck)** |
| **Game FG Idle Stream (`tlou-i`)** | None (`AppView`) | `1280x720`, `HDR=0`, `FSR Bal`, Edge open | 80s | **`9.0–9.7 FPS`** | — | — | `0` | **`FAIL` (Native Game + 6GB VRAM)** |
| **Test 1 (Low Baseline)** | `Ethernet 3` (NSD) | `720p30 @ 5 Mbps`, `HDR OFF`, `Balanced` | 3m | `~60` (`fps_pattern`) | `29.92–30.05` / `29.55–30.05` | `0.00%` / `2–3 ms` (`var 0–1`) | `30–32` / `87–105 µs` | `PASS` (RNDIS path) |
| **Test 2 (Medium Baseline)** | `Ethernet 3` (NSD) | `1080p30 @ 8 Mbps`, `HDR OFF`, `Balanced` | 3m | `~60` (`fps_window`) | `30.00–30.04` / `29.55–30.04` | `0.00%` / `2–3 ms` (`var 0–1`) | `31–32` / `291–344 µs` | `PASS` (RNDIS path) |
| **Test 3 (Full-HD Wi-Fi)** | **Pure `Wi-Fi`** | `1080p60 @ 10 Mbps`, `HDR OFF`, `Balanced` | **5m** | `~60` (`fps_window`) | **`56.10–60.10` / `52.20–55.67`** | `0.00%` / `8–13 ms` (`var 7–11`) | `56–61` / `248–285 µs` | **`PASS`** |
| **After-Fix Game (`tlou-i`)** | **Pure `Wi-Fi`** | `720p`, `HDR=0`, `Preset=0`, `FSR Perf`, `60 cap`, `10 Mbps` | 60s (`T+30` -> `T+60`) | `8.7` -> **`33.3 FPS`** (`T+60s`) | `38.50` -> **`46.65` / `45.66`** | `0.00%` / `4–5 ms` (`var 0–1`) | `29–37` / `178–294 µs` | **`PARTIAL` (`3.8x` game FPS gain)** |

---

## 18. Controller Verification

- Phase 2 verified USB OTG XInput gamepad (`moto g34 5G` -> `Moonlight` -> `Sunshine` -> `ViGEmBus v1.22.0` -> `USB\VID_045E&PID_028E\01` `Status: OK` -> `SDL3` `XInput#0`, `Rumble Pulse: true`, live gameplay `"working perfect"`). Not re-attached during this ADB-tethered diagnostic session because the phone's single USB-C port carried the ADB cable (`PARTIAL` for this run; hardware verified in Phase 2).

---

## 19. Remaining Hardware / Environment Problems

1. **`The Last of Us - Part I` on 4 GB `GTX 1650` + `i7-4790S`:** Even at `720p + Very Low + FSR Performance`, initial shader/asset loading dips to `8.7 FPS` before settling at **`33.3 FPS`** (`3,196 MB` Dedicated + `2,836 MB` Shared). Recommend capping in-game FPS at **`30` or `40 FPS`** and closing `msedge` (`2.03 GB` RAM, `109 MB` VRAM) before launching games.
2. **Windows HAGS (`Active GPU has HAGS enabled`):** Remains ON (`HwSchMode`); disabling HAGS in Windows Graphics Settings + rebooting is recommended if `GPU 100%` still pauses Sunshine capture in AAA games.
3. **2.4 GHz Single-Stream Wi-Fi Hardware Ceiling (`RTL8188ETV`, `72.2 Mbps`):** Existing PC adapter does not support 5 GHz; keep Moonlight Wi-Fi bitrate at **`8–10 Mbps` (`Audio FX = ON`)**, or use USB RNDIS / wired Ethernet when available.
4. **Windows `Wi-Fi` Profile Churn:** Android SoftAP BSSID rotation can mark new profiles `Public`; verify `Wi-Fi` stays `Private`.

---

## 20. Final Acceptance Criteria Status

| Requirement | Status | Measured Evidence |
| --- | --- | --- |
| Local routing | **`PASS`** | Moonlight connected to `10.227.248.12:47989`; `WiFi_Tx = 3.5–6.2 Mbps` |
| Internet independence (WAN disconnect) | **`NOT TESTED`** | Phone hotspot IS the cellular uplink; `ip route get` & `computers4.db` confirm zero WAN stream routing |
| No relay | **`PASS`** | `computers4.db` `remote = null`; zero relay hops |
| Game performance | **`PARTIAL`** | Fixed from `9.0–9.8 FPS` to **`33.3 FPS`** settled (`T+60s`); 4 GB GPU hardware ceiling prevents locked 60 FPS in TLOU |
| Stream performance | **`PASS`** | `56.1–60.1 FPS` (`52.2–55.7` render) over 5m pure Wi-Fi (`Test 3`); `46.65` in / `45.66` render with TLOU |
| Network stability | **`PASS`** | `0.00%` frame drop across all runs; `4–13 ms` latency; `33` audio pending drops over 5m @ `10 Mbps` |
| Hardware encoding | **`PASS`** | `hevc_nvenc` verified (`178–405 µs`) |
| Android decoding | **`PASS`** | `c2.qti.hevc.decoder.low_latency` verified (`0.09–8.73 ms`) |
| Audio | **`PARTIAL`** | `VB-CABLE` + `Audio FX = ON` verified in `Test 3` (`33` drops / 5m); 20-min human listen remains open |
| Controller | **`PARTIAL`** | `PAD-02` verified in Phase 2 (`ViGEmBus` + USB OTG); USB-C occupied by ADB during this trace run |
| Security | **`PASS`** | Auto `Public` `Sunshine` rules removed; `Private + LocalSubnet` enforced; `Wi-Fi` restored to `Private` |
| Reconnect | **`PASS`** | Verified fresh `am force-stop` -> reconnect to `10.227.248.12:47989` -> `com.limelight.Game` |
