# NexaDesk — Seven-Phase Roadmap

The project is delivered in seven separately reviewable phases. Each phase must have its own scope, issues/tasks, change log, test evidence and Git milestone. No phase is complete merely because the UI compiles.

| Phase | Name | Primary outcome | Exit gate |
|---|---|---|---|
| 1 | Foundation & repository governance | Approved architecture, repo scaffold, requirements, upstream/license baseline and controller specification | Review docs; confirm Git history and issue plan; no unresolved architecture contradiction |
| 2 | Upstream engine proof-of-concepts | Independently build/test RustDesk, the existing NexaDesk QUIC project, Sunshine, Moonlight Android/Qt and gamepad/haptics paths | Evidence for each supported OS/engine combination; integration and license report |
| 3 | Host integration | Windows and macOS host lifecycle, capture/audio/encoder permissions and engine management | Real host sessions work on supported OS versions; no fake host status |
| 4 | Client applications & adaptive UI | Android and macOS clients, OS/device detection, Gaming-first Android and Desktop-first Mac UI | Correct mode proposal, manual override and real client sessions |
| 5 | Controller & gaming experience | Xbox/XInput-compatible and generic gamepad hot-plug, mapping, virtual touch controls and rumble/haptics | Controller matrix passes on actual devices; honest capability indicators and fallback |
| 6 | Unified connectivity & advanced features | Secure device registry, session router, LAN/remote connectivity, files, clipboard, monitors and safe system controls | Threat-model tests, remote connectivity tests and feature permissions pass |
| 7 | Hardening, packaging & release | Performance/security/license audit, installers, updates, documentation and reproducible release | Release checklist, SBOM, notices, test report and source availability complete |

## Balanced delivery rule

Phases 2–5 should contain both desktop-mode and gaming-mode work. Avoid finishing the entire desktop path before starting gaming or vice versa. The order above is a dependency order, not a decision to deprioritize either experience.

## Per-phase documentation requirement

Each phase must update:

- `DEVELOPMENT_STATUS.md`
- `CHANGELOG.md`
- The relevant `docs/phase-N/` execution record
- `docs/decisions/` when architecture decisions change
- `compliance/` when dependencies, upstream commits or licenses change
- Automated tests and test evidence

Use a dedicated milestone/tag, e.g. `phase-1-foundation`, `phase-2-engine-poc`, etc. Do not rewrite published history; use follow-up commits.
