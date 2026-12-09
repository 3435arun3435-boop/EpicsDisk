# NexaDesk — Remaining Work Register (Dependency-Ordered)

**Last Updated:** 2026-12-09  
**Active Branch:** `phase-8/secure-wan-remote-streaming` *(latest verified CI baseline before final doc commit: Run [`#48201335680`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48201335680) @ `0d714f40e4f0dc5ef5e8777ce37b3da5c6aef556`)*  
**Overall Release Status:** **`production_ready = false`**

---

## 1. Completed Phase 8 Software & Audit Milestones

| Task ID | Status | Source Files Changed | Test Evidence | Commit / CI Reference | Owner Approval Required | Next Action |
|---|---|---|---|---|---|---|
| **P8-CORE-01** | **PASS** | `crates/host-manager/src/{wan.rs,ipc.rs,manager.rs,lib.rs}`, `crates/client-core/src/{wan.rs,lib.rs}`, `crates/client-core/tests/wan_tests.rs` | `cargo test --workspace` (**67/67 PASS** incl. `wan_tests` 5/5 & `host-manager` 30/30); cryptographic peer `PublicKey`/expiry check, IPv4 `100.64.0.0/10` + IPv6 ULA `fd00::/8` | Pending final push on `phase-8/secure-wan-remote-streaming` *(baseline `0d714f4` CI `#48201335680` PASS)* | No | Re-verify triggered CI on final commit |
| **P8-CP-02** | **PASS** | `services/control-plane/src/routes.rs`, `services/control-plane/tests/gates_tls_and_security_tests.rs` | `nexadesk-control-plane` (**9/9 PASS**); async `spawn_blocking`, `/api/v1/wan/{status,config,authorize-session,disconnect}`, `peer_public_key` + IPv6 ULA + `403` disabled-by-default | Same | No | Re-verify triggered CI on final commit |
| **P8-DESK-03** | **PASS** | `apps/desktop/src-tauri/src/{control_plane_client.rs,lib.rs,bridge.rs}`, `apps/desktop/src-tauri/tests/control_plane_integration_tests.rs`, `apps/desktop/src/{types/host.ts,api/nexadeskIpc.ts,App.tsx}`, `apps/desktop/src/components/WanRemotePage.tsx`, `apps/desktop/src/utils/{wanHelpers.ts,wanHelpers.test.ts}` | `nexadesk-desktop` Rust (**8/8 PASS** incl. live TLS integration); Desktop UI (**18/18 PASS** + Vite `307.11 kB`) | Same | No | Physical WebdriverIO/tray smoke during live test |
| **P8-AND-04** | **PASS** | `apps/android/.../{wan/WanRemoteManager.kt,discovery/HostDiscoveryManager.kt,protocol/ControlPlaneApiClient.kt,session/AndroidGamingCoordinator.kt,ui/NexaDeskAppScreens.kt,MainActivity.kt}`, `WanStreamingAndRegressionTest.kt`, `ControlPlaneIntegrationTest.kt` | Android JUnit4 (**26/26 PASS**) + `assembleDebug` APK (`SHA256=011455f4...`) preserving offline USB & Local Wi-Fi + IPv6 ULA + live pinned-TLS tests | Same | Yes (`-ApproveInstall`) for physical Moto G34 | Install & run real cellular test upon owner approval |

---

## 2. Open Hardware, Network, Governance, & Feature Tasks

| Task ID | Status | Related Files / Baseline | Verification Gate | Owner Approval Required | Next Action |
|---|---|---|---|---|---|
| **P8-WAN-E2E-01** | **PENDING** | `docs/WAN_REAL_WORLD_TEST_PLAN.md` (`OP-WAN-01..04`) | `tailscale=NOT_INSTALLED`; Moto G34 5G cellular vs PC separate ISP not yet executed (15-min + 60-min runs) | **YES — install Tailscale/WireGuard, Android VPN consent, WAN opt-in** | Present exact commands & rollback; execute upon owner approval |
| **P7-SOAK-01** | **PENDING** | `scripts/windows/Start-NexaDesk-Gaming-SoakTest.ps1`, `docs/GAMING_BASELINE_REPORT.md` | Post-fix 60-min gaming soak test (`G-1..G-4`); `2026-12-05` test stopped early at `17.2m` by OS Event `1074` | **YES — owner gameplay session & `PROP-01..05` selection** | Run 60-min clean soak after owner confirms cable/Wi-Fi transport (`PROP-01`) |
| **PROP-01..05** | **PENDING** | `docs/GAMING_RECOMMENDATIONS.md` | `PROP-01` clean single transport (RJ45 Ethernet or clean USB/Wi-Fi), `PROP-02` shader/VRAM budget, `PROP-03` Auto HDR toggle, `PROP-04` GTX 1650 Sunshine profile, `PROP-05` Event `1074` reboot check | **YES — explicit owner approval per change** | Keep OS/Sunshine unmodified (`sunshineConfMutated=false`) until approved |
| **AND-PHYS-01** | **BLOCKED** | `scripts/windows/Test-NexaDesk-Android-Physical.ps1`, `apps/android/.maestro/` | `2026-12-09` run observed `adb_devices=R9ZR903SPZB unauthorized` & `-ApproveInstall` gate | **YES — accept USB debug prompt + `-ApproveInstall`** | Re-run with authorized Moto G34 & execute 6 Maestro flows + physical APK smoke |
| **DESK-LIVE-01** | **PENDING** | `crates/host-manager/src/{desktop_hdr.rs,desktop_audio.rs}`, `nexa-agent.exe` | Desktop live mode intentionally returns `NotImplemented` (`D-1..D-3`); Sunshine Desktop stream serves as current working gaming/desktop transport | Future milestone | Integrate live `R16G16B16A16_FLOAT` DXGI capture & browser WebRTC audio or confirm Sunshine Desktop as unified stream path |
| **PAD-HW-01 (V-1)** | **PENDING** | `crates/controller-core/`, `docs/phase-3/VIRTUAL_GAMEPAD_PRODUCTION_PATH.md` | `ViGEmBus` stays test-only; `VIIPER` backend reports `Unavailable`; physical BT/DualSense/generic HID matrix (`PAD-01, 03..06, 08..10`) unexecuted | **YES — virtual HID driver approval (`V-1`)** | Keep zero driver installs until owner approves production driver |
| **REL-LIC-01** | **PENDING** | `compliance/LICENSE_POLICY.md`, `compliance/DEPENDENCY_LICENSES.csv` | Root `LICENSE` omitted cleanly (`license_policy=PENDING_OWNER_DECISION`); `Cargo.toml` vs `Sunshine` (`GPL-3.0-only`) reconciled in docs | **YES — owner root license decision** | Owner selects repository license model (`GPL-3.0` / separation boundary) |
| **REL-SIGN-01** | **PENDING** | `apps/desktop/src-tauri/tauri.conf.json` (`bundle.active: false`), `apps/android/app/build.gradle.kts` | Unsigned builds stay CI/dev-only; Windows Authenticode / NSIS-MSI updater signing & Android keystore release signing unconfigured | **YES — signing certs & secrets setup** | Keep `bundle.active: false` & `production_ready=false` until signing & license close |
| **MAC-HW-01** | **BLOCKED** | `apps/macos/`, `platform/macos/NexaDeskMacBridge.swift` | CI `macos-latest` (`swiftc -typecheck`, Cargo `macos-client`, `npm test/build`) passes; no local Apple hardware / ScreenCaptureKit / Accessibility runtime | External Apple Mac device availability | Re-validate native macOS runtime once physical Apple hardware test bench is ready |
