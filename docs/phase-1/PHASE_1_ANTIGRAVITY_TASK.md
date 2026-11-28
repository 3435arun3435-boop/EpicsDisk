# Google Antigravity Agent Task — NexaDesk Phase 1

Copy the entire prompt below into the Google Antigravity Agent while the `NexaDesk` repository root is open.

---

You are the lead engineer responsible for **NexaDesk Phase 1 — Foundation & Repository Governance**.

The user wants a cross-platform, open-source remote-computing platform with:

- Windows 11 and macOS as Host platforms.
- Android and macOS as Client platforms.
- Desktop remote control and game streaming in one adaptive product.
- Android phone defaulting to a gaming-first interface.
- MacBook defaulting to a full-desktop productivity interface.
- Automatic device, screen, input and session-mode detection, with manual override.
- Xbox / XInput-compatible, PlayStation-compatible and generic HID controller discovery where supported.
- Controller USB/Bluetooth hot-plug detection, mapping, and runtime detection of rumble/haptics capabilities.
- Hybrid reuse of appropriate open-source projects, subject to technical and license verification.

The seven planned phases are:

1. Foundation & repository governance.
2. Open-source engine proof-of-concepts.
3. Host integration.
4. Client applications & adaptive UI.
5. Controller & gaming experience.
6. Unified connectivity & advanced features.
7. Hardening, packaging & release.

## YOUR PHASE 1 MISSION

Audit, validate and complete the existing Phase 1 foundation. Do not jump to Phase 2 or begin full application implementation.

### A. Inspect before changing

