# NexaDesk — Phase 9 Implementation Report (`Engine Contracts`)

**Date:** `2026-12-09`  
**Branch:** `phase-9/engine-contracts`  
**Parent Commit:** `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c`

---

## 1. Summary of Implemented Work

Phase 9 establishes the typed engine contract boundary separating NexaDesk Host Manager / UI layers from upstream streaming implementations without altering runtime USB, Local Wi-Fi, Control Plane, Desktop, Android, or Sunshine/Tailscale host behavior.

### Added / Modified Source & CI Files
1. **`crates/host-manager/src/contracts.rs` (Created):**
   - `EngineError` & `EngineErrorCode` (`ExecutableMissing`, `VersionIncompatible`, `ProtocolMismatch`, `InvalidLifecycleTransition`, `InvalidSessionTransition`, `CapabilityUnsupported`, `LicenseBoundaryBlocked`, `ProcessOwnershipConflict`, `Timeout`, `Internal`), plus `From<EngineError> for HostError` and `is_recoverable()`.
   - `ProtocolVersion`, `ProtocolCompatibilityRange`, `CompatibilityDecision`, and strict `negotiate_protocol_compatibility()`.
   - `EngineLifecycle` (`Uninitialized` .. `Unsupported`) with deterministic transition validation (`can_transition_to`, `transition_to`, `from_health_probe`).
   - `SessionState` (`Idle` .. `Revoked`, `Failed`) enforcing authentication & revocation security invariants.
   - `EngineCapabilities`, `VideoCodec`, `EncoderBackendKind`, `TransportCapability`, `InputCapability`, `ComponentDistributionBoundary`, and `validate_requested_profile()`.
   - `ComponentInventoryEntry` and `nexadesk_component_catalog()` reconciling component commits, SPDX licenses, and blocked/excluded flags.
2. **`crates/host-manager/src/model.rs` (Modified):**
   - Added `EngineId::NexadeskNative` variant cleanly alongside existing `Sunshine`, `NexadeskDesktop`, and `Rustdesk`.
3. **`crates/host-manager/src/adapters.rs` (Modified):**
   - Extended `EngineAdapter` backwards-compatibly with `capabilities()`, `protocol_range()`, `licensing_boundary()`, and `lifecycle()`.
   - Implemented explicit capabilities & `SeparateProcessGpl` boundary on `GamingSunshineAdapter`, honest conditional capabilities (`supports_hdr10 = false`, `supports_audio_capture = false`) on `DesktopNexaAdapter`, and added license-gated **`NativeStreamingEngineBoundary`**.
4. **`crates/host-manager/src/lib.rs` (Modified):**
   - Exported `contracts` module and all Phase 9 contract symbols cleanly.
5. **`crates/host-manager/tests/engine_contracts_tests.rs` (Created):**
   - Added `5` automated contract/integration tests validating lifecycle/session security transitions, semver negotiation/mismatch rejection, capability profile limits, `GamingSunshineAdapter` compatibility parity, `NativeStreamingEngineBoundary` license gate blocking, and component catalog classification.
6. **`.github/workflows/ci-nexadesk.yml` (Modified):**
   - Added `"phase-9/**"` through `"phase-17/**"` to `push.branches` so GitHub Actions CI runs automatically for Phase 9 and subsequent milestone branches.

## 2. Deliberately Excluded / Deferred Scope

- No Phase 10 native binary launching, MSI/APK packaging, or GPL source vendoring (`moonlight-common-c`, `Sunshine` source builds, `nexa-agent.exe` live Desktop launch).
- No mutations to Windows Firewall, `sunshine.conf`, Tailscale, Auto HDR, or physical Moto G34 APK installs.
