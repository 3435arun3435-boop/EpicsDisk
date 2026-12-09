# NexaDesk — Project Master Status

**Last Reconciled:** 2026-12-09 *(preserving `2026-12-05`, `2026-12-04`, and `2026-11-30` historical records)*  
**Canonical GitHub Repository:** `https://github.com/3435arun3435-boop/EpicsDisk.git`  
**Active Development Branch:** `phase-8/secure-wan-remote-streaming` *(branched cleanly from `phase-7/gaming-baseline-and-client-integration` @ `ac0ed5d`; preserving `phase-6/telemetry-soak-hardening` @ `44a19e9ea`, `phase-6/secure-control-plane-mvp` @ `0d61ccd6`, `phase-4/software-implementation-slices` @ `78cd9564`, `phase-4/audit-and-continuation` @ `df4c0128`, `phase-4/ci-gradle-and-g1-validation` @ `c5ab094`, and `phase-3/native-host-manager` @ `949de0ed`)*  
**Phase 8 & Readiness Reports:** [`docs/WINDOWS_TAILSCALE_INSTALLATION_REPORT.md`](docs/WINDOWS_TAILSCALE_INSTALLATION_REPORT.md), [`docs/WAN_HOST_READINESS_REPORT.md`](docs/WAN_HOST_READINESS_REPORT.md), [`docs/WAN_NETWORK_CHANGE_AUDIT.md`](docs/WAN_NETWORK_CHANGE_AUDIT.md), [`docs/WAN_ANDROID_NEXT_STEPS.md`](docs/WAN_ANDROID_NEXT_STEPS.md), [`docs/PHASE_8_CLOSURE_AUDIT.md`](docs/PHASE_8_CLOSURE_AUDIT.md), [`docs/WAN_REAL_WORLD_TEST_PLAN.md`](docs/WAN_REAL_WORLD_TEST_PLAN.md), [`docs/WAN_SECURITY_ACCEPTANCE.md`](docs/WAN_SECURITY_ACCEPTANCE.md), [`docs/WAN_E2E_ACCEPTANCE_REPORT.md`](docs/WAN_E2E_ACCEPTANCE_REPORT.md), [`docs/MASTER_PROJECT_AUDIT.md`](docs/MASTER_PROJECT_AUDIT.md), [`docs/REMAINING_WORK_REGISTER.md`](docs/REMAINING_WORK_REGISTER.md)  
**Overall Project Gate:** **NOT `PRODUCTION READY` — Software Verified (`67/67` Rust, `26/26` Android JUnit4 + APK `011455f4...`, `18/18` Desktop TS, `3/3` macOS TS, `21/21` Pester, `52/52` Launcher, `583` SBOM; CI `#48206949173` `4/4`) | Windows Tailscale `1.106.4` Online + Clean 60-Min Local Soak `20261209-202011` (`0` Crashes/Disconnects) | Moto G34 Cross-Network WAN & `PROP-02..04` `PENDING OWNER APPROVAL`, Apple HW `BLOCKED`**

---

## 1. Phase Gate Summary

