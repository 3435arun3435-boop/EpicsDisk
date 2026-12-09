# NexaDesk Phase 8 — Secure WAN Implementation Plan & Acceptance Matrix

**Date:** 2026-12-09  
**Branch:** `phase-8/secure-wan-remote-streaming`

| Sub-Phase | Deliverable | Automated Software Verification | Physical / Owner Gate |
|---|---|---|---|
| **8.0** | Architecture, Threat Model, Diagnostics Spec, Implementation Plan | Markdown links & release hygiene | — |
| **8.1** | `crates/client-core/src/wan.rs` + `crates/host-manager/src/wan.rs`: NAT/CGNAT/IPv4/IPv6/Direct-vs-Relay diagnostics, latency stats (`avg/med/p95/p99/jitter/loss`), IP masking | Unit tests for CIDR/NAT/CGNAT, IP masking, latency quantiles, Windows read-only probe | Separate-network live probe (`PENDING`) |
| **8.2** | `WanTunnelProvider` abstraction + `TailscaleOverlayParser` + disabled-by-default security guard + `WanAdaptiveController` (`0.45 GB/hr` meter + downgrade) | Deterministic simulated direct/relay/failover/drop/downgrade/auth-rejection unit tests | Tailscale/WireGuard CLI install & login (`OWNER APPROVAL REQUIRED`) |
| **8.3** | `HostManager` WAN IPC commands (`GetWanDiagnostics`, `GetWanSessionStatus`, `SetWanConfig`, `DisconnectWanSession`) + `services/control-plane` `/api/v1/wan/status` & `/api/v1/wan/config` | Named Pipe IPC + real TLS Control Plane server WAN gating & revocation integration tests | Sunshine Desktop streaming over live overlay (`PENDING`) |
| **8.4** | Desktop (`WanRemotePage.tsx`) + Android (`WanRemoteManager.kt`, `NexaDeskAppScreens.kt` 3-mode selector, `AndroidGamingCoordinator.kt`, `VpnService` readiness guard) | Desktop TS tests + Android JUnit4 tests (`WanStreamingAndRegressionTest.kt`) covering USB, offline Wi-Fi, WAN pairing/revocation/adaptive downgrade | Physical Moto G34 mobile-data test (`PENDING OWNER APPROVAL & DUAL NETWORK`) |
| **8.5–8.7** | Real cross-network Desktop/Input/Audio/Reconnect tests + latency/FPS/data report + security verification | Simulated E2E security/regression suite PASS; physical E2E checklist prepared | Real Location A + Location B test (`PENDING`) |
| **8.8** | Release integration, SBOM check, status/changelog reconciliation, full CI (`windows`, `macos`, `android`, `frontend`) | Full workspace Clippy/test, Gradle test+APK, npm test+build, Pester, SBOM `--check`, Hygiene, 4/4 CI PASS | `production_ready` remains `false` until physical gates pass |
