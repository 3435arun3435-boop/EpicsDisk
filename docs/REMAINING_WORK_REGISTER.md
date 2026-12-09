# NexaDesk — Remaining Work Register (Dependency-Ordered)

**Last Updated:** 2026-12-09  
**Active Planning / Implementation Branch:** `phase-10/windows-native-runtime`  
**Verified Parent Baseline Commit & CI:** `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c` / Run [`#48343215990`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48343215990) (`android-client`, `frontend-clients`, `rust-workspace (windows-latest)` **`success`**; `rust-workspace (macos-latest)` **`cancelled`** by GitHub runner queue; prior `4/4 success`: `#48206949173`)  
**Overall Release Status:** **`production_ready = false`**

---

## 1. Completed Phase 8 & 8.9 Software & Host Setup Milestones

| Task ID | Status | Source Files Changed | Test Evidence | Commit / CI Reference | Owner Approval Required | Next Action |
|---|---|---|---|---|---|---|
| **P8-CORE-01** | **PASS** | `crates/host-manager/src/{wan.rs,ipc.rs,manager.rs,lib.rs}`, `crates/client-core/src/{wan.rs,lib.rs}`, `crates/client-core/tests/wan_tests.rs` | `cargo test --workspace` (**67/67 PASS** incl. `wan_tests` 5/5 & `host-manager` 30/30); cryptographic `PublicKey`/expiry check, IPv4 `100.64.0.0/10` + IPv6 ULA `fd00::/8`, `NeedsLogin` JSON support | `dfafdb83be47924cff32d6f1c1fa1543f712d290` / CI [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) (`4/4` PASS) + follow-up `8.9` fix | No | Re-verify triggered CI on Phase 8.9 push |
| **P8-CP-02** | **PASS** | `services/control-plane/src/routes.rs`, `services/control-plane/tests/gates_tls_and_security_tests.rs` | `nexadesk-control-plane` (**9/9 PASS**); async `spawn_blocking`, `/api/v1/wan/{status,config,authorize-session,disconnect}`, `peer_public_key` + IPv6 ULA + `403` disabled-by-default | `dfafdb83be47924cff32d6f1c1fa1543f712d290` / CI [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) | No | Keep green on final CI run |
| **P8-DESK-03** | **PASS** | `apps/desktop/src-tauri/src/{control_plane_client.rs,lib.rs,bridge.rs}`, `apps/desktop/src-tauri/tests/control_plane_integration_tests.rs`, `apps/desktop/src/{types/host.ts,api/nexadeskIpc.ts,App.tsx}`, `apps/desktop/src/components/WanRemotePage.tsx`, `apps/desktop/src/utils/{wanHelpers.ts,wanHelpers.test.ts}` | `nexadesk-desktop` Rust (**8/8 PASS** incl. live TLS integration); Desktop UI (**18/18 PASS** + Vite `307.11 kB`) | `dfafdb83be47924cff32d6f1c1fa1543f712d290` / CI [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) | No | Physical WebdriverIO/tray smoke during live test |
| **P8-AND-04** | **PASS** | `apps/android/.../{wan/WanRemoteManager.kt,discovery/HostDiscoveryManager.kt,protocol/ControlPlaneApiClient.kt,session/AndroidGamingCoordinator.kt,ui/NexaDeskAppScreens.kt,MainActivity.kt}`, `WanStreamingAndRegressionTest.kt`, `ControlPlaneIntegrationTest.kt` | Android JUnit4 (**26/26 PASS**) + `assembleDebug` APK (`SHA256=011455f434ab1023d9a4e8ab8e51e600c8d39f7a59895545e963a7460acf5839`) preserving offline USB & Local Wi-Fi + IPv6 ULA + live pinned-TLS tests | `dfafdb83be47924cff32d6f1c1fa1543f712d290` / CI [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) | Yes (`-ApproveInstall`) for physical Moto G34 | See [WAN_ANDROID_NEXT_STEPS.md](WAN_ANDROID_NEXT_STEPS.md) |
| **P8.9-WIN-TS** | **PASS (Signed In / Online)** | `docs/{WINDOWS_TAILSCALE_INSTALLATION_REPORT.md,WAN_HOST_READINESS_REPORT.md,WAN_NETWORK_CHANGE_AUDIT.md,WAN_ANDROID_NEXT_STEPS.md}`, `crates/host-manager/src/wan.rs` | Installed official `Tailscale.Tailscale` v`1.106.4` (`WINGET_INSTALL_EXIT_CODE=0`), `Tailscale` service `Running`, signed in (`BackendState="Running"`, `SelfOnline=true`, masked IPv4 `100.84.x.x` + IPv6 `fd7a:115c:a1e0:x::`, `PeerCount=0`), live `wan_tests` re-verified (`5/5` PASS), zero firewall/DNS/route mutations | Phase 8.9 (`79e6b3c8e9df8c55a408f4c16f9946e920790b59`, CI [`#48206949173`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48206949173)) | Approved & completed on Windows | Obtain `OP-WAN-02..04` approvals to pair Moto G34 on cellular mobile data |
| **P7-SOAK-01** | **PASS (60-Min Capture + `SW-BUG-04` Fixed)** | `docs/GAMING_SOAK_20261209_REPORT.md`, `scripts/windows/{NexaDesk-Gaming-Common.ps1,Start-NexaDesk-Gaming-SoakTest.ps1,Test-NexaDesk-GamingLauncher.ps1}`, `tests/powershell/Start-NexaDesk-Gaming-SoakTest.Tests.ps1` | Full `60m 05s` soak (`20261209-202011`, `3,576` samples, `5 GHz 433 Mbps`, `0` crashes, `0` disconnects, `3.39 ms` avg RTT, `28.98%` gameplay CPU) + `SW-BUG-04` (`encoder_restarts_delta` 2x overcount) fixed & regression-tested (`21/21` Pester, `52/52` Launcher PASS) | `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c` | Completed cleanly | Review `PROP-02/03/04` before A/B VRAM/AutoHDR optimization |
| **P9-CONTRACTS-01** | **PASS (Contracts, ADRs `0005–0007`, License Gate)** | `crates/host-manager/src/{contracts.rs,adapters.rs,model.rs,lib.rs}`, `crates/host-manager/tests/engine_contracts_tests.rs`, `docs/decisions/ADR-0005..0007.md`, `docs/phase-9/PHASE_9_*.md`, `.github/workflows/ci-nexadesk.yml` | Typed `EngineCapabilities`, `EngineLifecycle`, `SessionState`, `EngineError`, protocol negotiation, `NativeStreamingEngineBoundary` license gate (`5/5` new tests; `72/72` Rust workspace PASS), CI `phase-9..17/**` push trigger enabled | Current `phase-9/engine-contracts` | Completed cleanly | Advance to Phase 10 (`phase-10/windows-native-runtime`) + Moto G34 mobile-data WAN E2E when ready |

