# NexaDesk — Master Project Audit

**Audit Date:** 2026-12-04  
**Repository:** `3435arun3435-boop/EpicsDisk` (`https://github.com/3435arun3435-boop/EpicsDisk`)  
**Verified Baseline Branch / Commit:** `phase-4/ci-gradle-and-g1-validation` @ `c5ab094a2addab794799327ffae0bfa1c3dffb51`  
**Audit Continuation Branch:** `phase-4/audit-and-continuation`  
**Preserved Frozen Reference:** Tag `phase-2-frozen-2026-11-29` / `phase-2/final-poc-closeout` @ `10bcb2c` (`main` @ `6af6d4e`; `phase-3/native-host-manager` @ `949de0e`; `phase-4/android-real-gaming-integration` @ `dd7da2b`; `phase-4/client-applications` & `phase-5/controller-gaming` @ `eb0f0b8`)  
**Open GitHub Issues / PRs:** `0` open issues, `0` open PRs (inspected 2026-12-04 via GitHub REST API)

---

## 1. Executive Project Status (`NOT PRODUCTION READY`)

NexaDesk has substantial, well-tested software foundations across **Phases 1–5**, cleanly passing **4/4 GitHub Actions CI jobs** (`#47008279681` on `c5ab094`), **43/43 Rust tests**, **41/41 PowerShell tests**, **19/19 Android JUnit4 tests**, **9/9 Desktop UI tests**, and **3/3 macOS UI tests** (all re-executed on `2026-12-04`). However, **the project is strictly NOT `PRODUCTION READY`** for three verified reasons:

1. **Physical Validation Open:** Zero formal Phase 3 gaming gates (`G-1..G-4`), desktop gates (`D-1..D-3`), WAN recovery (`N-1`), virtual gamepad approval (`V-1`), physical Android pairing/Maestro runs, or Phase 5 multi-controller matrix checks (`PAD-01, 03..06, 08..10`) are closed on real hardware (`2026-12-04` read-only preflight reported `ADB devices detected: 0 -> BLOCKED_NO_ADB_DEVICE`; Apple hardware remains unavailable / `BLOCKED`).
2. **Desktop Mode Gated / End-to-End Unwired:** Desktop Mode live launch is intentionally blocked (`ErrorCode::NotImplemented` / `CONDITIONAL_NOT_IMPLEMENTED`) across `crates/host-manager`, `crates/client-core`, `apps/desktop`, and `apps/android` because `nexa-agent.exe` lacks live Windows HDR `R16G16B16A16_FLOAT` tone-mapping integration, desktop browser audio capture, and a real touch/pointer network sink.
3. **Phases 6 & 7 Are Specs / Prep Only:** `infrastructure/`, `services/control-plane/`, and Phase 6 remote connectivity (QR registry, WAN/VPN routing, file transfer, clipboard sync, power actions) have zero server/service implementation code; Phase 7 signing/installers/root `LICENSE` remain pending.

---

## 2. Freshly Verified Build & CI Evidence (`2026-12-04`)

