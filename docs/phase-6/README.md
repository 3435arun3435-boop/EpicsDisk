# Phase 6 — Unified Connectivity & Advanced Features

## Objective
Integrate secure device management and cross-engine workflows, then enable remote access beyond the local network.

## Workstreams
- NexaDesk control plane: trusted devices, QR pairing, revocation, session metadata and policy.
- Bind NexaDesk device identity to engine-specific pairing/identity without weakening native engine authentication.
- Selected desktop engine rendezvous/relay stack (for example, RustDesk Server OSS or `nexa-signal` depending on Phase 2 selection) for Desktop Mode remote connectivity.
- Private VPN first for Sunshine/Moonlight remote gaming; design protocol-compatible relay only after validation.
- File manager with explicit folder grants, progress, cancellation and integrity validation.
- Clipboard sync with explicit opt-in.
- Multi-monitor selection and session recovery.
- Allowlisted power actions with confirmation.
- Performance dashboard based on actual telemetry.

## Deliverables
- Device registry and pairing workflow.
- LAN and remote connectivity guide.
- File/clipboard services and permission tests.
- Multi-monitor and safe system-control features.
- Threat model and security test report.

## Exit gate
Remote sessions are authenticated, device-revocable and permission-scoped. Desktop and gaming connection paths are each tested on LAN and private remote networking. No unauthenticated public remote-control port is required by default.
