# NexaDesk — Post-Install WAN Network Change Audit

**Timestamp:** `2026-12-09 07:08:00 +05:30`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Baseline Commit:** `dfafdb83be47924cff32d6f1c1fa1543f712d290` (`CI #48204321439` `4/4 success`)  
**Installed Component:** `Tailscale.Tailscale` v`1.106.4` (**`Running`**, **`SelfOnline = true`**)  
**Production Readiness Gate:** **`production_ready = false`**

---

## 1. Pre-Install vs Post-Login Diff (Observed Read-Only Snapshots)

| Subsystem | Pre-Install (`20261209-070408`) | Post-Install (`20261209-070408`) | Attribution & Verdict |
|---|---|---|---|
| **Active Adapter (`Wi-Fi 2`)** | `AIC8800D80 USB WiFi` (`Up`, `86 Mbps`) | `AIC8800D80 USB WiFi` (`Up`, `86 Mbps`) | **Unchanged** (Safe) |
| **Tailscale Virtual Adapter** | Absent | `Tailscale` (`Tailscale Tunnel`, `Up`, `100 Gbps`) | **Expected change created by approved `Tailscale.Tailscale` MSI** |
| **Ethernet Adapter** | `Realtek PCIe GbE` (`Disconnected`, `0 bps`) | `Realtek PCIe GbE` (`Disconnected`, `0 bps`) | **Unchanged** |
| **Default IPv4 Gateway (`0.0.0.0/0`)** | `Wi-Fi 2 -> 10.173.x.x` (Metric `0`) | `Wi-Fi 2 -> 10.173.x.x` (Metric `0`) | **Unchanged** (No route hijacking) |
| **Default IPv6 Gateway (`::/0`)** | `Wi-Fi 2 -> fe80::...` (Metric `16`) | `Wi-Fi 2 -> fe80::...` (Metric `16`) | **Unchanged** (Jio IPv6 preserved) |
| **Wi-Fi 2 DNS (`AddressFamily 2`)** | `10.173.x.x` | `10.173.x.x` | **Unchanged** (Safe; Tailscale adapter shows standard IPv6 link-local `fec0:...` defaults only) |
| **Windows Firewall Profiles** | `Domain/Private/Public`: `Enabled=True`, Inbound/Outbound `NotConfigured` | `Domain/Private/Public`: `Enabled=True`, Inbound/Outbound `NotConfigured` | **Unchanged** (Zero public exposure) |
| **Port Forwarding / UPnP / `sunshine.conf`** | None / untouched | None / untouched | **Unchanged** (Safe) |
| **Tailscale Service & Overlay IP** | Missing / None | `Tailscale` `Running` (`Automatic`), Signed In (`Running`), Masked IPv4 `100.84.x.x`, Masked IPv6 `fd7a:115c:a1e0:x::` | **Authenticated cleanly on owner Tailnet; `PeerCount = 0`** |
| **Internet Reachability (`pkgs.tailscale.com:443`)** | `TcpTestSucceeded=True` (`Wi-Fi 2`) | `TcpTestSucceeded=True` (`Wi-Fi 2`) | **Healthy & uninterrupted** |

---

## 2. Security & Stability Assessment

- Zero unauthorized route overrides, DNS hijacks, firewall weakenings, or unrelated adapter/VPN changes occurred.
- Local USB RNDIS (`Local USB Streaming`) and offline `Local Wi-Fi Streaming` routing tables remain unimpacted.
- **Verification Executed:** Full test matrix (`67/67` Rust, `18/18` Desktop TS + build, Android `assembleDebug` + `26/26` JUnit4, `20/20` Pester, `51/51` GamingLauncher, `583` SBOM).
- **Owner Actions Required:** Approve Moto G34 setup (`OP-WAN-02..04`) to test cellular cross-network connectivity without changing PC firewall/router rules.
- **Rollback:** `winget uninstall --exact --id Tailscale.Tailscale` removes the `Tailscale Tunnel` adapter cleanly.
- **Next Task:** Join Moto G34 on cellular mobile data (after owner approval) and verify peer route (`Direct P2P` vs `DERP Relay`).
