# NexaDesk — Real-World Cross-Network WAN Test Plan & Read-Only Preflight Report

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Status:** **`PREFLIGHT MEASURED | EXECUTION PENDING EXPLICIT OWNER APPROVAL`**  
**Constraint:** No same-LAN test counts as WAN acceptance. Moto G34 5G MUST have Wi-Fi disconnected and run over cellular mobile data (`4G/5G`) on a genuinely separate network from the Windows 11 host.

---

## 1. Read-Only Pre-Test Environment Snapshot (Observed `2026-12-09 06:48 IST`)

All measurements below were gathered via read-only PowerShell/ADB inspection with **zero** OS, firewall, Sunshine, driver, or Android mutations:

| Metric | Observed Measured Value | Notes / Readiness Impact |
|---|---|---|
| **Host Active Adapter** | `Wi-Fi 2` (`AIC8800D80 USB WiFi`), `Status: Up`, `LinkSpeed: 86 Mbps` | Active wireless link; `Ethernet (Realtek PCIe GbE)` is currently `Disconnected` |
| **Host IPv4 Address & Route** | `10.173.87.46/24` via `0.0.0.0/0 -> 10.173.87.183` (Metric `0`) | Private RFC 1918 behind upstream mobile/ISP NAT/CGNAT (`nat_classification = carrier_grade_nat / private_behind_router_nat`) |
| **Host Global IPv6 & Route** | `2409:40f4:1000:8153:... (/64 & /128)` via `::/0 -> fe80::18d4:3aff:fea5:8192` | Native Jio India IPv6 dual-stack available — direct WireGuard/Tailscale UDP over IPv6 may bypass IPv4 CGNAT when mobile client also has IPv6 |
| **Overlay Software (`tailscale` / `wireguard`)** | **`Tailscale.Tailscale` v`1.106.4` RUNNING & SIGNED IN** (`DESKTOP-IRV97TL`, `SelfOnline=true`, masked `100.84.x.x` + `fd7a:115c:a1e0:x::`, `PeerCount=0`); `wireguard = NOT_INSTALLED` | Windows host authenticated onto owner Tailnet (`HealthMessages=[]`); ready for Moto G34 peer setup after owner approval |
| **Sunshine Streaming Host** | Running (`sunshine.exe PID 14016`), TCP ports `47984, 47989, 47990, 48010` listening | Web UI stays locked to `origin_web_ui_allowed = pc`; Desktop target entry ready |
| **Host Remote Access Default** | `remote_access_enabled = false` (`DISABLED_BY_DEFAULT`) | Must be explicitly toggled ON only for authorized test duration |
| **Android Device (`adb devices`)** | `R9ZR903SPZB` (`unauthorized`) | Phone RSA debugging trust not accepted or ADB unplugged for cellular mode |
| **Android Overlay & Mobile Data** | `android_apk SHA256=011455f4...` built locally (`NOT INSTALLED` on phone yet) | Cellular IPv4/IPv6 & actual DERP relay RTT are **`NOT_AVAILABLE (PENDING PHYSICAL RUN)`** |
| **Starting WAN Data Budget** | `Balanced` (`720p60 @ 5 Mbps` = **`~2.25 GB/hr`** est.), `Mobile Saver` (`720p30 @ 3 Mbps` = **`~1.35 GB/hr`** est.) | Metered mobile cap (`1.5–2.5 GB`) protects cellular quota |

---

## 2. Explicit Owner Approvals Required Before Execution

Do **NOT** execute any item below until the owner explicitly approves:

| Approval Item | Exact Action | Reason & Security Impact | Rollback Procedure |
|---|---|---|---|
| **OP-WAN-01 (PC Overlay)** | Install official Tailscale (`winget install Tailscale.Tailscale`) on Windows 11 PC and sign into owner tailnet | **COMPLETED & SIGNED IN (`v1.106.4` `Running`)** — `DESKTOP-IRV97TL` online (`100.84.x.x` / `fd7a:115c:a1e0:x::`, zero firewall/route/UPnP mutations) | Run `tailscale logout` & `winget uninstall --exact --id Tailscale.Tailscale` |
| **OP-WAN-02 (Phone Overlay)** | Install official Tailscale app on Moto G34 5G & accept Android `VpnService` consent dialog | Connects Moto G34 cellular data to the same owner tailnet as PC; authenticates peer node key (`nodekey:...`) | Disconnect inside Tailscale Android toggle / revoke VPN consent / remove device in Tailscale admin |
| **OP-WAN-03 (APK Update)** | Connect Moto G34 ADB & run `Test-NexaDesk-Android-Physical.ps1 -ApproveInstall` (`SHA256=011455f434ab1023d9a4e8ab8e51e600c8d39f7a59895545e963a7460acf5839`) | Deploys Phase 8 3-mode + pinned TLS Control Plane Android build | Uninstall/reinstall prior APK cleanly (`adb uninstall dev.nexadesk.client`) |
| **OP-WAN-04 (WAN Opt-In)** | Enable `Remote Internet Access` toggle in NexaDesk Desktop (`setWanRemoteAccess(true)` + `POST /api/v1/wan/config`) | Unlocks Control Plane `/api/v1/wan/authorize-session` for paired & unrevoked device ONLY | Click **Disable Remote Internet Access** & **Disconnect WAN Session** in Desktop UI |

