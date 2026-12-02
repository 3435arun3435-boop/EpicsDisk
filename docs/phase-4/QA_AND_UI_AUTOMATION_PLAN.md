# NexaDesk — QA & UI Automation Plan (Android Maestro & Desktop WebdriverIO)

**Date:** 2026-12-03  
**Branch:** `phase-4/android-real-gaming-integration`

---

## 1. Android UI Automation — Maestro (`apps/android/.maestro/`)

- **Root Compose Enablement:** `NexaDeskClientApp` in [NexaDeskAppScreens.kt](../../apps/android/app/src/main/java/dev/nexadesk/client/ui/NexaDeskAppScreens.kt) sets `Modifier.semantics { testTagsAsResourceId = true }` on root `Scaffold` (`@OptIn(ExperimentalComposeUiApi::class)`) so every `Modifier.testTag(...)` is exposed to Maestro via Android `resource-id`.
- **Implemented Flows (`apps/android/.maestro/`):**
  1. `01_app_launch_and_navigation.yaml` — Cold launch (`DISCONNECTED`), bottom-bar navigation across `Hosts`, `Dashboard`, `Desktop`, `Gaming`, `Gamepad`, disabled `Desktop (Gated)` & `Start NexaDesk` check.
  2. `02_manual_ip_validation_and_error_states.yaml` — Offline client-side rejection of `0.0.0.0`, `127.0.0.1`, `8.8.8.8`, and honest `OFFLINE` probe state on unreachable `10.255.255.254` (pair button stays disabled).
  3. `03_host_discovery_and_manual_probe.yaml` — LAN NSD scan + manual probe against `HOST_IP` (defaults to `10.0.2.2` RFC1918 Android Emulator loopback alias).
  4. `04_pairing_pin_ui_and_wrong_pin_error.yaml` — PIN banner visibility, 4-digit PIN format assertion, transition to `READY` or `ERROR`.
  5. `05_session_status_and_moonlight_missing_error.yaml` — Verifies honest `Moonlight NOT INSTALLED` gating (must remain `READY`, never faking `GAMING_ACTIVE`) or transition into `STARTING_GAMING`/`GAMING_ACTIVE`.
  6. `06_disconnect_reconnect_and_revoke.yaml` — Background/resume (`onPause`/`onResume`), Disconnect, reconnect from encrypted `PersistentKeystoreVault`, and `/unpair` credential revocation.
- **Honesty Boundary:** Maestro validates UI state, validation, persistence, and `ShortcutTrampoline` Intent dispatch **only**. Live NVENC/MediaCodec video, Opus audio, USB OTG/BT controller polling, and hardware rumble still require physical `Moto G34 5G` + Windows 11 GTX 1650 validation (`PHASE_4_MILESTONE_2_REPORT.md` Section 6).

---

## 2. Desktop Tauri UI E2E Evaluation — `@wdio/tauri-service` (`apps/desktop/`)

### Existing Unit Suites (Preserved Unchanged)
- `apps/desktop/`: `node --experimental-strip-types --test src/utils/statusHelpers.test.ts src/utils/desktopInputController.test.ts` (**9/9 PASS**)
- `apps/macos/`: `node --experimental-strip-types --test src/utils/macClientState.test.ts` (**3/3 PASS**)

### Feasibility Assessment
1. **Windows (`windows-latest` / Windows 11): Feasible (`tauri-driver` + `msedgedriver.exe` + WebdriverIO)**
   - **Prerequisites:** `cargo install tauri-driver --locked`, `msedgedriver.exe` matching the runner's installed Edge WebView2 runtime, and pre-built `nexadesk-desktop.exe`.
   - **Critical Lifecycle Hazard (`apps/desktop/src-tauri/src/lib.rs:163-170`):** `WindowEvent::CloseRequested` hides the Tauri window to the system tray (`api.prevent_close(); window.hide();`). Automated WDIO teardown MUST terminate `nexadesk-desktop.exe` (or use an explicit test env exit hook such as `NEXADESK_EXIT_ON_CLOSE=1` in debug/test runs) so test runners do not hang.
   - **Isolation Rule:** Keep any WDIO configuration (`e2e/wdio.conf.ts`, `e2e/tsconfig.json`, specs) **outside** `apps/desktop/src/` (since `apps/desktop/tsconfig.json` includes `["src"]`) so Mocha/@wdio global types never break `npm test` (`9/9`) or `npm run build` (`tsc --noEmit && vite build`). Add `data-testid` attributes to navigation tabs and host control actions before authoring specs.
2. **macOS (`macos-latest`): NOT Supported by `tauri-driver`**
   - Official `tauri-driver` does **not** support macOS `WKWebView`. Additionally, `apps/desktop` is Windows-only (`WindowsPipeTransport`) and `apps/macos/src-tauri` is currently an `rlib` crate without a runnable `.app` bundle.
   - Cross-platform frontend regression on non-Windows hosts should use Playwright/WDIO against `vite preview` with a mocked `__TAURI_INTERNALS__` stub (explicitly labeled **UI-only / mocked IPC**).

---

## 3. Remaining Code & Test Gaps Tracked for Future Slices

1. **`crates/client-core/src/bridge.rs`:** Only implements `MockHostTransport` (`is_simulated() == true`); real Named Pipe / LAN client-core transport remains to be added after Phase 3 `G-1` / physical Android gaming gates pass.
2. **Android Instrumented (`androidTest`):** Real `AndroidKeyStoreAesGcmCipher`, `AndroidNsdHostBrowser` mDNS/MulticastLock, `AndroidControllerBridge` hardware rumble / API 31+ gyro sensors, and `RealSunshineHttpTransport` TLS pinning tests require Android Emulator or physical `Moto G34 5G` execution.
3. **Host Tauri & macOS Native Runtime:** Tray menu (`tray.rs`), `nexadesk://` events, and Swift/Cocoa FFI (`NexaDeskMacBridge.swift`) lack automated runtime integration tests (`macOS` physical hardware remains `BLOCKED`).
