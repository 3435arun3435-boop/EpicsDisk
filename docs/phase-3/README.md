# Phase 3 — Host Integration

## Objective
Turn the proven host engines into managed NexaDesk host experiences on Windows and supported macOS versions.

## Workstreams
- Host lifecycle manager: launch, health check, restart, stop and safe shutdown.
- Windows: capture/display enumeration, audio, encoder/driver readiness, host identity and input permissions.
- macOS: ScreenCaptureKit/engine capture, OS-version gating, Screen Recording, Accessibility and audio permission diagnostics.
- Sunshine host manager for Gaming Mode.
- Selected desktop engine host manager for Desktop Mode (RustDesk or `dollarkillerx/NexaDesk`, per Phase 2 selection).
- Visible active-session indicator, host approval and emergency disconnect.
- Secure local IPC between NexaDesk and engine processes.

## Deliverables
- Windows host vertical slice.
- macOS host vertical slice for verified OS versions.
- Permission/setup wizard and diagnostics.
- Host capability manifest and integration tests.

## Exit gate
Real sessions can be started, observed and stopped from NexaDesk on supported host OS versions. Permissions and failures are presented accurately; no fake `online` or `streaming` status.