| Phase | Branch / Tag | Status | Verified Highlights |
|---|---|---|---|
| **Phase 1 — Foundation** | `main` (`6af6d4e`) | **COMPLETE** | Architecture (`FINAL_ARCHITECTURE.md`, `ADR-0001`), 7-phase roadmap, Desktop vs Gaming engine split, mode precedence, controller/haptics spec, license/governance baseline, 0 broken links. |
| **Phase 2 — Open-Source Engine POC** | `phase-2/final-poc-closeout` (`10bcb2c`, tag `phase-2-frozen-2026-11-29`) | **FORMALLY FROZEN** | Verified Windows toolchains, clean upstream builds (`SDL3`, `rustdesk-server`, `dollarkillerx/NexaDesk`, `moonlight-android`), `Sunshine v2026.914.233613` + `Moto G34 5G` live LAN gaming, `VB-CABLE` headless audio, `ViGEmBus` `PAD-02` USB OTG & `PAD-07` SDL3 probes, Private+LocalSubnet firewall cleanup, One-Click Gaming scripts. |
| **Phase 3 — Native Host Manager & Stutter Stabilization** | `phase-3/native-host-manager` (`949de0ed`) | **UNIT/INTEGRATION VERIFIED / `PHYSICAL VALIDATION PENDING`** | Native Rust Host Manager (`crates/host-manager/`), Named Pipe IPC w/ current-user SID DACL, Tauri 2 + React 19 System Tray dashboard (`apps/desktop/`), GTX 1650 telemetry + 14-cause stutter classifier + adaptive profiles, LAN/VPN failover + recovery hardening, `VirtualGamepadBackend` + `VIIPER` proposal, Desktop HDR scRGB/`SurfaceCacheKey` + Audio state machine + Mobile Touch/Trackpad controller, `1s` soak collector (`4883482`), and G-1 Run 2 `INCONCLUSIVE` evidence preserved. |
| **Phase 4 — Client Applications (Android + macOS)** | `phase-4/android-real-gaming-integration` | **UNIT VERIFIED + CI PASS / `PHYSICAL VALIDATION PENDING` (`macOS` HW `BLOCKED`)** | `crates/client-core` (`4/4` PASS), Android GameStream HTTP/HTTPS `:47989/:47984` pairing + `AndroidKeyStore` AES-GCM vault + bounded polling & recovery + `MoonlightNativeBridge` (`ADR-0004`) (`19/19` JUnit4 PASS + `app-debug.apk`), 6 Maestro UI flows (`IMPLEMENTED`, not yet executed on device), repeatable `Test-NexaDesk-Android-Physical.ps1`, `apps/macos` shell + CI `macos-latest` (`swiftc` + Cargo release PASS; Apple HW `BLOCKED`), `549`-component workspace SBOM + notices. |
| **Phase 5 — Controller & Gaming Ecosystem** | `phase-5/controller-gaming` | **UNIT VERIFIED / HARDWARE & `V-1` `PENDING`** | `crates/controller-core` (`4/4` PASS), `AndroidControllerBridge` + `GCController` shim, zero kernel driver coupling (`VIIPER` remains `Unavailable`). Physical controllers & `V-1` approval pending. |
| **Phase 6–7** | `phase-7/gaming-baseline-and-client-integration` | **CLIENT INTEGRATED / PHYSICAL VALIDATION `PENDING`** | Real `services/control-plane` TLS backend + pinned Desktop (`apps/desktop`) & Android (`apps/android`) Control Plane API integration w/ live TLS E2E tests (`61/61` Rust, `23/23` Android JUnit4, `14/14` Desktop TS), `SW-BUG-01..03` telemetry fixes, `2026-12-05` `17.2m` pre-fix gaming forensic diagnosis, and LAN/WAN + Hardware Acceptance docs; post-fix 60-min soak, `PROP-01..05`, WAN deploy, root `LICENSE`, & physical gates remain open (`NOT PRODUCTION READY`). |
| **Phase 8 — Secure WAN / Internet Remote Streaming** | `phase-8/secure-wan-remote-streaming` | **SOFTWARE & LOOPBACK TLS VERIFIED / CROSS-NETWORK `PENDING APPROVAL`** | Independent 3-mode selector preserving `Local USB` & offline `Local Wi-Fi`; WireGuard/Tailscale `100.64.0.0/10` & IPv6 `fd00::/8` `WanTunnelProvider` w/ cryptographic `PublicKey`/expiry peer verification, Control Plane `/api/v1/wan/{status,config,authorize-session,disconnect}`, synced Desktop WAN management & device revocation, Android peer-key + IPv6 ULA + `Bitrate_Mbps * 0.45` (`67/67` Rust, `26/26` Android JUnit4 + APK, `18/18` Desktop TS); cross-network ISP + Moto G34 mobile-data test requires owner overlay approval (`NOT PRODUCTION READY`). |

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
