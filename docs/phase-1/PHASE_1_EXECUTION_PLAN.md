# Phase 1 — Foundation & Repository Governance

**Goal:** Establish a reliable source-of-truth repository and remove preventable uncertainty before integrating third-party engines.

## Scope

### In scope

- Project scaffold and developer documentation.
- Seven-phase roadmap and exit gates.
- Architecture baseline and engine boundaries.
- Upstream repository inventory and license-review plan.
- Platform support matrix and capability caveats.
- Device detection precedence.
- Controller discovery, Xbox/XInput compatibility, mapping and haptics specification.
- Git conventions, milestone and changelog policy.
- GitHub repository creation/push instructions.

### Out of scope

- Copying/vendorizing upstream source code.
- Claiming RustDesk/Sunshine/Moonlight is already integrated.
- Implementing screen capture, video streaming, remote input or file transfer.
- Claiming controller vibration works on untested device/OS combinations.
- Deploying a public relay or exposing remote-control ports.

## Deliverables created

- `README.md`
- `DEVELOPMENT_STATUS.md`
- `CHANGELOG.md`
- `UPSTREAMS.md`
- `docs/ROADMAP.md`
- `docs/architecture/FINAL_ARCHITECTURE.md`
- `controllers/CONTROLLER_AND_HAPTICS_SPEC.md`
- `docs/research/UPSTREAM_REPOSITORY_AUDIT.md`
- `compliance/LICENSE_POLICY.md`
- `docs/decisions/ADR-0001-hybrid-engine-architecture.md`
- `docs/decisions/ADR-0002-controller-abstraction.md`
- `docs/phase-1/PHASE_1_EXECUTION_PLAN.md`
- `docs/phase-1/PHASE_1_ACCEPTANCE.md`
- `docs/phase-1/PHASE_1_START_HERE.md`
- `docs/phase-1/PHASE_1_ANTIGRAVITY_TASK.md`
- `docs/phase-1/PHASE_1_REPORT.md`
- `docs/phase-1/GITHUB_SETUP.md`
- `docs/research/NEW_NEXADESK_NAME_COLLISION.md`
- `scripts/publish_to_github.ps1`

## Tasks

1. Create and initialize the `NexaDesk` Git repository.
2. Add initial architecture and governance documentation.
3. Record pinned upstream URLs and known licenses without vendoring code.
4. Review current upstream build instructions and platform support in Phase 2.
5. Define desktop and gaming engine adapter contracts.
6. Define controller lifecycle and haptic capability reporting.
7. Add repository issue/milestone template and document commit conventions.
8. Create a Phase 1 review commit and push to the GitHub remote.

## Git conventions

- Branches: `main`, `phase/1-foundation`, `phase/2-engine-poc`, etc.
- Commits: conventional style, e.g. `docs(phase-1): establish architecture baseline`.
- Do not commit secrets, signing keys, tokens, personal device identifiers or test credentials.
- Tag only after the phase acceptance checklist passes.

## Phase 1 completion gate

- Every deliverable exists and is internally consistent.
- No upstream source has been copied before license review.
- Project status lists actual completed and pending items accurately.
- Git repository contains an auditable initial history.
- GitHub remote push is verified, or explicitly remains pending due to an unavailable authenticated write path.
