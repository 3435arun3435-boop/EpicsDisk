# ADR-0007: Component Packaging, Distribution Boundaries, and Licensing Policy

- **Status:** Accepted Engineering Boundary (`production_ready` & Root `LICENSE` Owner Approval Required Before Bundling GPL/AGPL Binaries)
- **Date:** `2026-12-09`
- **Branch:** `phase-9/engine-contracts`
- **Related:** `compliance/LICENSE_POLICY.md`, `compliance/DEPENDENCY_LICENSES.csv`, `compliance/SBOM/nexadesk-sbom.spdx.json`, `docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md`

---

## 1. Verified License Tension Requiring Explicit Owner Resolution

1. `Cargo.toml` (`[workspace.package]`) declares `license = "GPL-3.0-or-later"`, whereas **no root `LICENSE` file exists** (`license_policy = PENDING_OWNER_DECISION` in `Check-NexaDesk-ReleaseHygiene.ps1`).
2. Candidate upstream components carry distinct copyleft/permissive terms:
   - `SunshineStream/Sunshine` (`738edb64`, `v2026.914.233613`): **`GPL-3.0-only`** (+ `NOTICE`). Cannot be statically linked into `GPL-3.0-or-later` or `AGPL-3.0` combined binaries.
   - `moonlight-stream/moonlight-common-c` (`874ac954`) & `moonlight-android` (`b48494cb`): **`GPL-3.0`** (+ bundled `MIT` `cgutman/enet`).
   - `dollarkillerx/NexaDesk` (`1aec0cbb`) & `rustdesk` (`1210eb29`): **`AGPL-3.0-or-later` / `AGPL-3.0`**.
   - `Tailscale` (`v1.106.4`): **`BSD-3-Clause`** client CLI/daemon (commercial control server coordination is proprietary/external service — WireGuard alone does NOT replicate Tailscale coordination).
   - `libsdl-org/SDL` (`b21ee37b`): **`Zlib`** (permissive).
   - `Alia5/VIIPER` (`v0.9.0`): **`GPL-3.0 / MIT`** loopback virtual gamepad target (kernel driver install gated on owner `V-1` approval).
   - `LizardByte/libvirtualhid`: **LizardByte Source-Available License** (requires paid machine license) — **EXPLICITLY EXCLUDED** from NexaDesk distribution.
   - `nefarius/ViGEmBus v1.22.0`: **EOL / Archived (`BSD-3-Clause`)** — Phase 2/3 test reference only; **NEVER** a production dependency.

## 2. Classification Matrix Enforced by `nexadesk_component_catalog()`

| Component | Boundary (`ComponentDistributionBoundary`) | Current Status |
|---|---|---|
| NexaDesk Rust crates / Desktop / macOS / Android shells | `BlockedPendingGplReview` (for unified binary release) | Original code compiles (`583`-component SBOM PASS); awaiting owner root `LICENSE` choice |
| `SunshineStream/Sunshine` | `SeparateProcessGpl` | Out-of-process execution only (`GamingSunshineAdapter`); bundler review required for Phase 11/16 |
| `moonlight-common-c` / `moonlight-android` | `BlockedPendingGplReview` / `ExternalUserProvided` | Intent handoff active today (`ADR-0004`); JNI integration gated on owner GPL-3.0 release approval |
| `dollarkillerx/NexaDesk` | `BlockedPendingGplReview` | Conditional (`live_launch_enabled = false`); Phase 13 evaluates native capture/audio replacement |
| `libsdl-org/SDL` | `InProcessPermissive` | Approved `Zlib` abstraction |
| `Tailscale` | `ExternalUserProvided` | Independent service (`Running` on host); redistribution/installer packaging evaluated in Phase 14/16 |
| `LizardByte/libvirtualhid` | `ExternalUserProvided` (`excluded_from_production = true`) | Prohibited in open-source builds |

## 3. Rules Enforced in Code & Release Tooling

1. `NativeStreamingEngineBoundary` (`crates/host-manager/src/adapters.rs`) blocks execution (`EngineError::LicenseBoundaryBlocked`) whenever `gpl_redistribution_approved == false`.
2. `apps/desktop/src-tauri/tauri.conf.json` preserves `bundle.active: false` until owner license selection, third-party notices, corresponding-source archival plan, and Authenticode/Android keystore signing close in Phase 16.
