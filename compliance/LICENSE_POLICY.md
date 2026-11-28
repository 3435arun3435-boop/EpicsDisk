# Open-Source and License Policy

## Project intent

NexaDesk is intended to be an open-source project. The repository must remain auditable and preserve the provenance and license obligations of every reused component.

## Why the root license is pending

The planned upstream projects use different GPL-family licenses. The legal consequences depend on whether each component is a separate process, a linked library, a modified fork, a combined distribution or a network service. The repository must not guess that one root license automatically covers all components.

For Phase 1:

- No upstream code is copied or vendored.
- Each upstream source remains a separately tracked dependency candidate.
- Original license and notice files must be retained when code is imported.
- The final license for original NexaDesk code and the distribution model must be reviewed before the first integrated release.

## Required compliance artefacts

- `THIRD_PARTY_NOTICES.md`
- `DEPENDENCY_LICENSES.csv` or SPDX document
- Software Bill of Materials (SBOM)
- Upstream commit pin and patch history
- Source-code availability and corresponding-source plan
- Build and distribution notices

## Rules

1. Never remove upstream copyright or license notices.
2. Never relicense third-party code without permission.
3. Keep upstream modifications documented and reproducible.
4. Audit transitive dependencies, drivers and binary assets.
5. Review whether a component is linked, embedded, forked or distributed as a separate process.
6. Review source-code obligations for network-accessible modified components.
7. Do not distribute binaries until license compatibility and required notices/source offers are complete.

This is an engineering compliance policy, not legal advice. Obtain legal review before public binary distribution.
