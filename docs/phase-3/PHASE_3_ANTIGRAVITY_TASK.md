# Google Antigravity Task — NexaDesk Phase 3
## Windows + macOS Host Development

You are the principal engineer implementing **NexaDesk Phase 3 only**. Work inside the existing NexaDesk repository. Preserve existing files, architecture decisions, Phase 1/2 evidence, upstream notices, Git history and user data.

## 0. Mandatory phase gate

Before editing implementation code, inspect:
- `DEVELOPMENT_STATUS.md`
- `docs/ROADMAP.md`
- `docs/architecture/FINAL_ARCHITECTURE.md`
- `docs/phase-2/PHASE_2_REPORT.md`
- `docs/phase-2/ENGINE_SELECTION_DECISION.md`
- `docs/phase-2/PHASE_2_ACCEPTANCE.md`
- `docs/phase-2/ENGINE_POC_MATRIX.md`
- `compliance/LICENSE_POLICY.md`
- `UPSTREAMS.md`

The Phase 2 report and engine decision may not exist yet. If they are absent, incomplete, or not accepted, STOP before engine integration. Produce `docs/phase-3/PHASE_3_GATE_REPORT.md` listing missing evidence, failed tests, and exact user actions needed. You may complete read-only preflight, static host architecture, interface contracts and tests that do not presume an engine. Do not label Phase 3 implementation started or passed. Never invent Phase 2 success.

Proceed with host implementation only for engine/OS combinations that Phase 2 proved. Pin every upstream commit/tag and preserve the license/provenance record.

## 1. Scope

Build Host functionality for:
- Windows 11 x64.
- macOS only on exact OS versions validated in Phase 2.

Desktop Host mode uses the accepted RustDesk-derived host integration if Phase 2 proves it.

Gaming Host mode uses the accepted Sunshine host integration if Phase 2 proves it.

Do not implement Android client UI, MacBook client UI, automatic client-device UI selection, full virtual gamepad mapping UI, or complete client haptics in this phase. Those belong to later phases. Phase 3 must expose host-side gamepad/input capability status and route supported remote controller input through the selected engine only when the Phase 2 POC proves it.

## 2. Inspect before modifying

- Record current `git status`, branch and latest commits.
- Inspect existing folders, code, toolchain, build scripts and current tests.
- Do not overwrite working implementation.
- Record exact tool versions and upstream SHAs.
- Work on a dedicated branch named `phase-3/host-development` if safe; do not rewrite or force-push history.
- Do not run untrusted scripts from upstream without inspecting them.

## 3. Common host architecture

Implement a platform-independent Host Manager contract in Rust (or adapt the actual core selected by the project). Keep host lifecycle separate from UI and from upstream engine internals.

Required concepts:
- `HostManager`: start, stop, restart, status, health, diagnostics.
- `HostEngineAdapter`: launch/attach to a selected upstream engine; no assumption that every engine has an embeddable SDK.
- `HostCapabilityManifest`: OS, OS version, engine/version/SHA, capture modes, audio modes, display count, encoder availability, input modes, virtual gamepad support, permissions and unsupported features.
- `HostSession`: session id, authorized peer/device, selected engine, granted permissions, start/stop timestamps.
- `HostState`: `Stopped`, `Starting`, `AwaitingPermission`, `Ready`, `SessionActive`, `Stopping`, `Failed`, `Unsupported`.
- structured, redacted logs and actionable errors.

Never map process-running to `Streaming`. `SessionActive` requires confirmation from the engine or real session telemetry. No fabricated FPS, bitrate or latency values.

Host Manager must support:
- Start/stop and clean shutdown.
- Process health and crash detection.
- Bounded restart policy with backoff (avoid restart loops).
- Graceful shutdown and child-process cleanup.
- User-controlled startup-at-login as an optional setting, off by default until enabled.
- Version and binary integrity checks for managed upstream processes.

## 4. Windows 11 Host

### Runtime model

Run capture/desktop host components in the logged-in interactive user session by default. Do not implement an interactive Windows service. Windows services run in Session 0; do not depend on a service UI or Session 0 desktop capture. An optional privileged helper is out of scope unless a documented feature truly requires it and the user explicitly approves its design and installation.

