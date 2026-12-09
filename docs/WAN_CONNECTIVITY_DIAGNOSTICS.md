# NexaDesk Phase 8 — Read-Only WAN Connectivity Diagnostics Specification

**Date:** 2026-12-09  
**Constraint:** Strictly read-only inspection. Never alters Windows Firewall, routes, DNS, adapter metrics, router config, or `sunshine.conf`.

---

## 1. Diagnostic Fields & Honest Epistemic Semantics

Every field distinguishes **Measured**, **Inferred**, or **Unavailable (`None` / `NOT_MEASURED`)** — never substituting `0` for unmeasured values or claiming `Connected` merely because DNS/HTTP works.

| Field | Detection Source | Epistemic Note |
|---|---|---|
| `host_internet_reachable` | Optional read-only probe outcome (DNS/TCP check) | `Measured` when probed; `false`/unknown when offline |
| `client_internet_reachable` | Client-side connectivity/network probe | Verified independently on Android |
| `scope_classification` | Local RFC1918 vs Overlay CGNAT (`100.64.0.0/10`) vs Remote WAN | Exact CIDR classification |
| `private_ip_masked` / `public_ip_masked` | Local socket/adapter vs external reflection (if run) | Public IPv4 automatically masked (`x.y.*.*`) when persisted |
| `nat_classification` | Compares local adapter address (RFC1918 vs CGNAT `100.64..127` vs Public) with peer/public behavior | Marks `CarrierGradeNat`, `DoubleNatSuspected`, `SymmetricOrRestrictedNat`, `DirectPublic`, or `Unknown` honestly without false certainty |
| `ipv4_available` / `ipv6_available` | Active host adapter IP families | Exact OS address family check |
| `udp_reachability` | Overlay peer direct UDP status (`CurAddr` present vs DERP-only) | `Unknown` if overlay not active |
| `overlay_provider` & `overlay_status` | Windows adapter (`Tailscale` / `WireGuard` / `100.64.x.x`) + read-only `tailscale status --json` if installed | Reports `NotInstalled` cleanly when absent |
| `route_mode` | `DirectPeerToPeer` vs `PeerRelay` / `EncryptedRelay` vs `Unreachable` | Mirrors actual WireGuard peer `CurAddr` vs `Relay` |
| `host_upload_mbps` / `client_download_mbps` | Actual measured throughput sample (`Option<f32>`) | `None` (`NOT_MEASURED`) unless real probe ran |
| `rtt_avg_ms`, `rtt_median_ms`, `rtt_p95_ms`, `rtt_p99_ms`, `jitter_ms`, `packet_loss_pct` | Computed from real ICMP/probe samples in `compute_latency_stats()` | Returns `None` on zero samples |

---

## 2. Bandwidth-to-Profile Guidance (Heuristic Starting Points Only)

| Profile | Resolution | FPS | Bitrate | Formula (`Mbps × 0.45`) | Minimum Recommended Upload/Download |
|---|---|---:|---:|---:|---|
| **Mobile Saver** | `1280x720` | `30` | `3 Mbps` | `~1.35 GB/hour` | `>= 5 Mbps` stable, jitter `< 25 ms`, loss `< 1.0%` |
| **Balanced** | `1280x720` | `60` | `5 Mbps` | `~2.25 GB/hour` | `>= 8 Mbps` stable, jitter `< 15 ms`, loss `< 0.5%` |
| **High Quality** | `1920x1080` | `60` | `10 Mbps` | `~4.50 GB/hour` | `>= 15 Mbps` stable (preferably Direct P2P, jitter `< 10 ms`) |
| **Custom** | User-configured | User-configured | Bounded cap | `bitrate_mbps × 0.45` | Shown transparently before streaming |
