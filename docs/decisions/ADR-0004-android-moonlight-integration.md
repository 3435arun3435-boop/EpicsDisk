# ADR-0004: Android Native Moonlight & Sunshine Integration Architecture (Phase 4 Milestone 2)

**Date:** 2026-11-30  
**Status:** Accepted (Milestone 2 Integration Boundary; Optional In-App JNI Deferred to Milestone 3+ Subject to GPL-3.0 Review)  
**Branch:** `phase-4/android-real-gaming-integration`

---

## 1. Context & Problem Statement

In Phase 4 Milestone 1 (`eb0f0b8`), `apps/android/` (`dev.nexadesk.client`) implemented Android `NsdManager`, controller probing, Compose UI, and unit-tested state machines, but pairing and host start actions in `MainActivity.kt` were diagnostic stubs using `InMemoryCredentialStorage` and never established a real Sunshine/GameStream connection.

Section 4 of Phase 4 Milestone 2 requires:
1. Real Android Gaming discovery, pairing, encrypted persistence, session telemetry, and live streaming.
2. Preserving native Android hardware `MediaCodec` video decoding, native `AudioTrack` low-latency audio, native USB OTG / Bluetooth gamepad input, and controller vibration without transporting high-rate video through any JS bridge.
3. Strict honesty (no synthetic stream active states, no unauthenticated remote-control servers, no undocumented fictional SDKs) and strict GPL-3.0 compliance.

---

## 2. Evaluated Options

### Option A — Direct In-Process Embedding of `moonlight-common-c` + `moonlight-android` Java/JNI Stack inside `apps/android/`
- **Investigation of `moonlight-stream/moonlight-android` (`b48494cb`):**
  - `moonlight-android` publishes **no official Maven/AAR SDK library**; its stream pipeline (`Game.java`, `MediaCodecDecoderRenderer.java`, `AndroidAudioRenderer.java`, `ControllerHandler.java`, and `moonlight-common-c` JNI bindings `MoonBridge`) is tightly coupled inside an application module licensed under **`GPL-3.0`**.
  - Direct embedding requires vendoring/compiling the CMake NDK stack (`moonlight-common-c`, `enet`, `libopus`, `OpenSSL`), adapting ~15,000+ lines of upstream `GPL-3.0` Java/C code, and relicensing the entire `apps/android` module under `GPL-3.0`.

### Option B — Real Clean-Room Sunshine/GameStream Protocol Client + Separate-Process Native Moonlight Engine Handoff (SELECTED)
1. **Clean-Room GameStream HTTP/HTTPS Client inside `apps/android/` (`SunshineProtocolClient` + `SunshineCrypto` + `AndroidKeystoreVault`):**
   - Implements the real documented GameStream HTTP (`47989`) / mutual-TLS HTTPS (`47984`) protocol directly in Kotlin over standard `java.net` / `javax.net.ssl` / `javax.crypto`:
     - Live host reachability probe & XML `/serverinfo` parsing (`hostname`, `uniqueid`, `HttpsPort`, `PairStatus`, `state`, `currentgame`, `appversion`, `MaxLumaPixelsHEVC`), plus latency measurement.
     - Genuine **5-step GameStream cryptographic pairing** (`getservercert` -> `clientchallenge` -> `serverchallengeresp` -> `clientpairingsecret` -> `pairchallenge`) using a client **RSA-2048 X.509 certificate + SHA256withRSA keypair**, client-generated **4-digit random PIN** (entered by the owner in Sunshine Web UI on host, preserving explicit host authorization), `AES-128-ECB` challenge encryption, and **pinned server SHA-256 X.509 certificate verification** (MITM protection).
     - **Persistent Android Keystore (`AndroidKeyStore` AES-256-GCM) Vault:** Stores client TLS keypair + trusted host records (`hostId`, `uniqueId`, `name`, `ip`, `httpPort`, `httpsPort`, pinned `serverCertDerB64` & `serverCertSha256`) encrypted at rest on device storage (zero plaintext secret persistence, zero credential logging).
     - Real HTTPS `/applist`, `/unpair?uniqueid=...` revocation, `/cancel?uniqueid=...` stream stop, and real `/serverinfo` state polling so `STARTING_GAMING -> GAMING_ACTIVE` **only occurs when the live host confirms `currentgame > 0` / `SUNSHINE_SERVER_BUSY`**.
2. **Native Streaming Execution via OS Intent Process Boundary (`MoonlightNativeBridge`):**
   - Queries Android `PackageManager` for installed native Moonlight Android (`com.limelight` or `com.limelight.debug`, GPL-3.0 binary already built/tested in Phase 2).
   - Launches `ShortcutTrampoline` with official extras (`UUID`, `Name`, `AppId`, `AppName`) or host view fallback when selected app is launched.
   - Preserves **100% native `MediaCodec` (`hevcDLowLat`), native `AudioTrack` (`Opus 48 kHz`), native `InputManager` / USB OTG / BT gamepad passthrough, and `VibratorManager` rumble** in an isolated process.
   - If Moonlight is absent on device, reports an honest actionable blocker diagnostic (`Moonlight Android not installed`) instead of launching a fake stream.

---

## 3. Licensing & Security Decision Rationale

1. **GPL-3.0 Integrity (`compliance/THIRD_PARTY_LICENSE_AUDIT.md`):** Invoking `com.limelight` / `com.limelight.debug` via standard Android OS `Intent` keeps GPL-3.0 code (`moonlight-android` + `moonlight-common-c`) cleanly in its own upstream APK process while NexaDesk (`dev.nexadesk.client`) speaks the documented GameStream network protocol over TCP/TLS, avoiding unintended license contamination while still preserving upstream attribution & notices in the app and docs.
2. **Host Authorization:** Pairing uses Sunshine's real PIN prompt on the Windows Host Web UI (`https://localhost:47990/pin`) — NexaDesk never installs an unauthenticated remote backdoor on Windows.
3. **Desktop Mode:** Stays cleanly gated (`CONDITIONAL_NOT_IMPLEMENTED`) in UI and controller logic until host HDR/WebRTC audio readiness closes.
4. **Upgrade Path:** Because streaming launch is abstracted behind `GamingStreamLauncher`, an optional GPL-3.0 in-app JNI `moonlight-common-c` module remains cleanly swappable in Phase 4 Milestone 3+ if desired.