### Desktop Engine

Use the Phase 2 accepted RustDesk host integration. Prefer upstream capture/input/transport implementations over a parallel custom pipeline. Wrap the engine using a documented adapter and secure local IPC. If upstream API boundaries do not support embedding, use a separate managed process/window and document the UX limitation rather than making invasive unsupported changes.

### Gaming Engine

Use the Phase 2 accepted Sunshine build and version. Manage it as a user-session process. Detect and report encoder availability at runtime. Do not hardcode NVIDIA or assume GTX 1650 guarantees a usable NVENC path. Do not install ViGEmBus, virtual-HID drivers, services or firewall rules without explicit user approval. Report physical controller input vs host virtual-gamepad injection as separate capabilities.

### Native diagnostics/fallback

Only implement Windows Graphics Capture / D3D11 or WASAPI native adapters if Phase 2 identified a real gap that cannot be satisfied by the selected upstream engine. Any native adapter must be separately tested and must not create a second competing capture pipeline by default.

When used, GraphicsCapture must use user-consented target selection where applicable and handle display/window changes, capture closure and device loss. WASAPI loopback must handle endpoint changes, format changes, device removal and protected-content limitations.

## 5. macOS Host

### Platform support

Use exact OS minimums from Phase 2 evidence. Do not claim all macOS versions are supported. ScreenCaptureKit is the modern screen capture framework (available beginning macOS 12.3); Sunshine current docs describe native system audio capture through Apple's Audio Tap API on macOS 14+. Feature-gate each capability independently.

### Permission model

Implement permission detection and guided user action for:
- Screen Recording / screen capture.
- Accessibility / remote keyboard and mouse input.
- Input Monitoring if the selected engine requires it.
- Microphone permission only for microphone capture (not a substitute for system audio).
- Local Network access if required by the engine.

Do not bypass TCC or manipulate protected privacy databases. Do not silently grant permissions. Provide clear explanation, an Open System Settings action where supported, refresh/re-check, and restart-required messaging.

For native capture POCs, use ScreenCaptureKit and its supported content-selection flow. Keep native helper code small and expose a documented interface to Rust. If the accepted RustDesk/Sunshine engine owns capture, do not duplicate capture unnecessarily.

### Desktop and Gaming engines

- Desktop Host: accepted RustDesk integration only if Phase 2 verified it.
- Gaming Host: accepted Sunshine integration only if Phase 2 verified the tested macOS version.
- Capture, system audio, virtual keyboard/mouse, and virtual gamepad must each be represented as independent capability flags.
- macOS gamepad injection may rely on a separate Virtual HID Broker and its own licensing/installation model. Do not install or bundle any such component without legal review and explicit user approval. If unsupported, report unsupported and expose only a tested fallback.
- Command/Option mapping differences must be documented and tested.

## 6. Secure local IPC

Use OS-appropriate local IPC:
- Windows named pipes with restrictive ACLs for the current user/session.
- macOS Unix domain socket in a user-owned protected runtime directory, with restrictive permissions and peer identity validation where available.

Requirements:
- Bind only to local IPC, not an unauthenticated public TCP port.
- Authenticate the NexaDesk UI/manager peer.
- Validate every message against a versioned schema.
- Use request IDs, bounded payloads, timeouts and explicit errors.
- Apply least privilege.
- Never pass secrets on command lines or log sensitive payloads.
- Do not expose arbitrary shell/process execution.
- Only allow a defined command set (start approved engine, stop own child process, fetch status, request diagnostics, request approved power action if separately implemented).

## 7. Session safety and transparency

- Show a visible Host Active indicator.
- Show connected remote device identity and current permissions.
- Require host approval for a new trusted device/session according to the security policy.
- Provide a one-click Emergency Stop that terminates the active engine session and releases input state.
- Stop forwarding remote input after disconnect/revocation.
- Release virtual input devices and clear held keys/buttons on all exits.
- Audit connection metadata, not screen/audio contents or raw keystrokes.

