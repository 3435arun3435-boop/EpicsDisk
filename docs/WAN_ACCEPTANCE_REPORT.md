# NexaDesk Phase 8 — Secure WAN Acceptance Report

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Overall Release Status:** **`production_ready = false`**  
**Phase 8 Software Implementation Gate:** **`PASSED`**  
**Phase 8 Physical Cross-Network WAN Acceptance Gate:** **`PENDING OWNER APPROVAL & DUAL-NETWORK TEST`**

---

## 1. Architecture & Security Gate Checklist

| Requirement | Implementation Evidence | Gate Status |
|---|---|---|
| **Preserve Local USB & Offline Local Wi-Fi Modes** | Explicit `StreamingTransportMode` / `StreamingMode` enum separation across Rust (`wan.rs`), Desktop (`WanRemotePage.tsx`), and Android (`WanRemoteManager.kt` + `NexaDeskAppScreens.kt`); regression verified offline (`must_work_offline = true`) | **PASS** |
| **Private Encrypted Overlay (No Custom Crypto)** | `WanTunnelProvider` + `TailscaleOverlayProvider` enforcing WireGuard/Tailscale CGNAT `100.64.0.0/10` (`crates/client-core/src/wan.rs`, `WanRemoteManager.kt`); zero proprietary tunnel crypto | **PASS** |
| **Remote Access Disabled by Default** | `WanHostPolicy::default().remote_access_enabled == false`; Control Plane returns `403 Forbidden` until owner opts in via admin bearer (`POST /api/v1/wan/config`) | **PASS** |
| **No Public Ports / UPnP / Firewall Weakening** | Zero `netsh`, UPnP, or Sunshine Web UI (`origin_web_ui_allowed = pc`) relaxation; `/api/v1/capabilities` confirms `public_wan_relay_active: false` | **PASS** |
| **Explicit Device Auth, Pairing & Revocation** | Pinned SHA-256 TLS + paired session bearer + device revocation checks in `/api/v1/wan/status` and `/api/v1/wan/authorize-session`; raw public/LAN IPs rejected (`400 Bad Request`) | **PASS** |
| **No Secrets in Code, Logs, or UI** | `mask_ipv4_for_logs` redacts non-overlay IPs; Control Plane log scrubber and Android/Desktop clients strip bearer tokens/PINs | **PASS** |
| **Honest Direct vs Relay vs Unreachable UI** | Direct P2P / Peer Relay / Encrypted Relay / Unreachable / Insufficient Quality explicitly separated; never shows "Connected" just because Internet is up | **PASS** |
| **Mobile Data Controls & Estimator** | Exact `Bitrate_Mbps * 0.45` (`Estimated GB/hr`) implemented across Rust, Desktop, and Android + metered mobile bitrate cap + session cap warnings | **PASS** |

---

## 2. Owner Approval Required Before Physical Cross-Network E2E (Phase 8.5–8.6)

The following actions were intentionally **NOT** run automatically and require explicit owner approval:
1. Installing Tailscale (or WireGuard) on Windows 11 PC and Moto G34 5G (`winget install Tailscale.Tailscale` + Play Store Tailscale + Android VPN consent dialog).
2. Opting in to `remote_access_enabled = true` during live Internet test on home ISP + Moto G34 mobile data.
3. Installing updated `app-debug.apk` on Moto G34 (`Test-NexaDesk-Android-Physical.ps1 -ApproveInstall`).
4. Pre-existing open owner gates from Phase 3–7: 60-min post-fix gaming soak test (`Start-NexaDesk-Gaming-SoakTest.ps1`), `PROP-01..05` (`sunshine.conf` tuning / route metric choice), root `LICENSE` choice, Desktop/Android signing, and Apple macOS hardware build/test (`BLOCKED`).

---

## 3. Acceptance Recommendation

- **Software & Security Controls:** Approved as complete for Phase 8.0–8.4 on branch `phase-8/secure-wan-remote-streaming`.
- **Production Readiness:** Remains **`false`** until Phase 8.5–8.6 cross-network cellular validation, 60-minute post-fix gaming soak, release signing, and owner licensing decisions complete.
