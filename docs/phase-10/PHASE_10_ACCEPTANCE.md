# NexaDesk Phase 10 Acceptance Criteria
## Smart Component Manager + Managed Windows Host Runtime

**Branch:** `phase-10/windows-native-runtime`
**Status:** Not yet implemented — planning baseline only.
**Project readiness:** `production_ready = false`.

## Gate A — Repository and architecture
- [ ] Phase 9 base commit and CI result reverified.
- [ ] Existing component catalog, Host Manager, process supervisor, Named Pipe IPC, Tauri commands, and current tests audited.
- [ ] ADR-0008 accepted or replaced with an evidence-based alternative.
- [ ] Component Manager and Host Manager responsibilities remain separate.
- [ ] New dependencies and license implications documented.
- [ ] No owner-controlled settings or devices modified.

## Gate B — Manifest and catalog
- [ ] Versioned typed manifest schema.
- [ ] Manifest signature verified before consuming URLs/metadata.
- [ ] Production trust root pinned via reviewed process; no production installs if missing.
- [ ] Component IDs restricted to catalog allowlist.
- [ ] OS, architecture, version, dependencies, expiry and downgrade policy validated.
- [ ] License/distribution boundary checked using existing Phase 9 catalog.
- [ ] Blocked GPL/AGPL/source-available/paid/driver packages cannot be installed.

## Gate C — Download and verification
- [ ] HTTPS only; certificate verification enabled.
- [ ] Host/origin allowlist and redirect allowlist enforced.
- [ ] Timeouts, cancellation, retries and maximum package size enforced.
- [ ] SHA-256 must match exactly.
- [ ] Authenticode publisher policy enforced for Windows executable payloads.
- [ ] Corrupt, truncated, oversized, expired, unsigned, tampered or downgraded packages rejected.
- [ ] No executable runs before every verification gate passes.

## Gate D — Safe transactional installation
- [ ] Default per-user installation path under a NexaDesk-owned directory.
- [ ] Private staging directory and safe archive extraction.
- [ ] Absolute paths, traversal, UNC/drive paths, links, reparse points, duplicate paths rejected.
- [ ] Concurrent install lock.
- [ ] Atomic promotion to versioned install directory.
- [ ] Previous known-good version retained until health check succeeds.
- [ ] Interrupted update recovers safely.
- [ ] Repair and rollback work.
- [ ] Uninstall preserves user data and removes only NexaDesk-owned files.

## Gate E — Managed Windows runtime
- [ ] Runtime runs in interactive user session by default.
- [ ] No default Session 0 service for desktop/media work.
- [ ] Runtime launches only verified catalogued binaries.
- [ ] Host Manager typed lifecycle contracts reused.
- [ ] Current-user SID ACL enforced on Named Pipe IPC.
- [ ] Allowlisted IPC commands only; no arbitrary shell execution.
- [ ] Start/stop/restart/health/cancel operations are deterministic.
- [ ] Restart policy bounded; crash loop reported and stopped.
- [ ] PID reuse and process ownership conflict protected.
- [ ] External/unmanaged Sunshine and unrelated processes never terminated.
- [ ] Shutdown timeout and orphan-process handling verified.

## Gate F — Desktop Setup Center
- [ ] Required/optional component inventory displayed from backend.
- [ ] Accurate states: unavailable, blocked, downloading, verifying, installing, installed, healthy, failed, cancelled, update available.
- [ ] Progress and error reasons are backend-derived.
- [ ] User consent requested before actions that modify the system.
- [ ] License-blocked components cannot be activated by UI.
- [ ] UI never displays success on button click alone.
- [ ] Retry, repair, update and rollback states tested.

## Gate G — Testing and CI
- [ ] All existing Phase 9 regression suites remain green.
- [ ] New unit and integration suites pass.
- [ ] Security/adversarial cases in `PHASE_10_TEST_PLAN.md` pass.
- [ ] Windows and macOS CI jobs complete successfully where applicable.
- [ ] Android and frontend CI remain green.
- [ ] Test commands, environment, exit codes, counts, logs and commit SHA recorded.
- [ ] Physical Windows verification recorded separately from CI/unit evidence.

## Gate H — Release boundary
- [ ] Root LICENSE decision remains owner-controlled.
- [ ] No unapproved GPL/AGPL upstream package redistribution.
- [ ] No Windows Service, firewall, route, driver, registry, GPU/HDR or phone mutation without explicit owner approval.
- [ ] Desktop production bundling remains disabled until signing/licensing gates close.
- [ ] SBOM/release hygiene remains accurate.
- [ ] `production_ready = false` until all project release gates close.

## Phase decision

- **PASS:** Every mandatory Phase 10 gate above is satisfied with evidence.
- **PASS WITH DOCUMENTED LIMITATIONS:** All implemented scope gates pass, but an explicitly separate physical or owner-controlled gate remains.
- **BLOCKED:** A mandatory prerequisite prevents safe implementation or verification.
- **FAIL:** A mandatory acceptance test fails or a safety/security invariant is violated.

A documentation-only commit is a planning deliverable, not Phase 10 implementation acceptance.
