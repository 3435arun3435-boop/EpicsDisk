# NexaDesk Phase 8 — Secure WAN Remote Streaming Test Report

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming` *(branched cleanly from verified `phase-7/gaming-baseline-and-client-integration` @ `ac0ed5d`)*  
**Status:** **AUTOMATED SOFTWARE & LOOPBACK TLS TESTS PASSED | PHYSICAL CROSS-NETWORK WAN TEST `PENDING OWNER APPROVAL`**

---

## 1. Test Scope & Honesty Boundary

This report separates:
1. **Verified Automated Software, Regression, Cryptography & Real Loopback TLS Tests** — executed locally on Windows 11 with real sockets, named pipes, SQLite WAL persistence, Gradle JUnit4, Cargo, Vitest/Node test runner, and PowerShell Pester.
2. **Physical Cross-Network E2E Tests (Windows 11 ISP Host + Moto G34 5G Mobile Data Client over Tailscale/WireGuard)** — **`NOT EXECUTED / PENDING OWNER APPROVAL`**. Neither Tailscale nor WireGuard is currently installed on this Windows host, and no APKs/drivers/firewall changes were performed automatically.

---

## 2. Mode Preservation Regression Results (Local USB & Offline Local Wi-Fi)

| Mode | Offline Requirement | Verified Test Evidence | Outcome |
|---|---|---|---|
| **Mode 1: Local USB Streaming** | `worksOfflineWithoutInternet() == true` | `crates/client-core/tests/wan_tests.rs::streaming_modes_keep_usb_and_local_wifi_offline_capable`; `apps/desktop/src/utils/wanHelpers.test.ts`; `apps/android/.../WanStreamingAndRegressionTest.kt::offlineUsbAndLocalWifiModesWorkWithoutInternetAndStayIsolatedFromWan` | **PASSED** |
| **Mode 2: Local Wi-Fi Streaming** | Works offline on LAN with zero Internet | Same tests verify discovery/connect/`/serverinfo`/`/applist` + stream dispatch on `192.168.1.50` with `WanTunnelState.DISABLED` and zero WAN network dependency | **PASSED** |

---

## 3. Secure WAN / Internet Mode Test Matrix

| Layer | File / Suite | Key Scenarios Verified | Outcome |
|---|---|---|---|
| **Shared Host Core (`nexadesk-host-manager`)** | `crates/host-manager/src/wan.rs` + `crates/client-core/tests/wan_tests.rs` (`5/5`) | `GetWanDiagnostics`, `GetWanPolicy`, `SetWanRemoteAccess`, `DisconnectWanSession` IPC; disabled-by-default `WanHostPolicy`; RFC 4180/CJK/public IP masking (`mask_ipv4_for_logs`); NAT classification; exact `Mbps * 0.45` formula; mobile bitrate caps; latency `avg/median/p95/p99/max/jitter/loss` | **PASSED (`30/30` host-manager + `13/13` client-core)** |
| **Client WAN Tunnel & Policy (`nexadesk-client-core`)** | `crates/client-core/src/wan.rs` + `wan_tests.rs` | `TailscaleOverlayProvider` JSON parser (`DirectPeerToPeer`, `PeerRelay`, `EncryptedRelay`, `Unreachable`), strict `100.64.0.0/10` CGNAT check rejecting raw public & LAN IPs, `authorize_wan_session` disabled-by-default & revoked device blocks | **PASSED** |
| **Control Plane API (`nexadesk-control-plane`)** | `services/control-plane/src/routes.rs` + `gates_tls_and_security_tests.rs` (`3/3` in suite, `9/9` crate) | `GET /api/v1/wan/status`, Admin-gated `POST /api/v1/wan/config`, Session-gated `POST /api/v1/wan/authorize-session`, `/api/v1/capabilities` `"wan_remote_access_enabled"`, `spawn_blocking` isolation for OS NIC probing, `403` disabled-by-default & revocation, `400` public IP rejection | **PASSED (`9/9` control-plane)** |
| **Desktop Tauri + React (`nexadesk-desktop`)** | `apps/desktop/src-tauri/tests/control_plane_integration_tests.rs` + `bridge_tests.rs` (`8/8` Rust) + `wanHelpers.test.ts` (`17/17` TS) | Live `rustls` TLS `get_control_plane_wan_status` & `update_control_plane_wan_config`, named-pipe WAN host IPC, `Remote Internet` 3-mode React UI + Vite production build (`tsc --noEmit && vite build`) | **PASSED (`8/8` Rust + `17/17` TS + Vite build)** |
| **Android Client (`apps/android`)** | `WanStreamingAndRegressionTest.kt` + `ControlPlaneIntegrationTest.kt` + full JUnit4 suite (`26/26`) + `assembleDebug` | 3-mode UI selector & WAN card, `WanRemoteManager` `0.45 GB/hr` & adaptive mobile stepdown, live pinned `SSLServerSocket` TLS `/api/v1/wan/status` & `/api/v1/wan/authorize-session`, disabled-by-default `403`, public IP block, unreachable Sunshine non-connected honesty, Desktop target launch, revocation lockout | **PASSED (`26/26` JUnit4 + APK build)** |

---

## 4. Workspace & CI Regression Summary (`2026-12-09`)

- `cargo fmt --all -- --check`: **PASS**
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS (0 warnings)**
- `cargo test --workspace`: **67/67 PASSED** (`client-core` 13, `control-plane` 9, `controller-core` 5, `desktop` 8, `host-manager` 30, `macos-client` 2)
- Desktop UI (`npm test` + `npm run build`): **17/17 PASSED**, Vite bundle built
- macOS UI (`npm test` + `npm run build`): **3/3 PASSED**, Vite bundle built
- Android (`.\gradlew.bat testDebugUnitTest assembleDebug --no-daemon`): **26/26 PASSED**, debug APK built
- PowerShell Pester (`Run-NexaDesk-PesterSuite.ps1`): **20/20 PASSED**
- PowerShell Gaming Launcher (`Test-NexaDesk-GamingLauncher.ps1`): **51/51 PASSED**
- Deterministic SBOM (`generate_workspace_sbom.py --check`): **583/583 components PASS**

---

## 5. Pending Physical Cross-Network WAN Tests (Phase 8.5–8.6)

To complete physical WAN validation after owner approval:
1. Install Tailscale or WireGuard on Windows 11 Host + Moto G34 5G (`ACTION REQUIRES EXPLICIT OWNER APPROVAL`).
2. Keep Windows Firewall Private/LocalSubnet rules and Sunshine `origin_web_ui_allowed = pc` locked.
3. Enable Remote Access toggle explicitly in Desktop UI/Control Plane.
4. Connect Moto G34 5G over cellular 4G/5G (different network from PC) -> verify Direct vs DERP Relay classification, full Windows Desktop visibility, touch/mouse/keyboard/controller input, adaptive bitrate (`Mobile Saver`/`Balanced`), session revoke/disconnect, and real latency/bitrate/data-usage measurements.
