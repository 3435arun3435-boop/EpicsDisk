# NexaDesk — Windows 11 Tailscale Host Installation Report

**Timestamp:** `2026-12-09 07:08:00 +05:30`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Verified Baseline Commit:** `dfafdb83be47924cff32d6f1c1fa1543f712d290`  
**Verified GitHub Actions Run:** [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) (`4/4` jobs `completed / success`)  
**Production Readiness Gate:** **`production_ready = false`**

---

## 1. Installation Outcome Summary

- **Installation Result:** **SUCCESS (`WINGET_INSTALL_EXIT_CODE=0`)**
- **WinGet Package ID:** `Tailscale.Tailscale` (`winget v1.29.380`)
- **Publisher / Source Verified:** `Tailscale Inc.` (`https://tailscale.com/`, MSI from `https://pkgs.tailscale.com/stable/tailscale-setup-1.106.4-amd64.msi`)
- **Installer Hash Verification:** `Successfully verified installer hash` (SHA-256 `9686848637e3f499532ef714bfe30709b15515f2b9a7173da95cc0ca549ac3ad`)
- **Installed Version:** `1.106.4` (`1.106.4-t88274021a-g0d21e28df`, Go `go1.27.4`)
- **Installed Binary Path:** `C:\Program Files\Tailscale\tailscale.exe`
- **Service Status:** `Tailscale` service `Exists=True`, `Status=Running`, `StartType=Automatic`
- **Active Processes:** `tailscaled.exe` (PIDs `15496`, `16380`) and `tailscale-ipn.exe` (PID `13512`)
- **Sign-In State:** **`BackendState = "Running"` (`SelfOnline = true`)** — authenticated by owner cleanly onto Tailnet (`HasPublicKey = true`, `HasTailnet = true`, `HealthMessages = []`)
- **Overlay IP Availability:** **Assigned & Active (masked):** IPv4 `100.84.x.x` (`100.64.0.0/10`) and IPv6 `fd7a:115c:a1e0:x::` (`fd7a:115c:a1e0::/48`); **`PeerCount = 0`** (Moto G34 5G not yet joined)
- **Connectivity Result:** Host `Wi-Fi 2` Internet intact (`pkgs.tailscale.com:443 TcpTestSucceeded=True`); host Tailnet node `DESKTOP-IRV97TL` online; cross-network peer streaming **PENDING MOTO G34 SETUP & APPROVAL**

---

## 2. Preflight & Post-Install Snapshot Artifacts (Local Only, Gitignored)

Saved cleanly outside Git under `%LOCALAPPDATA%\NexaDesk\wan-preflight\20261209-070408\`:
- `preinstall-snapshot.json`
- `postinstall-snapshot.json`
- `postlogin-snapshot.json` (verified `BackendState="Running"`, `SelfOnline=true`, masked `100.84.x.x` & `fd7a:115c:a1e0:x::`, firewall/routes intact)

Required host services verified **Running** both pre- and post-install: `Dnscache`, `iphlpsvc`, `netprofm`, `WinHttpAutoProxySvc`. Local drives checked: `C: 13.21 GB free`, `D: 8.82 GB free`.

---

## 3. Code Fix Identified During Host Integration Verification

- **Path & NeedsLogin State Fix ([`crates/host-manager/src/wan.rs`](../crates/host-manager/src/wan.rs)):**
  - Added `C:\Program Files\Tailscale\tailscale.exe` fallback alongside `tailscale` in `query_local_tailscale_status_readonly()` so pre-existing processes detect Tailscale without requiring a Windows restart.
  - Updated `probe_host_wan_diagnostics()` so `BackendState == "NeedsLogin"` accurately reports `overlay_provider = "Tailscale"`, `overlay_status = "TAILSCALE_NEEDS_LOGIN"`, `overlay_ip = None`, `route_type = "unreachable"`, and a clear login warning (never claiming connected while logged out).
  - Added regression test for real `1.106.4` `NeedsLogin` JSON in [`crates/client-core/tests/wan_tests.rs`](../crates/client-core/tests/wan_tests.rs).

---

## 4. Verification Executed (`2026-12-09`)

| Suite | Result |
|---|---|
| Rust (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`) | **67/67 PASSED**, 0 warnings |
| Desktop UI (`npm test && npm run build`) | **18/18 PASSED**, Vite bundle built |
| Android (`.\gradlew.bat testDebugUnitTest assembleDebug --no-daemon`) | **BUILD SUCCESSFUL** (`26/26` JUnit4 + APK `SHA256=011455f4...`) |
| PowerShell (`Run-NexaDesk-PesterSuite.ps1` + `Test-NexaDesk-GamingLauncher.ps1`) | **20/20 Pester PASSED** + **51/51 Launcher PASSED** |
| SBOM Check (`generate_workspace_sbom.py --check`) | **583 components PASS** |

---

## 5. Network Changes, Rollback & Next Actions

- **Network Changes Applied:** Approved `Tailscale.Tailscale` MSI created the `Tailscale` (`Tailscale Tunnel`) virtual interface (`Up`, `100 Gbps`). Zero firewall rules, Wi-Fi settings, router port-forwarding, UPnP, DNS settings, or `sunshine.conf` files were changed. See [WAN_NETWORK_CHANGE_AUDIT.md](WAN_NETWORK_CHANGE_AUDIT.md).
- **Owner Actions Still Required:**
  1. Explicitly approve Moto G34 steps in [WAN_ANDROID_NEXT_STEPS.md](WAN_ANDROID_NEXT_STEPS.md) (`OP-WAN-02..04`: Android Tailscale install + VPN consent + `-ApproveInstall` APK + temporary Desktop WAN opt-in) when ready for the first cellular cross-network E2E test.
- **Rollback Procedure:** If unwanted, click Tray -> Logout or run `winget uninstall --exact --id Tailscale.Tailscale` (or uninstall via Windows Settings -> Installed apps -> `Tailscale`), restoring exact pre-install adapter state.
- **Next Task:** Obtain owner approval for Moto G34 Tailscale + cellular test (`OP-WAN-02..04`) -> verify peer `PublicKey` handshake & Direct/DERP route -> run 15-min & 60-min cross-network Desktop streaming acceptance.