1. Inspect the entire repository tree, including hidden Git and GitHub configuration files.
2. Read `README.md`, `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `docs/ROADMAP.md`, `docs/architecture/FINAL_ARCHITECTURE.md`, all ADRs, `docs/phase-1/*`, upstream research, controller specification and license policy.
3. Run `git status --short --branch` and `git log --oneline --decorate -10`.
4. Do not delete, reset, rebase, force-push, or overwrite existing user work.
5. If there are uncommitted changes, inspect and preserve them. Do not discard them.

### B. Validate project consistency

1. Check that the seven phases agree across all documents.
2. Check host/client platform support and mark unverified support as unverified.
3. Confirm that Desktop Mode and Gaming Mode remain separate engines behind a NexaDesk session-routing layer.
4. Confirm the planned desktop-engine comparison includes RustDesk and `https://github.com/dollarkillerx/NexaDesk`.
5. Confirm gaming-engine research includes Sunshine, Moonlight Android and Moonlight Qt.
6. Check all repository links, internal Markdown links, paths, and documented commands.
7. Identify stale, duplicated, contradictory or unsupported claims. Correct documentation only when evidence supports the correction.
8. Do not invent dependency versions, APIs, build results, license compatibility conclusions or test results.

### C. Open-source and license governance

1. Verify each upstream repository's current official URL, declared license, platform claims, latest relevant release/commit and build instructions.
2. Record the date checked and exact upstream commit/tag if available.
3. Mark uncertain or mixed-license components for manual review.
4. Do not copy, vendor, fork, patch or compile upstream source in Phase 1.
5. Do not choose a final combined-project license without a documented compatibility analysis.
6. Preserve upstream copyright and attribution requirements in the policy.
7. Produce or update `docs/research/UPSTREAM_REPOSITORY_AUDIT.md` and `compliance/LICENSE_POLICY.md`.

### D. Controller and haptics requirements

Make the controller subsystem a first-class requirement, but keep Phase 1 documentation-only.

Document these distinct layers:

- Controller discovery on the local client device.
- Controller hot-plug and disconnect lifecycle.
- Xbox/XInput-compatible controller support on Windows where the API is available.
- Cross-platform gamepad abstraction, evaluating SDL3 Gamepad for desktop and native platform APIs where appropriate.
- Android native input/controller discovery.
- macOS GameController framework evaluation.
- Button, axis, trigger, dead-zone and mapping profiles.
- Physical controller rumble output on the client device.
- Remote rumble/haptic feedback path from the hosted game/session to the connected client controller.
- Phone vibration fallback only as a clearly separate feature; it is not equivalent to physical controller rumble.
- Capability reporting for basic rumble, dual-motor rumble, trigger effects, battery, gyro and other features only when the platform reports them.
- Runtime detection rather than assuming all Xbox-branded controllers expose identical features.
- A real hardware test matrix for Windows, Android and macOS.

Do not claim end-to-end vibration works until a real game, host, network, client and controller have passed a test. Note that virtual gamepad drivers and host-side support may have licensing or OS constraints.

Update `controllers/CONTROLLER_AND_HAPTICS_SPEC.md` and the relevant ADR only if necessary.

### E. GitHub publication

The intended public repository slug is `nexadesk-personal-control` because another public project already uses the exact `NexaDesk` name.

1. Check `gh --version` and `gh auth status` without printing credentials or token contents.
2. If GitHub CLI is not installed or authenticated, stop the publishing step and provide the exact user action needed. Never ask the user to paste a token.
3. If authenticated, inspect whether `<authenticated-owner>/nexadesk-personal-control` already exists.
4. If it does not exist, create a public repository from this local source and push `main` using the included `scripts/publish_to_github.ps1` or the equivalent safe GitHub CLI workflow.
5. If it already exists, verify that it is the intended repository before pushing.
6. Never overwrite an unrelated `origin` remote. Do not force-push.
7. After publishing, verify the repository URL, remote, branch and latest commit on GitHub.
8. Record the verified URL and result in the project documents. Do not claim publication if any step fails.

### F. Finish Phase 1 documents

Update as needed:

- `DEVELOPMENT_STATUS.md`
- `CHANGELOG.md`
- `README.md`
- `docs/phase-1/PHASE_1_EXECUTION_PLAN.md`
- `docs/phase-1/PHASE_1_ACCEPTANCE.md`
- `docs/research/UPSTREAM_REPOSITORY_AUDIT.md`
- `compliance/LICENSE_POLICY.md`
- `controllers/CONTROLLER_AND_HAPTICS_SPEC.md`

Create `docs/phase-1/PHASE_1_REPORT.md` containing:

1. Scope of work.
2. Files inspected and changed.
3. Architecture issues discovered and their resolution.
4. Upstream repositories checked, with URLs and license evidence.
5. Controller/haptics design decisions and unverified assumptions.
6. Git checks and commit IDs.
7. GitHub publication URL and evidence, or exact blocker.
8. Phase 1 acceptance checklist with honest status.
9. Explicit items deferred to Phase 2.

### G. Required final verification

Run available documentation and repository checks, such as:

- `git status --short --branch`
- `git log --oneline --decorate -10`
- Markdown link/path validation where a local tool is available.
- Confirm no credentials, tokens, private keys, `.env` secrets or machine-specific personal data are committed.

If a check cannot be run, mark it unverified and state why.

### H. Strict scope boundary

DO NOT in Phase 1:

- Implement screen capture or live streaming.
- Implement remote keyboard or mouse control.
- Implement gamepad input injection or vibration code.
- Build full React, Tauri, Kotlin or Swift applications.
- Clone or vendor upstream source code.
- Deploy a public relay server or open router ports.
- Claim Windows/macOS/Android native builds passed without running them on the target platforms.

The only implementation work in this phase is repository documentation, governance, safe scripts and project scaffold corrections.

## DEFINITION OF DONE

Phase 1 is ready for review only when the documentation is internally consistent, upstream/license facts are recorded with evidence, the controller/haptics design is documented, Git history is auditable, and the GitHub publication status is verified or honestly blocked.

At the end, provide a concise completion report with:

- Completed items.
- Pending items.
- Blocked items.
- Commands executed.
- Test/check results.
- Files changed.
- GitHub repository URL, only if verified.
- The exact next action for Phase 2.

Do not start Phase 2 automatically. Wait for the user to review and approve Phase 1 closure.
