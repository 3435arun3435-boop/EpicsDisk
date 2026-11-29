# Phase 3 — Host Lifecycle and IPC Contract

## Host states

`Stopped -> Starting -> AwaitingPermission -> Ready -> SessionActive -> Stopping -> Stopped`

Any state may transition to `Failed` with a stable error code. `Unsupported` is a capability result, not a transient failure.

Rules:
- `Ready` means a host engine process has passed health checks and is configured to accept authorized sessions.
- `SessionActive` means an actual engine session has been observed, not merely that a process exists.
- If permission is denied, state remains `AwaitingPermission` or becomes `Failed` with a permission-specific reason; do not claim `Ready`.
- Stop must terminate only NexaDesk-managed child processes, release input state and clean IPC endpoints.
- Crash restart must use bounded backoff and must not loop indefinitely.

## IPC messages

Use a versioned schema with `protocol_version`, `request_id`, `command`, `payload`, and response/error envelope.

Allowed commands (initial):
- `host.get_status`
- `host.get_capabilities`
- `host.start_engine` (allowlisted engine and profile only)
- `host.stop_engine`
- `host.get_diagnostics`
- `host.approve_session`
- `host.reject_session`
- `host.emergency_stop`

Do not expose arbitrary `exec`, shell, PowerShell, AppleScript, or command-line pass-through.

## Local IPC security

- Windows named pipe with ACL restricted to current user/session; validate process identity where feasible.
- macOS Unix domain socket under user-owned directory with restrictive permissions; validate peer credentials where supported.
- No unauthenticated TCP listener for local control.
- Validate message schema, size limits, timeouts and request IDs.
- Redact secrets and sensitive paths from logs.

## Process supervision

Store executable path, signed/hash/version metadata, arguments from a fixed allowlist, child process id and startup timestamp. Never interpolate arbitrary UI input into command lines. Capture stdout/stderr with bounded log rotation and redaction. Ensure no orphaned child remains after host manager exits.
