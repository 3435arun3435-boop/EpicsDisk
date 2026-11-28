# Phase 7 — Hardening, Packaging & Release

## Objective
Prepare a reproducible, auditable and supportable open-source release.

## Workstreams
- Performance profiling: FPS, input latency, RTT, bitrate, packet loss, CPU, GPU, memory and A/V sync.
- Security review: pairing, identity, session permission enforcement, local IPC, relay credentials, file access and revocation.
- Compatibility testing on supported Windows/macOS/Android versions and real controllers.
- License compatibility review, source availability, attribution, SPDX inventory and SBOM.
- Windows installer, macOS signed/notarized packaging where credentials permit, Android APK/AAB.
- Reproducible builds, versioning, release notes and rollback/update process.
- User setup, troubleshooting and privacy documentation.

## Deliverables
- Release candidate builds.
- Test and performance reports.
- Security findings and remediation report.
- License and SBOM package.
- Installation and user documentation.
- Release checklist and signed artifacts where configured.

## Exit gate
All advertised release features have passing tests or clearly documented limitations. No test results, platform support or haptics capability are fabricated. Required source, notices and license obligations are included with the release.
