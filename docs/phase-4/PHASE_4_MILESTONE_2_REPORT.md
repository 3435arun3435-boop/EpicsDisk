# NexaDesk — Phase 4 Milestone 2 Engineering & Verification Report

**Date:** 2026-11-30  
**Branch:** `phase-4/android-real-gaming-integration` (branched from `phase-4/client-applications` @ `eb0f0b8`)  
**Decision Reference:** [ADR-0004: Android Native Moonlight & Sunshine Integration Architecture](../decisions/ADR-0004-android-moonlight-integration.md)  
**Overall Gate Status:** **`PARTIAL` — Software, Cryptographic Protocol & APK Verified / Physical `Moto G34 5G` & Apple Hardware Pending**

---

## 1. CI Root-Cause Investigation & Fixes (Priority Zero)

Inspected GitHub Actions run **`46468794015`** on `https://github.com/3435arun3435-boop/EpicsDisk`:
- `android-client`: **`PASS`**
- `frontend-clients`: **`PASS`**
- `rust-workspace (windows-latest)`: **`PASS`**
- `rust-workspace (macos-latest)`: **`CANCELLED`** (runner never acquired / queue cancellation after `16m 21s` with `runner_name` empty).

### Root Causes & Fixes Applied
1. **False-success mask removed:** `.github/workflows/ci-nexadesk.yml` line 27 contained `swiftc -typecheck platform/macos/NexaDeskMacBridge.swift || true`, masking Swift compilation errors. Removed `|| true` so Swift failures fail CI honestly.
2. **Missing Swift framework import fixed:** `platform/macos/NexaDeskMacBridge.swift` calls `AXIsProcessTrusted()`, which belongs to `ApplicationServices` (not just `CoreGraphics`). Added `import ApplicationServices`.
3. **CI Matrix Isolation & Clippy Parity:** Added `strategy: fail-fast: false` and explicit `timeout-minutes` (`20` / `15`) so a `macos-latest` runner stall/timeout cannot cancel or obscure sibling jobs, plus added cross-platform `cargo clippy -p nexadesk-client-core -p nexadesk-controller-core -p nexadesk-macos-client --all-targets -- -D warnings`.

---

## 2. What Was Implemented in Milestone 2 (`apps/android/`)

1. **Real Sunshine / GameStream HTTP & Mutual-TLS Client (`SunshineProtocolClient.kt` + `SunshineCrypto.kt`):**
   - Clean-room ASN.1 DER **RSA-2048 X.509** self-signed client identity builder (`ClientCertificateBuilder`) tested on both Android API 26–37 and standard JVM 17.
   - Real LAN `/serverinfo` HTTP (`:47989`) probe measuring live round-trip latency (`rttMs`) and tracking genuine `ONLINE` / `OFFLINE` status.
   - Full 5-phase **GameStream PIN + RSA pairing handshake** (`getservercert` -> `clientchallenge` -> `serverchallengeresp` -> `clientpairingsecret` -> HTTPS `pairchallenge`) using 4-digit client-generated PIN entered in Windows Host Sunshine Web UI (`https://localhost:47990/pin`), `AES-128-ECB` zero-padded block challenges, `SHA-256` verification, and server SHA-256 certificate pinning.
   - XXE-hardened `SunshineXmlParser` (`DISALLOW_DOCTYPE_DECL = true`, external entities disabled).
   - Mutual-TLS (`SSLContext` with client `X509KeyManager` + pinned SHA-256 `X509TrustManager`) HTTPS (`:47984`) `/serverinfo`, `/applist`, `/cancel`, and `/unpair`.