| Suite / Check | Exact Command / Reference | Observed Result | Honesty Scope |
| --- | --- | --- | --- |
| **GitHub Actions CI** | Run [`#47008279681`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/47008279681) (`c5ab094`) | **4/4 `completed / success`** (`frontend-clients`, `rust-workspace (windows-latest)`, `rust-workspace (macos-latest)`, `android-client` + `nexadesk-android-debug-and-tests` `16,586,430` B) | Clean cloud runners; `macos-latest` runs `client-core`, `controller-core`, `macos-client`, `swiftc -typecheck` (Apple HW runtime not tested) |
| **Rust Format / Clippy / Test** | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` | **`43/43 PASS`** (`client-core` 4, `controller-core` 4, `desktop` 5, `host-manager` 29, `macos-client` 1) | Windows Named Pipe tests real; `MockHostTransport` & `MockGamepadBackend` used for transport/driver doubles |
| **PowerShell Suite** | `.\scripts\windows\Test-NexaDesk-GamingLauncher.ps1` | **`41/41 PASS`** (`FAILED=0`, `collectionGapCount=0` soak test + sustained vs acute cooldown) | Unit/synthetic fake logs; not a long physical soak |
| **Desktop Frontend** | `npm test && npm run build` (`apps/desktop`) | **`9/9 PASS`** + `tsc --noEmit && vite build` (`270.11 kB` bundle) | `DesktopInputController` & helpers unit-tested; not yet executed in WebdriverIO Tauri E2E |
| **macOS Frontend** | `npm test && npm run build` (`apps/macos`) | **`3/3 PASS`** + `tsc --noEmit && vite build` (`222.12 kB` bundle) | Pure TS state/validation only; zero Tauri IPC |
| **Android Unit + APK** | `.\gradlew.bat testDebugUnitTest assembleDebug --no-daemon --stacktrace` | **`19/19 PASS` (`0` failed/skipped)** + `BUILD SUCCESSFUL` (`app-debug.apk` `17,062,491` B, SHA-256 `5408ef95...`) | JUnit4 uses `JvmAesGcmCipher`, `FakeSunshineHostProtocolTransport`, and `FakeMoonlightLauncher` |
| **Android Physical Preflight** | `.\scripts\windows\Test-NexaDesk-Android-Physical.ps1 -MaestroScope none` | **`BLOCKED_NO_ADB_DEVICE`** (`0` devices); Windows host `10.179.80.12`, Sunshine `PID 17928` (`47984,47989,47990,48010` ready), Maestro `SKIPPED_NOT_INSTALLED` | Live Windows host probed read-only; Moto G34 5G not currently attached |

---

## 3. Code-Level Audit: Completed vs Incomplete / Broken / Missing / Duplicated

### 3.1 `crates/host-manager/` (Phase 3 Windows Host Core)
- **Completed & Verified:**
  - `src/ipc.rs`: Named Pipe (`\\.\pipe\nexadesk-host-manager`), current-user SID DACL (`D:(A;;GA;;;<SID>)`), `PIPE_REJECT_REMOTE_CLIENTS`, `SingleInstanceGuard`, 64 KiB cap, 17-command `IpcCommand` allowlist.
  - `src/process.rs`: `AtomicStateStore`, `OwnershipRegistry` (`ManagedByNative` / `PowershellLauncher` / `ExternalUnmanaged`), `OsProcessController` (`QueryFullProcessImageNameW` + `GetProcessTimes` anti-PID-reuse protection), `redact_sensitive_text`.
  - `src/adapters.rs` (`GamingSunshineAdapter`): Dynamic Sunshine discovery, read-only `sunshine.conf`, duplicate-safe start, ownership-safe stop.
  - `src/capabilities.rs`, `src/telemetry.rs`, `src/stutter.rs`, `src/gaming_profiles.rs`, `src/network_failover.rs`: Real read-only Windows hardware/GPU/NVENC/network/log diagnostics, 14-cause stutter classifier (incl. client thermal/pending-audio offline model fields), adaptive GTX 1650 profiles, LAN/VPN failover w/ hysteresis & cooldown.
  - `src/desktop_hdr.rs`: Pure-Rust `R16G16B16A16_FLOAT` -> `B8G8R8A8_UNORM` tone-mapper & `SurfaceCacheKey`.
- **Incomplete / Stubbed / Missing:**
  - `DesktopNexaAdapter` (`src/adapters.rs:285-482`) & `HostManager::start_desktop`/`stop_desktop` (`src/manager.rs:375-469`): `live_launch_enabled = false`; returns `ErrorCode::NotImplemented` / `CONDITIONAL_NOT_IMPLEMENTED`.
  - `src/desktop_hdr.rs:8,302-307`: Reference algorithm only — **not integrated into `nexa-agent.exe` live DXGI capture**; `R10G10B10A2Unorm` returns `ErrorCode::NotImplemented`.
  - `src/desktop_audio.rs:29,93`: Read-only audit model (`BrowserWebRtcUnimplemented` hardcoded; `physical_audio_playback_verified: false`).
  - `src/virtual_gamepad.rs`: `LegacyVigemBackend::reset_all_inputs` (`L221-227`) returns `NotImplemented`; `ViiperPrototypeBackend` (`L232-310`) hardcoded `Unavailable` + `NotImplemented`; `FutureWindowsGamepadBackend` (`L314-373`) stub; `MockGamepadBackend` test-only.
  - `src/manager.rs:583-623`: `get_gaming_telemetry` returns hardcoded synthetic numbers (`cpu_total_pct: Some(18.0)`, `gpu_temp_c: Some(45.0)`) when `!self.is_production_runtime`; `set_session_permissions` (`L497-519`) updates in-memory policy without propagating toggles to Sunshine.
  - `src/telemetry.rs:188-200`: `collect_live_telemetry` hardcodes `game_rendered_fps: None`, `stream_target_fps: Some(60)`, `stream_codec: Some("hevc_nvenc")`, `stream_bitrate_kbps: Some(10_000)`, `controller_connected: None`, `client_telemetry_status: CLIENT_TELEMETRY_UNAVAILABLE`.
  - Non-Windows (`#[cfg(not(windows))]`) capability/process/failover paths return empty stubs (`main.rs:192-197`).
