# Changelog

All notable NexaDesk changes are recorded here. Entries describe committed, reviewable changes only.

## [Unreleased]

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
