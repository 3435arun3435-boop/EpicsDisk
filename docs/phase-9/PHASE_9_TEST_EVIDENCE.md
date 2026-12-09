# NexaDesk — Phase 9 Test Evidence Report

**Date / Time:** `2026-12-09 22:04 IST` (`UTC+05:30`)  
**Branch:** `phase-9/engine-contracts`  
**Environment:** Windows 11 Pro (`10.0.22621`), `rustc/cargo 1.100.1`, Node `v24.20.0`, Python `3.12.10`, Android SDK / Gradle `9.7.1`, local live `sunshine.exe` (`PID 13380`), read-only Moto G34 ADB check untouched.

---

## 1. Automated Verification Matrix (All Run Post-Code Edit)

| Layer | Exact Command | Evidence Type | Exit Code | Actual Result |
|---|---|---|---|---|
| **Rust Format** | `cargo fmt --all -- --check` | Static / Workspace | `0` | **PASS** (zero diffs) |
| **Rust Clippy** | `cargo clippy --workspace --all-targets -- -D warnings` | Static / Workspace | `0` | **PASS** (0 warnings across all 6 crates) |
| **Rust Workspace Tests** | `cargo test --workspace` | Unit + Integration (Named Pipe / `rustls`) | `0` | **`72` passed, `0` failed, `0` ignored** (`client-core` 13, `control-plane` 9, `controller-core` 5, `desktop` 8, **`host-manager` 35 incl. `engine_contracts_tests` 5/5**, `macos-client` 2) |
| **PowerShell Pester** | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\windows\Run-NexaDesk-PesterSuite.ps1` | Unit + Dry-Run Soak | `0` | **`21` passed, `0` failed, `0` skipped** |
| **PowerShell Launcher** | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\windows\Test-NexaDesk-GamingLauncher.ps1` | Unit + Integration | `0` | **`52` passed, `0` failed** |
| **Desktop Frontend** | `cd apps\desktop && npm test && npm run build` | Unit (`node --test`) + Vite/TS | `0` | **`18` passed, `0` failed**; Vite bundle `307.11 kB` |
| **macOS Frontend** | `cd apps\macos && npm test && npm run build` | Unit (`node --test`) + Vite/TS | `0` | **`3` passed, `0` failed**; Vite bundle `222.12 kB` |
| **Android Client** | `cd apps\android && .\gradlew.bat testDebugUnitTest assembleDebug --no-daemon` | JUnit4 + Mock/Loopback TLS + APK Build | `0` | **`BUILD SUCCESSFUL`** (`testDebugUnitTest` + debug APK cleanly built) |
| **SBOM Reproducibility** | `python .\compliance\SBOM\generate_workspace_sbom.py --check` | Compliance | `0` | **`SBOM_CHECK_PASS: 583 components verified deterministically`** |
| **Release Hygiene** | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\windows\Check-NexaDesk-ReleaseHygiene.ps1` | Compliance / Secret Scan | `0` | **`RELEASE_HYGIENE_PASS components=583 license_policy=PENDING_OWNER_DECISION desktop_bundle_active=false`** |

---

## 2. Physical Hardware & CI Boundaries (Honesty Record)

- **Physical Phone / Apple / Driver Tests Executed in Phase 9:** **NONE** (`NOT_TESTED` — Moto G34 mobile data WAN run `OP-WAN-02..04` Phase 3–5, `PROP-02..04`, `D-1..D-3`, `V-1`, and Apple macOS HW remain open).
- **CI Trigger Update:** `.github/workflows/ci-nexadesk.yml` now includes `"phase-9/**"`..`"phase-17/**"` so GitHub Actions executes on Phase 9 push and records live runner results.
