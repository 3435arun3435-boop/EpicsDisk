# ADR-0006: Android In-Process Decoder Integration Roadmap (Phase 9 -> Phase 12)

- **Status:** Accepted Roadmap (Android Intent Handoff Active Today; Phase 12 In-Process JNI Gated on `ADR-0007`)
- **Date:** `2026-12-09`
- **Branch:** `phase-9/engine-contracts`
- **Extends:** `ADR-0004`

---

## 1. Verified Current Baseline (`apps/android/`)

1. Inspection of `apps/android/app/src/main/java/dev/nexadesk/client/streaming/MoonlightNativeBridge.kt` confirms that NexaDesk Android (`dev.nexadesk.client`) currently uses **`AndroidMoonlightLauncher`** implementing `GamingStreamLauncher`:
   - `probeEngine()` checks `PackageManager` for external `com.limelight` or `com.limelight.debug` (`v12.2` verified installed on Moto G34 5G during Phase 8 preflight).
   - `launchGameStream()` dispatches an Android OS `Intent` to `com.limelight.ShortcutTrampoline` with `UUID`, `Name`, `AppId`, and `AppName`.
   - When absent, it returns `StreamLaunchResult.EngineMissing`.
2. **Honesty Constraint:** `apps/android/` **does NOT yet contain an in-process C/JNI streaming video/audio decoder** (`MediaCodec`/`AudioTrack` pipeline inside `dev.nexadesk.client`). Claiming in-process decoding before Phase 12 implementation and Moto G34 runtime verification would be inaccurate.

## 2. Target Architecture for Phase 12 (`phase-12/android-inprocess-streaming`)

When `ADR-0007` owner licensing approval closes for Android `GPL-3.0`:
1. **Transport & Core Layer (`moonlight-common-c` + pinned `cgutman/enet`):**
   - Pin exact upstream commits (`moonlight-common-c` `874ac954` + its `MIT` `cgutman/enet` submodule — never substitute OS `libenet`).
   - Expose typed Kotlin/JNI boundaries without leaking raw unsafe pointers into UI/ViewModels.
2. **Hardware Decode & Audio Boundaries:**
   - `MediaCodecVideoDecoder`: probe Moto G34 / runtime device codec capabilities (HEVC/H.264/AV1), low-latency surface decode, and explicit error propagation on codec failure (no black-screen silent success).
   - `AudioTrackPlayback`: 48 kHz Opus decode with adaptive jitter resilience and `AudioManager` focus/interruption recovery.
   - `Controller & Haptics Bridge`: reuse verified `AndroidControllerBridge` + `VibratorManager` capability probing, preserving Android background/foreground and screen-lock cleanup.
3. **Compatibility Preservation:**
   - Retain `AndroidMoonlightLauncher` behind `GamingStreamLauncher` as an optional fallback compatibility backend even after Phase 12 enables built-in decoding.

## 3. Acceptance Gate

Phase 12 cannot be marked `PASS` until unit tests, APK NDK packaging checks, and physical **Moto G34 5G** validation without external `com.limelight` installed confirm real in-process video, audio, and input.
