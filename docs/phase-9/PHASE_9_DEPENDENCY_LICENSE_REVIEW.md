# NexaDesk — Phase 9 Dependency & License Review

**Date:** `2026-12-09`  
**Branch:** `phase-9/engine-contracts`  
**Baseline SBOM:** `compliance/SBOM/nexadesk-sbom.spdx.json` (**`583`** verified components; zero new external Cargo/npm/Gradle crates added in Phase 9)

---

## 1. Phase 9 Dependency Impact

- **New Cargo crates added:** **`0`** (all Phase 9 contracts in `crates/host-manager/src/contracts.rs` reuse existing workspace crates `serde` and `std`).
- **New npm / Gradle dependencies added:** **`0`**.
- **Unreviewed GPL source code vendored:** **`0`** lines (`moonlight-common-c`, `Sunshine`, `rustdesk`, and `dollarkillerx/NexaDesk` source remain external to this repository).

## 2. Programmatic Component Inventory (`nexadesk_component_catalog()`)

| Component | Version / Commit Pin | License | Boundary (`contracts.rs`) | Approved for Direct Bundling Today? | Required Action Before Phase 11/12/16 Packaging |
|---|---|---|---|---|---|
| `nexadesk-workspace` | `0.1.0` | `GPL-3.0-or-later` (`Cargo.toml`; no root `LICENSE`) | `BlockedPendingGplReview` | No | Owner root `LICENSE` choice reconciling `Cargo.toml` vs `Sunshine` (`GPL-3.0-only`) |
| `SunshineStream/Sunshine` | `v2026.914.233613` (`738edb64`) | `GPL-3.0-only` + `NOTICE` | `SeparateProcessGpl` | Out-of-process compatibility ONLY | Corresponding-source offer, `NOTICE`, and installer packaging plan |
| `moonlight-stream/moonlight-android` | `v12.2` (`b48494cb`) | `GPL-3.0` | `ExternalUserProvided` | No (separate APK `Intent` boundary) | Kept cleanly isolated (`ADR-0004`) |
| `moonlight-stream/moonlight-common-c` | `874ac954` (+ `cgutman/enet` `MIT`) | `GPL-3.0` + `MIT` | `BlockedPendingGplReview` | **NO** | Explicit owner GPL-3.0 Android approval before Phase 12 JNI work (`ADR-0006`) |
| `dollarkillerx/NexaDesk` | `v0.1.48` (`1aec0cbb`) | `AGPL-3.0-or-later` | `BlockedPendingGplReview` | **NO** | Evaluate network corresponding-source or replace in Phase 13 |
| `Tailscale` | `v1.106.4` (`88274021`) | `BSD-3-Clause` | `ExternalUserProvided` | Separate service approved (`Running`) | Document redistribution/installer rules in Phase 14/16 (`ADR-0007`) |
| `libsdl-org/SDL` | `3.4.20` (`b21ee37b`) | `Zlib` | `InProcessPermissive` | Yes (permissive) | Preserve Zlib notice |
| `Alia5/VIIPER` | `v0.9.0` | `GPL-3.0` / `MIT` | `BlockedPendingGplReview` | **NO** (`Unavailable`) | Explicit owner `V-1` driver approval in Phase 15 |
| `LizardByte/libvirtualhid` | `excluded` | Paid Source-Available | `ExternalUserProvided` (`excluded_from_production=true`) | **PROHIBITED** | Permanently excluded from NexaDesk builds |

## 3. Compliance Decision

Phase 9 adds **zero** license debt and codifies `LicenseBoundaryBlocked` checks so downstream phases cannot silently bundle unapproved GPL/AGPL components (`ADR-0007`).
