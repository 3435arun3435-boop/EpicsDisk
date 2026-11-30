---
name: nexadesk-project-guardrails
description: Mandatory NexaDesk architectural honesty, branch preservation, license compliance, security boundary, and physical validation guardrails for all sessions and agents.
---

# NexaDesk Project Guardrails

Apply these non-negotiable engineering rules whenever working on `NexaDesk` (`https://github.com/3435arun3435-boop/EpicsDisk`):

## 1. Source-of-Truth Verification
- Before planning or claiming status, inspect `PROJECT_MASTER_STATUS.md`, `DEVELOPMENT_STATUS.md`, `git status --short --branch`, `git log -n 5`, and remote branch state (`git fetch origin --prune`).
- Never treat stale Phase 1/2 notes or unverified memory as current; reconcile outdated status docs with dated progress notes instead of deleting historical records.

## 2. Strict Honesty Levels (Never Overclaim)
Maintain explicit separation across every report, checklist, and UI label:
- **`IMPLEMENTED`:** Source code exists on disk.
- **`UNIT VERIFIED`:** Relevant unit tests passed locally/CI.
- **`INTEGRATION VERIFIED`:** Real components communicate successfully (clearly distinguish in-process cryptographic doubles vs. live Sunshine/Host Manager IPC).
- **`PHYSICAL VERIFIED`:** Tested end-to-end on real physical hardware (`Moto G34 5G` + Windows host + physical controllers with captured logs/evidence).
- **`PRODUCTION READY`:** Security, performance, compatibility, packaging, license notices, and release gates all passed.

Rules:
- Never report mocked or simulated transports (`MockHostTransport`, `FakeSunshineHostProtocolTransport`) as real host validation.
- Never report unit/JVM tests as physical Android or controller hardware validation.
- Never show `CONNECTED` or `GAMING_ACTIVE` in UI from a button click alone; confirm live state from the engine/host.

## 3. Repository & Phase Preservation
- Keep `main`, `phase-2/final-poc-closeout`, tag `phase-2-frozen-2026-11-29`, and `phase-3/native-host-manager` evidence untouched and unrewritten (`--force` pushes and destructive resets are forbidden).
- Do not close Phase 3's 9 open physical validation items (`G-1`..`G-4`, `D-1`..`D-3`, `N-1`, `V-1`) without genuine owner evidence (`G-1 Run 2 = INCONCLUSIVE` stays `INCONCLUSIVE`).
- Keep `macOS` native hardware checks marked `BLOCKED` until Apple hardware or a verified `macos-latest` runner result exists.

## 4. CI & Test Integrity
- Never suppress failed tests or compiler checks with `|| true`, swallowed exit codes, or weakened assertions.
- Follow the TDD vertical-slice workflow for code changes: locate existing code -> write/update failing test -> verify expected failure -> implement minimal fix -> re-run unit/integration/build checks -> review diff -> commit atomically.

## 5. Third-Party Licenses & Upstreams
- Preserve upstream license files, copyright notices, and provenance.
- `moonlight-android` and `moonlight-common-c` are `GPL-3.0`; `Sunshine` is `GPL-3.0-only`; `dollarkillerx/NexaDesk` and `rustdesk` are `AGPL-3.0`. Never vendor or statically/JNI-link GPL-3.0 upstream code into `dev.nexadesk.client` until NexaDesk's top-level license & distribution decision is explicitly approved.
- Never adopt EOL `ViGEmBus` or `ViGEmBus`-dependent repositories (`hamzalgh/Virtual-Gamepad`) as a production controller path. `Alia5/VIIPER` remains subject to explicit owner `V-1` approval.

## 6. Security & System Safety
- Never modify Windows Firewall rules, network profiles, Windows services, registry keys, BIOS/GPU/HDR settings, kernel drivers, or connected Android devices without explicit owner approval.
- Never create unauthenticated remote-control endpoints, never log secrets/PINs/private keys, and never store plaintext credentials or private keys on disk.
