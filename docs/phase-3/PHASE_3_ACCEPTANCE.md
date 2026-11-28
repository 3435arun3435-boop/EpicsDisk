# Phase 3 Acceptance Checklist

**Current status (`2026-11-28`):** **STOPPED AT ENTRY GATE (`BLOCKED` — Phase 2 has not passed).** Read-only Windows preflight (`artifacts/phase-3/phase3-host-preflight-windows.txt`) and static Phase 3 specification staging completed; **native Phase 3 engine integration has NOT started**.

## Entry criteria
- [x] Phase 1 completion report reviewed (`docs/phase-1/PHASE_1_REPORT.md`).
- [x] Phase 2 report reviewed (`docs/phase-2/PHASE_2_REPORT.md` — status `IN PROGRESS / BLOCKED`).
- [ ] Phase 2 engine selection decision accepted (`PROVISIONAL / NOT FINALIZED` in `ENGINE_SELECTION_DECISION.md` & `ADR-0003`).
- [ ] Exact engine versions and commit SHAs verified by unmodified Phase 2 builds (SHAs cloned/audited, builds `BLOCKED`).
- [ ] License/provenance inventory complete (`compliance/THIRD_PARTY_LICENSE_AUDIT.md` & manifest SBOM done; binary SBOM/root license pending Phase 2 builds).
- [ ] Native Windows/Mac test machines available for claims made (Windows 11 host missing build toolchains/controller/Android device; Mac host unavailable).

## Common host manager (NOT STARTED — blocked at Phase 2 gate)
- [ ] State machine implemented and unit-tested.
- [ ] Capabilities manifest generated from runtime probes.
- [ ] Engine process launch/stop/health works.
- [ ] Crash cleanup/restart backoff works.
- [ ] IPC restricted and schema-validated.
- [ ] Active session indicator works.
- [ ] Emergency stop works and releases held input.

## Windows 11 host (NOT STARTED — blocked at Phase 2 gate)
- [ ] Desktop host starts using Phase 2-approved engine.
- [ ] Gaming host starts using Phase 2-approved engine.
- [ ] Actual session verified.
- [ ] Audio endpoint and capture status accurately reported.
- [ ] Display topology changes handled.
- [ ] No Session 0 dependency for desktop capture/control.
- [ ] No driver/service/firewall change without approval.

## macOS host (NOT RUN — environment unavailable & blocked at Phase 2 gate)
- [ ] Exact supported macOS version identified.
- [ ] Desktop host starts using Phase 2-approved engine.
- [ ] Gaming host starts where Phase 2 proved it.
- [ ] Screen Recording permission denied/granted states handled.
- [ ] Accessibility/Input Monitoring states handled.
- [ ] System audio feature-gated by OS/engine.
- [ ] Display changes handled.
- [ ] No TCC bypass or hidden daemon.

## Reporting (Gate-stop documentation complete; runtime evidence pending)
- [x] Host engine compatibility matrix updated (`HOST_ENGINE_COMPATIBILITY.md` — `BLOCKED`/`NOT RUN`).
- [x] Permission test results recorded (`HOST_PERMISSION_TEST_RESULTS.md` — `BLOCKED`/`NOT RUN`).
- [x] Session test results recorded (`HOST_SESSION_TEST_RESULTS.md` — `BLOCKED`/`NOT RUN`).
- [x] Sanitized preflight evidence saved in `artifacts/phase-3/phase3-host-preflight-windows.txt`.
- [x] `DEVELOPMENT_STATUS.md` and `CHANGELOG.md` updated.
- [x] Phase 3 gate report and Phase 3 report created (`PHASE_3_GATE_REPORT.md`, `PHASE_3_REPORT.md`).

## Exit decision
- [ ] PASS — all required target combinations verified.
- [ ] PARTIAL — some target combinations blocked/unsupported and clearly documented.
- [ ] FAIL — critical safety, integrity, lifecycle or session failures remain.
- [x] **STOPPED AT ENTRY GATE (NOT STARTED)** — Phase 2 builds, LAN streaming POCs, controller hardware tests, and final engine selection must pass before Phase 3 implementation begins.

Do not move to Phase 4 until Phase 2 passes, Phase 3 is implemented and verified, and the user reviews and accepts the Phase 3 exit decision.
