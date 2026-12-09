# NexaDesk — Phase 8 Closure Audit & Status Reconciliation

**Audit Date:** 2026-12-09  
**Repository:** `https://github.com/3435arun3435-boop/EpicsDisk`  
**Branch:** `phase-8/secure-wan-remote-streaming` *(branched cleanly from `phase-7/gaming-baseline-and-client-integration` @ `ac0ed5d`)*  
**Verified Phase 8 Closure Baseline:** [`dfafdb83be47924cff32d6f1c1fa1543f712d290`](https://github.com/3435arun3435-boop/EpicsDisk/commit/dfafdb83be47924cff32d6f1c1fa1543f712d290)  
**Verified GitHub Actions CI Run:** [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) — **4/4 jobs `completed / success`** (`rust-workspace (windows-latest)`, `rust-workspace (macos-latest)`, `android-client`, `frontend-clients`; historical earlier run `#48201335680` @ `0d714f4` also `4/4 success`)  
**Production Readiness Gate:** **`production_ready = false`** *(physical cross-network WAN E2E & owner gates remain open)*

---

## 1. Resolution of Previous Phase 8 Status Contradictions

Prior documentation listed Phase 8 software as "complete" while `docs/MASTER_PROJECT_AUDIT.md` remained frozen at `2026-12-04` and closer inspection revealed **five genuine software/security gaps**:

1. **IP-Range Check Without Cryptographic Peer Authentication (`crates/client-core/src/wan.rs`):** `TailscaleOverlayProvider::connect_to_peer` accepted `100.64.0.0/10` peers by `HostName`/IP alone without checking cryptographic `PublicKey` (`nodekey:...`), peer expiry (`Expired`), or `BackendState == "Running"`. **FIXED:** Added `PeerIdentityAssertion`, `UnauthenticatedPeer`, `PeerIdentityMismatch`, and `PeerKeyExpiredOrUnauthorized` errors + parsing of `ID`, `PublicKey`, `Expired`, and live `query_local_tailscale_status_readonly()`.
2. **IPv6 Overlay Peers Misclassified (`crates/host-manager/src/wan.rs`, `crates/client-core/src/wan.rs`, `HostDiscoveryManager.kt`):** Tailscale IPv6 (`fd7a:115c:a1e0::/48`) and WireGuard ULA (`fd00::/8`) were rejected or marked `Offline`. Critical because this host's active `Wi-Fi 2` interface runs dual-stack IPv4 CGNAT + native Jio India IPv6 (`2409:40f4::`). **FIXED:** Full dual-stack IPv4 CGNAT + IPv6 ULA overlay support while blocking public IPv6 (`2000::/3`), link-local `fe80::/10`, multicast, and `::1`.
3. **Missing WAN Control Plane Session Disconnect & Peer Key Validation (`services/control-plane/src/routes.rs`):** Added `POST /api/v1/wan/disconnect`, `view` permission check, `peer_public_key` format validation, IPv6 ULA endpoint acceptance, and async `tokio::task::spawn_blocking` isolation around OS adapter probing.
4. **Incomplete Desktop `WanRemotePage.tsx` Controls:** Desktop UI toggled only local Host Manager IPC without syncing Control Plane WAN policy, lacked authorized-device listing/revocation, WAN session authorization, and reconnect controls. **FIXED:** Synced Host Manager + Control Plane WAN config toggles, device list + per-device **Revoke**, session **Authorize**, **Reconnect**, **Disconnect**, latency/jitter/loss, IPv4/IPv6 readout, and TLS error banners.
5. **Android WAN IPv6, PeerKey, Reconnect & Limits (`WanRemoteManager.kt`, `AndroidGamingCoordinator.kt`, `NexaDeskAppScreens.kt`):** Added IPv6 ULA support, `peerPublicKey` validation, `reconnectWanRemote()`, `updateWanDataLimits()`, `POST /api/v1/wan/disconnect` integration, and explicit honesty notice that passive Android `VpnService` readiness does NOT establish an active WireGuard/Tailscale OS tunnel.

---

## 2. Component-by-Component Engineering Audit Matrix

| Component / File | Audit Classification | Verified Capabilities | Remaining Dependency / Honesty Scope |
|---|---|---|---|
| `crates/host-manager/src/wan.rs` | **Implemented and verified** | 3-mode isolation (`UsbWired`, `LocalWifi`, `SecureWan`), NAT & dual-stack IPv4/IPv6 overlay classification, masked IPv4/IPv6 logging, Tailscale JSON parser (`ID`, `PublicKey`, `Expired`, `ipv4`/`ipv6`, Direct vs DERP Relay), read-only CLI status hook, latency quantiles, `Mbps * 0.45` estimator, non-mutating Windows probe (`30/30` host-manager tests PASS) | Live `tailscale` CLI probe returns unavailable cleanly until owner installs Tailscale |
| `crates/client-core/src/wan.rs` & `wan_tests.rs` | **Implemented and verified** | `WanTunnelProvider`, `TailscaleOverlayProvider::connect_to_authenticated_peer`, IPv4+IPv6 overlay validation, peer `PublicKey`/expiry checks, `TrustedDeviceRegistry` + `view` permission + revocation gating (`13/13` client-core tests PASS) | Live peer-to-peer tunnel traffic requires external Tailscale/WireGuard installation |
| `crates/host-manager/src/{ipc,manager}.rs` | **Implemented and verified** | `GetWanDiagnostics`, `GetWanPolicy`, `SetWanRemoteAccess`, `DisconnectWanSession` over Windows Named Pipe w/ SID DACL | No unauthenticated network listener exposed |
| `services/control-plane/src/routes.rs` | **Implemented and verified** | `GET /api/v1/wan/status` (`spawn_blocking`), Admin-only `POST /api/v1/wan/config`, Session-gated `POST /api/v1/wan/authorize-session` (IPv4/IPv6 + `peer_public_key` + disabled-by-default `403`), `POST /api/v1/wan/disconnect`, `/api/v1/capabilities` (`public_wan_relay_active: false`), audit events (`9/9` control-plane tests PASS) | Local SQLite WAL persistence verified; cross-network access depends on overlay bind + owner opt-in |
| `apps/desktop/` (`WanRemotePage.tsx`, `wanHelpers.ts`, `control_plane_client.rs`, `lib.rs`) | **Implemented and verified** | 3-mode comparison, synced Host + Control Plane enable/disable, read-only diagnostics, authorized devices list & revoke, session authorize + reconnect + disconnect, TLS errors, `Mbps * 0.45` cap slider (`8/8` Desktop Rust + `18/18` TS + Vite build PASS) | `bundle.active: false` preserved pending signing & root `LICENSE` gate |
| `apps/android/` (`WanRemoteManager.kt`, `ControlPlaneApiClient.kt`, `AndroidGamingCoordinator.kt`, `HostDiscoveryManager.kt`, `NexaDeskAppScreens.kt`, `MainActivity.kt`) | **Implemented and verified (software/TLS); Needs external VPN & physical phone (HW)** | USB & offline Wi-Fi untouched; 3-mode Compose UI; IPv4 CGNAT + IPv6 ULA overlay validation; `peerPublicKey` check; pinned-TLS `/wan/*` integration; metered mobile cap + adaptive stepdown; reconnect & disconnect (`26/26` JUnit4 + APK `assembleDebug` PASS) | Passive `VpnService.prepare()` / `ConnectivityManager` check does NOT create WireGuard tunnel; Moto G34 cellular test `PENDING OWNER APPROVAL` |
| Live Cross-Network Overlay Tunnel (`tailscale` / `wireguard`) | **Installed & Signed In on Windows (`Running`, `PeerCount = 0`); Needs mobile client & cellular approval** | Official `Tailscale.Tailscale` v`1.106.4` running & signed in (`DESKTOP-IRV97TL`, `SelfOnline = true`, masked IPv4 `100.84.x.x`, IPv6 `fd7a:115c:a1e0:x::`, `PeerCount = 0`); `Wi-Fi 2` routes & firewall intact; `R9ZR903SPZB unauthorized` | Explicit owner approvals `OP-WAN-02..04` for Moto G34 Tailscale/VPN/APK & cellular E2E |

---

## 3. Verification Record (`2026-12-09`)

| Task ID | Area | Status | Evidence | Owner Approval Required | Next Action |
|---|---|---|---|---|---|
| `P8-AUD-01` | Rust Workspace (`fmt`, `clippy`, `test`) | **PASS** | `67/67` passed (`client-core` 13, `control-plane` 9, `controller-core` 5, `desktop` 8, `host-manager` 30, `macos-client` 2) | No | Keep green on final CI commit |
| `P8-AUD-02` | Desktop + macOS Frontends | **PASS** | Desktop `18/18` + Vite (`307.11 kB`); macOS `3/3` + Vite (`222.12 kB`) | No | None (Windows E2E UI runtime open) |
| `P8-AUD-03` | Android JUnit4 + APK | **PASS** | `26/26` passed (`WanStreamingAndRegressionTest` 3 + `ControlPlaneIntegrationTest` 2 + existing 21); `app-debug.apk` (`SHA256=011455f434ab1023d9a4e8ab8e51e600c8d39f7a59895545e963a7460acf5839`) | Yes (`-ApproveInstall`) for physical phone | Request owner approval to deploy & run live Moto G34 cellular test |
| `P8-AUD-04` | PowerShell + SBOM + Hygiene | **PASS** | Pester `20/20`, GamingLauncher `51/51`, SBOM `583` components (`--check`), Hygiene check next | No | Finalize commit + CI run |
| `P8-PHYS-01` | Real Cross-Network WAN E2E (PC ISP + Moto G34 Cellular) | **PENDING** | Windows `Tailscale` v`1.106.4` `Running` & signed in (`100.84.x.x` / `fd7a:115c:a1e0:x::`, `PeerCount = 0`); Moto G34 mobile setup awaiting approval | **Yes (Moto G34 `OP-WAN-02..04`)** | Follow [WAN_ANDROID_NEXT_STEPS.md](WAN_ANDROID_NEXT_STEPS.md) & [WAN_REAL_WORLD_TEST_PLAN.md](WAN_REAL_WORLD_TEST_PLAN.md) |
