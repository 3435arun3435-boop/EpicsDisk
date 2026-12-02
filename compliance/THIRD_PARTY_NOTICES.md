# NexaDesk — Third-Party Software Notices

**Last Generated / Audited:** 2026-12-03  
**Workspace SBOM:** [compliance/SBOM/nexadesk-workspace-sbom.json](SBOM/nexadesk-workspace-sbom.json)  
**Dependency License Table:** [compliance/DEPENDENCY_LICENSES.csv](DEPENDENCY_LICENSES.csv) (`549` resolved components, `30` distinct SPDX license expressions, `0` unspecified)

---

## 1. Pending Top-Level License Notice

NexaDesk's root repository `LICENSE` and final distribution model remain **pending explicit owner sign-off** (`compliance/LICENSE_POLICY.md`). While root `Cargo.toml` currently carries `license = "GPL-3.0-or-later"` for NexaDesk's workspace crates, upstream GPL-3.0 / AGPL-3.0 engines remain strictly isolated across OS process/IPC boundaries (`ADR-0001`, `ADR-0004`).

---

## 2. Out-of-Process Upstream Streaming & Ecosystem Attribution

NexaDesk interacts with or evaluates the following external upstream projects across OS process/network/IPC boundaries (none of these copyleft/source-available C/C++/Java codebases are statically linked into `apps/android`, `apps/desktop`, or `crates/*` today):

- **Sunshine (`SunshineStream/Sunshine`)** — `GPL-3.0-only` + upstream `NOTICE` (Valve / Steam trademark notices preserved). Runs as an external Windows gaming host speaking documented GameStream HTTP/HTTPS protocols. Optional external virtual controller drivers referenced by Sunshine (`LizardByte/libvirtualhid` Virtual HID Broker under LizardByte Source-Available License requiring paid machine license; EOL `nefarius/ViGEmBus` under `BSD-3-Clause`) are explicitly separated and disclosed rather than bundled silently.
- **Moonlight Android (`moonlight-stream/moonlight-android`)** — `GPL-3.0`. Launches on Android strictly via separate-process OS `Intent` (`ShortcutTrampoline`) when installed on device (`com.limelight` / `com.limelight.debug`).
- **Moonlight Common C (`moonlight-stream/moonlight-common-c`)** — `GPL-3.0` + modified `cgutman/enet` (`MIT`). Audited reference protocol / deferred Milestone 3+ candidate; **not linked** in `apps/android`.
- **SDL / SDL3 (`libsdl-org/SDL`)** — `Zlib` (controller capability reference & Phase 2 probe harness).
- **Desktop Mode Research References (`dollarkillerx/NexaDesk` [`AGPL-3.0-or-later`], `rustdesk/rustdesk` [`AGPL-3.0`], `rustdesk/rustdesk-server` [`AGPL-3.0`])** — Audited in Phase 2; Desktop Mode live launch remains gated (`CONDITIONAL_NOT_IMPLEMENTED`).

---

## 3. Development Tooling & Workspace Dependencies

- **Addy Osmani Agent Skills (`addyosmani/agent-skills`)** — `MIT` License (installed subset in `.agents/skills/` with individual upstream `LICENSE` files preserved verbatim).
- **Maestro (`mobile-dev-inc/Maestro`)** — `Apache-2.0` (external Android UI E2E runner; YAML test specs in `apps/android/.maestro/`).
- **Rust Workspace Crates (`cargo` ecosystem)** — Permissive dependencies (`MIT`, `Apache-2.0`, `MPL-2.0`, `Unicode-3.0`, `Zlib`, `BSD-3-Clause`, `ISC`, `Unlicense`, `0BSD`, `CC0-1.0`) generated directly from `Cargo.lock` via `cargo metadata --locked` in [DEPENDENCY_LICENSES.csv](DEPENDENCY_LICENSES.csv).
- **Frontend UI Packages (`npm` — React 19, Vite, TypeScript, Lucide, Tauri API)** — Recorded verbatim from `apps/desktop/package-lock.json` and `apps/macos/package-lock.json` in [DEPENDENCY_LICENSES.csv](DEPENDENCY_LICENSES.csv).
- **Android Client Libraries (`gradle` — AndroidX Core/Activity/Compose BOM/Material3, JUnit 4)** — Compose/AndroidX libraries under `Apache-2.0`; JUnit `4.13.2` (`testImplementation` only) under `EPL-1.0`.