- **Duplicated Logic:**
  - `find_running_image_pids` (`capabilities.rs:582-614`) vs `OsProcessController::find_running_by_name` (`process.rs:277-311`) — both run `tasklist /FO CSV /NH`.
  - `probe_tcp_port` (`adapters.rs:638-643`) vs `probe_tcp_host_port` (`network_failover.rs:562-567`).
  - `detect_udp_ports_for_pid` (`adapters.rs:606-636`) vs `is_sunshine_udp_active` (`telemetry.rs:288-310`) — both run `netstat -ano -p UDP`.

### 3.2 `crates/client-core/` & `crates/controller-core/` (Shared Rust Cores)
- **Completed:** Pure-Rust mode precedence (`resolve_client_mode`), IPv4 validator (`validate_target_ipv4`), RFC 2104 HMAC-SHA256 pairing (`CredentialStore`), 13-state session FSM (`ClientSessionStateMachine`), radial dead-zone & edge-deduplicated gamepad normalization (`ControllerManager`, `dispatch_haptics`, v1->v2 profile migration).
- **Incomplete / Missing:**
  - `client-core/src/bridge.rs:17-79`: **`MockHostTransport` is the sole `HostTransport` implementation**; no live TLS/WebSocket/Named-Pipe network client or disk persistence exists for `CredentialStore`/`PreferredModeStore`.
  - `client-core/src/pairing.rs:185`: Unknown `host_id` returns `PairingError::InvalidProof`.
  - `controller-core/src/manager.rs:41`: Connecting >8 simultaneous controllers overwrites slot `7` silently without eviction/error; no real OS driver I/O or on-disk profile persistence exists inside `controller-core`.

### 3.3 `apps/android/` (`dev.nexadesk.client`)
- **Completed:** Real Kotlin GameStream HTTP/HTTPS client (`SunshineCrypto.kt`, `SunshineProtocolClient.kt` w/ RSA-2048 X.509, pinned server SHA-256, 5-step PIN pairing, `/serverinfo`, `/applist`, `/cancel`, `/unpair`), hardware-backed `AndroidKeystoreVault`, queued `NsdManager` browser (`HostDiscoveryManager`), OS Intent boundary launch of `com.limelight` (`MoonlightNativeBridge`), live `AndroidControllerBridge` (`InputManager` + `VibratorManager`), 5-tab Compose UI w/ Maestro `testTag`s.
- **Broken / Mismatched / Stubbed / Duplicated:**
  - **[VERIFIED BUG] Desktop Tab "Stop NexaDesk" Mismatch (`MainActivity.kt:180-184`, `NexaDeskAppScreens.kt:360-408`):** `onStopNexaDesk` calls `coordinator.stopGamingStream()`, which executes Sunshine Gaming `/cancel` on the host instead of a Desktop session stop (currently disabled by `canStop`, yet miswired).
  - **[VERIFIED BUG] Trackpad Compose Gesture Plumbing (`NexaDeskAppScreens.kt:455-489`):** `desktop_trackpad_surface` injects hardcoded synthetic timestamps (`100L`, `140L`, `180L`), sends `(0f, 0f)` on `onDragEnd`, and uses single-pointer `detectTapGestures`/`detectDragGestures` — making `DesktopTouchController`'s 2-finger scroll and 2-finger right-click unreachable from the Compose UI!
  - **[VERIFIED STUB] Desktop & Controller Input Transport (`MainActivity.kt:74-110`):** `DesktopInputSink` and `AndroidControllerBridge.onPadFrameUpdated` only update local Compose state (`inputTrace` string) — zero wire protocol transmits touch/keyboard/gamepad packets from `dev.nexadesk.client` to Windows host (in-stream controller relies exclusively on separate-process `com.limelight`).
  - **[VERIFIED STUB] Streaming Quality Slider (`NexaDeskAppScreens.kt:516-521`, `MoonlightNativeBridge.kt:80-89`):** `gaming_bitrate_slider` updates UI state only; `ShortcutTrampoline` Intent passes only `UUID`, `Name`, `AppId`, `AppName`.
  - **Unused / Duplicated Kotlin Modules:** `PairingAuthManager.kt` + `@Deprecated InMemoryCredentialStorage` are unused dead code (superseded by `SunshineProtocolClient` + `PersistentKeystoreVault`); `HostAddressValidator`, `ModePrecedenceResolver`, `ControllerInputStateTracker`, `SessionStateMachine`, `DesktopTouchController` mirror Rust/TS code because `apps/android` does not link Rust via JNI/UniFFI.

