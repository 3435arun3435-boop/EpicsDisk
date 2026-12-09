# NexaDesk — Phase 8 WAN Security Acceptance Audit

**Audit Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Overall Security Gate (Software/Loopback):** **`PASS (10/10 Automated Controls Verified)`**  
**External Exposure Policy:** **`public_wan_relay_active = false` | `origin_web_ui_allowed = pc` | `UPnP/PortForward = NONE`**

---

## 1. Endpoint, Transport, & Cryptographic Identity Audit Matrix

| Surface | Audited Implementation | Security Verification | Status |
|---|---|---|---|
| **Disabled-by-Default WAN Gate** | `WanHostPolicy::default().remote_access_enabled = false` across Host Manager & `ControlPlaneState` | `GET /api/v1/wan/status` reports `authorized_for_wan: false`; `POST /api/v1/wan/authorize-session` returns `403 Forbidden` until admin explicitly opts in via `POST /api/v1/wan/config` | **PASS** |
| **Cryptographic Peer Identity** | `TailscaleOverlayProvider::connect_to_authenticated_peer`, `PeerIdentityAssertion`, `is_valid_overlay_public_key` (`crates/client-core/src/wan.rs`, `host-manager/src/wan.rs`) | Rejects `100.64.0.0/10` peers lacking a valid WireGuard/Tailscale `PublicKey` (`UnauthenticatedPeer`), rejects mismatched keys (`PeerIdentityMismatch`), and rejects expired keys (`PeerKeyExpiredOrUnauthorized`) | **PASS** |
| **Dual-Stack IPv4/IPv6 Overlay Guard** | `is_overlay_ipv4` (`100.64.0.0/10`), `is_overlay_ipv6` (`fd00::/8` ULA incl. `fd7a:115c:a1e0::/48`), `HostAddressValidator.kt`, `isValidOverlayEndpoint` | Accepts valid IPv4 CGNAT and IPv6 ULA overlay peers; blocks public IPv4 (`49.205.12.88`), public IPv6 (`2001:4860:4860::8888`), link-local `fe80::/10`, loopback, and RFC 1918 WAN spoofing | **PASS** |
| **Control Plane Auth & Permission Scoping** | `GET /api/v1/wan/status`, `POST /api/v1/wan/config`, `POST /api/v1/wan/authorize-session`, `POST /api/v1/wan/disconnect`, `/api/v1/capabilities` | Requires SHA-256 hashed Admin bearer (`config`) or active non-revoked Session bearer (`status`/`authorize-session`), checks `dev.permissions.view`, rejects expired sessions (`401`) & revoked devices (`403`) | **PASS** |
| **Pinned TLS & Cert Rejection** | `ControlPlaneTlsClient` (`rustls`) + `RealControlPlaneTlsTransport` (Android `X509TrustManager` pin check) | Mismatched leaf certificate SHA-256 fingerprint aborts TLS handshake immediately (`certificate_pin_error`) | **PASS** |
| **Host Manager IPC & Sunshine Isolation** | `\\.\pipe\nexadesk-host-manager` SID DACL + `PIPE_REJECT_REMOTE_CLIENTS` (`ipc.rs`); `origin_web_ui_allowed = pc` enforced (`adapters.rs`, `Test-NexaDesk-GamingLauncher.ps1`) | Control Plane and WAN endpoints NEVER open unauthenticated host management or expose Sunshine Web UI `:47990` to LAN/WAN | **PASS** |
| **Secret Redaction & Masking** | `mask_ip_for_logs` (`203.0.x.x`, `2001:4860:x:x::`), `redact_sensitive_text`, `ControlPlaneApiClient.sanitizeSecrets`, audit table hash/meta logging | Pairing PINs, bearer tokens, private keys, and raw public subscriber IPs never written to normal logs | **PASS** |

---

## 2. Verification Against Part 4 Required Security Test Cases

| # | Required Security Test | Exact Automated Proof | Verdict |
|---|---|---|---|
| 1 | **WAN access disabled by default** | `wan_routes_enforce_disabled_by_default_overlay_only_and_device_revocation`, `WanStreamingAndRegressionTest`, `desktop_bridge_end_to_end...` | **PASS** |
| 2 | **Unauthenticated session rejected** | `gates_tls_and_security_tests.rs` (`/api/v1/wan/status` & `/api/v1/wan/authorize-session` w/o bearer -> `401`) | **PASS** |
| 3 | **Unapproved device rejected** | `pairing_auth_session_tests.rs` + `wan_tests.rs` (`unknown-dev` -> `UnauthorizedOrRevokedDevice`) + `dev.permissions.view` check | **PASS** |
| 4 | **Revoked device rejected** | `gates_tls_and_security_tests.rs` + `WanStreamingAndRegressionTest` (`revokeDevice` -> `403`, launcher blocked) | **PASS** |
| 5 | **Invalid peer identity rejected** | `wan_tests.rs` (missing `PublicKey`, mismatched `nodekey`, `Expired: true` -> error) + `/api/v1/wan/authorize-session` invalid `peer_public_key` -> `400` + Android invalid key -> `ERROR` | **PASS** |
| 6 | **Raw public / unauthorized LAN endpoint rejected** | `49.205.12.88`, `2001:4860:4860::8888`, `192.168.1.10`, `fe80::1` rejected across Rust, Control Plane, Desktop TS, and Android | **PASS** |
| 7 | **Invalid TLS certificate rejected** | `ControlPlaneIntegrationTest.kt` (`badPinCfg` -> `certificate_pin_error`) + `control_plane_integration_tests.rs` (`"f".repeat(64)` -> `certificate_pin_error`) | **PASS** |
| 8 | **Expired session rejected** | `pairing_auth_session_tests.rs` + `ControlPlaneDb::load_session_by_token_hash` TTL check + expired Tailscale node key rejection | **PASS** |
| 9 | **Remote session terminated safely** | `POST /api/v1/wan/disconnect` (Control Plane) + `DisconnectWanSession` (Host IPC) + Android `disconnectWanRemote()` clearing active state & tokens | **PASS** |
| 10 | **Secrets & private keys never appear in logs** | `healthz_readyz_request_ids_limits_and_secret_scrubbing`, `test_bridge_redacts_secrets...`, `ControlPlaneIntegrationTest`, `Test-NexaDesk-GamingLauncher.ps1` physical log redaction | **PASS** |

---

## 3. Remaining Operational Boundary

- The Control Plane binds strictly to loopback (`127.0.0.1`) in default test/local configurations or explicit private LAN/overlay interfaces over mutual-pin TLS (`never 0.0.0.0` — rejected by config validation).
- Real cross-network network penetration/traversal (`Direct` UDP vs `DERP` relay) requires owner approval to install Tailscale/WireGuard (`PENDING`).
