# NexaDesk LAN & WAN Readiness Architecture and Verification Guide

**Date:** 2026-12-05  
**Branch:** `phase-7/gaming-baseline-and-client-integration`  
**Status:** LAN Control Plane + Gaming/Discovery software integrated & tested over local loopback TLS and Windows Named Pipe; Physical LAN multi-transport re-validation `PENDING OWNER RUN`; Public WAN Relay deployment `NOT DEPLOYED` (`public_wan_relay_active = false`).

---

## 1. Architectural Separation: LAN Control Plane vs Streaming Data Plane

NexaDesk enforces a strict three-tier boundary so security hardening never adds latency or frame pacing regressions to gameplay:

| Plane | Port / Transport | Security Boundary | Role |
|---|---|---|---|
| **Host IPC (Local)** | `\\.\pipe\nexadesk-host-manager` | Current-user SID DACL + `PIPE_REJECT_REMOTE_CLIENTS` | Desktop UI (`apps/desktop`) ↔ `nexadesk-host-manager` lifecycle, GPU/NVENC telemetry, capability audit |
| **Control Plane (LAN / Trusted VPN)** | HTTPS / TLS 1.2–1.3 (`:47995` default) | SHA-256 leaf cert pinning, QR/HMAC-SHA256 pairing (`nexadesk-pair://v1`), scoped bearer tokens, SQLite WAL audit, non-proxy (`Proxy.NO_PROXY`) | Device pairing, trust revocation, permission gating (`files`, `clipboard`, `gamepad`, `system_actions`), session lifecycle |
| **Gaming Media Plane** | Sunshine `:47984/:47989/:47990/:48010` ↔ Moonlight | Direct host-to-client LAN/USB-RNDIS/CGNAT socket (`ADR-0004`, `streaming_engine_control_only = true`, zero middlebox proxy) | Low-latency HEVC/NVENC video, Opus 48 kHz audio, gamepad/input frames |

---

## 2. LAN Readiness (Verified Local & Physical Transports)

### 2.1 Supported Local Transports (Windows 11 Host + Moto G34 5G)

1. **Dedicated Physical Gigabit Ethernet (`Realtek PCIe GbE` — Optimal Target):**
   - Observed status during `2026-12-05` audit: `Disconnected` (no RJ45 cable connected).
   - Recommended whenever possible for zero Wi-Fi airtime contention and < 2 ms deterministic RTT.
2. **USB Tethering (`Remote NDIS Compatible Device` / `rndis0`):**
   - Verified `426.0 Mbps` PHY link during `2026-12-05` investigation (`10.163.36.196` ↔ `10.163.36.27`).
   - **Critical Operational Finding:** Running USB RNDIS (`Ethernet 3`) and Wi-Fi (`10.179.80.30`) simultaneously with competing equal-metric (`Metric 0`) `0.0.0.0/0` default routes causes Windows NLA profile churn (`Public` vs `Private`), route flapping, and Sunshine `Ping Timeout` disconnects. Use **USB Tethering alone** (Android Wi-Fi off) **or** Wi-Fi alone during a session.
3. **2.4 GHz Wi-Fi (`Realtek RTL8188ETV 802.11n`, 72.2 Mbps PHY):**
   - Verified baseline median RTT ~`2 ms` when clean, with tail spikes to `65–327 ms` under hotspot multi-client traffic or contention.
   - Safe operating window on 802.11n 2.4 GHz: **6–8 Mbps HEVC**, `1080p60` max, single Moonlight client, Audio FX ON, Android Wi-Fi connected on private home router (not shared Android SoftAp hotspot).

### 2.2 Software Readiness Implemented & Verified

- **Windows Telemetry & Preflight (`SW-BUG-01..03` fixes):**
  - `Get-NexaDeskAdbClientIp` auto-discovers `rndis0` (`adb-rndis-autodiscovered`) when USB RNDIS is primary, preserving `wlan0` fallback.
  - `Get-NexaDeskLanStatus` / `Check-NexaDesk-Gaming.ps1` flags competing dual `0.0.0.0/0` default routes (`DualDefaultRoutesWarning`) and `Public` NLA profiles without mutating Windows Firewall or network state.
  - `Resolve-NexaDeskActiveTransport` matches active adapter & connection type (`USB-RNDIS` / `Wi-Fi` / `Ethernet`) per sample subnet accurately.