### 3.4 `apps/desktop/` (Windows Tauri 2 + React Tray Dashboard)
- **Completed:** Named Pipe IPC client (`WindowsPipeTransport`), dynamic tray icon + poller, close-to-tray lifecycle, clean ownership UI (`OverviewPage`, `GamingPage`, `HardwarePage`, `DiagnosticsPage`, `SettingsAboutPage`).
- **Missing / Dead Code:**
  - `DesktopPage.tsx:41-55`: `Start Desktop` / `Stop Desktop` buttons permanently disabled; `nexadeskIpc.ts:39-49` (`startDesktop`, `stopDesktop`, `getSessionStatus`) is dead/unused in UI.
  - **7 `host-manager` IPC commands (`GetGamingTelemetry`, `MarkIncident`, `GetNetworkPaths`, `RecommendGamingProfile`, `GetDesktopAudioAudit`, `GetVirtualGamepadStatus`, `SetSessionPermissions`) are NOT wired into `apps/desktop/src-tauri/src/lib.rs` or the UI**, leaving Diagnostics/Hardware tabs missing live telemetry/soak/failover controls.
  - `src/utils/desktopInputController.ts` is unit-tested (`desktopInputController.test.ts`) but not imported by any React page.
  - `tauri.conf.json:30`: `"bundle": { "active": false }` (no Windows MSI/NSIS installer).

### 3.5 `apps/macos/` & `platform/macos/` (macOS Client Shell — `BLOCKED` on Apple HW)
- **Scaffold Only:** `apps/macos/src-tauri/Cargo.toml` does **not** depend on `tauri`; `main.rs` prints `probe_macos_runtime_honesty()` JSON; `App.tsx` has zero Rust IPC (permissions hardcoded `false`, controllers `[]`); `NexaDeskMacBridge.swift` passes `swiftc -typecheck` on `macos-latest` CI but has no Xcode/SwiftPM/FFI build integration and zero live Mac execution.

### 3.6 `scripts/windows/` & Stub Directories
- **Completed:** Clean modular `NexaDesk-Gaming-Common.ps1` + launcher scripts + non-blocking single-runspace `Start-NexaDesk-Gaming-SoakTest.ps1` + `Test-NexaDesk-Android-Physical.ps1`.
- **[VERIFIED DEFECT] `scripts/windows/NexaDesk-Desktop-Widget.ps1` (`L10-11, L36-73`):**
  1. Fallback `Stop-NexaDesk` (when `Stop-NexaDesk-Gaming.ps1` is missing) runs `Stop-Process -Name "sunshine" -Force` unconditionally, bypassing ownership safety rules that forbid killing unmanaged `sunshine.exe`!
  2. Docstring (`L10-11`) points to `Install-NexaDesk-Shortcuts.ps1` instead of `Install-NexaDesk-Widget-Shortcut.ps1`.
- **Zero-Code Planning Directories:** `infrastructure/`, `services/control-plane/`, `engines/`, `controllers/CONTROLLER_AND_HAPTICS_SPEC.md` contain markdown specifications only.

