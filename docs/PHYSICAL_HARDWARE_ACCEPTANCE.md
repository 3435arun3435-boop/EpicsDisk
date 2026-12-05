# NexaDesk Physical Hardware Acceptance & Open Owner Gates

**Date:** 2026-12-05  
**Repository:** `3435arun3435-boop/EpicsDisk`  
**Branch:** `phase-7/gaming-baseline-and-client-integration`  
**Overall Project Status:** `NOT PRODUCTION READY` (`production_ready = false`)

> [!NOTE]
> Automated software tests (Rust workspace, Control Plane TLS integration, Desktop UI/Tauri, Android JUnit4 + APK debug build, PowerShell Pester/Launcher, SBOM, Release Hygiene) do **NOT** substitute for physical gameplay, thermal, audio, controller, or Apple hardware runs. Unexecuted physical items remain explicitly marked below.

---

## 1. Gaming Streaming & Telemetry Gates (`G-1 .. G-4` + Proposals)

| Gate ID | Description | Current Status | Evidence / Blocker |
|---|---|---|---|
| **Baseline Run (`20261205-054041`)** | Initial Pre-Fix Gaming Soak (`1,034` samples / `17.2m`) | **PARTIAL / INTERRUPTED** | Ended early at `05:57:57 IST` by Windows OS restart (`System Event 1074`); exposed `tlou-i.exe` `100%` CPU + `9.77 GB` RAM pressure, `93.4%` VRAM peak, `4` `NvEnc` timeouts + Display `4125`, `6` Sunshine `Ping Timeout`s, and `sunshine.exe` crash (`0xc0000005`). |
| **G-1** | 5-min Controlled `tlou-i.exe` Gameplay Smoke | **`INCONCLUSIVE` / RE-RUN PENDING** | Earlier runs (`20261130-141612`, `20261203-054750`, `20261205-054041`) captured key root causes; formal controlled re-run with clean transport needed. |
| **Post-Fix 60-Min Baseline Re-Run** | Full 60-minute soak after `SW-BUG-01..03` fixes (`Start-NexaDesk-Gaming-SoakTest.ps1`) | **`NOT YET EXECUTED (PENDING OWNER RUN)`** | Owner to start collector before launch, use single clean transport (USB RNDIS with Wi-Fi off OR 2.4 GHz router Wi-Fi @ `6–8 Mbps`), and close background apps (`chrome.exe`, IDEs). |
| **G-2** | 20-min Stutter Regression Comparison (w/ Moonlight Android overlay stats) | **`PENDING OWNER RUN`** | Blocked on owner capturing Moonlight stats overlay (`FPS`, decode ms, network drops) + clean G-1/60m run. |
| **G-3 / G-4** | `2 × 30-min` Sustained Gameplay Repeats (`NvEnc` = 0, `Ping Timeout` = 0) | **`PENDING OWNER RUN`** | Blocked on G-2 & owner decision on `PROP-01..05`. |
| **PROP-01..05** | Single-transport route hygiene, `Auto HDR` off for `tlou-i.exe`, single-pass NVENC preset A/B, 6–8 Mbps 2.4 GHz bitrate cap, `30–45 FPS` game cap + pagefile headroom | **`PENDING OWNER APPROVAL`** | Strictly non-mutated in software (`docs/GAMING_RECOMMENDATIONS.md`); owner must approve/apply Windows/Sunshine/game settings. |

---

## 2. Desktop Mode, Network Failover & Virtual Gamepad Gates (`D-1..D-3`, `N-1`, `V-1`)

| Gate ID | Description | Current Status | Software / Unit Proof | Remaining Physical Requirement |
|---|---|---|---|---|
| **D-1** | Windows Physical HDR Monitor Toggle (`Use HDR` during `nexa-agent` capture) | **`PENDING OWNER RUN`** | `desktop_pipeline_tests.rs` (`SurfaceCacheKey` + tone-map unit tests PASS) | Toggle HDR live on Windows Display Settings and confirm no black/blank frames on Android viewer. |
| **D-2** | Audible Desktop Browser Audio E2E | **`PENDING OWNER RUN / BLOCKED ON UPSTREAM AUDIO`** | `AudioAudit` & WASAPI probe PASS; Phase 2 `VB-CABLE` `290 -> 57` drops verified | Upstream `<video muted>` browser viewer audio & 20-min sustained human audio listening test pending. |
| **D-3** | Android Mobile Touch & Relative Trackpad UX (`DesktopTouchController`) | **`PENDING OWNER RUN`** | `desktopInputController.test.ts` + Android `DesktopTouchAndControllerTest` PASS | Live Moto G34 multi-touch pointer drag, two-finger scroll/right-click, and focus-loss input reset test. |
| **N-1** | Live Offline Wi-Fi Drop → Failover / Reconnection Verification | **`PENDING OWNER RUN`** | `network_recovery_tests.rs` & Android/Desktop offline-recovery TLS integration tests PASS | Toggle router/Wi-Fi mid-session and verify `Reconnecting -> Connected` recovery without orphan processes. |
| **V-1** | Virtual Gamepad Production Path (`Alia5/VIIPER`) | **`PENDING OWNER APPROVAL`** | `VirtualGamepadMatrix` & `VIIPER` feasibility audit complete (`ViGEmBus v1.22.0` test driver stays EOL/TestOnly) | Owner approval to install/sign `VIIPER` driver and verify XInput/DualSense rumble & teardown. |

---

## 3. Moto G34 5G (`ZA222JHFMZ`), Controllers & Apple Hardware

| Area | Item | Current Status | Evidence / Action Needed |
|---|---|---|---|
| **Moto G34 5G (Android 15)** | APK Install & On-Device Runtime Verification (`dev.nexadesk.client`) | **`AWAITING OWNER APPROVAL`** | `Test-NexaDesk-Android-Physical.ps1` verified ADB device (`ZA222JHFMZ`) + APK SHA-256 (`com.limelight.debug` present; `dev.nexadesk.client` not installed). Requires `-ApproveInstall` from owner. |
| **Moto G34 5G** | Automated UI Flows (`Maestro` 6 flows) | **`PENDING TOOLING + OWNER RUN`** | 6 flows written; `maestro` CLI not installed on Windows host PATH. |
| **Moto G34 5G** | Thermal & Decode Long-Run (`< 43.0°C` skin threshold) | **`PENDING OWNER RUN`** | Verified `42.995°C` skin limit alert & `[hevcDLowLat_1021] Pending(0)` via ADB; needs post-fix 60-min check. |
| **Controllers (`PAD-01, 03, 04, 08, 09, 10`)** | Bluetooth Xbox, USB/BT PlayStation DualSense (gyro/triggers), Generic HID, Hot-Unplug All-Zero Cleanup | **`PENDING HARDWARE ACCESS`** | `PAD-02` (OTG Xbox 360 via `ViGEmBus`) and `PAD-07` (`SDL3` rumble probe) verified in Phase 2; remaining physical controllers not present on desk. |
| **macOS / Apple Hardware** | Apple Silicon / Intel Host & Client Runtime + Xcode Signing + Hardware Streaming | **`BLOCKED (APPLE HARDWARE UNAVAILABLE LOCALLY)`** | `apps/macos/` + `NexaDeskMacBridge.swift` compile cleanly on GitHub Actions `macos-latest` (`cargo` + `swiftc` + TS tests). Note: Owner mentioned experimenting with Antigravity on an external Mac; no Mac commits exist on remote `3435arun3435-boop/EpicsDisk` and no Apple runtime logs exist in this workspace. |
