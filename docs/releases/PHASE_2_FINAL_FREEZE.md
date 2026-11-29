# NexaDesk Phase 2 Final Freeze Record

- **Freeze Date:** 2026-11-29
- **Frozen Branch:** `phase-2/final-poc-closeout`
- **Pre-Freeze Feature Baseline Commit:** `6894105` (parent chain: `0145b3a` -> `4393fcc` -> `61a46dc` -> `a60730b` -> `571d426` -> `f961a82` -> `b60db87` -> `6894105`)
- **Release Tag:** `phase-2-frozen-2026-11-29` (annotated tag on the verified Phase 2 freeze commit)
- **Remote Repository:** `https://github.com/3435arun3435-boop/EpicsDisk.git` (`origin`)

> [!IMPORTANT]
> **Phase 2 Freeze Policy:** Phase 2 (`phase-2/final-poc-closeout` at tag `phase-2-frozen-2026-11-29`) is formally **FROZEN** as an immutable engineering baseline. After this freeze commit and tag are pushed, **Phase 2 will not receive ordinary feature development or Phase 3 code changes**. All Phase 3 native implementation proceeds strictly on `phase-3/native-host-manager`.

---

## 1. Verified Deliverables Inventory

| Deliverable | Path | Purpose |
| --- | --- | --- |
| One-Click Start Launcher | `scripts/windows/Start-NexaDesk-Gaming.ps1` | Dynamic Sunshine detection, LAN IP check, port probe, reuse/duplicate prevention, balloon status |
| Safe Managed Stop | `scripts/windows/Stop-NexaDesk-Gaming.ps1` | Stops only launcher-owned Sunshine PID via `%LOCALAPPDATA%\NexaDesk\gaming-host-state.json` |
| Health Checker | `scripts/windows/Check-NexaDesk-Gaming.ps1` | Non-mutating JSON/console health & firewall/Wi-Fi diagnostic |
| Desktop Shortcut Installer | `scripts/windows/Install-NexaDesk-Shortcuts.ps1` | Installs `START NEXADESK GAMING.lnk` & `STOP NEXADESK GAMING.lnk` without admin or auto-startup |
| Shared Launcher Helpers | `scripts/windows/NexaDesk-Gaming-Common.ps1` | Shared Sunshine locator, LAN/Wi-Fi/VPN/firewall inspection, port checks, log/state helpers |
| One-Click User Guide | `docs/user-guides/ONE_CLICK_GAMING_GUIDE.md` | 10-section Windows + Android Moonlight end-user guide |
| Audio Stability Report | `docs/phase-2/AUDIO_STABILITY_REPORT.md` | Windows WASAPI/`VB-CABLE` + Profile A vs B (`290 -> 57` drops) + Reconnect #3 diagnostics |
| Desktop Viewer POC Report | `docs/phase-2/DESKTOP_VIEWER_POC_REPORT.md` | `nexa-agent.exe` LAN TLS + Chrome WebRTC SDR/HDR (`gpu.rs` black screen root cause) |
| Security Audit | `docs/phase-2/SECURITY_AUDIT_2026-11-29.md` | Windows Firewall backup, Public `Sunshine` rule removal, WPA2-Personal hardening |
| LAN & Low-FPS Report | `docs/diagnostics/LAN_DIRECT_STREAMING_REPORT.md` | Direct LAN route proof (`10.227.248.12:47989`) and TLOU `2–10 FPS` 4 GB VRAM root-cause analysis |
| Controller Test Results | `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md` | `PAD-01..PAD-10` hardware results & driver evaluation (`ViGEmBus` vs `Alia5/VIIPER`) |
| Phase 2 Core Governance Docs | `docs/phase-2/PHASE_2_REPORT.md`, `PHASE_2_ACCEPTANCE.md`, `ENGINE_POC_MATRIX.md`, `ENGINE_SELECTION_DECISION.md`, `UPSTREAM_BUILD_LOG.md`, `docs/decisions/ADR-0003-engine-selection.md`, `DEVELOPMENT_STATUS.md` | Full upstream audits, unmodified clean builds, conditional ADR, and progress state |

---

## 2. Preserved Test Results (Honest Status Ledger)

### 2.1 `PASS`
- Clean unmodified upstream builds: `libsdl-org/SDL` (`SDL3.dll` + `testcontroller.exe`), `rustdesk/rustdesk-server` (`hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe`), `dollarkillerx/NexaDesk` (`NexaDesk.exe` NativeAOT + `nexa-agent.exe` + `cargo test --lib` `544/544` w/ `DEBUG=0`), and `moonlight-stream/moonlight-android` (`app-nonRoot-debug.apk`).
- `Sunshine v2026.914.233613` + `Moonlight Android` (`moto g34 5G`, Android `15`) Gaming LAN POC (`1080p60 @ 10 Mbps` pure `2.4 GHz Wi-Fi`, `56.10–60.10 FPS` in 5-min `Test 3`, `hevc_nvenc`, `c2.qti.hevc.decoder.low_latency`, `0.00%` drops).
- `VB-CABLE` (`CABLE Input`) basic headless Opus `48 kHz` stereo audio POC (`0` Windows WASAPI errors).
- Android USB OTG XInput controller `PAD-02` (`ViGEmBus v1.22.0` Phase 2 test-only -> `SDL3` `XInput#0` + live gameplay) & Windows USB Xbox 360 probe `PAD-07`.
- One-Click Gaming Launcher (`Start-NexaDesk-Gaming.ps1`), Desktop `START`/`STOP` shortcuts, duplicate Sunshine process prevention (`SAME_PID=True`), dynamic private LAN IP detection (`10.227.248.12`), and managed-PID safe stop ownership check (refusing unmanaged Sunshine termination).
- Android Moonlight local NSD discovery (`DESKTOP-IRV97TL`), saved pairing preservation, and local-IP reconnection (`10.227.248.12:47989`; `1080p HEVC`, `0.00%` drops, `~6 ms` net latency, `~0.07 ms` decode in latest One-Click verification — *note: stream delivery metrics do not independently prove in-game render FPS*).
- Phase 2 firewall backup, initial `Public` `Sunshine` Query User rule cleanup, and `Jio fiber 5G` WPA2-Personal (`CCMP`) hardening.

