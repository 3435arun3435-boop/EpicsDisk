# ADR-0008: Smart Component Manager and Per-User Windows Runtime

- **Status:** Proposed for Phase 10 implementation review
- **Date:** 2026-12-09
- **Branch:** `phase-10/windows-native-runtime`
- **Supersedes:** None
- **Related:** ADR-0005, ADR-0006, ADR-0007; Phase 9 typed engine contracts

## Context

NexaDesk's product goal is a single end-user application with a managed backend. Users should not have to manually locate, configure, and launch each runtime component. At the same time, components require independent versioning, integrity checks, lifecycle supervision, rollback, license enforcement, and safe updates.

Phase 9 introduced typed engine and component distribution boundaries. Existing Host Manager code already owns process supervision and process-ownership protections. Component package lifecycle is a distinct responsibility and must not duplicate process supervision.

Windows capture and interactive media need the signed-in desktop session. A conventional Windows Service runs in Session 0 and is not the default execution context for desktop capture.

## Decision

1. Introduce a distinct Component Manager boundary. Prefer a small `crates/component-manager` crate if a dependency audit confirms a clean separation; otherwise document the narrower module alternative before coding.
2. Component Manager owns authenticated manifests, component eligibility, HTTPS download, signature/hash verification, staging, installation, update, repair, rollback, uninstall, and inventory.
3. Host Manager remains the owner of running-process lifecycle, session state, engine health, and process identity/ownership.
4. The Desktop Setup Center is a presentation layer; all success/failure state comes from backend operations and persisted inventory.
5. Default installed scope is per-user, under a NexaDesk-owned directory with restrictive ACLs. A machine-wide install requires a separate elevation and owner-approval design.
6. Default runtime is a per-user background process in the interactive session. Do not use Session 0 Windows Service for desktop/media work by default.
7. Production manifests must be signed by a reviewed, pinned trust root. No production package installation when that trust root is absent.
8. Every package must pass catalog allowlisting, platform/version/dependency validation, license eligibility, size limit, HTTPS origin validation, SHA-256 validation, and publisher-signature policy where applicable.
9. Installation is transactional: stage, validate, atomically promote, health-check, and retain a rollback target.
10. GPL/AGPL, source-available, paid, Tailscale, virtual HID, and kernel driver distribution stays blocked unless the owner-approved license/security/release gates are satisfied. ADR-0007 remains authoritative.
11. No firewall, route, registry, service, driver, GPU/HDR, or connected-device changes are authorized by this ADR.

## Consequences

Positive:
- One NexaDesk experience can manage separately versioned runtime components.
- Component updates and rollbacks can be audited and tested independently.
- Existing Host Manager process ownership remains the single source of truth for running engines.
- User-level runtime aligns with interactive desktop/media requirements.

Trade-offs:
- Requires manifest signing-key governance and secure package hosting.
- Per-user installation may not provide every machine-wide startup scenario.
- Some components remain blocked until license and redistribution approvals.
- Phase 10 cannot claim single-app streaming until Phase 11/12 integrate a compliant media engine/client.

## Alternatives considered

- **External apps manually installed by the user:** rejected as the target UX because it conflicts with the single-app experience.
- **One monolithic installer containing all upstream binaries:** rejected until licensing, signatures, notices, SBOM and update/rollback obligations are resolved.
- **Windows Service for all runtime work:** rejected as the default because interactive desktop capture/media cannot be assumed to work correctly in Session 0.
- **Rewrite all streaming/media engines:** rejected as unnecessarily risky and slow; use a hybrid architecture behind NexaDesk-owned contracts.
