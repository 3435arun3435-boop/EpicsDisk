# NexaDesk 30-Day MVP Execution Plan
## Quality-First Hybrid Native Delivery

**Planning start:** After Phase 9 CI verification.
**Target:** Demonstrable Smart Installer + Managed Windows Runtime, with a single-app Windows-to-Android Gaming vertical slice as a stretch target.
**This is a schedule target, not a delivery guarantee.**

## MVP definition

Minimum useful product outcome:
1. NexaDesk Windows app opens a Setup Center.
2. Setup Center reads an authenticated component catalog and shows required/optional/blocked packages.
3. NexaDesk downloads, verifies, stages and installs an approved first-party test/runtime package.
4. Component inventory persists across app restarts.
5. NexaDesk starts and monitors its per-user runtime safely.
6. User can see real install/runtime health and actionable errors.
7. Existing process ownership and local connectivity behavior do not regress.

The stronger gaming MVP additionally requires a working in-app Android stream path. An external Moonlight Intent handoff is a compatibility mode only and does not satisfy the single-app target.

## Weekly execution

| Window | Primary focus | Deliverable |
|---|---|---|
| Days 1–3 | P10.0 audit, ADR-0008, manifest/security design | Approved file plan, threat model, contracts |
| Days 4–9 | P10.1 component schema/catalog/state machine | Typed manifest and validation tests |
| Days 10–14 | P10.2 secure downloader and verification | Authenticated test package downloaded and verified |
| Days 15–20 | P10.3 transactional installer; P10.4 runtime lifecycle | Install/health/update/rollback; managed per-user runtime |
| Days 21–24 | P10.5 Desktop Setup Center | Backend-driven component and runtime status UI |
| Days 25–27 | Regression, security and recovery tests | CI evidence and clean-profile test |
| Days 28–30 | Physical Windows verification, fixes, demo | MVP report with honest PASS/BLOCKED decisions |

## Parallel tracks

- Track W (Windows): component manager, Host Manager runtime, Tauri IPC/Setup Center.
- Track A (Android feasibility only): inspect current decoder options, license obligations, build integration and physical codec capability; no Phase 10 file ownership.
- Track Q (Quality): manifest/download attack tests, process-ownership regression, SBOM and CI review.
- Integrator: owns Phase 9 contracts, interface definitions, branch integration and final release decision.

Use strict file ownership. No two agents edit the same file simultaneously.

## Day-5 decision gate

Confirm:
- Whether root license decision permits the intended upstream client/server distribution.
- Which native streaming implementation is technically viable on target hardware.
- Whether the Android in-process client can be integrated without violating ADR-0007.
- Whether a 30-day single-app Gaming MVP remains feasible.

If blocked, keep Smart Installer/Windows Runtime MVP moving and report the native streaming blocker. Never silently fall back to a separate app and describe it as single-app.

## Daily operating rhythm

1. Start from a verified clean branch.
2. Assign one bounded task per agent with exact file ownership.
3. Require failing test first for code changes.
4. Integrate at least one small verified vertical slice daily where feasible.
5. Run relevant local tests and CI.
6. Review diff, license, security and generated artifacts.
7. Commit and push only after evidence is captured.
8. Update the remaining-work register and report blockers.

## End-of-month decision

- **MVP DEMONSTRATED:** all defined MVP outcomes physically verified on Windows; single-app streaming is reported separately and must be physically verified on Android.
- **MVP WITH LIMITATIONS:** installer/runtime works, but native streaming or an owner approval remains blocked.
- **NOT DEMONSTRATED:** mandatory component lifecycle, security, install, runtime or physical tests fail.

No percentage-complete estimate may replace the gate-by-gate evidence.