- **Desktop & Android Pinned-TLS Control Plane Integration:**
  - `apps/desktop/src-tauri/src/control_plane_client.rs`: end-to-end TLS handshake (`ControlPlaneTlsClient`), cert SHA-256 mismatch rejection, pairing challenge/confirm/cancel, device list, permissions (`files`, `clipboard`, `gamepad`, `system_actions`, canonical `allowed_folders`), session reconnect/disconnect, revocation, offline recovery, verified against real `spawn_control_plane_server`.
  - `apps/android/app/.../ControlPlaneApiClient.kt`: `RealControlPlaneTlsTransport` with `Proxy.NO_PROXY`, SHA-256 TrustManager + HostnameVerifier, HMAC-SHA256 pairing (`PairingAuthManager`), protocol header `x-nexadesk-protocol: 1.0`, error/secret redaction, verified against real `SSLServerSocket` TLS integration tests.

### 2.3 Reproducible LAN Verification Checklist

1. Run `powershell -ExecutionPolicy Bypass -File scripts/windows/Check-NexaDesk-Gaming.ps1 -Json` and confirm `State == HOST READY`, `NetworkProfile == Private`, zero `DualDefaultRoutesWarning`, and expected Sunshine TCP/UDP ports ready.
2. Connect Desktop Tauri dashboard (`Control Plane` tab) or Android client (`Hosts` tab -> `Control Plane TLS`) using the host LAN IP (`192.168.x.x` / `10.x.x.x`), Control Plane port, and 64-hex SHA-256 cert fingerprint.
3. Confirm QR/PIN pairing succeeds, `/api/v1/sessions/current` returns active session, disconnecting clears local token cleanly, and Moonlight streaming connects directly without proxying media through Control Plane.
4. Capture 60-minute soak baseline with `Start-NexaDesk-Gaming-SoakTest.ps1 -DurationMinutes 60 -IntervalSeconds 1` and verify `pingTimeoutsLogDelta == 0`, `nvencEncodeTimeoutsDelta == 0`, and `collectionGapCount == 0`.

---

## 3. WAN & Remote Connectivity Readiness (Non-Deployed Design & Security Gates)

> [!IMPORTANT]
> NexaDesk **has NOT deployed any public WAN relay, cloud control-plane server, or UPnP/NAT port-forwarding**, and `production_ready = false`. Public IP endpoints remain blocked by default unless explicitly permitted by trusted VPN (`100.64.0.0/10` CGNAT) or audited relay policy.

### 3.1 Supported WAN Transport Model (Recommended First: Trusted Mesh VPN)

| Option | Status | Security Posture | Notes |
|---|---|---|---|
| **Option A: Tailscale / WireGuard Mesh (`100.64.0.0/10`)** | Design Ready (`HostAddressValidator` permits CGNAT VPN IPv4s; Windows adapter detection classifies VPN candidates safely) | End-to-end WireGuard encryption + pinned Control Plane TLS + zero open router ports | Preferred remote access path once `V-1`, `G-1..G-4`, and `N-1` LAN gates pass |
| **Option B: Self-Hosted Relay (`hbbs`/`hbbr` Desktop POC)** | Phase 2 Loopback POC Only | Requires explicit TLS keypair, public-domain ACME/pin distribution, rate limiting & DDoS controls | Not required for Gaming Mode; deferred pending security audit sign-off |

### 3.2 Security & Privacy Gates Required Before Enabling WAN Access

1. **Zero Unauthenticated Exposure:** Never bind `nexadesk-control-plane` to `0.0.0.0` (`allow_wildcard_bind = false` by default) or expose Sunshine Web UI (`origin_web_ui_allowed = pc` preserved strictly).
2. **TLS Certificate Pinning & Rotation:** Generate host ECDSA/RSA-2048+ TLS certificate stored in OS keychain/ACL-locked folder; distribute SHA-256 fingerprint solely over LAN QR (`nexadesk-pair://v1`) or authenticated setup channel — never auto-trust arbitrary CA certs.
3. **Strict Session & Rate Limiting:** Maintain `request_timeout_ms`, per-IP rate limits (`rate_limit_max_per_window`), 5-attempt challenge PIN brute-force lockouts, short session TTLs with token rotation on `/reconnect`, and immediate device revocation propagation.
4. **Privilege & Audit Integrity:** Confirm `clipboard_opt_in_enabled` & folder canonicalization checks block path traversal across WAN, and ship structured tamper-evident audit logs (`request_id`, `correlation_id`, redacted tokens/PINs).
5. **Re-Verification Required Over Real WAN Link:** Measure RTT jitter, packet loss recovery, audio buffer underruns, and battery/thermal behavior across mobile LTE/5G over WireGuard/Tailscale (`N-1` + `G-2` WAN equivalents) before marking WAN validated.
