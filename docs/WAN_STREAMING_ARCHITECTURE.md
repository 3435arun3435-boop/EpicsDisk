# NexaDesk Phase 8 — Secure WAN / Internet Remote Desktop & Gaming Architecture

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming` (from `phase-7/gaming-baseline-and-client-integration` @ `ac0ed5d`)  
**Status:** Design Verified Against Existing Repo; Software Implementation In Progress (`NOT PRODUCTION READY` until physical separate-network validation passes)

---

## 1. Three Independent Streaming Modes

NexaDesk preserves both existing working local modes and introduces WAN Remote Access as an isolated third transport mode:

| Mode | Scope & Network | Discovery & Pairing | Media / Desktop Path | Must Work Offline (No Internet)? |
|---|---|---|---|---|
| **1. USB Wired Streaming** | Windows PC ↔ Moto G34 over USB RNDIS (`rndis0`) | USB ADB (`Get-NexaDeskAdbClientIp -PreferRndis`) + GameStream LAN TLS `:47984/:47989` | Direct USB-RNDIS LAN Sunshine ↔ Moonlight | **YES** |
| **2. Local Wi-Fi Streaming** | Windows PC ↔ Client on same LAN/Router | mDNS/NSD + Manual RFC1918 IP + Control Plane Pinned TLS | Direct LAN Wi-Fi/Ethernet Sunshine ↔ Moonlight | **YES** |
| **3. Remote Internet (WAN)** | Host at Location A ↔ Client on Mobile Data / Remote Wi-Fi at Location B | Private encrypted WireGuard overlay (`100.64.0.0/10`) + Control Plane Pinned TLS over overlay IP | Direct P2P encrypted WireGuard OR Peer/DERP Relay → Sunshine Desktop / App (`ADR-0004`) | No (requires Internet on both ends) |

---

## 2. Evaluated Connectivity Options & Selected MVP Architecture

| Option | Security & NAT Traversal | Verdict |
|---|---|---|
| Raw Public IP / Port Forwarding / UPnP | Exposes home IP and Sunshine ports to Internet scanners; fails completely on CGNAT/double-NAT mobile ISPs | **REJECTED** |
| Custom Crypto / Proprietary Relay | High cryptographic risk; breaks security principles; requires cloud relay fleet | **REJECTED** |
| **Private Encrypted WireGuard Overlay (Tailscale / Headscale-compatible provider abstraction)** | Proven WireGuard Noise/ChaCha20-Poly1305 encryption, CGNAT `100.64.0.0/10` addressing (already supported in `discovery.rs` and `HostAddressValidator.kt`), automatic Direct UDP hole-punching + encrypted DERP relay fallback when UDP/double-NAT blocks direct peers, zero open router ports | **SELECTED MVP PROVIDER** via `WanTunnelProvider` trait |
| Native `boringtun` / `wireguard-nt` Embedded Driver | Future provider behind `WanTunnelProvider` if zero third-party client dependency is later approved by owner | **FUTURE PROVIDER INTERFACE** |

### Path Priority & Fallback Chain
1. **Direct Encrypted Peer-to-Peer (`DirectPeerToPeer`):** Direct WireGuard UDP path between host and remote client (`CurAddr` active).
2. **Encrypted Peer/Server Relay Fallback (`PeerRelay` / `EncryptedRelay`):** Automatic WireGuard-encrypted DERP/relay forwarding when symmetric NAT, double NAT, or carrier firewall blocks direct UDP (`Relay` active; never an unauthenticated plaintext relay).
3. **Explicit Route Failure (`Unreachable`):** Surfaces clear failure state without reporting `Connected` merely because general Internet exists.

---

## 3. Component Reuse & New Phase 8 Extensions

- **Reused Without Rewriting:**
  - `crates/client-core/src/discovery.rs`: `is_private_lan_or_trusted_cgnat` (`100.64.0.0/10`) and `validate_target_ipv4`.
  - `crates/client-core/src/connectivity.rs`: `TrustedDeviceRegistry`, `ExtendedSessionPermissions`, `ClipboardSyncGate`, `FileTransferAuthorizer`, `PowerActionController`.
  - `crates/host-manager/src/network_failover.rs`: `NetworkPathCandidate`, `PathKind::TrustedVpnOverlay`, `detect_vpn_provider`, `discover_windows_network_paths`.
  - `services/control-plane`: Pinned TLS 1.2/1.3, QR challenge-PIN HMAC pairing (`nexadesk-pair://v1`), device revocation, audit logging, session token rotation.
  - `apps/android/.../AndroidMoonlightLauncher.kt` (`ADR-0004`): Launches native Moonlight targeting Sunshine's `Desktop` (`AppTitle = "Desktop"`) or games over the overlay `100.64.x.x` IP with hardware MediaCodec + AudioTrack + keyboard/mouse/gamepad passthrough.
- **New Phase 8 Modules:**
  - `crates/client-core/src/wan.rs`: `StreamingMode`, `WanQualityProfile`, `EstimatedDataUsage` (`Mbps * 0.45 GB/hr`), `WanAdaptiveController`, `WanTunnelProvider` + `TailscaleOverlayParser`, `WanDiagnosticReport`, `WanSessionStateMachine`.
  - `crates/host-manager/src/wan.rs`: Read-only Windows WAN/NAT/CGNAT/Tailscale adapter/IPv4-IPv6/Sunshine diagnostics + `WanHostPolicy` (disabled by default; Web UI localhost guard).
  - `services/control-plane`: `/api/v1/wan/status` and `/api/v1/wan/config` endpoints enforcing explicit owner opt-in (`wan_remote_access_enabled = false` by default) and device trust verification.
  - `apps/desktop` & `apps/android`: Mode selector (`Local USB`, `Local Wi-Fi`, `Remote Internet`), WAN status & mobile-data meter UI, Android `VpnService` readiness boundary check, adaptive profile selector (`Mobile Saver`, `Balanced`, `High Quality`, `Custom`).

---

## 4. Owner Approval & Hardware Gates Preserved

Software code, unit tests, simulated direct/relay/disconnect tests, and local TLS integration tests proceed immediately. The following remain gated until explicit owner approval and separate-network hardware availability:
- Installing/authorizing Tailscale or WireGuard driver/client on Windows 11 & Moto G34 5G.
- Granting Android `VpnService` permission on Moto G34 5G.
- Running Phase 8.5 cross-network test (PC on home Internet + Moto G34 on mobile data with Wi-Fi OFF).
