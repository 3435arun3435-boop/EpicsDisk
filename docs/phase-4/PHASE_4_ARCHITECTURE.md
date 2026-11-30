# NexaDesk — Phase 4 Client Applications Architecture (`Android` & `macOS`)

**Branch:** `phase-4/client-applications` (branched from `phase-3/native-host-manager` @ `949de0edbc4407a789995405d637b62b45da4393`)  
**Scope:** Cross-platform NexaDesk clients connecting to the existing Windows Native Host Manager (`crates/host-manager/`) and streaming stacks (`Sunshine` Gaming Mode + Conditional Desktop Mode).

---

## 1. Technology Selection & Comparative Rationale

### Android Client (`apps/android/`)
| Option Evaluated | Maintenance & OS Range | Performance & Native Video/Input | Dependencies & License | Security & Long-Term Compatibility | Verdict |
|---|---|---|---|---|---|
| **Kotlin + Jetpack Compose + Material 3 wrapping Moonlight Android C/Java MediaCodec & `InputManager`/`VibratorManager`** | Active Google/Jetpack LTS; targets `minSdk 26` (Android 8.0) through `targetSdk 36 / compileSdk 36–37` (tested on `Moto G34 5G` Android 15) | Hardware `MediaCodec` (`hevcDLowLat`), zero JS bridge frame marshalling, direct `MotionEvent` / `InputManager` controller & touch capture | Apache-2.0 Compose/Kotlin + existing GPL-3.0 `moonlight-common-c` integration path | Native `AndroidKeyStore` / encrypted token storage, scoped `NsdManager` LAN discovery, battery-aware `Lifecycle` pause/resume | **SELECTED** |
| Flutter / React Native | Cross-platform UI | Extra platform-channel bridge needed for MediaCodec surface & low-latency `InputDevice` / `VibratorManager` actuators | Heavy SDK footprint (~`4+ GB` noted blocked in Phase 2) | Extra surface for native lifecycle bugs | Deferred / Rejected |

### macOS Client (`apps/macos/`)
| Option Evaluated | Maintenance & OS Range | Performance & Native Video/Input | Dependencies & License | Security & Long-Term Compatibility | Verdict |
|---|---|---|---|---|---|
| **Tauri 2 + React 19 UI wrapping Shared Rust Core (`client-core` + `controller-core`) + Native macOS (`ScreenCaptureKit` / `CG` / `GameController` / `Unix Domain Socket` IPC) Adapter** | Mirrors verified `apps/desktop/` Tauri 2 + React 19 stack; supports Apple Silicon & Intel macOS (`13+` client, `15.0+` host note) | Reuses exact tested React components & Rust `client-core`/`controller-core` logic without JavaScript frame copying; delegates high-FPS video surface to native decoder / Moonlight path | MIT/Apache-2.0/GPL-3.0-compatible workspace | Zero Windows-only API imports on macOS (`#[cfg(target_os = "macos")]`), strict UDS peer auth, Keychain credential boundary | **SELECTED** *(Windows build verifies shared Rust/UI; native Apple build/run remains `BLOCKED — Apple hardware unavailable`)* |
| Native SwiftUI-only rewrite | macOS-only | Clean native Cocoa/Swift | Duplicates pairing/session/profile/telemetry logic vs Rust crates | Two separate protocol implementations to audit | Secondary (keep Swift/ObjC strictly in native macOS capability shim `platform/macos/`) |

---

## 2. End-to-End Client Topology & Ownership Boundary

```text
  [Android Client: Kotlin + Compose]        [macOS Client: Tauri 2 + React + macOS Adapter]
       |  (NsdManager / mDNS / Manual)            |  (Bonjour / Manual / Shared client-core)
       +----------------------+-------------------+----------------------+
                              |                                          |
                Paired & Authenticated Control Session (`client-core`)
               HMAC-SHA256 Challenge/Response + Expiring Pairing Tokens
                              |
             Windows Host Manager Contracts (`crates/host-manager/`)
             - Does NOT mutate firewall/Wi-Fi/HDR/drivers remotely
             - Never stops external/unmanaged Sunshine sessions
             +------------------------+----------------------------------+
             |                                                           |
      [Gaming Mode]                                               [Desktop Mode]
   Sunshine (RTSP/UDP)                                  Conditional WebRTC / Desktop Stack
   Controller + Audio + Video                           Direct Touch / Relative Trackpad + Audio
```

---

## 3. Subsystems & Contracts

1. **Host Discovery (`client-core::discovery` / Android `HostDiscoveryManager`):**
   - Discovers `_nvstream._tcp` / `_nexadesk._tcp` LAN hosts and accepts manual private LAN / trusted VPN IP entry.
   - Rejects wildcard `0.0.0.0` and flags unverified public endpoints with explicit diagnostics instead of failing silently.
2. **Secure Pairing & Credential Storage (`client-core::pairing` / Android `PairingAuthManager`):**
   - User-initiated 6-digit pairing sessions with strict expiry (`ttl_secs = 120`, single-use nonce).
   - Verifies host SHA-256 identity fingerprint + HMAC-SHA256 challenge signature (`sha2`) before issuing scoped `DeviceIdentity` + revocable `PairedCredential`.
   - Zero hardcoded keys; revoking unpairs client immediately and purges stored session token.
3. **Unified Client Session State Machine (`client-core::session`):**
   - States: `Disconnected -> Discovering -> Pairing -> Connected -> Authenticating -> Ready -> StartingDesktop / DesktopActive | StartingGaming / GamingActive -> Reconnecting -> Stopping -> Error`.
   - Enforces single-active-mode exclusivity (`DesktopActive` cannot silently enter `StartingGaming` without explicit stop) and cleans up held inputs on cancellation, timeout, backgrounding, or disconnect.
4. **Mode Precedence & Adaptive UI (`client-core::device`):**
   - Defaults: Android Phone = `Gaming`-first; Android Tablet = adaptive (`remembered preference`); macOS / Laptop = `Desktop`-first.
   - Explicit user override always wins and persists per device ID.
5. **Streaming, Input, Audio, Telemetry & Recovery:**
   - High-rate video stays strictly native (Android `MediaCodec` / Moonlight surface; macOS native surface), never routed through JS bridges.
   - Desktop interaction reuses the Phase 3 `DesktopInputController` semantics (`direct_touch` vs `relative_trackpad`, 2-finger scroll/right-click, view-only & disconnect modifier release).
   - Desktop audio keeps Phase 3 `DesktopAudioPlaybackState` honesty (`MutedAwaitingUserGesture`, `WebRtcAudioTrackMissing`, `Ready`, `InterruptedDeviceInvalidated`).
   - Gaming input integrates cleanly with `crates/controller-core/` (`Phase 5`) over authenticated `SessionPermissions.input == true`.
