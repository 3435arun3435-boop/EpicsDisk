# ADR-0005: Hybrid Native Engine Contracts & Boundary Architecture (Phase 9)

- **Status:** Accepted (Phase 9 Baseline Contract)
- **Date:** `2026-12-09`
- **Branch:** `phase-9/engine-contracts`
- **Supersedes / Extends:** `ADR-0001`, `ADR-0003`

---

## 1. Context

NexaDesk aims to give end users a single cohesive Windows Host and Android Client experience without forcing manual discovery or management of separate upstream applications (`Sunshine`, `Moonlight`, `Tailscale`), while preserving strict safety, process ownership isolation, and legal open-source compliance.

Prior Phase 3–8 code introduced `EngineAdapter` in `crates/host-manager/src/adapters.rs`, but lacked explicit typed contracts for:
- Engine capabilities (`EngineCapabilities`) vs static configuration
- Supervised process lifecycle states (`EngineLifecycle`)
- Session authorization/pairing/streaming/revocation invariants (`SessionState`)
- Typed engine error codes (`EngineError` -> `HostError`)
- Host/client semantic protocol version negotiation (`ProtocolVersion`, `ProtocolCompatibilityRange`)
- A legal/license gate around future bundled native streaming engines (`NativeStreamingEngineBoundary`)

## 2. Decision

1. **Preserve Existing Proven Compatibility Adapters Untouched at Runtime:**
   - `GamingSunshineAdapter` (`EngineId::Sunshine`) remains supported as a `SeparateProcessGpl` compatibility boundary preserving anti-PID-reuse `OwnershipRegistry` guarantees and zero-mutation reads of `sunshine.conf`.
   - `DesktopNexaAdapter` (`EngineId::NexadeskDesktop`) remains honestly gated (`live_launch_enabled = false`, `supports_hdr10 = false`, `supports_audio_capture = false`) until Phase 13 resolves DXGI HDR conversion and desktop WebRTC audio.
2. **Adopt `crates/host-manager/src/contracts.rs` as Canonical Shared Engine Contract Layer:**
   - Extend `EngineAdapter` backwards-compatibly with defaulted `capabilities()`, `protocol_range()`, `licensing_boundary()`, and `lifecycle()` methods.
   - Enforce legal `EngineLifecycle` transitions (`Uninitialized -> Probing -> Stopped -> Starting -> Running -> Degraded -> Stopping`, forbidding `Unsupported -> Starting` or `Stopped -> Running`) and `SessionState` security invariants (forbidding `Idle -> Streaming` bypass and `Revoked -> Connecting/Streaming`).
   - Require explicit `negotiate_protocol_compatibility()` major-version matching (`1.x`) and profile bounds checking (`EngineCapabilities::validate_requested_profile()`).
3. **Introduce `NativeStreamingEngineBoundary` (`EngineId::NexadeskNative`) Gated on `ADR-0007`:**
   - Future Phase 10/11 bundled or supervised engines implement `NativeStreamingEngineBoundary` cleanly behind NexaDesk ownership and hash/signature checks, refusing execution (`EngineError::LicenseBoundaryBlocked`) until `gpl_redistribution_approved` and runtime supervision verification complete.

## 3. Consequences

- Phase 10 (`phase-10/windows-native-runtime`) and Phase 11 (`phase-11/native-streaming-integration`) build directly on typed, testable contracts without rewriting Control Plane, `client-core`, `controller-core`, USB, or Local Wi-Fi paths.
- Single-app UX never violates copyleft/licensing gates or conceals unimplemented desktop features behind fake success statuses.
