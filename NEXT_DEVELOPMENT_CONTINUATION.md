# NexaDesk — Next Development Continuation Guide

Use this document to resume **NexaDesk** cleanly in a new workspace/session after cloning from GitHub.

---

## 1. Snapshot & Baseline
- **Architecture:** Hybrid dual-engine remote system controlled by a native Rust Host Manager (`crates/host-manager/`), secure local Named Pipe IPC (`\\.\pipe\nexadesk-host-manager` with current-user SID ACL + single-instance Mutex), Tauri 2 + React 19 Windows System Tray UI (`apps/desktop/`), Gaming Mode (`Sunshine` + `Moonlight Android` + `VB-CABLE`), and Conditional Desktop Mode (`DesktopNexaAdapter` / WebRTC research modules).
- **Completed Phases:**
  - **Phase 1:** Complete (`main` @ `6af6d4e`)
  - **Phase 2:** Formally frozen (`phase-2/final-poc-closeout` @ `10bcb2c`, tag `phase-2-frozen-2026-11-29`)
  - **Phase 3:** Native Host Manager, System Tray UI, Telemetry/Failover/Stutter Classifier, Desktop HDR/Audio/Mobile Input modules, Virtual Gamepad inspection (`949de0ed`); **physical validation remains OPEN** (`G-1 Run 2 = INCONCLUSIVE`; 9 physical gates open).
  - **Phase 4 (`phase-4/android-real-gaming-integration`):** Milestone 2 software verified (`crates/client-core` `4/4`, `apps/android` GameStream pairing/`AndroidKeyStore` vault/native Moonlight bridge `12/12` JUnit4 + `app-debug.apk`, `apps/macos` Tauri/React/Swift CI fix `3/3` TS + `1/1` Rust); physical `Moto G34 5G` tests `PHYSICAL VALIDATION PENDING`, Apple hardware build/run `BLOCKED`.
  - **Phase 5 (`phase-5/controller-gaming`):** Milestone 1 software verified (`crates/controller-core` `4/4`, `AndroidControllerBridge` hot-unplug zeroing + haptic separation, zero kernel driver coupling); physical controller tests & owner `V-1` sign-off pending.
- **Active Branch:** `phase-4/android-real-gaming-integration` (branched from `phase-4/client-applications` @ `eb0f0b8`)
- **Completed Core Modules:** `manager.rs`, `ipc.rs`, `process.rs`, `adapters.rs`, `capabilities.rs`, `telemetry.rs`, `stutter.rs`, `gaming_profiles.rs`, `network_failover.rs`, `virtual_gamepad.rs`, `desktop_hdr.rs`, `desktop_audio.rs`, `desktopInputController.ts`, PowerShell 1s soak/incident scripts (`Start-NexaDesk-Gaming-SoakTest.ps1`, `Mark-NexaDesk-Incident.ps1`).

---

## 2. Physical Validation Status & Known Open Issues
- **G-1 (5-Min Controlled Smoke Check):** Currently **`INCONCLUSIVE`** (`docs/phase-3/evidence/g1-run2-20261130-141612/` — `300.9s` / `294` samples collected cleanly with `0` gaps, `0` NVENC/`10055` deltas, `4.79 ms` RTT, `0%` loss, **but `tlou-i.exe` exited at `5.5s`** leaving `289/294` idle desktop samples and `0` Moonlight overlay notes). **Do NOT mark PASS.**
- **Remaining Physical Validation Items (`8` items):**
  - `G-1` (clean 5-min active `tlou-i` repeat) -> `G-2` (`20 min`) -> `G-3` & `G-4` (`2 x 30 min`)
  - `D-1` (Physical HDR monitor `Use HDR` OFF->ON->OFF test)
  - `D-2` (Audible Desktop browser audio — note upstream `nexa-web` audio track is not yet wired)
  - `D-3` (Android touch / relative trackpad UX verification)
  - `N-1` (Physical Wi-Fi disconnect/reconnect recovery test)
  - `V-1` (Owner UAC/driver approval for `Alia5/VIIPER` + `usbip-win2` — `ViGEmBus` stays `RUNNING` / `DetectedTestOnly` only)
- **Known Host Constraints Observed Live:**
  1. Host `Wi-Fi` (`RTL8188ETV`) runs on `2.4 GHz` (`72.2 Mbps`) and often receives `Public` profile on hotspot reconnect (`Jio fiber 5G N`) — keep Moonlight bitrate conservative (`6–8 Mbps`, `Audio FX = ON`, **single active client only**).
  2. `tlou-i.exe` pushes GTX 1650 `4 GB` VRAM (`~89%`) and `16 GB` DDR3 RAM (`~94%`), and Windows Auto HDR (`Display Event 4125`) coincided with `NvEnc` startup timeouts (`14:09:19–14:09:30`).

---

## 3. Install, Build, Test & Launch Commands

```powershell
git clone https://github.com/3435arun3435-boop/EpicsDisk.git NexaDesk
Set-Location .\NexaDesk
git checkout phase-3/native-host-manager

# Frontend restore, unit tests, and Vite build
Set-Location .\apps\desktop
npm ci
npm test
npm run build
Set-Location ..\..

# Rust lint, workspace unit tests, and Host Manager release binary
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p nexadesk-host-manager

# PowerShell launcher & soak collector tests
powershell -ExecutionPolicy Bypass -File .\scripts\windows\Test-NexaDesk-GamingLauncher.ps1

# Tauri 2 Desktop UI release binary
Set-Location .\apps\desktop
npx tauri build --no-bundle
Set-Location ..\..
```

Launch Gaming Host & Tray UI:
```powershell
.\scripts\windows\Start-NexaDesk-Gaming.ps1
# or launch GUI dashboard:
.\target\release\nexadesk-desktop.exe
```

**Next Recommended Action:** Run **G-1** (5 full continuous minutes of active in-game `tlou-i.exe` gameplay on Moto G34 5G at `6–8 Mbps` with `Start-NexaDesk-Gaming-SoakTest.ps1` + Moonlight overlay readings), review telemetry honestly, then sequence `G-2 -> G-3/G-4 -> D-1..D-3 / N-1 / V-1` before opening Phase 4.

---

## 4. Antigravity Continuation Prompt (Copy-Paste Next Session)

> Continue development of my NexaDesk project freshly cloned from `https://github.com/3435arun3435-boop/EpicsDisk` on branch `phase-3/native-host-manager`. First read `PROJECT_MASTER_STATUS.md`, `NEXT_DEVELOPMENT_CONTINUATION.md`, `docs/phase-3/PHASE_3_GAMING_STABILITY_ACCEPTANCE.md`, and `docs/phase-3/VIRTUAL_GAMEPAD_PRODUCTION_PATH.md`. Preserve `main`, `phase-2/final-poc-closeout`, tag `phase-2-frozen-2026-11-29`, and the historical G-1 Run 2 `INCONCLUSIVE` record (`docs/phase-3/evidence/g1-run2-20261130-141612/`). Verify automated tests (`cargo test --workspace`, `apps/desktop npm test`, `Test-NexaDesk-GamingLauncher.ps1`) and read-only Windows preflight (`sunshine`, GPU/VRAM, `ViGEmBus`, `Wi-Fi` profile) without mutating system settings or drivers. Do NOT advance to Phase 4 until we complete real owner-verified physical validation starting with a clean G-1 (`5-min` active `tlou-i` gameplay + Moonlight overlay readings), followed sequentially by G-2 (`20m`), G-3/G-4 (`2x30m`), D-1..D-3, N-1, and V-1 driver decision.
