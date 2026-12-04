# NexaDesk — Project Master Status

**Last Reconciled:** 2026-12-04 *(preserving `2026-11-30` Milestone 2 & Phase 3 historical backups)*  
**Canonical GitHub Repository:** `https://github.com/3435arun3435-boop/EpicsDisk.git`  
**Active Development Branch:** `phase-6/telemetry-soak-hardening` *(child branch from `phase-6/secure-control-plane-mvp` @ `0d61ccd6`; `phase-4/software-implementation-slices` @ `78cd9564`; `phase-4/audit-and-continuation` @ `df4c0128`; `phase-4/ci-gradle-and-g1-validation` @ `c5ab094`; `phase-3/native-host-manager` preserved at `949de0ed`)*  
**Verified 4/4 CI Baseline (`0d61ccd6`):** Prior `phase-6/secure-control-plane-mvp` CI verified; updated CI run triggered on `phase-6/telemetry-soak-hardening` (`ci-nexadesk.yml` now includes `Start-NexaDesk-Gaming-SoakTest.Tests.ps1`).  
**Master Repository Audit:** [`docs/MASTER_PROJECT_AUDIT.md`](docs/MASTER_PROJECT_AUDIT.md)  
**Phase 6 Control Plane Report:** [`docs/PHASE_6_CONTROL_PLANE_IMPLEMENTATION_REPORT.md`](docs/PHASE_6_CONTROL_PLANE_IMPLEMENTATION_REPORT.md)  
**Gaming Telemetry Hardening Report:** [`docs/GAMING_TELEMETRY_HARDENING_REPORT.md`](docs/GAMING_TELEMETRY_HARDENING_REPORT.md)  
**Overall Project Gate:** **NOT `PRODUCTION READY` — Software/Telemetry Verified (`19/19` Pester + `50/50` PowerShell Launcher + `583`-component SBOM `--check` + `RELEASE_HYGIENE_PASS`; Rust/Android/Frontend untouched) | Post-Hardening Soak Benchmark & Controlled A/B `G-1..G-4` `PENDING`, Apple HW `BLOCKED`**

---

## 1. Phase Gate Summary

| Phase | Branch / Tag | Status | Verified Highlights |
|---|---|---|---|
| **Phase 1 — Foundation** | `main` (`6af6d4e`) | **COMPLETE** | Architecture (`FINAL_ARCHITECTURE.md`, `ADR-0001`), 7-phase roadmap, Desktop vs Gaming engine split, mode precedence, controller/haptics spec, license/governance baseline, 0 broken links. |
| **Phase 2 — Open-Source Engine POC** | `phase-2/final-poc-closeout` (`10bcb2c`, tag `phase-2-frozen-2026-11-29`) | **FORMALLY FROZEN** | Verified Windows toolchains, clean upstream builds (`SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk`, `moonlight-android`), `Sunshine v2026.914.233613` + `Moto G34 5G` live LAN gaming, `VB-CABLE` headless audio, `ViGEmBus` `PAD-02` USB OTG & `PAD-07` SDL3 probes, Private+LocalSubnet firewall cleanup, One-Click Gaming scripts. |
| **Phase 3 — Native Host Manager & Stutter Stabilization** | `phase-3/native-host-manager` (`949de0ed`) | **UNIT/INTEGRATION VERIFIED / `PHYSICAL VALIDATION PENDING`** | Native Rust Host Manager (`crates/host-manager/`), Named Pipe IPC w/ current-user SID DACL, Tauri 2 + React 19 System Tray dashboard (`apps/desktop/`), GTX 1650 telemetry + 14-cause stutter classifier + adaptive profiles, LAN/VPN failover + recovery hardening, `VirtualGamepadBackend` + `VIIPER` proposal, Desktop HDR scRGB/`SurfaceCacheKey` + Audio state machine + Mobile Touch/Trackpad controller, `1s` soak collector (`4883482`), and G-1 Run 2 `INCONCLUSIVE` evidence preserved. |
| **Phase 4 — Client Applications (Android + macOS)** | `phase-4/android-real-gaming-integration` | **UNIT VERIFIED + CI PASS / `PHYSICAL VALIDATION PENDING` (`macOS` HW `BLOCKED`)** | `crates/client-core` (`4/4` PASS), Android GameStream HTTP/HTTPS `:47989/:47984` pairing + `AndroidKeyStore` AES-GCM vault + bounded polling & recovery + `MoonlightNativeBridge` (`ADR-0004`) (`19/19` JUnit4 PASS + `app-debug.apk`), 6 Maestro UI flows (`IMPLEMENTED`, not yet executed on device), repeatable `Test-NexaDesk-Android-Physical.ps1`, `apps/macos` shell + CI `macos-latest` (`swiftc` + Cargo release PASS; Apple HW `BLOCKED`), `549`-component workspace SBOM + notices. |
| **Phase 5 — Controller & Gaming Ecosystem** | `phase-5/controller-gaming` | **UNIT VERIFIED / HARDWARE & `V-1` `PENDING`** | `crates/controller-core` (`4/4` PASS), `AndroidControllerBridge` + `GCController` shim, zero kernel driver coupling (`VIIPER` remains `Unavailable`). Physical controllers & `V-1` approval pending. |
| **Phase 6–7** | `phase-6/secure-control-plane-mvp` | **MVP SOFTWARE IMPLEMENTED (`NOT PRODUCTION READY`)** | Real `services/control-plane` server (Axum + SQLite WAL migrations + `rustls` TLS + pinned client transport, QR pairing, device revocation, sessions, file/clipboard/power gates; `8/8` integration tests PASS) and deterministic `583`-component SBOM `--check` + release manifest/hygiene automation; WAN relay deployment, root `LICENSE`, release signing, and physical gates remain open. |

