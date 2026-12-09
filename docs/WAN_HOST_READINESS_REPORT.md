# NexaDesk — WAN Host Readiness Report

**Timestamp:** `2026-12-09 07:08:00 +05:30`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Baseline Commit:** `dfafdb83be47924cff32d6f1c1fa1543f712d290` (`CI #48204321439` `4/4 success`)  
**Host Readiness Status:** **`INSTALLED_NEEDS_LOGIN` (Await Owner Browser Sign-In before Peer/Tailnet Checks)**  
**Production Readiness Gate:** **`production_ready = false`**

---

## 1. Installed Tailscale & Host Streaming State

| Check | Measured Status | Notes |
|---|---|---|
| **Tailscale Binary & Version** | Installed (`1.106.4-t88274021a-g0d21e28df`) | `C:\Program Files\Tailscale\tailscale.exe` (`winget` verified) |
| **Tailscale Windows Service** | `Running` (`Automatic`) | `tailscaled.exe` + `tailscale-ipn.exe` live |
| **Sign-In / Tailnet State** | **`NeedsLogin`** (`SelfOnline = false`) | Awaits personal owner browser sign-in at `login.tailscale.com` |
| **Overlay IPv4 (`100.64.0.0/10`)** | **Unavailable (pending sign-in)** | Masked until authenticated; `0` peers visible while logged out |
| **Overlay IPv6 (`fd7a:115c:a1e0::/48`)** | **Unavailable (pending sign-in)** | Host underlying ISP dual-stack IPv6 (`2409:40f4:...`) ready |
| **Host Device Name** | `DESKTOP-IRV97TL` | Verified from `tailscale status --json` |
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

- **Connectivity Result:** Host `Wi-Fi 2` (`86 Mbps`) Internet online (`10.173.x.x` masked private LAN + `2409:40f4:x:x::` masked global IPv6); Tailnet encrypted peer connectivity `PENDING OWNER SIGN-IN`.
- **Tests Executed:** `67/67` Rust workspace + Clippy `-D warnings`, `18/18` Desktop TS + Vite build, Android `assembleDebug` + `26/26` JUnit4, `20/20` Pester, `51/51` GamingLauncher, `583` SBOM `--check`.
- **Network Changes:** Only official Tailscale tunnel adapter added; firewall/gateway/DNS untouched.
- **Owner Actions Required:** Sign into Tailscale via browser prompt -> once signed in, agent will verify `BackendState == "Running"`, masked overlay IPv4/IPv6, Direct vs DERP relay state, and peer visibility -> then proceed to Moto G34 approvals.
- **Rollback:** Log out in Tailscale tray or uninstall via `winget uninstall --exact --id Tailscale.Tailscale`.
- **Next Task:** Owner Tailscale browser login -> post-login `tailscale status --json` readiness verification.
