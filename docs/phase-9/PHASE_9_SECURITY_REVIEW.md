# NexaDesk — Phase 9 Security Review

**Date:** `2026-12-09`  
**Branch:** `phase-9/engine-contracts`

---

## 1. Security Invariants Enforced in Code (`crates/host-manager/`)

| Control | Implementation | Verification (`engine_contracts_tests.rs`) |
|---|---|---|
| **Session Authentication Bypass Prevention** | `SessionState::can_transition_to()` forbids `Idle -> Streaming` and forbids revoked sessions (`SessionState::Revoked`) from transitioning directly to `Connecting`, `Streaming`, or `Reconnecting`. | Verified in `session_state_blocks_unauthenticated_and_revoked_bypasses`. |
| **Lifecycle Integrity & Terminal Unsupported State** | `EngineLifecycle::can_transition_to()` blocks `Stopped -> Running` (must go through `Starting`) and blocks `Unsupported -> Starting / Running`. | Verified in `engine_lifecycle_enforces_valid_and_rejects_invalid_transitions`. |
| **Strict Semantic Protocol Negotiation** | `ProtocolVersion::parse()` + `negotiate_protocol_compatibility()` reject cross-major or disjoint minor protocol ranges cleanly via `EngineError::ProtocolMismatch`. | Verified in `protocol_version_negotiation_handles_overlap_and_rejects_mismatches`. |
| **Capability & HDR Honesty Gate** | `EngineCapabilities::validate_requested_profile()` rejects unsupported HDR requests (`DesktopNexaAdapter`) and out-of-range resolution/FPS/bitrate. | Verified in `capabilities_and_adapter_boundaries_preserve_compatibility_and_gpl_gate`. |
| **GPL / Unverified Native Engine Block** | `NativeStreamingEngineBoundary::start()` refuses launch with `ErrorCode::PermissionDenied` (`EngineError::LicenseBoundaryBlocked`) when `gpl_redistribution_approved == false`. | Verified in `capabilities_and_adapter_boundaries_preserve_compatibility_and_gpl_gate`. |
| **Ownership & Unmanaged Process Safety Preserved** | Zero modifications to `OwnershipRegistry`, anti-PID-reuse `ProcessIdentity` matching, or `DesktopNexaAdapter` default gate (`live_launch_enabled = false`). | Verified across all existing `host-manager` suites. |
| **Firewall & Public Internet Restrictions Preserved** | Zero modifications to Windows Firewall, Tailscale, router, UPnP, or `sunshine.conf`. Note pre-existing `Sunshine Public Any` firewall rules remain flagged from Phase 8 preflight for owner-approved cleanup during WAN Phase 3/4. | Confirmed via CI & read-only host audit (`RELEASE_HYGIENE_PASS`). |

## 2. Residual Risks (Tracked for Phases 10–17)

1. Pre-existing Windows Firewall `Sunshine` `Public / Any` rules + `/32` Tailscale Windows interface prefix remain an owner-approval item (`OP-WAN-02..04`) before real WAN stream validation.
2. Root `LICENSE`, code signing (`bundle.active: false`), and Android release keystore signing remain open until Phase 16 (`production_ready = false`).
