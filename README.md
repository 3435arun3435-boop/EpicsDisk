# NexaDesk

**A personal, open-source remote computing platform for desktop control and game streaming.**

NexaDesk unifies two specialist engines behind one adaptive experience:

- **Desktop mode:** evaluate RustDesk and the existing `dollarkillerx/NexaDesk` QUIC remote-desktop project as upstream candidates; select after a build/integration comparison.
- **Gaming mode:** Sunshine + Moonlight-based game streaming.

The product targets Windows 11 and macOS as host platforms, with Android and macOS clients. The UI detects device capabilities and proposes the right experience: Gaming-first on Android phones and Desktop-first on MacBooks, while always allowing a manual mode switch.

> **Current status (`2026-12-03` reconciliation — NOT `PRODUCTION READY`):**
> - **Phase 1 (`main` @ `6af6d4e`):** Complete — repository governance, architecture, and upstream license audit.
> - **Phase 2 (`phase-2/final-poc-closeout` & `phase-2-frozen-2026-11-29` @ `10bcb2c`):** **Formally Frozen** — Sunshine + Moonlight (`com.limelight.debug`) + VB-CABLE + `ViGEmBus v1.22.0` (`DetectedTestOnly`) POC.
> - **Phase 3 (`phase-3/native-host-manager` @ `949de0e`):** Windows Native Host Manager (`crates/host-manager/`), Named Pipe IPC, Tauri 2 + React 19 tray UI (`apps/desktop/`), and `1s` soak telemetry verified in unit/IPC suites; **9 physical validation gates remain `PHYSICAL VALIDATION PENDING`** (`G-1 Run 2 = INCONCLUSIVE`).
> - **Phase 4 (`phase-4/android-real-gaming-integration`) & Phase 5 (`phase-5/controller-gaming`):** `UNIT VERIFIED` + CI PASS (`#46990905766` across Windows/macOS/Android). Kotlin + Jetpack Compose Android client (`apps/android/` — `19/19` JVM JUnit4 w/ in-process crypto doubles + `app-debug.apk`), `6` Maestro UI flows (`IMPLEMENTED`, not yet executed on hardware), `Test-NexaDesk-Android-Physical.ps1` harness, and `549`-component workspace SBOM are on disk; **physical `Moto G34 5G` / controller hardware tests remain `PHYSICAL VALIDATION PENDING`, and Apple `macOS` native hardware execution remains `BLOCKED`**.
> - **Phases 6–7:** Release readiness prep documented only (`docs/phase-7/RELEASE_AND_UPGRADE_READINESS.md`); not started. See [PROJECT_MASTER_STATUS.md](PROJECT_MASTER_STATUS.md) and [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).
>
> **Naming note:** An unrelated public repository already uses the exact name “NexaDesk” for a remote-desktop product. The app name remains a working title; use the distinct GitHub slug `nexadesk-personal-control` unless the owner chooses another name.

## Product decisions

| Decision | Selection |
|---|---|
| Source strategy | Open-source project; hybrid upstream reuse |
| Desktop engine | RustDesk vs. existing NexaDesk QUIC project (Phase 2 comparison) |
| Gaming host | Sunshine (subject to platform capability checks) |
| Gaming clients | Moonlight Android and Moonlight Qt (subject to native integration proof-of-concept) |
| Desktop shell | Tauri 2 + React + TypeScript + Rust |
| Android client | Kotlin + Jetpack Compose; evaluate native Moonlight integration |
| macOS native layer | Swift helpers and native frameworks where required |
| Device detection | Native OS + form factor + input capabilities + session mode |
| Gamepad abstraction | SDL3 Gamepad on supported desktop targets; native Android and Apple GameController adapters |
| Controller feedback | Runtime-detected rumble/haptics; no universal support assumption |
| Connectivity | Selected desktop engine networking; Sunshine/Moonlight gaming networking; private VPN first for remote gaming |

## Seven development phases

1. **Foundation & repository governance** — project structure, requirements, architecture, upstream/license audit baseline, controller/haptics specification.
2. **Upstream engine proof-of-concepts** — build and test RustDesk, the existing NexaDesk QUIC project, Sunshine, Moonlight and controller capability paths independently.
3. **Host integration** — Windows and macOS host adapters, permissions, capture/audio/encoder integration and host lifecycle.
4. **Client applications & adaptive UI** — Android and macOS clients, device detection, Gaming-first / Desktop-first experience.
5. **Controller & gaming experience** — Xbox/XInput-compatible and generic controller discovery, remapping, virtual controls, rumble/haptics.
6. **Unified connectivity & advanced features** — session routing, device registry, secure remote access, file/clipboard, monitors and system actions.
7. **Hardening, packaging & release** — performance/security/license testing, installers, documentation and reproducible releases.

See [docs/ROADMAP.md](docs/ROADMAP.md), [docs/phase-1/PHASE_1_EXECUTION_PLAN.md](docs/phase-1/PHASE_1_EXECUTION_PLAN.md), [docs/phase-1/PHASE_1_REPORT.md](docs/phase-1/PHASE_1_REPORT.md), and the individual `docs/phase-2/` through `docs/phase-7/` plans.

## Repository layout

```text
NexaDesk/
├── apps/                 # Desktop shell and Android client
├── crates/               # Shared Rust core and engine adapters (introduced in later phases)
├── platform/             # Windows and macOS native integrations
├── controllers/          # Controller discovery, mapping and haptics contracts
├── engines/              # Upstream engine integration boundaries
├── services/             # NexaDesk control plane
├── infrastructure/       # Self-hosting and private-network deployment
├── compliance/           # License inventory, SBOM and third-party notices
├── tests/                # Test plans and future automated tests
├── docs/                 # Architecture, decisions, research and phase records
└── DEVELOPMENT_STATUS.md # Source of truth for current implementation status
```

## Start here

1. Read [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md).
2. Read [docs/ROADMAP.md](docs/ROADMAP.md).
3. Read [docs/architecture/FINAL_ARCHITECTURE.md](docs/architecture/FINAL_ARCHITECTURE.md).
4. Read [docs/phase-1/PHASE_1_EXECUTION_PLAN.md](docs/phase-1/PHASE_1_EXECUTION_PLAN.md).
5. Do not vendor or modify upstream code until the Phase 2 license/build/integration checks are recorded.

## Development principles

- Never claim a feature is implemented without code and test evidence.
- Preserve upstream license files, copyright notices, and provenance.
- Keep upstream engines independently versioned and isolated behind adapters/process boundaries until legal and technical review approves tighter integration.
- Detect controller capabilities at runtime; never infer rumble support from the controller brand alone.
- Keep host-side remote access visible, authenticated, permission-scoped and revocable.
- Record every material architecture decision, phase result, dependency pin and release change in this repository.

## Licensing status

The project is intended to be open source. While root `Cargo.toml` sets `license = "GPL-3.0-or-later"` across the Rust workspace crates as a placeholder, the final repository-wide top-level `LICENSE` file and distribution model are **still pending explicit owner sign-off** because candidate upstreams span `GPL-3.0-only` (`Sunshine`), `GPL-3.0` (`moonlight-android` / `moonlight-common-c`), and `AGPL-3.0` (`dollarkillerx/NexaDesk` / `rustdesk`). Until resolved, GPL-3.0 upstream C/Android libraries are kept strictly across OS process/IPC boundaries (`ADR-0004`). See [compliance/LICENSE_POLICY.md](compliance/LICENSE_POLICY.md) and [docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md](docs/phase-4/UPSTREAM_REUSE_AND_LICENSE_IMPACT_REPORT.md).
