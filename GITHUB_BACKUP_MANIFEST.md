# NexaDesk — GitHub Backup Manifest

**GitHub Repository:** `https://github.com/3435arun3435-boop/EpicsDisk.git`  
**Backup Audit Date:** 2026-11-30  
**Git Storage Health:** `.git` is ~`1 MB`; **all tracked files are well under 1 MB** (Git LFS unnecessary; `0` silent omissions).

---

## 1. Preserved Branches & Tags on GitHub

| Git Reference | Scope Preserved |
|---|---|
| `main` (`6af6d4e`) | Closed Phase 1 architecture, roadmap, specs, and governance |
| `phase-2/engine-poc` (`0145b3a`) | Full Phase 2 upstream compatibility, hardware probes & POC logs |
| `phase-2/final-poc-closeout` (`10bcb2c`) | Frozen Phase 2 closeout baseline (One-Click scripts, LAN docs, closeout gate) |
| `tag: phase-2-frozen-2026-11-29` (`10bcb2c`) | Immutable freeze marker for Phase 2 |
| `phase-3/gate-and-contracts` (`6f62614`) | Phase 3 gate contracts |
| `phase-3/native-host-manager` | **Complete Phase 3 implementation**, tests (`33` Rust / `9` TS / `23` PS1), sanitized **G-1 Run 2 (`INCONCLUSIVE`)** evidence, safe `.env.example`, and backup/restore/continuation guides |

---

## 2. Tracked Repository Inventory Included in Backup

- **Rust Backend (`crates/host-manager/`):** `main.rs`, `lib.rs`, `manager.rs`, `ipc.rs`, `process.rs`, `adapters.rs`, `capabilities.rs`, `model.rs`, `error.rs`, `telemetry.rs`, `stutter.rs`, `gaming_profiles.rs`, `network_failover.rs`, `virtual_gamepad.rs`, `desktop_hdr.rs`, `desktop_audio.rs`.
- **Rust Test Suites (`crates/host-manager/tests/`):** `host_manager_tests.rs`, `stability_and_failover_tests.rs`, `milestone4a_tests.rs`, `stutter_incident_tests.rs`, `desktop_pipeline_tests.rs`, `network_recovery_tests.rs`, plus `apps/desktop/src-tauri/tests/bridge_tests.rs`.
- **Frontend & Tauri App (`apps/desktop/`):** React 19 + TypeScript components, `statusHelpers.ts/.test.ts`, `desktopInputController.ts/.test.ts`, `src-tauri/` system tray + Named Pipe async bridge, `package-lock.json`.
- **Windows Scripts (`scripts/windows/`):** `NexaDesk-Gaming-Common.ps1`, `Start-NexaDesk-Gaming.ps1`, `Stop-NexaDesk-Gaming.ps1`, `Check-NexaDesk-Gaming.ps1`, `Install-NexaDesk-Shortcuts.ps1`, `Start-NexaDesk-Gaming-SoakTest.ps1` (`4883482` fixes), `Stop-NexaDesk-Gaming-SoakTest.ps1`, `Mark-NexaDesk-Incident.ps1`, `Test-NexaDesk-GamingLauncher.ps1`.
- **Documentation & Phase 1–3 Reports (`docs/`, root `.md`):** Architecture, ADRs, SBOM/compliance, Phase 1–3 gate/acceptance/root-cause reports, user guides, plus the 5 master backup/restore/cleanup/continuation docs.
- **Preserved Sanitized G-1 Run 2 Evidence (`docs/phase-3/evidence/g1-run2-20261130-141612/`):**
  - `summary.json` (sanitized `%LOCALAPPDATA%\NexaDesk\...` path, verdict **`INCONCLUSIVE`** preserved verbatim)
  - `samples.csv` (`294` 1-second samples)
  - `stutter_events.json` (`2` `VRAM_PRESSURE` records)
  - `SUNSHINE_LOG_EXCERPT.md` (sanitized `13:23`, `14:09`, and `14:16–14:21` observations)

---

## 3. Excluded Files & Rationale (Verified Never Pushed)

| Excluded Local Path / Pattern | Why Excluded | Recovery / Replacement Method |
|---|---|---|
| `target/` (`~4.04 GB`) & `apps/desktop/dist/` (`0.26 MB`) | Reproducible Rust/Tauri/Vite build caches | Rebuilt cleanly via `cargo build --release` & `npx tauri build --no-bundle` |
| `apps/desktop/node_modules/` (`~124.4 MB`) | Reproducible npm packages locked via `package-lock.json` | Restored deterministically via `npm ci` |
| `.phase2-work/` (`~1.52 GB`: upstream clones/builds/ETL scratches/logs/`.wfw` backup) | Gitignored third-party upstream clones, multi-hundred-MB compiled `.exe`/`.apk` artifacts, & local system `.wfw` backup | Upstream commit SHAs pinned in `UPSTREAMS.md` (`compliance/SBOM/`); key findings documented in `docs/phase-2/*` |
| `<Sunshine>\config\credentials\`, `sunshine_state.json` | Host TLS keys, admin web password hash, Moonlight paired client certs (**SECRET/MACHINE-SPECIFIC**) | Re-pair Moonlight & set Web UI password cleanly after fresh Sunshine install |
| `%LOCALAPPDATA%\NexaDesk\incidents\20261130-0049-20min-stutter` (`~2.48 MB`) & raw soak/logs (`0.07 MB`) | Raw verbose PC/Android logs (`1.49 MB` ADB logcat + `8,717` line Sunshine log) | Complete forensic analysis & findings already preserved in `STUTTER_INCIDENT_20MIN_ROOT_CAUSE_REPORT.md` |
| `artifacts/phase-2/phase2-preflight.txt` | Machine hardware dump (gitignored) | Regenerated via `scripts/phase2_preflight.ps1` |
