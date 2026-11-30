# NexaDesk — Phase 4 Acceptance Checklist

**Overall Gate Status:** **MILESTONE 2 SOFTWARE VERIFIED / PHYSICAL VALIDATION PENDING (`BLOCKED` on Apple Hardware)**  
**Note:** Phase 3 physical validation items (`G-1` = `INCONCLUSIVE`, `G-2..G-4`, `D-1..D-3`, `N-1`, `V-1`) remain tracked independently in [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](../phase-3/PHASE_3_GAMING_STABILITY_ACCEPTANCE.md).

---

## Automated Software & Protocol Criteria
- [x] `crates/client-core` unit & integration tests PASS (`4/4`: `SessionState` transitions, discovery validation, pairing expiry & HMAC verification, revocation, mode precedence, host contract ownership, reconnect/cleanup; `MockHostTransport` explicitly tagged simulated).
- [x] `apps/android` Kotlin unit & GameStream protocol integration tests PASS (`12/12` JUnit4 tests: discovery validation, 5-step PIN/RSA pairing, wrong PIN rejection, MITM cert swap block, AES-256-GCM persistent vault + tamper check, XXE XML block, native `ShortcutTrampoline` handoff & `/cancel` + `/unpair`, background/resume, hot-unplug zero-frame cleanup) & Gradle APK verified (`apps/android/app/build/outputs/apk/debug/app-debug.apk`, `17,372,783` bytes).
- [x] `apps/macos` frontend TypeScript tests/build (`3/3` Vitest + `vite build`) + shared Rust core tests (`1/1` in `nexadesk-macos-client`) PASS cleanly on Windows without Windows-only API leakage (`apps/macos/`), and CI false-success `|| true` removed (`swiftc` fixed with `import ApplicationServices`). *(Native macOS bundle remains `BLOCKED — Apple hardware unavailable`.)*
- [x] Zero regression in Phase 3 automated suites (`42/42` workspace Rust tests, `9/9` `apps/desktop` TS tests + build, `23/23` PowerShell tests).

## Physical Validation Criteria (`PHYSICAL VALIDATION PENDING` / `BLOCKED`)
- [ ] **Android (`Moto G34 5G`):** Onboarding, host discovery, real expiring pairing, Desktop Mode (`touch`/`trackpad`), Gaming Mode (`1080p @ 60fps`), audio/haptics honesty, reconnect & app background/resume (**`PHYSICAL VALIDATION PENDING`**).
- [ ] **macOS:** Native macOS build, `ScreenCaptureKit`/Cocoa lifecycle, and physical MacBook streaming (**`BLOCKED — Apple hardware unavailable`**).