---

## 2. Open Hardware, Network, Governance, & Feature Tasks

| Task ID | Status | Related Files / Baseline | Verification Gate | Owner Approval Required | Next Action |
|---|---|---|---|---|---|
| **P8-WAN-E2E-01** | **PENDING** | `docs/WAN_REAL_WORLD_TEST_PLAN.md` (`OP-WAN-02..04`), `docs/WAN_ANDROID_NEXT_STEPS.md` | Windows `Tailscale` online (`100.84.x.x` / `fd7a:115c:a1e0:x::`, `PeerCount=0`); Moto G34 Tailscale/VPN/APK & cellular vs PC ISP run not yet executed (`15m` + `60m`) | **YES — Moto G34 Tailscale/VPN consent/APK & WAN opt-in** | Request Moto G34 approvals `OP-WAN-02..04` & run live cellular test |
| **PROP-02..04 (A/B)** | **PENDING** | `docs/GAMING_RECOMMENDATIONS.md`, `docs/GAMING_SOAK_20261209_REPORT.md` | Clean `5 GHz` `60m` soak proved `0` disconnects/crashes; remaining `9` `NvEnc` timeouts (`5` near `Event 4125`) + `94.2%` VRAM peak require `PROP-02` (textures/VRAM), `PROP-03` (Auto HDR A/B), or `PROP-04` (GTX 1650 single-pass) | **YES — explicit owner approval per change** | Keep `sunshine.conf` & Auto HDR unmodified (`sunshineConfMutated=false`) until approved |
| **AND-PHYS-01** | **BLOCKED** | `scripts/windows/Test-NexaDesk-Android-Physical.ps1`, `apps/android/.maestro/` | `2026-12-09` run observed `adb_devices=R9ZR903SPZB unauthorized` & `-ApproveInstall` gate | **YES — accept USB debug prompt + `-ApproveInstall`** | Re-run with authorized Moto G34 & execute 6 Maestro flows + physical APK smoke |
| **DESK-LIVE-01** | **PENDING** | `crates/host-manager/src/{desktop_hdr.rs,desktop_audio.rs}`, `nexa-agent.exe` | Desktop live mode intentionally returns `NotImplemented` (`D-1..D-3`); Sunshine Desktop stream serves as current working gaming/desktop transport | Future milestone | Integrate live `R16G16B16A16_FLOAT` DXGI capture & browser WebRTC audio or confirm Sunshine Desktop as unified stream path |
| **PAD-HW-01 (V-1)** | **PENDING** | `crates/controller-core/`, `docs/phase-3/VIRTUAL_GAMEPAD_PRODUCTION_PATH.md` | `ViGEmBus` stays test-only; `VIIPER` backend reports `Unavailable`; physical BT/DualSense/generic HID matrix (`PAD-01, 03..06, 08..10`) unexecuted | **YES — virtual HID driver approval (`V-1`)** | Keep zero driver installs until owner approves production driver |
| **REL-LIC-01** | **PENDING** | `compliance/LICENSE_POLICY.md`, `compliance/DEPENDENCY_LICENSES.csv` | Root `LICENSE` omitted cleanly (`license_policy=PENDING_OWNER_DECISION`); `Cargo.toml` vs `Sunshine` (`GPL-3.0-only`) reconciled in docs | **YES — owner root license decision** | Owner selects repository license model (`GPL-3.0` / separation boundary) |
| **REL-SIGN-01** | **PENDING** | `apps/desktop/src-tauri/tauri.conf.json` (`bundle.active: false`), `apps/android/app/build.gradle.kts` | Unsigned builds stay CI/dev-only; Windows Authenticode / NSIS-MSI updater signing & Android keystore release signing unconfigured | **YES — signing certs & secrets setup** | Keep `bundle.active: false` & `production_ready=false` until signing & license close |
| **MAC-HW-01** | **BLOCKED** | `apps/macos/`, `platform/macos/NexaDeskMacBridge.swift` | CI `macos-latest` (`swiftc -typecheck`, Cargo `macos-client`, `npm test/build`) passes; no local Apple hardware / ScreenCaptureKit / Accessibility runtime | External Apple Mac device availability | Re-validate native macOS runtime once physical Apple hardware test bench is ready |


