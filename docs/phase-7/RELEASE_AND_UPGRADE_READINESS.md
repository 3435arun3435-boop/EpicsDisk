# NexaDesk — Production Release, Signing & Upgrade Readiness Checklist (Phase 7 Prep)

**Date:** 2026-12-03  
**Current Gate:** **NOT `PRODUCTION READY`** (`PHYSICAL VALIDATION PENDING`, License/Signing Pending)

---

## 1. Security, Privacy & Permissions Boundary Audit

| Surface | Policy & Controls Implemented | Remaining Gate Before Release |
|---|---|---|
| **Android Permissions (`AndroidManifest.xml`)** | Only `INTERNET`, `ACCESS_NETWORK_STATE`, `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE`, `VIBRATE`, and `<queries>` for `com.limelight` / `com.limelight.debug`. `allowBackup="false"` enforced. | Publish user-facing Privacy & LAN Permission explanation sheet before Play/APK release. |
| **Android Keystore & Secrets** | `AndroidKeyStoreAesGcmCipher` (hardware/OS 256-bit AES-GCM) encrypts RSA-2048 client key + paired hosts (`NDV1`). `ClientIdentityMaterial.toString()` redacts `clientPrivateKeyPkcs8B64`. Zero plaintext credentials on disk. | Verify `StrongBox`/TEE fallback behavior on physical `Moto G34 5G` across app restart and Keystore invalidation. |
| **Windows Host Named Pipe IPC** | Current-user SID DACL (`D:(A;;GA;;;<USER_SID>)`), `PIPE_REJECT_REMOTE_CLIENTS`, strict command allowlist (`IpcCommand`), zero shell/exec forwarding. | Re-verify installer UAC elevation scope and standard-user pipe isolation on clean Windows 11 install. |
| **Log & Diagnostic Redaction** | Rust `redact_home_path`, TypeScript `redactDisplayText`, PowerShell `Redact-NexaDeskSensitiveText`, Android redacted `toString()`. | Add release-mode ProGuard/R8 log stripping verification (`isMinifyEnabled` currently `false` in debug/alpha config). |

---

## 2. Build Signing, Packaging & Vulnerability Hygiene

1. **Android Debug vs. Release Signing (`apps/android/app/build.gradle.kts`):**
   - Today's `app-debug.apk` uses standard Gradle debug signing only and **must not** be shipped as a production release.
   - Production requires an offline owner-held release keystore injected strictly via CI secrets/env at release time (never committed to Git), `isMinifyEnabled = true`, and R8 keep-rules validation against `SunshineCrypto` & XML/TLS APIs.
2. **Windows Installer Readiness (`apps/desktop/` & `crates/host-manager/`):**
   - Local release builds (`cargo build --release -p nexadesk-host-manager`, `npx tauri build --no-bundle`) compile cleanly on Windows 11.
   - MSI/NSIS installer packaging (`tauri.conf.json` currently `"bundle": { "active": false }`), Authenticode signing, and automatic `nexadesk-host-manager` upgrade/rollback handling remain Phase 7 deliverables.
3. **macOS Packaging & Signing (`apps/macos/`):**
   - **`BLOCKED`:** macOS frontend + `nexadesk-macos-client` release binary + `swiftc -typecheck` pass on `macos-latest` CI, but `.app`/`.dmg` bundling, Apple Developer ID code signing, notarization, and physical `ScreenCaptureKit` / `Accessibility` / `GCController` verification remain blocked without Apple hardware.
4. **Dependency Vulnerability Audit:**
   - Workspace dependencies are inventoried in `compliance/SBOM/nexadesk-workspace-sbom.json` (`549` components). Automated `cargo audit`, `npm audit --omit=dev`, and Gradle dependency-check gates should be enabled alongside Phase 7 release workflows (`cargo-audit` is not installed yet on local host).

---

## 3. Upgrade & Rollback Strategy

- **Vault Schema (`PersistentKeystoreVault`):** Header magic `NDV1`; future vault migrations must bump magic (`NDV2`) while keeping read fallback or clean forced re-pair migration without crashing `onCreate`.
- **Host Manager State (`OwnershipRegistry`):** Atomic write-and-rename state persistence prevents corrupt shutdown recovery and never kills unmanaged external `sunshine.exe` processes during upgrades/rollbacks.
- **Hardware Physical Prerequisite:** Production release tags remain blocked until `G-1..G-4`, `D-1..D-3`, `N-1`, `V-1`, and Moto G34 5G end-to-end streaming/audio/controller gates are physically signed off.
