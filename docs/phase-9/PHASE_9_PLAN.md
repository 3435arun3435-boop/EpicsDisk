# NexaDesk — Phase 9 Plan (`Engine Contracts and Baseline`)

**Branch:** `phase-9/engine-contracts`  
**Parent Commit:** `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c`  
**Scope:** Strictly Phase 9 engine contracts, architectural decision records (`ADR-0005`..`ADR-0007`), component/license inventory, CI workflow branch coverage, unit/contract tests, and repository reconciliation. *(Zero Phase 10+ runtime spawning of unapproved binaries; zero `sunshine.conf`, firewall, driver, or APK installation mutations.)*

---

## 1. Exact Source-File Change Plan

| File | Action | Purpose |
|---|---|---|
| `.github/workflows/ci-nexadesk.yml` | Modify | Add `"phase-9/**"` through `"phase-17/**"` to `push.branches` so CI executes automatically on phase branches. |
| `crates/host-manager/src/model.rs` | Modify | Add `EngineId::NexadeskNative` variant cleanly without breaking `Sunshine` / `NexadeskDesktop` / `Rustdesk`. |
| `crates/host-manager/src/contracts.rs` | Create | Typed `EngineCapabilities`, `EngineLifecycle` + deterministic transitions, `SessionState` + deterministic transitions, `EngineError` + `From<EngineError> for HostError`, `ProtocolVersion` / `ProtocolCompatibilityRange` / `negotiate_protocol_compatibility`, `ComponentDistributionBoundary`, `ComponentInventoryEntry`, and `nexadesk_component_catalog()`. |
| `crates/host-manager/src/adapters.rs` | Modify | Extend `EngineAdapter` with backwards-compatible defaulted methods (`capabilities`, `protocol_range`, `lifecycle`, `licensing_boundary`), implement overrides on `GamingSunshineAdapter` & `DesktopNexaAdapter`, and add `NativeStreamingEngineBoundary` enforcing license & binary verification gates. |
| `crates/host-manager/src/lib.rs` | Modify | Export `pub mod contracts;` and re-export Phase 9 contract types & adapters cleanly. |
| `crates/host-manager/tests/engine_contracts_tests.rs` | Create | Comprehensive unit & contract test suite covering valid/invalid lifecycle & session transitions, protocol semver negotiation/mismatch, capability profile bounds checks, `NativeStreamingEngineBoundary` license blocking, `GamingSunshineAdapter` compatibility parity, and component catalog honesty. |
| `docs/decisions/ADR-0005-hybrid-native-engine-contracts.md` | Create | Formalize single-app UX over hybrid engine contracts, lifecycle/session separation, and version negotiation. |
| `docs/decisions/ADR-0006-android-inprocess-decoder-roadmap.md` | Create | Reconcile current Intent handoff (`ADR-0004`) vs Phase 12 native `MediaCodec`/`AudioTrack` plan gated on GPL-3.0 sign-off. |
| `docs/decisions/ADR-0007-component-packaging-and-licensing.md` | Create | Reconcile `Cargo.toml` vs `Sunshine` (`GPL-3.0-only`), `moonlight-common-c` (`GPL-3.0`), `AGPL-3.0`, `Tailscale`, `VIIPER` vs `libvirtualhid`, and bundling blockers. |
| `docs/phase-9/PHASE_9_*.md` | Create | `BASELINE_RECONCILIATION`, `PLAN`, `IMPLEMENTATION_REPORT`, `TEST_EVIDENCE`, `SECURITY_REVIEW`, `DEPENDENCY_LICENSE_REVIEW`, `ACCEPTANCE`. |
| `docs/{MASTER_PROJECT_AUDIT.md,REMAINING_WORK_REGISTER.md}`, `DEVELOPMENT_STATUS.md`, `PROJECT_MASTER_STATUS.md`, `CHANGELOG.md` | Modify | Update with verified Phase 9 results while preserving historical phases and `production_ready = false`. |

---

## 2. Unit & Regression Test Plan

1. Verify every existing test suite (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, Desktop `npm test/build`, macOS `npm test/build`, Android `testDebugUnitTest assembleDebug`, `Run-NexaDesk-PesterSuite.ps1`, `Test-NexaDesk-GamingLauncher.ps1`, `Check-NexaDesk-ReleaseHygiene.ps1`, `generate_workspace_sbom.py --check`) passes with zero regressions.
2. Verify new `engine_contracts_tests.rs` assertions:
   - Valid lifecycle sequence (`Uninitialized -> Probing -> Stopped -> Starting -> Running -> Degraded -> Running -> Stopping -> Stopped`) and rejection of invalid transitions (`Stopped -> Running`, `Unsupported -> Starting`, `Failed -> Streaming` N/A).
   - Valid host `SessionState` flow (`Idle -> Authorizing -> AwaitingConsent -> Connecting -> Streaming -> Reconnecting -> Streaming -> Disconnecting -> Closed`) and strict security blocking (`Idle -> Streaming` forbidden, `Revoked -> Connecting` / `Revoked -> Streaming` forbidden, zero bypass).
   - Protocol version negotiation selects highest compatible overlap (`(1.0..=1.2)` vs `(1.1..=1.3)` -> `1.2.0`) and returns typed `EngineError::ProtocolMismatch` across major mismatches or disjoint minor ranges.
   - `EngineCapabilities::validate_requested_profile` rejects exceeding bitrate/FPS/resolution or HDR on SDR-only `DesktopNexaAdapter`.
   - `NativeStreamingEngineBoundary::start` fails safely with `ErrorCode::PermissionDenied` (`EngineError::LicenseBoundaryBlocked`) while GPL redistribution approval is `false`, and leaves `GamingSunshineAdapter` 100% functional as compatibility mode.
   - `nexadesk_component_catalog()` accurately classifies `Sunshine` (`SeparateProcessGpl`, `GPL-3.0-only`), `moonlight-common-c` (`BlockedPendingGplReview`, `GPL-3.0`), and rejects `libvirtualhid` (`excluded: true`).