---

## 3. Controlled 15-Step Cross-Network WAN Acceptance Procedure

### Stage A — Pre-Test Setup (After Approvals Above)
1. Confirm Windows 11 PC is connected to home Internet (prefer home broadband Ethernet or standalone home Wi-Fi, **NOT** the phone's hotspot!).
2. On Moto G34 5G, **TURN OFF Wi-Fi completely** and enable **Mobile Data (4G/5G)** so host and client reside on two independent networks.
3. Connect Tailscale on both Windows PC (`tailscale status --json`) and Moto G34 5G; verify PC overlay IP (`100.x.y.z` / `fd7a:...`) and peer `PublicKey` (`nodekey:...`).
4. Confirm in NexaDesk Desktop -> `Remote Internet`: host overlay IP appears cleanly, NAT classification is honest, and `Sunshine Web UI Guard: Locked Localhost (Safe)` passes.

### Stage B — Authentication & Desktop Session Launch (Short 5-Min Smoke)
5. Confirm Android Control Plane TLS cert pin matches host Control Plane SHA-256 fingerprint and pair/verify device (`Moto G34 5G`).
6. Verify remote WAN fails (`403 Forbidden`) **before** enabling the Desktop opt-in toggle.
7. Enable Remote Internet Access on Desktop UI (`Balance / Mobile Saver`), enter PC overlay IP + expected Peer `PublicKey`, and tap **Connect Desktop** on Android (`Remote WAN` mode).
8. Record actual tunnel route mode: **`Direct P2P`** (`CurAddr` active) vs **`Encrypted DERP Relay`** (note relay region code e.g. `blr`/`bom`/`sin`).
9. Confirm full Windows desktop renders cleanly in Moonlight via overlay IP (NOT just terminal ping/API success).
10. Test remote mouse move, left/right click, two-finger scroll, virtual keyboard typing, and audio playback.
11. If launching a light app/game, test optional controller input cleanly.
12. Test **Disconnect WAN Session** -> verify stream stops safely and USB/Local Wi-Fi modes remain unaffected.
13. Test **Reconnect WAN** -> verify session recovery, then test **Revoke Device** -> verify immediate `403` lockout.

### Stage C — Extended Stability Runs (Only After Stage B Passes)
14. **15-Minute Controlled WAN Stability Test:** Run Desktop + light browsing/video under `Balanced` (`5 Mbps` / `~2.25 GB/hr` ceiling) over cellular mobile data.
15. **60-Minute Sustained WAN Stability Test (Owner Approval Required):** Confirm mobile data cap awareness before running, log RTT, jitter, packet loss, bitrate, FPS, CPU/GPU/NVENC, phone decode stats, and actual cellular MB consumed vs `Bitrate_Mbps * 0.45` formula.

---

## 4. Measured vs Estimated Telemetry Record Template (All Fields `NOT_AVAILABLE` Until Executed)

| Metric | Measured Cross-Network Value | Notes / Source |
|---|---|---|
| Connection Route (`Direct P2P` vs `DERP Relay`) | `NOT_AVAILABLE` | `tailscale status --json` (`CurAddr` vs `Relay`) |
| RTT Avg / Median / P95 / P99 (`ms`) | `NOT_AVAILABLE` | Real overlay ICMP/UDP probe across cellular link |
| Jitter (`ms`) & Packet Loss (`%`) | `NOT_AVAILABLE` | Real soak/network sample log |
| Average / Peak Bitrate (`Mbps`) & Actual FPS | `NOT_AVAILABLE` | Moonlight client stats overlay |
| Frame Drops / Stutters & Reconnect Time (`s`) | `NOT_AVAILABLE` | Measured during disconnect/network switch |
| Host CPU / GPU / NVENC Health | `NOT_AVAILABLE` | `Start-NexaDesk-Gaming-SoakTest.ps1` + Sunshine log |
| Measured vs Formula Data Usage (`GB`) | Formula `1.35 / 2.25 GB/hr`; Measured `NOT_AVAILABLE` | Android Mobile Data usage counter delta |
