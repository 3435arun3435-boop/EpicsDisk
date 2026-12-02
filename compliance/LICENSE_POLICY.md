# Open-Source and License Policy

## Project intent

NexaDesk is intended to be an open-source project. The repository must remain auditable and preserve the provenance and license obligations of every reused component.

## Why the root license decision remains pending

> **Note (`2026-12-03` reconciliation):** Root `Cargo.toml` currently declares `[workspace.package] license = "GPL-3.0-or-later"` for NexaDesk's original Rust workspace crates, **but no root `LICENSE` file has been approved yet**. Importantly, `SunshineStream/Sunshine` uses `GPL-3.0-only` (which cannot be linked into a `GPL-3.0-or-later` combined binary), while `moonlight-android` / `moonlight-common-c` are `GPL-3.0` and Desktop candidates (`dollarkillerx/NexaDesk`, `rustdesk`) are `AGPL-3.0`. Therefore, static/JNI linking of upstream GPL-3.0 / AGPL-3.0 engines remains blocked until the owner finalizes the repository-wide license and distribution boundary (`docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md`).

The candidate upstream projects verified on `2026-11-28` span multiple open-source and source-available license families:

- **Desktop Mode candidates (`dollarkillerx/NexaDesk`, `rustdesk/rustdesk`, `rustdesk/rustdesk-server`):** `AGPL-3.0` / `AGPL-3.0-or-later` (plus nested third-party crates such as `third_party/dimpl` under `MIT OR Apache-2.0`). AGPL-3.0 triggers corresponding-source obligations for network-accessible modified versions.
- **Gaming Mode stack (`SunshineStream/Sunshine`, `moonlight-stream/moonlight-android`, `moonlight-stream/moonlight-qt`):** `GPL-3.0` (plus trademark/attribution notices such as Sunshine's `NOTICE`).
- **Desktop gamepad abstraction (`libsdl-org/SDL`):** `Zlib` license.
- **Host-side virtual gamepad drivers (flag for manual review):** Sunshine's current Windows/macOS documentation references `Virtual HID Broker` (`libvirtualhid`), which uses the **LizardByte Source-Available License** and requires a paid machine license, alongside legacy end-of-life `ViGEmBus` on Windows.

The legal consequences depend on whether each component is run as a separate process over IPC, linked as a library, modified as a fork, distributed as a combined installer, or exposed as a network service. The repository must not guess that one root license automatically covers all components.

For Phase 1:

- No upstream code is copied or vendored.
- Each upstream source remains a separately tracked dependency candidate.
- Original license and notice files (including non-standard filenames such as `LICENCE`, `LICENSE.txt`, and `NOTICE`) must be retained when code is imported.
- The final license for original NexaDesk code and the distribution model must be reviewed and approved before the first integrated release.

## Required compliance artefacts

- `THIRD_PARTY_NOTICES.md`
- `DEPENDENCY_LICENSES.csv` or SPDX document
- Software Bill of Materials (SBOM)
- Upstream commit pin and patch history
- Source-code availability and corresponding-source plan
- Build and distribution notices (including any optional external driver disclosures)

## Rules

1. Never remove upstream copyright, trademark, or license notices (`LICENSE`, `LICENCE`, `NOTICE`, etc.).
2. Never relicense third-party code without permission from the copyright holders.
3. Keep upstream modifications documented and reproducible.
4. Audit transitive dependencies, drivers, submodules, and binary assets.
5. Review whether each component is linked, embedded, forked, or distributed/launched as a separate process.
6. Review corresponding-source obligations for network-accessible modified AGPL-3.0 components.
7. Clearly separate optional proprietary or source-available external drivers from the open-source core, and disclose licensing/cost constraints before installation.
8. Do not distribute binaries until license compatibility, required notices, and corresponding-source offers are complete.

This is an engineering compliance policy, not legal advice. Obtain legal review before public binary distribution.