---

## 4. CI History & Diagnosis Summary

- **Passing Run `#47008279681` (`c5ab094`, `phase-4/ci-gradle-and-g1-validation`):** **4/4 `success`** (`frontend-clients`, `rust-workspace (windows-latest)`, `rust-workspace (macos-latest)`, `android-client` w/ `gradle/actions/setup-gradle@v4`, `:help` plugin resolution smoke, `testDebugUnitTest assembleDebug`, and `16,586,430`-byte artifact upload).
- **Root Cause of Prior Failure `#47006391819` (`dd7da2ba`):** Diagnosed as a transient `ubuntu-26.04` (`centralus`) repository/CDN resolution glitch on `org.jetbrains.kotlin.plugin.compose:2.2.20` (confirmed `HTTP 200` on `repo.maven.apache.org` & `plugins.gradle.org`, `BUILD SUCCESSFUL in 1m 48s` on clean `GRADLE_USER_HOME`). Resolved via `google()` content filtering in `settings.gradle.kts`, `networkTimeout=30000`, `setup-gradle@v4`, and deterministic `:help --stacktrace --info` retry + curl diagnostics in `ci-nexadesk.yml`.

---

## 5. Security & Licensing Review

| Area | Verified State | Residual Risk / Required Action |
| --- | --- | --- |
| **Secret & Log Redaction** | Rust, Kotlin (`toString()` redaction), TS, and PowerShell (`Redact-NexaDeskSensitiveText`) all scrub PINs/tokens/PEMs; zero secrets in repo. | Keep R8/ProGuard verification (`isMinifyEnabled = false` in debug/alpha) before Phase 7 release APK. |
| **Windows Named Pipe IPC** | Current-user SID DACL + `PIPE_REJECT_REMOTE_CLIENTS` + `OwnershipRegistry` + anti-PID reuse (`QueryFullProcessImageNameW` + `GetProcessTimes`). | Add explicit `ImpersonateNamedPipeClient` token-SID audit assertion in Phase 6/7 hardening; fix `NexaDesk-Desktop-Widget.ps1` `Stop-Process` fallback immediately. |
| **Android Storage & HTTP** | `AndroidKeyStore` 256-bit AES-GCM (`allowBackup=false`), `HostAddressValidator`, XXE-disabled XML parser, server SHA-256 TLS pinning. | `network_security_config.xml` allows cleartext HTTP app-wide (required for GameStream `:47989` before `:47984` TLS); replace non-atomic `tmp.renameTo` fallback with overwrite/atomic safe strategy; verify StrongBox/TEE fallback on `Moto G34 5G`. |
| **Licensing & Root `LICENSE`** | `549`-component SBOM (`compliance/SBOM/nexadesk-workspace-sbom.json`) & `THIRD_PARTY_NOTICES.md` exist. | **`BLOCKED`:** No root `LICENSE` file committed; `Cargo.toml` `GPL-3.0-or-later` vs `Sunshine` (`GPL-3.0-only`) vs `AGPL-3.0` (`nexa-agent`/RustDesk) requires explicit owner legal/license sign-off before bundled distribution. |

---

## 6. Hardware Validation Matrix & Remaining Work by Phase

### 6.1 Immediate Physical Gates (`PHASE_3_GAMING_STABILITY_ACCEPTANCE.md` + `CONTROLLED_G1_G4_VALIDATION_PROTOCOL.md`)
- **`G-1` (5m continuous active `tlou-i.exe`, `gapCount=0`, `nvencDelta=0`, `10055Delta=0`, single client, Moonlight overlay readings):** Currently **`INCONCLUSIVE / DIAGNOSTIC PASS-PARTIAL`** (`20261203-054750` had `17.3m` active play, `0` mid-game NVENC/`10055`, but `5` startup NVENC timeouts near Display `4125`, `gapCount=4` pre-fix, and `NOT_MEASURED` overlay FPS; today `2026-12-04` Moto G34 ADB = `0` devices -> `BLOCKED_NO_ADB_DEVICE`).
- **`G-2` (`20m`), `G-3` (`30m`), `G-4` (`30m` repeat):** `PENDING` behind clean `G-1` pass.
- **`D-1` (HDR toggle), `D-2` (Audible Desktop audio), `D-3` (Android touch/trackpad), `N-1` (WAN drop -> restore):** `PENDING OWNER RUN`.
- **`V-1` (`Alia5/VIIPER` + `usbip-win2` driver approval):** `PENDING OWNER APPROVAL` (`ViGEmBus` stays Phase 2 test-only; zero new drivers installed).

