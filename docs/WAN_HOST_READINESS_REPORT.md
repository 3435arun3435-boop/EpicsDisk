# NexaDesk — WAN Host Readiness Report

**Timestamp:** `2026-12-09 07:08:00 +05:30`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Baseline Commit:** `dfafdb83be47924cff32d6f1c1fa1543f712d290` (`CI #48204321439` `4/4 success`)  
**Host Readiness Status:** **`RUNNING_ON_TAILNET` (`DESKTOP-IRV97TL` Online, `PeerCount = 0` — Ready for Moto G34 Approval)**  
**Production Readiness Gate:** **`production_ready = false`**

---

## 1. Installed Tailscale & Host Streaming State

| Check | Measured Status | Notes |
|---|---|---|
| **Tailscale Binary & Version** | Installed (`1.106.4-t88274021a-g0d21e28df`) | `C:\Program Files\Tailscale\tailscale.exe` (`winget` verified) |
| **Tailscale Windows Service** | `Running` (`Automatic`) | `tailscaled.exe` + `tailscale-ipn.exe` live; `HealthMessages = []` |
| **Sign-In / Tailnet State** | **`Running` (`SelfOnline = true`, `HasTailnet = true`)** | Signed in by owner; node cryptographic `PublicKey` present |
| **Overlay IPv4 (`100.64.0.0/10`)** | **Assigned (masked: `100.84.x.x`)** | Verified via read-only `tailscale ip -4` |
| **Overlay IPv6 (`fd7a:115c:a1e0::/48`)** | **Assigned (masked: `fd7a:115c:a1e0:x::`)** | Verified via read-only `tailscale ip -6` alongside Jio ISP dual-stack IPv6 |
| **Host Device Name & Peers** | `DESKTOP-IRV97TL`, **`PeerCount = 0`** | Moto G34 5G not joined yet; awaiting owner mobile setup |
| **Subnet Routes / Exit Node / Funnel / Serve** | **Disabled (None configured)** | Strictly prohibited unless explicitly approved |
| **Sunshine Host & Desktop Target** | Running (`sunshine.exe PID 14016`), ports `47984, 47989, 47990, 48010` ready | Web UI strictly `origin_web_ui_allowed = pc` |
| **NexaDesk WAN Policy Default** | `remote_access_enabled = false` | Disabled by default until explicit owner opt-in |

---

## 2. NexaDesk Integration Verification

- Verified in [`crates/host-manager/src/wan.rs`](../crates/host-manager/src/wan.rs), [`crates/client-core/src/wan.rs`](../crates/client-core/src/wan.rs), and [`services/control-plane/src/routes.rs`](../services/control-plane/src/routes.rs):
  1. `query_local_tailscale_status_readonly()` works even before `PATH` reload via fallback to `C:\Program Files\Tailscale\tailscale.exe`.
  2. `probe_host_wan_diagnostics()` distinguishes `TAILSCALE_NEEDS_LOGIN` honestly rather than showing connected.
  3. Dual-stack IPv4 `100.64.0.0/10` + IPv6 ULA `fd00::/8` and cryptographic `PublicKey`/expiry checks enforced (`connect_to_authenticated_peer`).
  4. Control Plane WAN authorization remains locked (`403`) until owner enables remote access AND peer device holds an active non-revoked session.
  5. Local USB Wired and offline Local Wi-Fi streaming remain completely independent.

---

## 3. Connectivity, Tests, Network Changes, Rollback & Next Actions

- **Connectivity Result:** Host `Wi-Fi 2` (`86 Mbps`) Internet online (`10.173.x.x` masked private LAN + `2409:40f4:x:x::` masked global IPv6); host Tailnet node `DESKTOP-IRV97TL` online (`100.84.x.x` / `fd7a:115c:a1e0:x::`); cross-network peer connectivity `PENDING MOTO G34 SETUP & APPROVAL`.
- **Tests Executed:** `67/67` Rust workspace + Clippy `-D warnings` (re-verified live `wan_tests` while Tailscale `Running`), `18/18` Desktop TS + Vite build, Android `assembleDebug` + `26/26` JUnit4, `20/20` Pester, `51/51` GamingLauncher, `583` SBOM `--check`.
- **Network Changes:** Only official Tailscale tunnel adapter active; firewall (`Domain/Private/Public` enabled), default IPv4/IPv6 routes, & DNS untouched.
- **Owner Actions Required:** Explicitly approve Moto G34 steps (`OP-WAN-02..04` in [WAN_ANDROID_NEXT_STEPS.md](WAN_ANDROID_NEXT_STEPS.md)) to install Tailscale + grant Android VPN consent + install APK `011455f4...` + test on cellular mobile data.
- **Rollback:** Log out in Tailscale tray or uninstall via `winget uninstall --exact --id Tailscale.Tailscale`.
- **Next Task:** Owner grants Moto G34 setup approval -> join Moto G34 on cellular mobile data -> verify authenticated peer `PublicKey` & Direct/DERP route -> run full Windows Desktop WAN test.
