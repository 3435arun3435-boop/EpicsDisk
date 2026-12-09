# NexaDesk Phase 8 — WAN Performance & Adaptive Mobile-Data Analysis

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Important Epistemic Notice:** No live cellular cross-network streaming session has been executed yet (`PENDING OWNER APPROVAL` for Tailscale/WireGuard overlay setup). All numeric figures below reflect verified deterministic formulas, configured profile envelopes, GTX 1650 hardware constraints from prior baselines, and measured Control Plane async latency fixes. Live cellular RTT, jitter, DERP relay throughput, and actual battery/data burn MUST be populated from real Phase 8.5–8.6 telemetry.

---

## 1. Initial Adaptive WAN Stream Profiles & Data Consumption Formula

Implemented identically across Rust (`crates/host-manager/src/wan.rs`), TypeScript (`apps/desktop/src/utils/wanHelpers.ts`), and Kotlin (`apps/android/.../wan/WanRemoteManager.kt`):

`Estimated GB/hour = Bitrate (Mbps) * 0.45` *(excluding overlay/protocol overhead)*

| Preset | Resolution | FPS | Bitrate (Mbps) | Formula Estimate (GB/hr) | Target Scenario |
|---|---|---:|---:|---:|---|
| **Mobile Saver** | `1280x720` | `30` | `3.0` | **`1.35 GB/hr`** | Weak cellular / DERP relay / high jitter |
| **Balanced** | `1280x720` | `60` | `5.0` | **`2.25 GB/hr`** | Default mobile-data WAN desktop & light gaming |
| **High Quality** | `1920x1080` | `60` | `10.0` | **`4.50 GB/hr`** | Strong unmetered WAN / direct peer-to-peer Wi-Fi |
| **Custom** | User configured | User | `1.5–30.0` | `Bitrate * 0.45` | Capped automatically on metered mobile data unless overridden |

---

## 2. Deterministic Adaptive Stepdown Policy

1. **Metered Mobile Data Cap:** When `isMeteredMobileData == true` (verified on Android via `ConnectivityManager`), bitrate is capped at `maxMobileBitrateKbps` (default `8–10 Mbps`) so the client never silently switches to unlimited high bitrate.
2. **Quality Degradation Triggers (`evaluateAdaptation` / `adapt_wan_profile`):**
   - `packet_loss_pct >= 2.0%`
   - `jitter_ms >= 25.0 ms`
   - `requested_mbps > available_download_mbps * 0.78`
   - Steps `High Quality (1080p60 @ 10M)` -> `Balanced (720p60 @ 5M)` -> `Mobile Saver (720p30 @ 3M)` -> `75% bitrate floor (1.5 Mbps)`.
3. **Insufficient Quality State:** At `packet_loss_pct >= 5.0%` or `jitter_ms >= 50.0 ms`, tunnel UI explicitly reports `INSUFFICIENT_QUALITY` (`"Network quality is insufficient."`) instead of misleadingly showing healthy playback.

---

## 3. Verified Control Plane Latency Defect & Async Fix

During integrated Desktop + Control Plane TLS verification (`2026-12-09`):
- **Observed Defect:** Calling `probe_host_wan_diagnostics()` synchronously inside Axum async `wan_status_handler` executed PowerShell `Get-NetAdapter` / `Get-NetIPAddress` on Tokio's async executor thread, causing a **`> 2500 ms` TLS request timeout** under concurrent Gradle/Cargo CPU load (`control_plane_integration_tests`).
- **Implemented Fix:** Moved `probe_host_wan_diagnostics()` inside `tokio::task::spawn_blocking(...)` in `services/control-plane/src/routes.rs` so async worker threads remain unblocked and read-only OS probes fail fast or complete cleanly. Re-verified passing across `cargo test --workspace` (`8.78s` full integration flow).

---

## 4. GTX 1650 Host Streaming Readiness Impact

From prior verified host baseline telemetry (`i7-4790S`, `GTX 1650 4 GB`, `16 GB DDR3`):
- Streaming full Windows Desktop at `720p30–720p60` (`3–5 Mbps` HEVC/H.264) imposes substantially lower NVENC/VRAM load than heavy AAA gameplay (`tlou-i.exe` `91–93%` VRAM) and fits within typical Indian mobile upload/download envelopes when ISP NAT allows direct UDP or Tailscale DERP fallback.
- Real cross-network **Direct P2P vs Peer/DERP Relay** benchmark measurements stay **`NOT_AVAILABLE (PENDING OWNER PHYSICAL RUN)`**.