### 6.2 Phase-by-Phase Remaining Roadmap
- **Phase 1 & 2:** Closed / Formally Frozen (`phase-2-frozen-2026-11-29` @ `10bcb2c`). Preserve untouched.
- **Phase 3 (CRITICAL — Active):** Close `G-1` -> `G-2` -> `G-3/G-4` + `N-1` + `D-1..D-3`; wire `GetGamingTelemetry`/`MarkIncident`/`GetNetworkPaths`/`RecommendGamingProfile` into Tauri desktop UI; eliminate duplicated process/port helpers in `host-manager`; fix `NexaDesk-Desktop-Widget.ps1` unsafe fallback; decide/resolve Desktop engine HDR+audio blocker (`dollarkillerx/NexaDesk` vs `RustDesk`).
- **Phase 4 (HIGH):** Obtain owner approval to sideload `app-debug.apk` on `Moto G34 5G` (`17,062,491` B, `SHA256: 5408ef95...`); run live LAN pairing, `/applist`, Moonlight handoff, and Maestro `01..06` flows; fix `Desktop` tab miswired `onStopNexaDesk`, multi-pointer trackpad gesture surface, and atomic vault save; keep `apps/macos` marked `BLOCKED` until Apple hardware exists.
- **Phase 5 (HIGH):** Obtain `V-1` owner decision on `Alia5/VIIPER` vs Sunshine Virtual HID Broker; build interactive stick/trigger calibration visualizer & persistent per-controller profile storage; execute physical controller matrix (`PAD-01, 03, 04, 08, 09, 10`).
- **Phase 6:** Implement persistent `TrustedHost`/`DeviceRegistry`, QR pairing, narrow permission enforcement on host engines, private VPN remote guide/health checks, scoped folder file transfer, opt-in clipboard sync, multi-monitor switching, allowlisted confirmation-gated power actions, and performance dashboard.
- **Phase 7:** Release keystore / MSI+NSIS (`bundle.active=true`) / signed macOS DMG (when Apple HW exists), `cargo-audit`/`npm audit`/Gradle vulnerability CI checks, ProGuard/R8 release APK testing, root `LICENSE` finalization, crash privacy & auto-update docs.

---

## 7. Exact Recommended Next Task

1. **Software Defects We Can Fix Safely Right Now (TDD, Zero Hardware Needed):**
   - Fix `scripts/windows/NexaDesk-Desktop-Widget.ps1` unsafe `Stop-Process -Name "sunshine" -Force` fallback (must NEVER kill unmanaged Sunshine!) + docstring typo, and add regression test in `Test-NexaDesk-GamingLauncher.ps1`.
   - Fix `apps/android` `MainActivity.kt` + `NexaDeskAppScreens.kt` miswired `onStopNexaDesk` (must stop Desktop state cleanly or stay guarded without cancelling active Gaming stream!) and preserve real gesture timestamps/release coords / 2-pointer `DesktopTouchController` forwarding + `AndroidKeystoreVault.kt` atomic overwrite fallback, verified by new unit tests (`./gradlew.bat testDebugUnitTest assembleDebug`).
2. **Physical Validation Gate Requiring Owner Interaction (`Phase 3 Step 6`):**
   - Attach **Motorola Moto G34 5G** (USB Debugging or Wireless ADB, `20%–80%` battery, single client, `Audio FX = ON`, `<= 8 Mbps` on `2.4 GHz` or `5 GHz`), enable **Moonlight Performance Overlay ON**, and run the controlled **G-1 (`>= 5m` active `tlou-i.exe`)** test per [`docs/phase-3/CONTROLLED_G1_G4_VALIDATION_PROTOCOL.md`](phase-3/CONTROLLED_G1_G4_VALIDATION_PROTOCOL.md).