### 2.2 `PARTIAL`
- **Audio stability (`20-minute` continuous listening):** Short A/B (`Audio FX OFF` `290` drops vs `Audio FX ON` `57` drops @ `10 Mbps`) and 3 reconnects passed, but a sustained 20-minute human audible listening confirmation has **not** completed (`PARTIAL`).
- **One-Click simultaneous USB OTG gameplay:** Latest One-Click verification (`task-1980`) verified Moonlight connection, stream, decode, and reconnect while ADB occupied the phone's USB-C port; simultaneous OTG gameplay through the new launcher awaits user physical test (`PARTIAL`).
- **Desktop Browser Viewer POC (`dollarkillerx/NexaDesk`):** Chrome WebRTC SDR worked (`2.2–194.6 Mbps @ ~58 fps`, TLS SHA-256 verified), but Windows HDR produced a `76.0 Kbps` black screen (`gpu.rs` `B8G8R8A8_UNORM` vs `R16G16B16A16_FLOAT`), browser has no audio (`<video muted>`), and mobile touch mouse ergonomics are poor (`DESK-05..06` `NOT RUN`).
- **Real Game FPS (`The Last of Us - Part I`):** Baseline `9.0–9.8 FPS` root-caused to 4 GB VRAM + DDR3 shared memory spillover (`~6.0 GB` total) + `100%` CPU; reversible 720p/SDR/FSR Performance tuning improved settled foreground render rate to `33.3 FPS` (`46.65 FPS` stream), short of 60 FPS due to GPU/CPU hardware ceiling.

### 2.3 `NOT TESTED` / `BLOCKED`
- **Internet/WAN-disconnected local streaming test:** **`NOT TESTED`** — `moto g34 5G` acts as both cellular uplink and SoftAP (`wlan0`); disabling mobile data safely on non-root SoftAP was not performed.
- **Controller matrix gaps:** `PAD-01` (Android BT), `PAD-03`/`PAD-09` (Generic HID), `PAD-04` (DualShock/DualSense), `PAD-08` (Windows BT), `PAD-10` (hot-unplug anti-stuck-key), and standalone phone-vibration fallback remain **`BLOCKED` / `NOT RUN`**.
- **Deferred SDK clean builds:** `rustdesk/rustdesk` (`vcpkg`, `Flutter`, `LLVM`), `Sunshine` source (`MSYS2 UCRT64`), and `moonlight-qt` (`Qt 6.11`) remain **`BLOCKED`** on intentionally deferred SDKs given `C: 14.19 GB / D: 11.90 GB` disk headroom.

### 2.4 `DEFERRED`
- **macOS Host & MacBook Client (`PAD-05`, `PAD-06`, macOS POC rows):** Formally **`DEFERRED`** due to unavailable Apple hardware.

---

## 3. Known Limitations & Warnings Carried Into Phase 3

1. **Network Profile Churn & Security Warning (`Wi-Fi 24`):** Android SoftAP MAC/BSSID rotation periodically creates new Windows Wi-Fi profiles (`Wi-Fi 24`) marked **`Public`**, causing Windows Firewall to auto-add unrestricted `Public` `Sunshine` Query User rules while blocking `Private`-only rules until switched to **Private**. Both `Check-NexaDesk-Gaming.ps1` and `Start-NexaDesk-Gaming.ps1` actively detect and warn on this condition without silently altering Windows Firewall/network profiles.
2. **Desktop Mode Constraints:** Upstream `dollarkillerx/NexaDesk` v0.1.48 lacks HDR DXGI tone-mapping, browser audio (`<video muted>`), Windows `SYSTEM`/UAC session service parity, and mobile trackpad UX.
3. **Gaming Mode Hardware Constraints:** `Realtek RTL8188ETV` is physically capped at `2.4 GHz 802.11n` (`72.2 Mbps` PHY -> keep Wi-Fi bitrate `<= 10 Mbps` with `Audio FX ON`). `ViGEmBus v1.22.0` is EOL Phase 2 test-only; production controller target remains `Alia5/VIIPER` (`127.0.0.1`). `HwSchMode` (Windows HAGS) remains enabled pending user reboot choice.

---

## 4. Engine Decisions (`ADR-0003`) & Phase 3 Starting Point

- **Gaming Stack:** **Accepted** (`Sunshine` GPL-3.0 + `Moonlight` GPL-3.0 + `VB-CABLE` + `SDL3` Zlib; `Alia5/VIIPER` Phase 3/5 controller target behind strict IPC/process boundaries).
- **Desktop Stack:** **Conditional** (`dollarkillerx/NexaDesk` vs. `RustDesk`) until Phase 3 resolves HDR tone-mapping, desktop audio, and mobile input parity behind NexaDesk's IPC adapter boundary.
- **Exact Phase 3 Starting Point:** Branch `phase-3/native-host-manager` created directly from tag `phase-2-frozen-2026-11-29`, importing the documented contracts from `phase-3/gate-and-contracts` (`6f62614`) and implementing the Common Rust Host Manager (`crates/host-manager/`), restricted local Named Pipe IPC, read-only Windows capability probes, and Gaming/Desktop engine adapters.
