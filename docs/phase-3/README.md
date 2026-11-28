# Phase 3 — Windows + macOS Host Development

Read in this order:
1. [Start Here](PHASE_3_START_HERE.md)
2. [Antigravity Task](PHASE_3_ANTIGRAVITY_TASK.md)
3. [Phase 3 Gate Report](PHASE_3_GATE_REPORT.md) *(current gate result: **STOPPED — Phase 2 not passed**)*
4. [Host Engine Compatibility](HOST_ENGINE_COMPATIBILITY.md)
5. [Host Permission Matrix](HOST_PERMISSION_MATRIX.md)
6. [Host Lifecycle and IPC Contract](HOST_LIFECYCLE_AND_IPC.md)
7. [Host Capability Schema](PHASE_3_HOST_CAPABILITY_SCHEMA.json)
8. [Test Log Template](HOST_TEST_LOG_TEMPLATE.md)
9. [Acceptance Checklist](PHASE_3_ACCEPTANCE.md)
10. [Report Template](PHASE_3_REPORT_TEMPLATE.md) & [Phase 3 Report](PHASE_3_REPORT.md)
11. [Technical Sources](PHASE_3_SOURCES.md)

## Objective
Implement the Host Manager and verified Windows/macOS host integrations for Desktop and Gaming engines selected and proven in Phase 2.

## Planned workstreams (gated on Phase 2 exit)
- Host lifecycle manager: launch, health check, restart, stop, and safe shutdown.
- Windows: capture/display enumeration, audio, encoder/driver readiness, host identity, and input permissions.
- macOS: ScreenCaptureKit/engine capture, OS-version gating, Screen Recording, Accessibility, and audio permission diagnostics.
- Gaming Mode host manager (Sunshine, once Phase 2 verifies build/stream and virtual gamepad policy).
- Desktop Mode host manager (Phase 2 selected desktop engine: RustDesk or `dollarkillerx/NexaDesk`).
- Visible active-session indicator, host approval, and emergency disconnect.
- Secure local IPC between NexaDesk and engine processes.

## Entry gate
Phase 1 and Phase 2 must be reviewed and accepted. Because Phase 2 (`IN PROGRESS / BLOCKED`) has not passed yet, Phase 3 native engine integration is **stopped**; only read-only preflight, static host specifications, and gate reporting are permitted until Phase 2 passes.

## Non-negotiable constraints
- No fake host/session status.
- No hidden monitoring or remote access.
- No TCC/UIPI/security bypasses.
- No drivers, privileged helpers, services, firewall changes or login items without explicit approval.
- Run Windows tests on Windows and macOS tests on macOS.
- Preserve upstream license and provenance.
- Do not start Phase 4 automatically.