---

## 3. Phase 10 Kickoff — Planning Committed, Implementation Not Yet Verified

**Branch:** `phase-10/windows-native-runtime`  
**Base:** Phase 9 commit `3301b16afcdc287e99df0842f35c43ac03ab332c`  
**Scope:** Smart Component Manager + Managed Windows Host Runtime  
**Target:** 30-day engineering MVP milestone (schedule target only)  
**Implementation status:** **NOT STARTED / NOT VERIFIED** at planning commit.

| Task ID | Status | Planned scope | Acceptance evidence | Owner approval |
|---|---|---|---|---|
| **P10-PLAN-01** | **PLANNING COMMITTED** | Phase 10 plan, master execution prompt, acceptance matrix, test plan, 30-day MVP schedule, proposed ADR-0008 | GitHub planning commit on `phase-10/windows-native-runtime`; docs-only change; no Phase 10 implementation tests claimed | No |
| **P10-CM-01** | **NOT STARTED** | Typed component manifest/catalog/state machine and eligibility validation | Unit tests for signature metadata, version, OS/architecture, dependencies, expiry and license blocking | No for design/tests; production trust-root approval required before production install |
| **P10-CM-02** | **NOT STARTED** | HTTPS downloader, signature/hash and publisher verification, secure staging | Adversarial URL, redirect, size, hash, signature and archive-path tests | Signing trust-root governance required |
| **P10-CM-03** | **NOT STARTED** | Transactional install/update/repair/rollback/uninstall | Crash/interruption, atomic promotion, rollback and user-data preservation tests | Explicit approval for changes beyond per-user NexaDesk-owned paths |
| **P10-HOST-04** | **NOT STARTED** | Per-user interactive runtime supervisor and SID-restricted IPC | Managed process lifecycle, PID-reuse, unmanaged process protection, bounded restart and IPC authorization tests | Separate approval before Windows Service, firewall, registry, driver or privileged system changes |
| **P10-UI-05** | **NOT STARTED** | Backend-driven Desktop Setup Center | UI integration tests prove state follows backend results | No |
| **P10-ACCEPT-06** | **NOT STARTED** | Full regression, clean-profile and physical Windows acceptance | CI run + physical evidence report with exact environment and logs | Owner consent before installation on primary PC/device |

### Phase 10 guardrails

1. Preserve the Phase 9 engine contracts, component catalog, ADR-0007 license gate, and existing Host Manager process ownership safeguards.
2. Keep Component Manager (package lifecycle) separate from Host Manager (running process lifecycle).
3. Default to per-user install and interactive-session runtime; do not default to Session 0 Windows Service for desktop/media.
4. No unapproved upstream GPL/AGPL/source-available/paid/driver packages may be bundled or installed.
5. Do not enable `apps/desktop/src-tauri/tauri.conf.json` `bundle.active`; signing and root license gates remain open.
6. No firewall, network, registry, service, driver, GPU/HDR, or Android device changes without explicit approval.
7. Keep `production_ready = false`.

See:
- [Phase 10 Plan](phase-10/PHASE_10_PLAN.md)
- [Phase 10 Master Execution Prompt](phase-10/PHASE_10_MASTER_EXECUTION_PROMPT.md)
- [Phase 10 Acceptance](phase-10/PHASE_10_ACCEPTANCE.md)
- [Phase 10 Test Plan](phase-10/PHASE_10_TEST_PLAN.md)
- [30-Day MVP Plan](phase-10/30_DAY_MVP_EXECUTION_PLAN.md)
- [ADR-0008](decisions/ADR-0008-component-manager-and-per-user-runtime.md)
