# NexaDesk Phase 10 — Master Execution Prompt
## Smart Component Manager + Managed Windows Host Runtime
### Hybrid Native | Quality-First | 30-Day MVP Target

You are the Principal Rust/Windows Engineer, Software Architect, Security Engineer, Desktop Integration Engineer, QA Lead, and GitHub Maintainer for NexaDesk.

Your assignment is to execute Phase 10 in the existing repository. This is an implementation task, not a design-only exercise. Inspect the actual source, implement small vertical slices, run the existing and new tests, update evidence, and commit only verified changes.

## 1. Verified starting point

Repository: `3435arun3435-boop/EpicsDisk`

Phase 10 branch: `phase-10/windows-native-runtime`

Required base commit: `3301b16afcdc287e99df0842f35c43ac03ab332c`

Phase 9 CI: [Run #48350780330](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48350780330) — all four jobs completed successfully (Android, Windows Rust, macOS Rust, Frontend).

Before editing, verify the live branch HEAD, clean/dirty working tree, recent commits, origin sync, and current Actions status. Never assume this document's baseline is still the current HEAD.

Read and obey:
- `.agents/skills/nexadesk-project-guardrails/SKILL.md`
- `.agents/skills/test-driven-development/SKILL.md`
- `.agents/skills/incremental-implementation/SKILL.md`
- `.agents/skills/security-and-hardening/SKILL.md`
- `.agents/skills/code-review-and-quality/SKILL.md`
- `docs/decisions/ADR-0005-hybrid-native-engine-contracts.md`
- `docs/decisions/ADR-0006-android-inprocess-decoder-roadmap.md`
- `docs/decisions/ADR-0007-component-packaging-and-licensing.md`
- `docs/phase-9/PHASE_9_ACCEPTANCE.md`
- `docs/MASTER_PROJECT_AUDIT.md`
- `docs/REMAINING_WORK_REGISTER.md`

If any listed path differs, discover the actual path from the repository tree. Do not create duplicate documents to compensate for a path typo.

## 2. Owner-approved product direction

Architecture: HYBRID NATIVE.
Priority: QUALITY.
Product experience: a Windows user installs NexaDesk, opens its Setup Center, selects or confirms required components, and NexaDesk downloads, verifies, installs, updates, monitors, and repairs those components. The user should not need to manually discover, configure, and launch separate Sunshine, Moonlight, or Tailscale applications.

This is a single NexaDesk user experience, not a requirement to rewrite every upstream media engine from scratch. Components may run as separate managed processes when this is safer and license-compatible. Android's final target is an in-app streaming experience, not an external Moonlight Intent handoff.

Do not describe a package as bundled, integrated, installed, or ready until the repository and runtime evidence prove it.

## 3. Phase 10 objective

Deliver two independently testable capabilities:

A. Smart Component Manager:
- Read a versioned, signed component manifest.
- Show required, optional, installed, available, blocked, and update-needed components.
- Download approved packages over HTTPS from allowlisted origins.
- Verify manifest signature, package SHA-256, expected size, platform, architecture, version, publisher/signature, and license eligibility.
- Stage and install atomically into a least-privilege per-user location.
- Track installed versions and health.
- Support safe repair, update, rollback, and uninstall without deleting user data.
- Never execute an arbitrary URL, path, command, script, or package supplied by untrusted input.

B. Managed Windows Host Runtime:
- Reuse Phase 9 typed engine contracts and existing Host Manager process ownership protections.
- Manage only NexaDesk-owned runtime processes.
- Provide bounded start/stop/restart/health operations and crash recovery.
- Preserve existing external Sunshine compatibility behavior.
- Provide authenticated, SID-restricted local IPC to the NexaDesk UI.
- Run media/capture processes in the interactive user session by default.

## 4. Critical Windows architecture decision

Do NOT default to a Windows Service for screen capture, desktop interaction, or interactive media. Windows services run in Session 0 and are not a suitable default location for an interactive user's desktop capture and UI-bound media pipeline.

Default to a per-user background runtime started for the signed-in user, with least privilege and explicit lifecycle ownership. Consider a privileged Windows Service only if a documented requirement proves it necessary, and only after a separate security review and explicit owner approval. Do not add a service, scheduled task, firewall rule, registry run key, driver, or elevation requirement as a convenience shortcut.

Keep the component package installer separate from the runtime process supervisor:
- Component Manager owns manifests, download, integrity, staging, installation, update, rollback, and installed-component metadata.
- Host Manager owns runtime process lifecycle, session state, process ownership, and engine health.
- Desktop UI owns user interaction and displays backend-reported state; UI clicks alone must never imply installation or connection success.

Prefer a small dedicated `crates/component-manager` crate if inspection confirms a clean dependency boundary. Otherwise propose a narrow module boundary with an ADR update. Do not duplicate existing Host Manager responsibilities or add dependencies without a documented need and license review.

## 5. Component manifest and trust policy

Design a versioned manifest with at least:
- schema_version and manifest_version
- release channel
- component_id and display name
- component version
- target OS and architecture
- package HTTPS URL and allowed origin
- expected byte size and SHA-256
- signed manifest metadata / signature envelope
- trusted publisher identity or Authenticode policy where applicable
- dependency IDs and version constraints
- minimum/maximum NexaDesk host version
- SPDX license identifier and distribution boundary
- license approval state
- install scope and allowlisted destination policy
- health-check identifier and rollback compatibility

Manifest signature verification must happen before trusting package URLs or metadata. A production signing public key must be pinned through a reviewed trust-root process. Test-only keys/fixtures are permitted in tests only. If the production trust root is not configured, production installation must remain blocked; never silently accept an unsigned manifest.

Only catalogued component IDs may be installed. Reject unknown components, non-HTTPS URLs, disallowed hosts, unsafe redirects, downgrade attacks, expired manifests, unexpected size, hash mismatch, invalid signatures, invalid publisher signatures, unsupported OS/architecture, and components whose license gate is blocked.

Never bundle or redistribute Sunshine, Moonlight, Tailscale, GPL, AGPL, source-available, paid, or driver components during Phase 10 unless their exact redistribution approval and compliance artifacts have been explicitly completed. In particular preserve the Phase 9 ADR-0007 gate and `production_ready = false`. Do not add a root LICENSE or change the declared license on your own.

## 6. Installation security and reliability

- Use HTTPS with normal certificate validation; do not disable TLS checks.
- Enforce origin allowlists and strict redirect policy.
- Stream downloads with hard size limits and cancellation.
- Hash while downloading or before promotion; compare exact expected SHA-256.
- Verify Authenticode/publisher trust for Windows executable payloads.
- Reject archive path traversal, absolute paths, drive paths, UNC paths, symlinks, hardlinks, reparse points, duplicate paths, and unexpected files.
- Stage under a private NexaDesk-owned directory; validate every extracted path remains under the staging root.
- Use atomic promotion/version directory switching; preserve the previous known-good version.
- Use an install lock to prevent concurrent installs/updates.
- Recover safely from process termination, partial downloads, low disk space, and interrupted update.
- Store state atomically and do not store secrets or private keys.
- Keep logs sanitized; never log tokens, pairing PINs, private keys, or credentials.
- Do not use shell interpolation or arbitrary command strings. Launch only fixed, allowlisted executables with validated arguments.
- Preserve user data during update, repair, rollback, and uninstall.

## 7. Phase 10 implementation slices

P10.0 — Baseline audit and design:
- Verify branch, commit, clean tree, existing process supervisor, Named Pipe IPC, component catalog, Tauri IPC, installer state, workflows, dependencies, and license policy.
- Produce exact source-file plan and ADR-0008.
- Write failing tests before implementation.

P10.1 — Manifest and component model:
- Typed manifest schema and validation.
- Component IDs, platform/architecture, versions, dependency graph, distribution boundary, install states.
- Reject invalid, cyclic, unsupported, expired, or license-blocked entries.

P10.2 — Secure downloader and verifier:
- HTTPS allowlist, redirect validation, timeout, cancellation, maximum size, SHA-256, manifest signature verification, Authenticode policy.
- Mock transport and deterministic test fixtures.
- Do not download or execute third-party production components.

P10.3 — Transactional installer:
- Private staging, safe archive validation, atomic install, install lock, durable state, health checks, rollback, repair, uninstall.
- Preserve user data and prior known-good version.

P10.4 — Managed per-user runtime:
- Reuse Host Manager contracts.
- Add runtime supervisor behavior only where missing.
- Bound retries and backoff.
- Verify binary identity before launch.
- Reuse Named Pipe IPC with current-user SID DACL; add only allowlisted commands.
- Protect unmanaged Sunshine and all unrelated processes.

P10.5 — Desktop Setup Center:
- Add an honest UI for component inventory, status, download progress, verification, install, repair, update, rollback, error, retry, and details.
- UI must consume backend state.
- Disable actions when licensing/consent/trust prerequisites are not satisfied.
- Do not enable Tauri production bundling while the root license/signing gate remains open.

P10.6 — Integration and acceptance:
- Unit, integration, security, regression, build, CI, and physical smoke tests.
- Update the Phase 10 report and remaining-work register with real evidence.

## 8. Parallel AI agent boundaries

Parallel agents may work only on disjoint ownership areas. The integrator owns interfaces and final merge.

- Agent A — Component Manager core: manifest, downloader, verifier, installer, unit tests. Own only the agreed component-manager crate/files.
- Agent B — Windows runtime: inspect existing Host Manager and implement missing supervisor behavior. Own only agreed Host Manager runtime files/tests.
- Agent C — Desktop Setup Center: UI and typed IPC client only. Do not invent backend commands or write backend-owned files.
- Agent D — QA/security: test plans, adversarial cases, license checks, review findings. Do not make production code edits without explicit assignment.
- Integrator — API contracts, branch coordination, conflict resolution, integration tests, final review, commit and GitHub status.

Before parallel execution, publish file ownership and interface contracts. Do not have multiple agents edit the same file concurrently. Integrate small commits frequently.

## 9. 30-day MVP target

The first 30 days are an aggressive engineering target, not a release guarantee:
- Days 1–3: source audit, ADR-0008, contracts and threat model.
- Days 4–9: component model, signed manifest schema, validation.
- Days 10–14: secure downloader, integrity verification, staging.
- Days 15–20: transactional install, health, update and rollback.
- Days 21–24: Windows runtime integration and Setup Center UI.
- Days 25–27: full regression, adversarial tests, package fixtures and clean-profile installation.
- Days 28–30: physical Windows verification, evidence, bug fixes and demo.

In parallel, an Android engineer may run a bounded in-process decoder feasibility spike for the 30-day Gaming MVP, but may not modify Phase 10-owned files. Phase 11/12 work starts only against agreed contracts and legal approval. The single-app gaming objective is not achieved by an external Moonlight Intent handoff. If GPL/AGPL distribution approval or native decoder integration is unresolved, report the blocker honestly and do not label the complete single-app gaming MVP as done.

## 10. Required tests

At minimum cover:
- Valid and malformed manifest.
- Invalid/expired signature and unknown signing key.
- HTTP URL, disallowed host, redirect to disallowed host, oversized package.
- SHA mismatch and truncated/corrupt download.
- Unsupported platform/architecture and incompatible version.
- License-blocked component.
- Dependency cycle and missing dependency.
- Zip-slip, absolute path, drive/UNC path, symlink, hardlink, reparse-point and duplicate-entry attacks.
- Concurrent install lock.
- Interrupted download and interrupted install.
- Atomic promotion and rollback to previous known-good version.
- Health check failure and repair.
- Uninstall preserving user data.
- Unmanaged Sunshine protection, PID reuse, process ownership conflict.
- Bounded restart, timeout, graceful stop, orphan-process recovery.
- Named Pipe SID authorization and rejected unauthorized requests.
- UI state follows backend state, including failed/cancelled/blocked states.

Run existing repository checks using the exact commands found in project scripts/workflows. Do not weaken or skip tests to obtain green CI.

## 11. Mandatory Git and reporting rules

- Do not modify `main`, Phase 2 frozen refs, historical evidence, or Phase 8/9 branches.
- Do not force-push, reset, delete branches, or overwrite user changes.
- Work only on `phase-10/windows-native-runtime` unless the owner explicitly authorizes another branch.
- Do not commit secrets, signing keys, tokens, local device identifiers, or private logs.
- Do not install packages onto the owner's PC/phone, change firewall/network/service/registry/driver settings, or alter Sunshine configuration without explicit approval.
- Keep the change set small, tested, and reviewable.
- Commit only after local checks pass; push only when the branch is verified and permissions allow it.
- Do not create or merge a PR unless asked or the established project workflow requires it.
- Keep `production_ready = false`.

For every cycle report:
1. Branch, HEAD, parent, working-tree status.
2. Changed files and implementation status.
3. Exact test commands, environment, exit codes and counts.
4. Failed/skipped tests and known limitations.
5. CI run URL and each job's final status.
6. Dependency/license/security status.
7. Commit and push evidence.
8. Physical tests actually performed.
9. Remaining tasks and owner approvals.
10. Phase decision: PASS, PASS WITH LIMITATIONS, BLOCKED, or FAIL.

Never claim installed, integrated, signed, connected, tested, pushed, or production-ready without direct evidence.

## 12. Start instruction

Start now with P10.0 repository audit. Then implement P10.1–P10.2 as the first vertical slice using test-driven development. Do not wait for unnecessary owner input for read-only audit or code that is independent of owner approvals. Stop only at genuine approval gates (license choice, production signing trust root, OS-level changes, driver/service installation, or physical-device consent).

Do not attempt to complete all phases in one commit. Preserve the 30-day MVP target while prioritizing security, correctness, user data safety, compatibility, observability, and evidence.
