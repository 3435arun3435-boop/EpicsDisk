# NexaDesk Phase 10 Test Plan
## Component Manager and Windows Runtime

**Status:** Planned test matrix; no Phase 10 tests have been run by this planning commit.

## 1. Manifest and catalog unit tests

| ID | Scenario | Expected result |
|---|---|---|
| CM-MAN-001 | Valid manifest and known component | Accept |
| CM-MAN-002 | Missing required field / unsupported schema | Reject with typed validation error |
| CM-MAN-003 | Unknown component ID | Reject |
| CM-MAN-004 | Unsupported OS or architecture | Reject |
| CM-MAN-005 | Expired manifest | Reject |
| CM-MAN-006 | Dependency missing or version conflict | Reject |
| CM-MAN-007 | Dependency cycle | Reject |
| CM-MAN-008 | Downgrade below policy | Reject |
| CM-MAN-009 | License boundary blocked | Reject and report blocked status |
| CM-MAN-010 | Invalid state transition | Reject with typed state error |

## 2. Trust, network, and integrity tests

| ID | Scenario | Expected result |
|---|---|---|
| CM-NET-001 | HTTPS allowlisted origin | Download permitted |
| CM-NET-002 | Plain HTTP URL | Reject |
| CM-NET-003 | Unapproved host | Reject |
| CM-NET-004 | Redirect to unapproved host | Reject |
| CM-NET-005 | Invalid TLS certificate | Reject |
| CM-SIG-001 | Valid manifest signature | Verify |
| CM-SIG-002 | Invalid/unknown signature key | Reject |
| CM-SIG-003 | Unsigned production manifest | Reject |
| CM-HASH-001 | Exact expected SHA-256 | Verify |
| CM-HASH-002 | Modified/truncated payload | Reject |
| CM-SIZE-001 | Package exceeds declared/max size | Abort and clean partial file |
| CM-AUTH-001 | Trusted Authenticode publisher | Accept under policy |
| CM-AUTH-002 | Unsigned or untrusted executable | Reject |

Use deterministic local fixtures and mock transport. Do not depend on live third-party package downloads in unit tests.

## 3. Archive and filesystem adversarial tests

Test ZIP/TAR (only if supported) entries containing:
- `../` and nested traversal.
- Absolute POSIX paths.
- Windows drive-letter paths.
- UNC paths.
- Symlinks and hardlinks.
- Reparse points.
- Duplicate/conflicting paths.
- Unexpected executable files.
- Very large expansion ratio / decompression bomb.
- Unicode/path normalization collisions.

Expected result: reject before promotion, remove staging artifacts, preserve installed version and user data.

## 4. Transactional installation tests

- First install to a private per-user destination.
- Existing version update.
- Atomic promotion after verification.
- Health-check failure restores prior known-good version.
- Interrupted download resumes or restarts safely according to policy.
- Interrupted install is reconciled on next launch.
- Concurrent installation is serialized.
- Repair restores approved files.
- Rollback selects the prior compatible version.
- Uninstall removes only NexaDesk-owned binaries and preserves user data.
- Low disk space fails cleanly without corrupting the current version.

## 5. Host runtime and IPC tests

- Start/stop/restart a controlled test process.
- Never terminate an unrelated process.
- Reject a PID reused by a different executable identity.
- Reject a binary with changed hash/signature.
- Enforce bounded restart count/backoff.
- Stop on crash-loop threshold and emit a diagnostic.
- Graceful shutdown and timeout path.
- Orphan detection and safe cleanup.
- Named Pipe request accepted only for the authorized user SID.
- Unauthorized SID, malformed IPC, unknown command, oversized message and replayed request rejected.
- Existing external Sunshine compatibility behavior remains unchanged.

## 6. Desktop UI integration tests

- Inventory reflects backend state.
- Download progress and cancellation reflect real backend events.
- Hash/signature/license failure displayed as failure/block, never success.
- Install/update/repair/rollback button states follow backend lifecycle.
- Restarting the UI does not fabricate or lose installed state.
- Retry is only available for recoverable failures.
- No arbitrary path or command can be submitted through the UI.

## 7. Regression and release commands

First inspect the current workflow and scripts. Use exact existing commands, including applicable equivalents of:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Desktop `npm test` and `npm run build`
- macOS `npm test` and `npm run build`
- Android `testDebugUnitTest` and `assembleDebug`
- PowerShell Pester and Gaming Launcher suites
- SBOM reproducibility and release hygiene checks

Do not claim these Phase 10 checks were executed by committing this plan. Each evidence record must include command, environment, exit code, pass/fail/skip counts, commit SHA, and CI run/job URL.

## 8. Physical verification

Physical Windows checks are separate from unit/CI checks:
- Install using a clean Windows user profile or clean VM.
- Confirm package setup without manual package installation.
- Confirm background runtime launches in interactive user session.
- Confirm runtime status survives UI restart.
- Confirm uninstall and rollback preserve user data.
- Confirm no unexpected service, firewall, registry, driver, network or GPU setting changes.

Do not install onto the owner's main PC or phone without explicit approval.
