# NexaDesk — Clean Project Restore & Build Guide

Follow this guide to restore the complete **NexaDesk** project from GitHub onto a clean Windows 11 PC after local cleanup.

---

## 1. Prerequisites on Windows 11 Pro

Install these shared tools before building (if removed or on a fresh OS):
1. **Git:** `git` (`2.45+`)
2. **Visual Studio 2022 Build Tools (`MSVC v143 / 14.44+` + Windows 11 SDK + C++ CMake tools)**
3. **Rust Toolchain (`MSVC` target):** `rustup` + `rustc` / `cargo` (`1.100+`, `stable-x86_64-pc-windows-msvc`)
4. **Node.js & npm:** `Node v20+` / `v24+` (for Vite + React + Tauri UI build & `--experimental-strip-types` TS tests)
5. **Runtime Streaming Dependencies (Outside Git Repo, Separate Install):**
   - **Sunshine Gaming Host (`v2026.914.233613` Windows AMD64 Lite or compatible)**
   - **VB-CABLE (`CABLE Input (VB-Audio Virtual Cable)`)** for headless audio streaming
   - **Android ADB Platform Tools** + paired Moonlight Android client (`moto g34 5G` or compatible)
   - *Optional test reference:* EOL `ViGEmBus v1.22.0` (or future owner-approved `Alia5/VIIPER` + `usbip-win2`)

---

## 2. Clone from GitHub & Checkout Active Branch

```powershell
git clone https://github.com/3435arun3435-boop/EpicsDisk.git NexaDesk
Set-Location .\NexaDesk
git checkout phase-3/native-host-manager
```

Verify frozen Phase 2 tag & branches are present:
```powershell
git branch -a
git tag -l
```

---

## 3. Restore Environment & Local Secrets (Not Stored in GitHub)

1. Copy `.env.example` if overriding default paths locally (optional — keep secrets out of Git):
   ```powershell
   Copy-Item .env.example .env
   ```
   *(Real `.env` files are gitignored by `.gitignore`.)*
2. Configure **Sunshine (`<SunshineDir>\config\sunshine.conf`)** cleanly:
   ```ini
   origin_web_ui_allowed = pc
   virtual_sink = CABLE Input (VB-Audio Virtual Cable)
   ```
3. **Recreated Machine Secrets / Credentials (NEVER in Git):**
   - Pair Moonlight Android clients fresh (`Sunshine Web UI https://127.0.0.1:47990` -> generates new TLS keys & `<Sunshine>\config\credentials\` + `sunshine_state.json`).
   - Re-create Windows Firewall `Private + LocalSubnet` inbound rules for `sunshine.exe` if migrating to a brand-new PC.

---

## 4. Install Dependencies, Test, and Build

### A. Frontend Dependencies & Verification (`apps/desktop`)
```powershell
Set-Location .\apps\desktop
npm ci
npm test
npm run build
Set-Location ..\..
```

### B. Rust Host Manager & Workspace Verification
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p nexadesk-host-manager
```

### C. PowerShell Launcher & Soak Collector Tests
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\windows\Test-NexaDesk-GamingLauncher.ps1
```

### D. Tauri 2 Desktop Application Release Build
```powershell
Set-Location .\apps\desktop
npx tauri build --no-bundle
Set-Location ..\..
```
*(Outputs: `target\release\nexadesk-host-manager.exe` and `target\release\nexadesk-desktop.exe`.)*

---

## 5. Run & Resume Physical Validation

1. Launch **One-Click Gaming Host**: `.\scripts\windows\Start-NexaDesk-Gaming.ps1`
2. Or launch **Tauri System Tray Control Dashboard**: `.\target\release\nexadesk-desktop.exe`
3. Check live host status read-only:
   ```powershell
   $p = Start-Process .\target\release\nexadesk-host-manager.exe -ArgumentList '--serve' -PassThru -WindowStyle Hidden
   Start-Sleep -Seconds 2
   .\target\release\nexadesk-host-manager.exe --status
   .\target\release\nexadesk-host-manager.exe --telemetry
   .\target\release\nexadesk-host-manager.exe --shutdown-manager
   ```