---

## 2. Preserved Branches & Tag References

| Reference | Commit SHA | Purpose |
|---|---|---|
| `main` | `6af6d4e` | Closed Phase 1 baseline |
| `phase-2/engine-poc` | `0145b3a` | Historical Phase 2 POC branch |
| `phase-2/final-poc-closeout` | `10bcb2c` | **Frozen** Phase 2 baseline |
| `tag: phase-2-frozen-2026-11-29` | `10bcb2c` | Immutable Phase 2 freeze tag |
| `phase-3/gate-and-contracts` | `6f62614` | Phase 3 gate contracts checkpoint |
| `phase-3/native-host-manager` | *(HEAD after backup commit)* | Active Phase 3 codebase & evidence source of truth |

---

## 3. Physical Validation Status (9 Open Owner Items)

| Test ID | Scope | Current Evidence Status |
|---|---|---|
| **G-1** | 5-min Controlled `tlou-i` Gameplay Smoke | **`INCONCLUSIVE` *(plus Live `17.3m` Diagnostic Run `20261203-054750`)* ** | Run 2 (`20261130-141612`) had `tlou-i` active only `5.5s`. Real `2026-12-03` Moto G34 Wireless ADB session (`20261203-054750`, `1251.7s` total, `1039` active `tlou-i.exe` samples, `active_sessions=1`, `0` mid-game `NvEnc`/`WSAENOBUFS`) exposed `5` startup `NvEnc` timeouts (`00:20:01–09Z`) before `Display 4125` HDR, `collectionGapCount=4` (collector WMI block), VRAM `91.5%`, Moto G34 skin `42.995C` / `18%` battery, and missing Moonlight overlay stats; formal `G-1` re-run pending with hardened collector + overlay stats. |
| **G-2** | 20-min Stutter Regression Comparison | **`PENDING OWNER ACTION`** (blocked on clean active G-1). |
| **G-3 / G-4** | 2 x 30-min Sustained Gameplay Repeats | **`PENDING OWNER ACTION`** (blocked on G-2). |
| **D-1** | Physical HDR Monitor Toggle (`Use HDR`) | **`PENDING OWNER ACTION`** (unit-tested in `desktop_pipeline_tests.rs`). |
| **D-2** | Audible Desktop Browser Audio E2E | **`PENDING OWNER ACTION`** (state machine unit-tested; upstream `<video muted>` browser audio remains unimplemented). |
| **D-3** | Android Mobile Touch & Relative Trackpad UX | **`PENDING OWNER ACTION`** (`DesktopInputController` unit-tested in `desktopInputController.test.ts`). |
| **N-1** | Offline Wi-Fi Drop -> Restoration Failover | **`PENDING OWNER ACTION`** (`NetworkFailoverController` unit-tested in `network_recovery_tests.rs`). |
| **V-1** | Virtual Gamepad Production Path (`VIIPER`) | **`PENDING OWNER APPROVAL`** (`ViGEmBus v1.22.0` pre-existing Phase 2 install = `RUNNING` / `DetectedTestOnly`; `Alia5/VIIPER` = `NOT INSTALLED` / `Unavailable`). |