## 8. Host capability manifest

Generate a real, machine-readable manifest (JSON/Serde) with at least:
- `platform`, `os_version`, `architecture`.
- `engine_id`, `engine_version`, `upstream_commit`.
- `host_mode_desktop`, `host_mode_gaming`.
- `screen_capture_supported`, `window_capture_supported`.
- `system_audio_supported`, `microphone_supported`.
- `display_count`, display ids/resolutions where allowed.
- `encoder_backends` and active encoder if known.
- `keyboard_input_supported`, `mouse_input_supported`.
- `virtual_gamepad_supported`, `virtual_gamepad_backend`, backend license/status.
- `permissions` with `granted`, `denied`, `not_determined`, `not_required`, or `unsupported`.
- `limitations` array with stable codes and user-readable explanations.

Do not include secrets, usernames, full filesystem paths or unnecessary personal information.

## 9. Tests

Unit tests:
- Host state transitions.
- Capability manifest serialization.
- IPC schema validation.
- Process restart/backoff.
- Permission-state mapping.
- Redaction.

Windows integration tests (run only on Windows):
- Start/stop each accepted host engine.
- Verify capture begins only after permission/consent.
- Verify engine reports real health.
- Display unplug/replug.
- Audio endpoint change.
- Engine crash and cleanup.
- User logoff/session switch behavior.

macOS integration tests (run only on Mac):
- Screen Recording not-determined/denied/granted states.
- Accessibility and Input Monitoring states.
- Screen capture start/stop/restart after granting permission.
- Audio capability by OS version.
- Display add/remove.
- Engine crash and cleanup.
- Host active indicator and emergency stop.

Cross-platform:
- Revoked peer cannot continue session.
- Disconnect releases held input.
- No false Online/Streaming states.
- IPC rejects malformed and unauthorized messages.

Do not claim tests ran on a platform that is not available in the current build environment. Mark each test `PASS`, `FAIL`, `BLOCKED`, or `NOT RUN`, with host OS, build, engine SHA and evidence path.

## 10. Build and implementation rules

- Use pinned, reviewed upstream commits from Phase 2.
- Do not silently update upstream revisions.
- Preserve license files, notices and source provenance.
- Keep third-party code separate and maintain SBOM/license inventory.
- No mandatory paid feature in the baseline.
- Do not install drivers, launch daemons, Windows services, firewall rules, certificates or system extensions without explicit user approval.
- No stealth, hidden monitoring, credential harvesting or security bypass.
- No mock `Ready` / `Streaming` UI states.
- Do not start Phase 4.

## 11. Required deliverables

Create/update:
- `platform/windows/host/README.md`
- `platform/macos/host/README.md`
- `crates/host-manager/` (only if supported by the repository's actual Rust workspace; otherwise document the justified alternative)
- `crates/host-protocol/` or equivalent versioned IPC schema
- `docs/phase-3/HOST_ENGINE_COMPATIBILITY.md`
- `docs/phase-3/HOST_PERMISSION_TEST_RESULTS.md`
- `docs/phase-3/HOST_SESSION_TEST_RESULTS.md`
- `docs/phase-3/PHASE_3_GATE_REPORT.md` if prerequisites are missing
- `docs/phase-3/PHASE_3_REPORT.md`
- `docs/phase-3/PHASE_3_ACCEPTANCE.md`
- `artifacts/phase-3/` for sanitized logs/screenshots/test evidence
- Updated `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `README.md`

## 12. Exit criteria

Phase 3 passes only when:
1. Phase 2 prerequisite gate is satisfied.
2. Each claimed host engine starts and stops on a real supported target OS.
3. The real host capability manifest is generated.
4. Permission denial and grant states are accurately handled.
5. At least one real host session is established for each supported engine/OS combination claimed.
6. Visible active-session indicator and emergency stop work.
7. Crash, disconnect and input-release tests pass.
8. No unsupported feature is marked available.
9. License/provenance records remain intact.
10. Platform-specific test evidence is attached.

At completion, summarize exact files changed, commands run, actual test results, unresolved issues and next steps. Stop at Phase 3.
