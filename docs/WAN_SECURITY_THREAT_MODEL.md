# NexaDesk Phase 8 — WAN Security Threat Model

**Date:** 2026-12-09  
**Scope:** Remote Internet (WAN) Desktop & Gaming Streaming (`phase-8/secure-wan-remote-streaming`)

---

## 1. Non-Negotiable Security Invariants

1. **Disabled by Default:** `wan_remote_access_enabled` MUST default to `false` on both Host Manager and Control Plane until explicitly enabled by the owner.
2. **Zero Public Inbound Exposure:**
   - Sunshine Web UI remains locked (`origin_web_ui_allowed = pc`; port `47990` never exposed over WAN/public IP).
   - Control Plane forbids wildcard `0.0.0.0` binding unless explicitly overridden (`allow_wildcard_bind = false`) and requires TLS on non-loopback binds (`config.rs`).
   - Zero automatic UPnP, NAT-PMP, router port forwarding, or Windows Defender Firewall rule weakening.
3. **Dual Authentication Barrier:**
   - **Layer 1 (Transport):** Private WireGuard/Tailscale overlay ACL ensuring only owner-authenticated tailnet/wireguard peers reach the host `100.64.x.x` overlay interface.
   - **Layer 2 (Application):** Existing NexaDesk Control Plane pinned SHA-256 TLS + QR/HMAC-SHA256 pairing (`nexadesk-pair://v1`) + scoped `TrustedDeviceRegistry` bearer token + GameStream client X.509 certificate pairing.
4. **No Secret Leakage:** PINs, WireGuard private keys, Control Plane bearer tokens, and raw full public home IPs in shared logs are masked/redacted.
5. **Independent Failure Blast Radius:** Revoking a remote device or turning off Remote Internet terminates active WAN sessions cleanly without breaking local USB Wired or Local Wi-Fi offline streaming.

---

## 2. Threat Matrix & Mitigations

| ID | Threat | Attack Vector / Failure Mode | Mitigation Enforced in Software |
|---|---|---|---|
| **T-WAN-01** | Unauthorized Internet peer scans or connects to Windows Desktop | Exposed public port or wildcard bind on ISP IP | No public port opened; all WAN endpoints restricted to authenticated overlay CGNAT (`100.64.0.0/10`) + disabled-by-default opt-in (`wan_remote_access_enabled = false`) + unapproved device rejection |
| **T-WAN-02** | Stolen or rogue client device retains remote desktop access | Lost Android phone or shared tablet | Explicit per-device registry in `services/control-plane`, single-click `Revoke Device` invalidates active session immediately, short session TTLs |
| **T-WAN-03** | Man-in-the-middle / rogue relay spoofing host | Untrusted public relay or spoofed endpoint on remote Wi-Fi | WireGuard E2E encryption underneath Control Plane's constant-time SHA-256 leaf cert pin verification (`ControlPlaneTlsClient` & `RealControlPlaneTlsTransport`) |
| **T-WAN-04** | Sunshine Admin Web UI (`:47990`) accessed remotely | Attacker on relay/peer launches Web UI to alter host config | `origin_web_ui_allowed = pc` strictly preserved; Phase 8 diagnostics actively flag any violation as security warning |
| **T-WAN-05** | Brute-force PIN guessing or pairing replay over WAN | Automated attempts against `/api/v1/pairing/confirm` | 5-attempt challenge lockout, rate-limit middleware, single-use challenge consumption, expiry enforcement, zero PINs in QR URI |
| **T-WAN-06** | Mobile data bill shock / silent high-bitrate saturation | Client defaults to `1080p60 @ 10+ Mbps` or uncapped LAN profile on LTE/5G | Separate WAN profiles (`Mobile Saver 3 Mbps`, `Balanced 5 Mbps`, `High Quality 10 Mbps`); real-time `Mbps × 0.45 GB/hr` tracker + warning/cap guard |
| **T-WAN-07** | Secret/PII leakage in telemetry logs or reports | Crash logs printing Bearer tokens, PINs, or raw ISP IP | Redaction helpers in `host-manager`, `control-plane`, `desktop`, and `android`; public IPv4 masked (`a.b.x.x`) in shareable WAN diagnostic reports |
