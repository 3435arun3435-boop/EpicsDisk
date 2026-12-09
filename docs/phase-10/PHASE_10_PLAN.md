# NexaDesk Phase 10 Plan
## Smart Component Manager + Managed Windows Host Runtime

**Branch:** `phase-10/windows-native-runtime`
**Base commit:** `3301b16afcdc287e99df0842f35c43ac03ab332c`
**Priority:** Quality-first
**Delivery target:** 30-day engineering MVP milestone (target, not guarantee)
**Current implementation status:** Planning committed; Phase 10 code implementation not yet verified.

## 1. Objective

Deliver a NexaDesk-owned package lifecycle manager and managed per-user Windows runtime. The end-user experience is one NexaDesk application: Setup Center discovers required components, downloads only approved packages, verifies authenticity and integrity, installs them safely, and reports their real state. Host Manager separately supervises NexaDesk-owned runtime processes.

The Component Manager must not become a second process supervisor. The two responsibilities remain separate.

## 2. Current repository facts to preserve

- Phase 9 typed contracts exist in `crates/host-manager/src/contracts.rs`.
- `nexadesk_component_catalog()` and `ComponentDistributionBoundary` provide an existing component/licensing boundary; inspect and extend rather than duplicate them.
- `GamingSunshineAdapter` remains the compatibility adapter for an existing Sunshine process.
- Host Manager already has process ownership controls, restart policy, and Named Pipe IPC; inspect exact guarantees before adding behavior.
- Android currently has a Moonlight Intent handoff, not a proven in-process decoder.
- Desktop live capture remains gated / not implemented in the prior audit.
- `apps/desktop/src-tauri/tauri.conf.json` has `bundle.active: false`; do not enable production bundling in Phase 10.
- Root LICENSE and upstream GPL/AGPL distribution approvals remain unresolved. Keep the ADR-0007 gate active.
- CI workflow already includes `phase-10/**` push coverage.
- Phase 9 CI Run #48350780330 completed successfully on all 4 jobs.

## 3. Architecture

### Component Manager
Owns:
- Signed manifest parsing and schema validation.
- Component catalog and eligibility checks.
- HTTPS download, redirect/origin policy, cancellation, and size caps.
- SHA-256 and publisher/signature verification.
- Safe staging and archive validation.
- Transactional install/update/repair/rollback/uninstall.
- Installed-component inventory and health status.

Suggested boundary: create `crates/component-manager` if it remains a clean dependency boundary. It should depend on shared Phase 9 contracts and small audited utility crates only. If a new crate adds unnecessary coupling, document a smaller alternative in ADR-0008.

### Host Manager
Owns:
- Runtime lifecycle, health probes, process ownership.
- Bounded crash recovery and safe shutdown.
- Existing external process protection.
- SID-restricted local IPC.
- Mapping engine state to UI-visible status.

Prefer a per-user background runtime in the signed-in interactive session. Do not default to Session 0 Windows Service for desktop capture/media. A privileged service is a separate opt-in architecture requiring explicit approval and security review.

### Desktop Setup Center
Owns presentation and user interaction only:
- Required/optional component inventory.
- Install/update/repair/rollback actions.
- Real progress and terminal state from backend events.
- Error explanation and retry.
- No fake success status from a click or optimistic UI state.

### Android
No Android production bundling/decoder implementation is included in Phase 10. A separate feasibility spike can run in parallel without editing Phase 10-owned files. Phase 12 must deliver an in-process streaming experience; external app handoff does not meet the single-app requirement.

## 4. Package manifest contract

The proposed schema must version and validate:
- `schema_version`, manifest version, issue/expiry time, channel.
- Component ID/name/version and dependency constraints.
- OS, architecture, minimum supported NexaDesk version.
- HTTPS download URL and allowlisted origin.
- Exact expected size and SHA-256 digest.
- Signed manifest envelope and pinned trust-root key ID.
- Windows Authenticode publisher policy where executable payloads are present.
- SPDX license, distribution boundary, approval state, and notices/source references.
- Install scope, allowlisted destination policy, health-check ID, rollback compatibility.

