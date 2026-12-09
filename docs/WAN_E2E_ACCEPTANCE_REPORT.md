# NexaDesk — Phase 8 End-to-End & Mode-Preservation Acceptance Report

**Report Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Production Readiness Flag:** **`production_ready = false`**

---

## 1. Strict Evidence Separation (Automated vs Physical E2E)

| Verification Tier | Scope | Result | Honesty Constraint |
|---|---|---|---|
| **Tier 1 — Automated Unit, Cryptographic, Loopback TLS & Mode Regression** | Rust Workspace (`67/67`), Desktop UI (`18/18` + Vite), macOS UI (`3/3` + Vite), Android JUnit4 (`26/26` + APK), Pester (`20/20`), PowerShell Launcher (`51/51`), SBOM (`583`) | **PASS (Zero Failures)** | Uses real loopback sockets (`rustls` + `SSLServerSocket`), real Windows Named Pipes, real SQLite WAL, and deterministic mocks for unavailable Tailscale daemon / physical Moonlight video |
| **Tier 2 — Real Same-Device Offline Mode Regression (USB + Offline Wi-Fi)** | Phase 2 frozen baseline + automated regression confirming `StreamingTransportMode.USB_WIRED` and `LOCAL_WIFI` work with `Internet = false`, `WanTunnelState.DISABLED`, and zero Control Plane WAN dependency | **PASS (Automated + Preserved Phase 2)** | Live re-run on Moto G34 pending `-ApproveInstall` & authorized ADB (`R9ZR903SPZB` currently `unauthorized`) |
| **Tier 3 — Real Cross-Network WAN E2E (PC ISP + Moto G34 Cellular Mobile Data)** | Full Windows Desktop + mouse/keyboard/audio/controller + 15m/60m cellular soak via WireGuard/Tailscale overlay | **PENDING OWNER APPROVAL** | **NOT** marked passed by mocks, loopback TLS, or same-LAN testing (`tailscale=NOT_INSTALLED`) |

---

## 2. Streaming Modes Compatibility Check

| Mode | Offline Requirement | Independent Regression Verdict | Notes |
|---|---|---|---|
| **1. Local USB Streaming (`USB_WIRED`)** | Must work without Internet | **PASS** | Protected in Rust (`StreamingMode::UsbWired`), Desktop (`WanRemotePage.tsx` / `wanHelpers.ts`), Android (`StreamingTransportMode.USB_WIRED`, `offlineUsbAndLocalWifiModesWorkWithoutInternetAndStayIsolatedFromWan`) |
| **2. Local Wi-Fi Streaming (`LOCAL_WIFI`)** | Must work offline on LAN with zero Internet | **PASS** | LAN discovery/pairing/`/serverinfo`/`/applist`/Moonlight handoff untouched; no WAN overlay dependency |
| **3. Secure WAN Streaming (`SECURE_WAN_INTERNET`)** | Disabled by default; encrypted overlay + pinned TLS + Peer PublicKey | **SOFTWARE & LOOPBACK TLS PASS / CELLULAR HW `PENDING`** | IPv4 `100.64.0.0/10` + IPv6 ULA `fd00::/8` + `Mbps * 0.45` estimator verified |

---

## 3. Exit Criteria Required to Mark Tier 3 `PASS`

Before any future update can change Physical Cross-Network WAN status from `PENDING` to `PASS`:
1. Owner grants `OP-WAN-01..04` approvals (install Tailscale/WireGuard, Android VPN consent, `-ApproveInstall` APK, opt-in WAN toggle).
2. Moto G34 5G runs **exclusively on mobile cellular data** (Wi-Fi OFF) and connects cleanly to PC on separate ISP network.
3. Full Windows Desktop renders smoothly, keyboard + mouse + audio pass real human verification, disconnect + reconnect + revoke succeed, and real RTT/jitter/loss/bitrate/FPS/data usage are recorded in [WAN_REAL_WORLD_TEST_PLAN.md](WAN_REAL_WORLD_TEST_PLAN.md).