2. **Android Keystore Persistent Encrypted Vault (`AndroidKeystoreVault.kt`):**
   - Replaced in-memory credential usage in `MainActivity` with `PersistentKeystoreVault` encrypted via **`AndroidKeyStoreAesGcmCipher` (`AES/GCM/NoPadding`, 256-bit hardware/OS key, random 12-byte IV, atomic write)**.
   - Stores client TLS identity (`uniqueId`, X.509 cert, PKCS#8 private key) and paired `TrustedHostRecord` entries on disk with zero plaintext secrets (`InMemoryCredentialStorage` marked `@Deprecated`).
3. **Host Discovery Lifecycle Hardening (`HostDiscoveryManager.kt`):**
   - Added `HostOnlineState` (`UNKNOWN`, `PROBING`, `ONLINE`, `OFFLINE`), host deduplication (`mergeHostList`), 15-second NSD discovery timeout, and `onPause`/`onDestroy` cleanup.
4. **Separate-Process Native Moonlight Handoff (`MoonlightNativeBridge.kt`):**
   - Queries `<queries>` (`com.limelight` / `com.limelight.debug`) via `PackageManager` and dispatches explicit `ShortcutTrampoline` intents (`UUID`, `Name`, `AppId`, `AppName`), preserving native `MediaCodec`, `AudioTrack`, USB OTG/BT gamepad passthrough, and `VibratorManager` rumble across the OS GPL-3.0 process boundary.
   - `AndroidGamingCoordinator.kt` transitions `STARTING_GAMING -> GAMING_ACTIVE` **only** when live HTTPS `/serverinfo` confirms `currentGameId > 0 || state.endsWith("_BUSY")`, never on UI click alone.
5. **Controller Normalization & Lifecycle Safety (`AndroidControllerBridge.kt`, `MainActivity.kt`, `NexaDeskAppScreens.kt`):**
   - Added `ControllerInputStateTracker`, `AndroidControllerFamily` classification (`XBOX_XINPUT`, `PLAYSTATION`, `GENERIC_HID`), live `MotionEvent` / `KeyEvent` forwarding, adjustable radial dead-zone, separate physical controller rumble vs opt-in phone vibration fallback, and neutral all-zero reset on hot-unplug, View-Only toggle, `onPause`, `onStop`, and `onDestroy`.
   - Desktop Mode live launch stays cleanly gated (`CONDITIONAL_NOT_IMPLEMENTED`).

---

## 3. Threat Model & Security Controls

| Threat / Attack Surface | Mitigation Implemented | Verification Status |
|---|---|---|
| **Unauthenticated remote control** | Zero custom remote-control server added; pairing requires physical/owner 4-digit PIN entry in host Sunshine Web UI (`127.0.0.1:47990/pin`) + mutual TLS X.509 client auth. | Protocol test PASS (`RealSunshineIntegrationTest`) |
| **MITM server certificate substitution** | Pinned server X.509 SHA-256 verified on every TLS session and re-pair (`HostIdentityMismatch` / `SignatureMitmDetected`). | Security test PASS (`hostCertificateFingerprintChangeBlockedAsMitmMismatch`) |
| **At-rest token / key leakage** | `AndroidKeyStoreAesGcmCipher` encrypts client PKCS#8 key & paired host records (`NDV1` + 256-bit Keystore key); `allowBackup="false"`. | Persistence & tamper test PASS (`persistentVaultEncryptsOnDiskReloadsIdentityAndRejectsTampering`) |
| **Wildcard / public IP SSRF or LAN leak** | `HostAddressValidator` blocks `0.0.0.0`, `127.x`, malformed IPs, and unapproved public IPs before opening sockets; `Proxy.NO_PROXY` enforced. | Unit test PASS (`discoveryRejectsWildcardLoopbackAndUnapprovedPublic`) |
| **Malicious XML / XXE from host** | `SunshineXmlParser` disables DOCTYPE & external entities. | Unit test PASS (`xxeDoctypePayloadsRejectedBySunshineXmlParser`) |
| **Cleartext LAN risk note** | `network_security_config.xml` permits HTTP exclusively because GameStream pairing initial `:47989` endpoint uses HTTP before `:47984` TLS; destination IPs are restricted to validated LAN/CGNAT by `HostAddressValidator`. | Code audit & validator PASS |

---

## 4. Verification Breakdown (`2026-11-30`)

> **Important Distinction:** All Android GameStream HTTP/HTTPS tests below ran against an **in-process cryptographic Sunshine test double** (`FakeSunshineHostProtocolTransport`, executing genuine AES-128-ECB, SHA-256, RSA-2048 X.509 signatures, and `PersistentKeystoreVault` AEAD AES-256-GCM disk persistence). Live over-the-air `Moto G34 5G` <-> Windows Sunshine tests remain **`PHYSICAL VALIDATION PENDING`**.

| Suite | Scope & Test Type | Command | Outcome | Count |
|---|---|---|---|---|
| **Rust Format** | Workspace formatting check | `cargo fmt --all -- --check` | **PASS** | All workspace crates |
| **Rust Clippy** | Workspace lint (`-D warnings`) | `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** | All workspace targets |
| **Rust Workspace** | Unit + Windows Named Pipe integration + Simulated `MockHostTransport` (`client-core` 4, `controller-core` 4, `desktop` 5, `host-manager` 28, `macos-client` 1) | `cargo test --workspace` | **PASS** | **42/42** |
| **Android Unit & Protocol Integration** | `DesktopTouchAndControllerTest` (3), `PairingAndDiscoveryTest` (2), `RealSunshineIntegrationTest` (5, in-process crypto double), `SessionStateMachineTest` (2) | `.\gradlew.bat testDebugUnitTest` | **PASS** | **12/12** (`0` skipped) |
| **Android Debug APK Build** | Full Kotlin + Compose compilation + APK packaging (`AGP 9.4.0`, `Gradle 9.7.1`, `compileSdk 37`) | `.\gradlew.bat assembleDebug --no-daemon` | **PASS** | `app-debug.apk` (`17,372,783` bytes) |
| **Desktop Tray Frontend** | Unit tests + TypeScript + Vite build | `npm test && npm run build` (`apps/desktop`) | **PASS** | **9/9** (`894 ms` build) |
| **macOS Client Frontend** | Unit tests + TypeScript + Vite build | `npm test && npm run build` (`apps/macos`) | **PASS** | **3/3** (`327 ms` build) |
| **PowerShell Suite** | Launcher safety, URL/IP checks, 1s soak & incident markers | `Test-NexaDesk-GamingLauncher.ps1` | **PASS** | **23/23** |
| **macOS Native Swift/Cargo** | `swiftc -typecheck` & native Apple execution | Not runnable on Windows (`macOS` CI runner queued/cancelled in run `46468794015`) | **`BLOCKED` (Apple HW unavailable)** | Requires macOS CI/Mac |
| **Physical Hardware (`Moto G34` + PC)** | Live LAN discovery, Sunshine Web UI PIN pair, Moonlight APK stream, controller BT/HID/OTG | Requires attached phone & controllers | **`PHYSICAL VALIDATION PENDING`** | `0` executed this milestone |

---

## 5. Known Limitations & Blockers

1. **Moonlight Separate-Process Dependency (`ADR-0004`):** Live video/audio rendering requires official `com.limelight` or `com.limelight.debug` APK (`GPL-3.0`) installed on the Android phone (already installed on owner's `Moto G34 5G` in Phase 2).
2. **Release Signing / GPL-3.0 Distribution Gate:** `app-debug.apk` is a debug build only; production release APKs must not ship until physical `Moto G34` tests pass and final license/signing checklists (`Phase 7`) are signed off.
3. **Desktop Mode Gated:** Desktop Mode launch stays disabled (`CONDITIONAL_NOT_IMPLEMENTED`) on Android until host HDR & WebRTC audio readiness completes.
4. **macOS Apple Hardware Unavailable:** Windows cannot natively run `swiftc` or `Xcode`. Verification requires a clean GitHub Actions `macos-latest` runner pass (after CI fix push) or physical Apple hardware.
5. **Phase 3 Physical Gates Open (`G-1` = `INCONCLUSIVE`, `G-2..G-4`, `D-1..D-3`, `N-1`, `V-1`):** Remain open and unmerged in [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](../phase-3/PHASE_3_GAMING_STABILITY_ACCEPTANCE.md).

---

## 6. Owner Physical Validation Checklist (Phase 4 Milestone 2 + Preserved Phase 3)

### Phase 4 Milestone 2 Physical Android Tests (`Moto G34 5G`)
- [ ] Enable USB Debugging or connect `Moto G34 5G` over LAN (`Private` Wi-Fi, single client).
- [ ] Install `apps/android/app/build/outputs/apk/debug/app-debug.apk` (`adb install -r ...`) alongside existing `com.limelight.debug`.
- [ ] Start Sunshine on Windows (`.\scripts\windows\Start-NexaDesk-Gaming.ps1`).
- [ ] Open **NexaDesk Client** -> **Hosts** -> tap **Scan LAN Hosts** (verify Windows PC appears with measured RTT `ms` and `ONLINE` status).
- [ ] Tap **Generate PIN & Pair**, enter displayed 4-digit PIN in Windows `https://localhost:47990/pin`, verify vault saves host, force-close NexaDesk Client and reopen to verify host remains paired.
- [ ] Connect & verify real `/applist` loads -> tap **Start Gaming** -> verify `ShortcutTrampoline` hands off to native Moonlight stream and NexaDesk transitions to `GAMING_ACTIVE`.
- [ ] Test controller USB OTG / Bluetooth dead-zone slider, test phone background -> resume, **Stop Stream** (`/cancel`), and **Revoke** (`/unpair`).

### Preserved Phase 3 Physical Gates (Must Still Be Completed Independently)
- [ ] **G-1** (5-min active `tlou-i.exe` continuous gameplay — repeat needed because Run 2 game exited at `5.5s`) -> **G-2** (`20m`) -> **G-3 / G-4** (`2 x 30m`)
- [ ] **D-1** HDR monitor toggle, **D-2** Audible Desktop audio, **D-3** Android Chrome touch/trackpad, **N-1** Wi-Fi disconnect/restore
- [ ] **V-1** Owner approval decision for `Alia5/VIIPER + usbip-win2` vs fallback

---

## 7. `2026-12-03` Status Reconciliation Addendum (Preserving `2026-11-30` Milestone 2 Baseline)

> Historical Milestone 2 (`2026-11-30`) results (`12/12` Android JUnit4, `42/42` Rust, `23/23` PowerShell) remain preserved verbatim above. Subsequent engineering hardening verified on `phase-4/android-real-gaming-integration`:
- **GitHub Actions CI Confirmed (`#46990905766` @ `664440b`):** **4/4 Jobs PASS** (`frontend-clients`, `rust-workspace (windows-latest)`, `rust-workspace (macos-latest)` incl. `swiftc -typecheck` & `nexadesk-macos-client` release build, and `android-client`). Workflow updated (`ci-nexadesk.yml`) with `workflow_dispatch` and Android APK + JUnit XML artifact upload (`actions/upload-artifact@v4`, 14-day retention).
- **TDD & Quality Gate Expansion:** Android JUnit4 suite expanded from `12/12` -> `19/19` PASS (bounded `/serverinfo` retry polling, `EndDiscovery` / `ERROR` recovery, deduplicated host merge, malformed hex & XML fuzz safety, secret-redacting `toString()`, vault revocation). Rust `client-core`, `macos-client`, PowerShell physical harness, and `549`-component workspace SBOM + `THIRD_PARTY_NOTICES.md` + `DEPENDENCY_LICENSES.csv` added cleanly.
- **Maestro Status Distinction:** `6` YAML UI flows + Compose `testTag`s exist (`IMPLEMENTED`), **NOT yet executed on emulator/Moto G34** (Maestro CLI is not installed on host, and no Moto G34 is currently attached over ADB).
- **Remaining Honesty Gate:** Still **`PHYSICAL VALIDATION PENDING`** and **NOT `PRODUCTION READY`**.
