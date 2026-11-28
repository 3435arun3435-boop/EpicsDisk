# Changelog

All notable NexaDesk changes are recorded here. Entries describe committed, reviewable changes only.

## [Unreleased]

### Added — 2026-11-28 (Phase 3 gate check & static host contracts)
- Checked mandatory Phase 1/2 entry gate for Phase 3 and stopped native engine integration cleanly because Phase 2 remains `IN PROGRESS / BLOCKED`.
- Staged static Phase 3 specifications, host capability JSON schema (`docs/phase-3/PHASE_3_HOST_CAPABILITY_SCHEMA.json`), permission matrix, lifecycle/IPC contract, host platform READMEs (`platform/windows/host/README.md`, `platform/macos/host/README.md`), and read-only preflight scripts (`scripts/phase3_host_preflight.ps1`, `scripts/phase3_host_preflight.sh`).
- Executed `scripts/phase3_host_preflight.ps1` and archived sanitized output in `artifacts/phase-3/phase3-host-preflight-windows.txt`.
- Added `docs/phase-3/PHASE_3_GATE_REPORT.md`, `HOST_PERMISSION_TEST_RESULTS.md`, `HOST_SESSION_TEST_RESULTS.md`, and `PHASE_3_REPORT.md`; updated `HOST_ENGINE_COMPATIBILITY.md`, `PHASE_3_ACCEPTANCE.md`, `README.md`, and `DEVELOPMENT_STATUS.md`.

### Added — 2026-11-28 (Phase 2 upstream audit & evidence records)
- Generated Windows 11 preflight record (`artifacts/phase-2/phase2-preflight.txt`, gitignored) and cloned all 7 upstream repositories unmodified into `.phase2-work/upstream/` (gitignored).
- Added `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/README.md`, `compliance/SBOM/generate_upstream_sbom.py`, and `compliance/SBOM/upstream-manifests-inventory.json`.
- Added `docs/phase-2/UPSTREAM_BUILD_LOG.md`, `docs/phase-2/ENGINE_COMPATIBILITY_REPORT.md`, `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md`, `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/phase-2/PHASE_2_REPORT.md`, and `docs/decisions/ADR-0003-engine-selection.md` (Proposed/Provisional).
- Populated `docs/phase-2/ENGINE_POC_MATRIX.md`, `docs/phase-2/PHASE_2_ACCEPTANCE.md`, `UPSTREAMS.md`, and `DEVELOPMENT_STATUS.md` with exact audited commit SHAs, Sunshine `Virtual HID Broker` vs. EOL `ViGEmBus` source findings, SDL3 `SDL_xinputjoystick.c` vs. HIDAPI findings, and honest `BLOCKED` / `NOT RUN` build/hardware gates.

### Added — 2026-11-28 (Phase 2 starter kit)
- Added Phase 2 start guide, Antigravity execution task, engine POC matrix, controller/haptics test plan, upstream build log template, Phase 2 acceptance checklist, and non-invasive Windows preflight script (`scripts/phase2_preflight.ps1`).
- Updated `.gitignore` to exclude `.phase2-work/` and generated `artifacts/phase-2/` outputs.

### Added — 2026-11-28 (Phase 1)
- Initial seven-phase roadmap and project scaffold.
- Hybrid desktop/gaming architecture baseline.
- Initial upstream repository and license inventory.
- Automatic device detection and mode-precedence specification.
- Controller discovery, Xbox/XInput compatibility, mapping, dead-zone, and haptics specification.
- Phase 1 plan, acceptance checklist, Windows setup guide, Antigravity task prompt, and `docs/phase-1/PHASE_1_REPORT.md`.

### Changed — 2026-11-28
- Aligned `ADR-0001`, `FINAL_ARCHITECTURE.md`, `UPSTREAMS.md`, `engines/README.md`, `docs/phase-3/README.md`, and `docs/phase-6/README.md` on the Phase 2 RustDesk vs. `dollarkillerx/NexaDesk` desktop-engine evaluation.
- Verified upstream repository canonical URLs (including `SunshineStream/Sunshine`), commit SHAs, release tags, build requirements, and license/notice files in `docs/research/UPSTREAM_REPOSITORY_AUDIT.md` and `compliance/LICENSE_POLICY.md`.
- Updated `controllers/CONTROLLER_AND_HAPTICS_SPEC.md` with dead-zone/calibration rules, SDL3/Moonlight capability details, and verified Sunshine `Virtual HID Broker` vs. EOL `ViGEmBus` host driver findings.
- Updated `DEVELOPMENT_STATUS.md`, `README.md`, `docs/phase-1/PHASE_1_EXECUTION_PLAN.md`, and `docs/phase-1/PHASE_1_ACCEPTANCE.md` with Phase 1 audit results and exact GitHub CLI publication status.

### Pending
- GitHub CLI installation/authentication and remote repository creation/push (`nexadesk-personal-control`).
- Phase 2 upstream build and integration proof-of-concepts.
