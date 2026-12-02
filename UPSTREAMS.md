# Upstream Sources

Audited commit SHAs below were cloned unmodified into `.phase2-work/upstream/` on `2026-11-28` for Phase 2 inspection (reproducible builds remain `BLOCKED` pending toolchain installation; do not use floating `main`/`master` branches for production builds). See [docs/research/UPSTREAM_REPOSITORY_AUDIT.md](docs/research/UPSTREAM_REPOSITORY_AUDIT.md) and [compliance/THIRD_PARTY_LICENSE_AUDIT.md](compliance/THIRD_PARTY_LICENSE_AUDIT.md).

- Existing NexaDesk QUIC project (`AGPL-3.0-or-later`): https://github.com/dollarkillerx/NexaDesk — branch `main`, release `v0.1.48`, audited commit `1aec0cbb244bdfe7c84bae6a32bf17a304156327`
- RustDesk (`AGPL-3.0`): https://github.com/rustdesk/rustdesk — branch `master`, release `1.5.3`, audited commit `1210eb292c7b91b2435b7f53b5e4ae57a3805cca`
- RustDesk Server OSS (`AGPL-3.0`): https://github.com/rustdesk/rustdesk-server — branch `master`, release `1.1.16` (`Cargo.toml` `1.1.17`), audited commit `680b60395ecf99a76f74a1d934e453bb6e5e0aa2`
- Sunshine (`GPL-3.0-only`, canonical org migrated from `LizardByte/Sunshine`): https://github.com/SunshineStream/Sunshine — branch `master`, release `v2026.914.233613` (`v2026.1128.53041` on HEAD), audited commit `738edb646494753fed1a4e4155389ae8e6e11fba`
- Moonlight Android (`GPL-3.0`): https://github.com/moonlight-stream/moonlight-android — branch `master`, release `v12.2`, audited commit `b48494cb96bff23d8886c4775cc4f39a1075495d`
- Moonlight Qt (`GPL-3.0`): https://github.com/moonlight-stream/moonlight-qt — branch `master`, tag `v6.2.0` + master, audited commit `a85f933ed0bcdefd47e70719a3b8d2f98b840897`
- SDL / SDL3 (`Zlib`): https://github.com/libsdl-org/SDL — branch `main`, version `3.5.0` dev (`release-3.4.20` latest tag), audited commit `b21ee37bbb6eeb37b76202403b7515e787d3a24a`

## Phase 4 Dev/QA Tooling & Additional Evaluated Upstreams (`2026-12-03`)

See [docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md](docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md) for the full reuse & license gate analysis:

- Addy Osmani Agent Skills (`MIT`): https://github.com/addyosmani/agent-skills — selected AI engineering skill subset installed into `.agents/skills/` (with upstream `LICENSE` preserved per skill).
- Maestro (`Apache-2.0`): https://github.com/mobile-dev-inc/Maestro — external Android UI E2E test runner (declarative flows in `apps/android/.maestro/`; no runtime code linked).
- WebdriverIO Tauri Service (`MIT`, `@wdio/tauri-service`): https://webdriver.io/docs/wdio-tauri-service — evaluated as Windows-only Tauri E2E dev/CI candidate (`macOS` `WKWebView` unsupported by `tauri-driver`).
- Moonlight Common C (`GPL-3.0`, pinned `cgutman/enet` `MIT` submodule): https://github.com/moonlight-stream/moonlight-common-c — deferred JNI Option B candidate (gated on top-level GPL-3.0 license decision; never substitute system `libenet`).
- CapSoftware `scap` (`MIT`): https://github.com/CapSoftware/scap — evaluated as raw frame-capture component only (NOT a full Desktop Mode engine; not adopted during Android Gaming sprint).
- `hamzalgh/Virtual-Gamepad` (retired `ViGEmBus`): **REJECTED** — obsolete/unavailable and coupled to EOL `ViGEmBus`.