Production installation remains disabled until a reviewed trust root is provisioned. Unsigned manifests and test keys are never accepted in production mode.

## 5. State model

Component states:
`Available`, `BlockedByLicense`, `Downloading`, `Downloaded`, `Verified`, `Staged`, `Installing`, `Installed`, `Healthy`, `UpdateAvailable`, `RepairRequired`, `RollingBack`, `Failed`, `Cancelled`, `Uninstalling`.

Transitions must be typed and deterministic. Illegal transitions return typed errors. Persist state atomically; a restart must recover or reconcile interrupted operations without trusting partial files.

## 6. Phase 10 slices

| Slice | Work | Exit evidence |
|---|---|---|
| P10.0 | Baseline audit, file ownership, threat model, ADR-0008 | Signed-off design and exact files |
| P10.1 | Typed manifest/catalog/state model | Unit tests and schema fixtures |
| P10.2 | HTTPS downloader and trust verification | Adversarial network/integrity tests |
| P10.3 | Safe staging, install, update, rollback | Transaction/recovery tests |
| P10.4 | Per-user runtime supervision and IPC | Process ownership/recovery tests |
| P10.5 | Desktop Setup Center | UI integration tests with backend states |
| P10.6 | Full regression/physical acceptance | CI and physical evidence report |

## 7. Suggested 30-day sequencing

- Days 1–3: audit existing code, confirm dependencies, ADR-0008, threat model, test matrix.
- Days 4–9: typed manifest, component catalog, state machine, dependency validation.
- Days 10–14: HTTPS downloader, signature/hash verification, cancellation, staging.
- Days 15–20: transactional install, health, update/repair/rollback, runtime lifecycle.
- Days 21–24: Tauri IPC and Setup Center.
- Days 25–27: regression, adversarial tests, clean Windows profile install.
- Days 28–30: physical smoke tests, issue correction, evidence and demo.

Parallel Android in-process decoder feasibility is a separate bounded spike. The full Windows-to-Android single-app Gaming MVP additionally requires Phase 11/12 implementation and approved upstream licensing. It must not be declared complete merely because the Setup Center works.

## 8. Explicit exclusions

Phase 10 does not authorize:
- Installing or redistributing Sunshine, Moonlight, Tailscale, AGPL/GPL upstream binaries, paid source-available products, or kernel drivers.
- Selecting the repository root license.
- Enabling `bundle.active`.
- Installing a Windows Service or creating scheduled tasks/registry autostart entries.
- Modifying firewall, routes, network profile, Sunshine configuration, GPU/HDR settings, drivers, or Android devices.
- Claiming native Android video decoding, live Desktop capture, WAN physical acceptance, or production readiness.

These remain separate, reviewed gates.

## 9. Quality and security targets

- Manifest signature validated before trusting its metadata.
- HTTPS only; strict origin and redirect allowlist.
- Size and timeout limits.
- SHA-256 exact match; Authenticode publisher verification for Windows executables.
- Archive traversal/link/reparse-point defenses.
- Atomic version promotion and rollback to previous known-good component.
- No arbitrary command execution or user-controlled executable paths.
- No secret-bearing logs.
- Existing managed/unmanaged process protections preserved.
- Uninstall preserves user-created data.
- `production_ready = false` until final release gates close.

## 10. Required Phase 10 documentation

- `PHASE_10_PLAN.md`
- `PHASE_10_MASTER_EXECUTION_PROMPT.md`
- `PHASE_10_TEST_PLAN.md`
- `PHASE_10_ACCEPTANCE.md`
- `PHASE_10_IMPLEMENTATION_REPORT.md` (create only after implementation begins)
- `PHASE_10_TEST_EVIDENCE.md` (record only tests actually run)
- `ADR-0008-component-manager-and-per-user-runtime.md`

## 11. Phase 10 completion decision

Phase 10 may be marked PASS only after component manager security and transactional install tests, managed runtime lifecycle tests, UI integration, full relevant CI, and required physical Windows verification pass. Documentation-only commits do not satisfy Phase 10 implementation acceptance.
