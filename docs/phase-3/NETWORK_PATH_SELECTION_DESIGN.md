# NexaDesk — Network Path Selection, Scoring & Failover Design

**Source Module:** [network_failover.rs](../../crates/host-manager/src/network_failover.rs)

---

## 1. Interface Classification & Priority Order

`discover_windows_network_paths` inspects active Windows IPv4 adapters while strictly excluding virtual hypervisor/loopback adapters (`Loopback`, `VirtualBox`, `VMware`, `Hyper-V`, `WSL`, `Bluetooth`):

1. **Healthy Wired Ethernet (`PathKind::WiredEthernet`)** / **Healthy Direct Private LAN (`PathKind::DirectLanWifi`)** — preferred first for lowest RTT and zero encryption/relay overhead.
2. **Trusted Private VPN / Overlay (`PathKind::TrustedVpnOverlay`)** — identifies `Tailscale` (`100.x` or adapter match), `WireGuard`, `ZeroTier`, or existing TAP/TUN interfaces without ever misclassifying a VPN interface as physical LAN.
3. **Explicitly Approved Remote (`PathKind::ApprovedRemote`)** — future controlled relay path.

Unreachable Sunshine TCP endpoints (`!sunshine_reachable`) score **`0.0` (`healthy: false`)**.

---

## 2. Quality-First Scoring (No Blind Link-Speed Dominance)

Base scores (`Ethernet: 95`, `Direct LAN Wi-Fi: 92`, `Trusted VPN: 76`) are penalized using **measured streaming health**, not advertised PHY link rate:
- Public LAN firewall profile penalty: `-18` (reminds user to switch Wi-Fi profile to `Private`)
- `2.4 GHz` Wi-Fi contention headwind: `-6`
- Packet loss penalty: `-(loss_pct * 14.0)` (capped at `45`; marks path unhealthy if `>= 2.0%`)
- Jitter penalty: `-(jitter_ms * 0.9)` (capped at `30`; marks path unhealthy if `>= 25.0 ms`)
- P95 RTT penalty above `20 ms`: `-((p95_ms - 20.0) * 0.35)` (marks path unhealthy if `>= 110.0 ms`)

---

## 3. Anti-Flapping Hysteresis & Connection State Machine

States:
`DISCOVERING` → `LAN_AVAILABLE` / `VPN_AVAILABLE` → `LAN_CONNECTED` / `VPN_CONNECTED` → `LAN_DEGRADED` / `VPN_DEGRADED` → `FAILING_OVER` → `RECONNECTING` → `RECOVERED` (or `CONNECTION_FAILED`).

Safeguards:
- **Consecutive Poor Windows (`poor_windows_threshold = 3`):** Transient 1–2 window jitter spikes stay in `LAN_DEGRADED` and reset `consecutive_poor_windows = 0` upon recovery without interrupting gameplay.
- **Measurable Improvement Delta (`min_switch_score_delta = 15.0`):** Switches only when an alternate path beats the degraded path by at least 15 points and is itself healthy.
- **Switch Cooldown (`cooldown_secs = 45`):** Blocks ping-pong transitions within 45s.
- **No Premature `RECOVERED`:** Transitioning to `FAILING_OVER` sets `awaiting_recovery_verification = true`; `RECOVERED` is emitted ONLY after the new path verifies healthy on a real subsequent check.

---

## 4. Moonlight Android Client Compatibility & Security Boundaries

- **External Moonlight APK Constraint:** The third-party `moonlight-android` client cannot silently hot-swap OS sockets between Wi-Fi and WireGuard/Tailscale mid-stream without interrupting RTSP/UDP. NexaDesk sets `transparent_roaming_supported = false` and `moonlight_reconnect_required = true`, surfacing the recommended fallback endpoint cleanly so user downtime stays minimal.
- **Duplicate Reconnect Suppression & Teardown Reset (`network_failover.rs`):** Tracks `pending_reconnect_endpoint`, `retry_attempts`, `session_state_consistent`, structured `incident_log`, and `reset_on_session_end()` so identical pending targets do not spam reconnect prompts and session termination leaves clean state.
- **Zero Public Exposure:** NexaDesk never opens Sunshine Web UI or RTSP/UDP ports to the public internet, never enables UPnP automatically, and never creates unrestricted `Public` allow rules or disables Windows Firewall.

---

## 5. Offline Physical WAN Disconnect / Recovery Validation Procedure (`PENDING USER RUN`)

To verify that a real Wi-Fi disconnect/reconnect recovers cleanly without crashing NexaDesk Host Manager or corrupting stream state:
1. Start Host Manager + Gaming session (`1920x1080 @ 60fps`), connect single phone client.
2. Disconnect Wi-Fi temporarily (`10–15s`) or unplug router WAN/tether briefly and re-enable it.
3. Verify `nexadesk-host-manager --network-paths` transitions cleanly (`LAN_CONNECTED -> CONNECTION_FAILED/LAN_DEGRADED -> RECOVERED`) with zero host crash and clean session reconnect in Moonlight.
4. Record outcome in `docs/phase-3/HOST_SESSION_TEST_RESULTS.md` (**automated unit tests passed via mocks; physical live toggle remains `PENDING USER RUN`**).
