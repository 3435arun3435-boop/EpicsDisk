# NexaDesk — Phase 9 Baseline Reconciliation Report

**Audit Date:** `2026-12-09`  
**Parent Branch & Commit:** `phase-8/secure-wan-remote-streaming` @ `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c`  
**Active Implementation Branch:** `phase-9/engine-contracts`  
**Previous Frozen Milestone:** `phase-2-frozen-2026-11-29` (`10bcb2c`, preserved)  
**Main Branch Baseline:** `main` (`6af6d4e`, Phase 1 — preserved, Phase 8+ NOT merged)  
**Production Readiness Flag:** **`production_ready = false`**

---

## 1. Repository & CI Reconciliation (`Phase 8 -> Phase 8.9 -> Phase 9`)

| Baseline Checkpoint | Verified Commit / CI | Verified Scope & Actual Status |
|---|---|---|
| **Phase 8 Software Closure** | `dfafdb83be47924cff32d6f1c1fa1543f712d290` / CI [`#48204321439`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48204321439) (`4/4` PASS) | Three-mode preservation (`USB`, offline `Local Wi-Fi`, `Secure WAN`), Control Plane `/api/v1/wan/*`, cryptographic peer `PublicKey`/expiry checks, IPv4 CGNAT + IPv6 ULA validation |
| **Phase 8.9 Windows Host Tailscale** | `79e6b3c8e9df8c55a408f4c16f9946e920790b59` / CI [`#48206949173`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48206949173) (`4/4` PASS) | Official `Tailscale.Tailscale` v`1.106.4` installed & signed in (`Running`, `100.84.x.x` / `fd7a:115c:a1e0:x::`), CLI path fallback in `crates/host-manager/src/wan.rs`, Moto G34 also observed online on tailnet (`100.72.x.x`, `Relay=bom`) |
| **Clean 60-Min Soak + `SW-BUG-04` Fix** | `9a43f9a0cdcc16c4ec8940d733cc01cd12f6aa2c` / CI [`#48343215990`](https://github.com/3435arun3435-boop/EpicsDisk/actions/runs/48343215990) (**3/4 `success`, 1/4 `macos-latest` `cancelled`**) | Full `60m 05s` local `5 GHz` soak (`0` crashes, `0` disconnects, `3.39 ms` avg RTT, `28.98%` gameplay CPU) + `SW-BUG-04` fix (`21/21` Pester, `52/52` Launcher). CI `android-client`, `frontend-clients`, and `rust-workspace (windows-latest)` passed; `macos-latest` job was cancelled by runner queue *(not a code failure)*. |

---

## 2. Verified Current Implementation vs. Genuine Gaps

| Module / Layer | Verified Implemented Behavior | Genuine Remaining Gaps & Honesty Boundaries |
|---|---|---|
| **Host Manager (`crates/host-manager/`)** | Native Windows Host Manager Daemon + Named Pipe SID DACL IPC, `EngineAdapter` trait (`GamingSunshineAdapter`, conditional `DesktopNexaAdapter`), `AtomicStateStore` anti-PID-reuse `OwnershipRegistry`, 14-cause stutter classifier, HDR tone-mapper math, audio state model, WAN diagnostics (`wan.rs`). | `EngineAdapter` lacks formal `EngineCapabilities`, `EngineLifecycle`, `SessionState` host-side contract state machine, typed `EngineError`, protocol semver negotiation, and a non-GPL-violating native bundled adapter boundary. Live Desktop HDR capture & WebRTC audio remain `NotImplemented` (`nexa-agent.exe` live launch gated). |
| **Shared Client Core (`crates/client-core/`)** | Pinned `LocalPipeHostTransport`, pairing/challenge/HMAC crypto, `TrustedDeviceRegistry`, `FileTransferAuthorizer`, `ClipboardSyncGate`, `PowerActionController`, `TailscaleOverlayProvider` w/ `PublicKey` & IPv4/IPv6 validation. | Cross-network physical Moto G34 mobile-data WAN E2E stream test (`OP-WAN-02..04` cellular run) NOT YET EXECUTED (`firewall Private LocalSubnet` vs `/32` Tailscale prefix + pre-existing `Public Any` Sunshine rules noted during read-only inspection). |
| **Controller Core (`crates/controller-core/`)** | Normalized gamepad model, radial deadzone, atomic `ControllerProfileStore`, strict 8-slot capacity, haptics preference dispatch. | Zero production kernel virtual gamepad driver (`ViGEmBus` stays test-only; `VIIPER` reports `Unavailable` pending `V-1` approval). Physical BT/DualSense/PS matrix (`PAD-01, 03..06, 08..10`) open. |
| **Control Plane (`services/control-plane/`)** | Real Rust `axum` + `rustls` HTTPS server, SQLite WAL migrations, lockout/revocation/audit logging, `/api/v1/wan/{status,config,authorize-session,disconnect}`. | Paired cleanly with Desktop & Android over loopback/pinned TLS; WAN overlay binding verified only at loopback/preflight stage pending cellular WAN test. |
| **Android Client (`apps/android/`)** | Real GameStream HTTP/HTTPS `:47989/:47984` client, `AndroidKeyStore` AES-256-GCM vault, 3-mode selector (`USB`, `Wi-Fi`, `Remote WAN`), pinned Control Plane TLS client, Compose UI. | `MoonlightNativeBridge.kt` detects `com.limelight` / `com.limelight.debug` (`v12.2` installed on Moto G34) and performs OS `Intent` handoff (`ShortcutTrampoline`) per `ADR-0004` — **NOT** an in-process decoder. Phase 12 in-process `MediaCodec`/`AudioTrack` awaits `GPL-3.0` / native architecture decision. |
| **Desktop & macOS Clients (`apps/desktop/`, `apps/macos/`)** | Tauri 2 + React 19 UI wired end-to-end to Host Manager IPC & pinned Control Plane HTTPS (`18/18` Desktop TS, `8/8` Rust); macOS UI + Swift bridge (`3/3` TS, `2/2` Rust, `swiftc -typecheck` on CI `macos-latest`). | `tauri.conf.json` keeps `bundle.active: false` pending signing certs & root `LICENSE`. Apple hardware execution remains `BLOCKED`. |
| **Compliance & Licensing (`compliance/`)** | Deterministic `583`-component SBOM (`generate_workspace_sbom.py --check`), release hygiene verifier (`Check-NexaDesk-ReleaseHygiene.ps1`), `UPSTREAMS.md`. | **BLOCKER:** `Cargo.toml` sets `license = "GPL-3.0-or-later"` while `Sunshine` is `GPL-3.0-only`, `moonlight-common-c` is `GPL-3.0`, `rustdesk`/`dollarkillerx/NexaDesk` are `AGPL-3.0`, `libvirtualhid` is source-available paid, and **no root `LICENSE` file exists** (`license_policy = PENDING_OWNER_DECISION`). |

---

## 3. Exact Next Implementation Milestone

Execute **Phase 9 (`phase-9/engine-contracts`)**:
1. Implement typed host engine contracts (`EngineCapabilities`, `EngineLifecycle`, `SessionState`, `EngineError`, `ProtocolVersion` compatibility negotiation, non-breaking `EngineAdapter` extensions, `NativeStreamingEngineBoundary` w/ license gate, and `EngineComponentCatalog`) with comprehensive unit tests.
2. Author `ADR-0005`, `ADR-0006`, and `ADR-0007` plus full Phase 9 documentation and test/license/security audit reports.
3. Verify `.github/workflows/ci-nexadesk.yml` triggers cleanly on `phase-9/**` and passes all local checks before moving to **Phase 10 (`phase-10/windows-native-runtime`)**.
