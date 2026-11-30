# NexaDesk — Master Progress, Error/Fix Playbook & Continuation Plan (Phases 1–7)

**Date:** 2026-11-30  
**Active Branch:** `phase-3/native-host-manager` (from frozen Phase 2 tag `phase-2-frozen-2026-11-29` @ `10bcb2c`; remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`)  
**Other Preserved Branches:** `main` (`6af6d4e`, closed Phase 1), `phase-2/engine-poc` (`0145b3a`), `phase-2/final-poc-closeout` (`10bcb2c`, **FROZEN**), and `phase-3/gate-and-contracts` (`6f62614`)  
**Overall Engineering Progress (Estimate across 7 Phases):** **~52%** *(Phase 1 `100%`, Phase 2 **FROZEN** at `10bcb2c`, Phase 3 `~85%` — Native Runtime, System Tray Dashboard, Priority 1 Gaming Stability & Failover (`network_failover.rs` duplicate-reconnect suppression + teardown reset), Milestone 4A, Recurring 20-Min Stutter Forensics (`17e2575`), and Tasks A–G (`PHASE_3_COMPLETION_AUDIT_REPORT.md`, `desktop_audio.rs` state machine, `desktop_hdr.rs` `SurfaceCacheKey`, `VIRTUAL_GAMEPAD_PRODUCTION_PATH.md`, `desktopInputController.ts`, fixed PS 5.1 soak JSON serialization, and `PHASE_3_GAMING_STABILITY_ACCEPTANCE.md`) verified **`33/33` Rust + `9/9` TS + `23/23` PS1 + Release builds + live CLI checks preserving `PID 11860`**; all 9 physical tests (`5m`/`20m`/`2x30m` soak, live HDR, audible audio, Android trackpad, WAN disconnect, VIIPER approval) remain **`PENDING USER RUN` / `PENDING OWNER APPROVAL`**, Phases 4–7 `0%`)*

> [!NOTE]
> `crates/host-manager/` and `apps/desktop/` now deliver the persistent `--serve` Named Pipe server (`\\.\pipe\nexadesk-host-manager`), thin IPC client CLI, and Tauri 2 Windows System Tray + React Control Dashboard (`15/15` Rust tests, `4/4` TS tests, Release build & live Windows verification `PASS`). See [PHASE_3_RUNTIME_INTEGRATION_REPORT.md](phase-3/PHASE_3_RUNTIME_INTEGRATION_REPORT.md) and [PHASE_3_MILESTONE_3_UI_REPORT.md](phase-3/PHASE_3_MILESTONE_3_UI_REPORT.md).

---

## 1. Completed Work & Remaining Roadmap (Phases 1–7)

### Phase 1 — Foundation (`100% COMPLETE` on `main` @ `6af6d4e`)
- **Done:** Repository governance, 7-phase [ROADMAP.md](ROADMAP.md), [FINAL_ARCHITECTURE.md](architecture/FINAL_ARCHITECTURE.md), mode-precedence specification, [CONTROLLER_AND_HAPTICS_SPEC.md](../controllers/CONTROLLER_AND_HAPTICS_SPEC.md), upstream repository & license baseline audit, `nexadesk-personal-control` slug collision note (`NEW_NEXADESK_NAME_COLLISION.md`), `0` broken internal links, `0` leaked secrets, [PHASE_1_REPORT.md](phase-1/PHASE_1_REPORT.md), and preserved Git history pushed to `origin/main`.
- **Remaining:** Enable GitHub branch protection on `main` and merge Phase 2 via PR only after Phase 2 acceptance closes.

---

### Phase 2 — Open-Source Engine POC (`~84% IN PROGRESS` on `phase-2/engine-poc`)
- **Done:**
  1. **Unmodified upstream clones & audits (7 repos in gitignored `.phase2-work/upstream/`):** `dollarkillerx/NexaDesk` (`1aec0cbb`), `rustdesk/rustdesk` (`1210eb29`), `rustdesk/rustdesk-server` (`680b6039`), `SunshineStream/Sunshine` (`738edb64`), `moonlight-stream/moonlight-android` (`b48494cb`), `moonlight-stream/moonlight-qt` (`a85f933e`), and `libsdl-org/SDL` (`b21ee37b`), plus [THIRD_PARTY_LICENSE_AUDIT.md](../compliance/THIRD_PARTY_LICENSE_AUDIT.md) & [upstream-manifests-inventory.json](../compliance/SBOM/upstream-manifests-inventory.json).
  2. **Windows 11 Toolchains (Stage A & Stage B `PASS`):** VS 2022 Build Tools `17.14.45` (`MSVC 14.44.35207`, Win11 SDK `10.0.26100`, C smoke test `PASS`), `rustc`/`cargo` `1.100.1` (`stable-x86_64-pc-windows-msvc`), `CMake 4.4.4`, `Ninja 1.13.2`, `.NET SDK 10.0.404`, `Temurin JDK 17.0.21.1+2`, `Android Studio 2026.2.2.10`, and `D:\Android\Sdk` (`platforms/android-37.0`, `ndk/29.0.14206865`, `build-tools/37.0.0`, `platform-tools 37.0.3` / `adb 1.0.41`, `cmdline-tools/latest 23.0.0`).
  3. **4 Clean Unmodified Upstream Builds & Local Loopback Smokes (`PASS`):**
     - `SDL3`: `568/568` targets compiled (`SDL3.dll`, `testcontroller.exe`); `ctest` `23/25` non-interactive (`time_dateTimeConversion` failed); Joystick virtual suite `3/3` (`SDL_AUDIO_DRIVER=dummy`).
     - `rustdesk-server`: `hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe` Release MSVC `PASS` (`libs/hbb_common` @ `69cea8da`), plus `127.0.0.1` loopback server startup & Ed25519 keygen `PASS`.
     - `dollarkillerx/NexaDesk`: `cargo clippy` (`exit=0`), Release Rust binaries + NativeAOT `NexaDesk.exe` (`30.3 MB`) `PASS`, `cargo test --lib` (`544/544`, `CARGO_PROFILE_TEST_DEBUG=0`), and `nexa-agent.exe` `127.0.0.1` loopback host smoke (`GPU H.264 up to 4096x2304 at 120 fps` + HTTPS web client `200 OK`) `PASS`. *(Recorded `.NET` suite `374` pass / `1` fail / hang abort).*
     - `moonlight-android`: `./gradlew.bat assembleNonRootDebug --no-daemon` `PASS` (`app-nonRoot-debug.apk` `17.7 MB`, `moonlight-common-c` `874ac954`).
  4. **Windows 11 -> Android Live Gaming Stream POC (`PASS` for Video + Audio + USB OTG Gamepad):** Hardened Windows Firewall (`Wi-Fi` set to `Private`, `Private` + `LocalSubnet` Sunshine rules, `origin_web_ui_allowed = pc`, zero services), authorized `moto g34 5G` (Android `15`) via ADB, sideloaded `app-nonRoot-debug.apk`, paired `DESKTOP-IRV97TL`, and streamed `1920x1080` `hevc_nvenc` -> Qualcomm `hevcDLowLat` up to `59.54 fps`.
  5. **Physical Xbox 360 Controller Hardware Probe (`PAD-07` SDL3 `PASS`):** Built [phase2_sdl3_probe.c](../scripts/phase2_sdl3_probe.c) and [phase2_hardware_check.ps1](../scripts/phase2_hardware_check.ps1); tested live USB `Xbox 360 Controller` (`0x045e:0x028e`, `xusb22`): resting axes `0`, `CAP_RUMBLE=true`, `SDL_RumbleGamepad=true`, `CAP_TRIGGER_RUMBLE=false` (`unsupported` as expected).
  6. **Gamepad Driver Research (`Alia5/VIIPER` Phase 3/5 target; `ViGEmBus` Phase 2 test driver installed):** Evaluated `ViGEmBus` (EOL), `libvirtualhid` (paid machine license), `Alia5/VIIPER` (`v0.9.0`, `GPL-3.0`/`MIT`, `usbip-win2`, localhost TCP only), and `hifihedgehog/HIDMaestro` (`v2.4.1`, `MIT` w/ custom preamble, UMDF2 local CA cert). User-approved temporary `ViGEmBus v1.22.0` (`2026-11-28`, `ViGEmBus.sys` `249400` bytes, `Nefarius Virtual Gamepad Emulation Bus` `Status: OK`) installed for Phase 2 testing only.
  7. **Headless Audio Fix (`VB-CABLE` `PASS` `2026-11-28`, verified `2026-11-29`):** Installed WHQL-signed `VB-CABLE` (`CABLE Input (VB-Audio Virtual Cable)`, `CABLE In 16ch`), configured `virtual_sink` in `sunshine.conf`, and verified live `Opus 48 kHz, 2 channels, 96 kbps` audio on `moto g34 5G` even without physical PC headphones connected.
  8. **End-to-End Mobile USB OTG XInput Gamepad -> PC Game (`PAD-02` `PASS` `2026-11-29`):** Connected XInput gamepad via **USB OTG adapter** to `moto g34 5G` over `Private` Wi-Fi (`10.227.248.32` -> `10.227.248.12`), Moonlight -> Sunshine (`Gamepad 0 will be Xbox 360 controller`) -> `ViGEmBus` (`USB\VID_045E&PID_028E\01` `Status: OK` under `ROOT\SYSTEM\0001`) -> `SDL3` (`phase2_sdl3_probe.exe` & `testcontroller.exe` `XInput#0`, `Rumble Pulse: true`) + real PC gameplay confirmed `"working perfect"` by user.
- **Selected Policy Directions (`2026-11-28` / Updated `2026-11-29`):**
  1. **Audio:** Verified `VB-CABLE` (`virtual_sink = CABLE Input (VB-Audio Virtual Cable)`) — works cleanly with or without headphones and requires zero `testsigning`.
  2. **Virtual Gamepad Driver:** EOL `ViGEmBus v1.22.0` installed solely for Phase 2 testing (`PAD-02` verified); retain **`Alia5/VIIPER`** (`GPL-3.0`/`MIT`, `127.0.0.1`-only USBIP) as Phase 3/5 open-source target.
  3. **Desktop Mode POC:** Test `dollarkillerx/NexaDesk` live first; defer `RustDesk` SDK (`vcpkg`/`Flutter`/`LLVM`) given `C: 15.22 GB / D: 12.49 GB` disk budget.
  4. **macOS Scope:** Formally mark `Hardware unavailable — Deferred` until Mac hardware is available, unblocking Windows 11 + Android Phase 3 entry once live desktop session and Phase 2 closeout finish.
- **Closeout additions (`2026-11-29` on `phase-2/final-poc-closeout`):**
  9. **Audio Stability Root-Cause & A/B Diagnostic (`PARTIAL`):** Isolated Windows WASAPI/VB-CABLE (`0` errors) vs. 2.4 GHz Wi-Fi (`40-299 ms` jitter spikes, USB selective suspend disabled) vs. Moonlight Android `10 ms` `AudioTrack` low-latency buffer (`290` drops `Audio FX OFF` vs. `57` drops `Audio FX ON` @ `10 Mbps`, 3 reconnects OK, HDR->SDR `1080p` tone-map clean). 20-minute sustained audible confirmation remains open ([AUDIO_STABILITY_REPORT.md](phase-2/AUDIO_STABILITY_REPORT.md)).
  10. **Desktop LAN Browser Viewer POC (`PARTIAL`):** Connected `nexa-agent.exe` (`10.227.248.12:19443`, `LocalSubnet`, TLS SHA-256 verified) to `moto g34 5G` Chrome WebRTC (`2.2-194.6 Mbps @ ~58 fps` SDR), exposed Windows HDR `gpu.rs` `B8G8R8A8_UNORM` vs. `R16G16B16A16_FLOAT` black screen (`76 Kbps`), missing browser audio (`<video muted>`), and hard mobile mouse control ([DESKTOP_VIEWER_POC_REPORT.md](phase-2/DESKTOP_VIEWER_POC_REPORT.md)).
  11. **Firewall Cleanup & WPA2 Hardening (`PASS`):** Backed up firewall (`firewall-backup-2026-11-29.wfw`), removed the 2 `Public` `Sunshine` Query User rules (`RemoteAddress: Any`), retained `Private` + `LocalSubnet` rules, and verified WPA2-Personal (`CCMP`) on `Jio fiber 5G` ([SECURITY_AUDIT_2026-11-29.md](phase-2/SECURITY_AUDIT_2026-11-29.md)).
- **Remaining / Carried Forward out of Phase 2:**
  1. Complete a 20-minute sustained human listening confirmation (`Audio FX = ON`, `10 Mbps`) to upgrade `AUDIO STABILITY` from `PARTIAL` to `PASS`.
  2. Resolve Desktop Engine HDR tone-mapping, browser/client audio, and touch-trackpad ergonomics in Phase 3 (plus `DESK-05..06`).
  3. Run optional hardware-gated controller cases (`PAD-01` BT Xbox, `PAD-03`/`PAD-09` Generic HID, `PAD-04` DualShock/DualSense, `PAD-08` Win BT, `PAD-10` hot-unplug cleanup).
  4. `macOS` (`macOS 15.0+` / `Xcode 15+`) remains formally **DEFERRED** until Apple hardware is available; `ADR-0003` updated to **`Conditional`**.

---

### Phase 3 — Host Development (`~85%` In Progress on `phase-3/native-host-manager` — `FIX IMPLEMENTED — PHYSICAL VALIDATION PENDING`)
- **Done:** Native `--serve` runtime (`crates/host-manager/`), Tauri 2 + React Windows System Tray & Dashboard (`apps/desktop/`), Host Telemetry + Failover + Milestone 4A (`916215e`), Recurring 20-Minute Stutter Forensics (`17e2575`), AND **Tasks A–G Completion Hardening**: reconciled gate report + audit (`PHASE_3_COMPLETION_AUDIT_REPORT.md`), Desktop Audio state machine (`desktop_audio.rs`), HDR `SurfaceCacheKey` cache-key fix + physical procedure (`desktop_hdr.rs`, `DESKTOP_HDR_ROOT_CAUSE_REPORT.md`), `VIRTUAL_GAMEPAD_PRODUCTION_PATH.md`, `DesktopInputController` (`desktopInputController.ts`), `network_failover.rs` duplicate-reconnect suppression + teardown cleanup, fixed PS 5.1 soak JSON serialization (`Start-NexaDesk-Gaming-SoakTest.ps1`), and `PHASE_3_GAMING_STABILITY_ACCEPTANCE.md` — **`33/33` Rust, `9/9` TS, `23/23` PS1, Release builds & live CLI checks preserving `PID 11860` `PASS`**.
- **Remaining in Phase 3 (Continue on `phase-3/native-host-manager`):**
  1. Owner runs physical validation (`G-1` `5m` -> `G-2` `20m` -> `G-3/G-4` `2x30m` Gaming soak, `D-1` HDR monitor, `D-2` audible Desktop audio, `D-3` Android touch/trackpad, `N-1` offline WAN toggle per [PHASE_3_GAMING_STABILITY_ACCEPTANCE.md](phase-3/PHASE_3_GAMING_STABILITY_ACCEPTANCE.md) — **`PENDING USER RUN`**).
  2. Owner reviews & approves [VIRTUAL_GAMEPAD_PRODUCTION_PATH.md](phase-3/VIRTUAL_GAMEPAD_PRODUCTION_PATH.md) (`Alia5/VIIPER` + signed `usbip-win2` Phase 4/5 admin installer — **`PENDING OWNER APPROVAL`**).

---

### Phase 4 — Client Development (`Milestone 2 Active` on `phase-4/android-real-gaming-integration`; `[2026-11-30 Reconciliation]`)
- **Historical Phase 3 Note Preserved:** Prior to branching `phase-4/client-applications` (`eb0f0b8`), Phase 4 was tracked at `0%` implementation while Phase 3 stabilization ran.
- **Done:** Architecture scope + `ADR-0004`, shared Rust protocol core (`crates/client-core/`), native Kotlin + Jetpack Compose Android client (`apps/android/`) with real GameStream HTTP/HTTPS discovery/pairing/session polling + `AndroidKeyStore`-backed persistent credentials + separate-process native Moonlight handoff, and cross-platform macOS Tauri/React/Swift shell (`apps/macos/` + `platform/macos/`).
- **Remaining:** Physical `Moto G34 5G` E2E gaming/pairing verification (`PHYSICAL VALIDATION PENDING`), macOS Apple hardware validation (`BLOCKED — Apple hardware unavailable`), and unblocking Desktop Mode host HDR/WebRTC audio.

---

### Phase 5 — Gaming & Controller (`Milestone 1 Verified / Hardware Pending` on `phase-5/controller-gaming`; `[2026-11-30 Reconciliation]`)
- **Done:** [CONTROLLER_AND_HAPTICS_SPEC.md](../controllers/CONTROLLER_AND_HAPTICS_SPEC.md), Phase 2 SDL3/driver audits, pure-Rust normalized controller engine (`crates/controller-core/` `4/4` PASS), Android `InputManager`/`VibratorManager` hot-plug bridge & dead-zone calibration (`apps/android/`), and macOS `GCController` shim (`platform/macos/`).
- **Remaining:** Interactive calibration visualizer/remapping UI (Milestone 5.3), physical controller matrix (`PAD-01`..`PAD-10` excluding completed `PAD-02`/`PAD-07`), and owner `V-1` driver approval (`Alia5/VIIPER`).

---

### Phase 6 — Connectivity & Advanced Features (`0%`)
- **Remaining:** Explicit device pairing & revocation registry (OS secure credential store), WireGuard / private VPN remote gaming + Desktop relay, narrow session permissions (`view-only`, input/audio/files/clipboard toggles), scoped folder file transfer, clipboard sync toggle, and multi-monitor display picker/switching.

---

### Phase 7 — Testing & Release (`~5%` Compliance Foundation / `0%` Release)
- **Remaining:** End-to-end latency/FPS/throughput benchmarks, threat-model & security audit tests, signed Windows installer (optional user-approved `Private`-only firewall rules), signed Android release APK & macOS DMG/pkg, full `GPL-3.0`/`AGPL-3.0`/`Zlib`/`MIT` source/notice/SBOM bundles, user documentation, and PR merge into protected `main`.

---

## 2. Error, Root-Cause & Fix Playbook (Lessons Learned `2026-11-28`)

| # | What Happened (Error / Symptom) | Why It Happened (Root Cause) | How We Fixed It & Future Rule |
|---|---|---|---|
| 1 | `winget install Microsoft.VisualStudio.2022.BuildTools` failed (`exit 2148734267`), retry hit `"Found an existing package already installed"`; `setup.exe` saw `installPath: C:\Program` | Transient DNS error (`0x80072ee7`) left instance `262f8b3a` registered; `Start-Process` array `-ArgumentList` dropped inner quotes around spaces | Invoked `setup.exe modify` directly with a **single `-ArgumentList` string** containing escaped `"..."`; verified `MSVC 14.44.35207` + `cl /nologo` `probe.c` smoke test |
| 2 | PowerShell terminated cleanly succeeding commands (`Temurin java -version`, `sdkmanager --licenses`, `ctest`, `cargo`) as `NativeCommandError` | PowerShell 5.1 `$ErrorActionPreference = 'Stop'` treats `stderr` warnings redirected via `2>&1` as terminating exceptions | Use `$ErrorActionPreference = 'Continue'` around native CLIs and explicitly check `$LASTEXITCODE` |
| 3 | `scripts/phase2_preflight.ps1` showed `rustc`/`cargo`/`cmake` missing right after install, and `java --version` failed | Active PowerShell shell hadn't reloaded Registry `Machine`/`User` `PATH`; pre-existing Oracle Java 8 rejects `--version` (`-version` only) | Reload `PATH`, `JAVA_HOME`, `ANDROID_*` from Registry in fresh sessions; keep User `JAVA_HOME` -> Temurin 17 ahead of Java 8 |
| 4 | `Test-Path "$env:ANDROID_HOME\platforms\android-37"` returned `False` after SDK install | Google Android SDK Platform 37 publishes packages under `platforms;android-37.0` (`ApiLevel=37.0`) | Verified `repository2-3.xml` & `platforms\android-37.0\source.properties`; `moonlight-android` (`AGP 9.4.0`, `compileSdk 37`) built cleanly against `platforms/android-37.0` |
| 5 | Relative `artifacts\phase-2\...` copy failed; `probe.obj` dropped in parent directory | Workspace CWD was parent `D:\NexaDesk-\NexaDesk-Phase1-STARTER-KIT` instead of Git repo root `...\NexaDesk` | Always `Set-Location` to `...\NexaDesk`; deleted scratch `probe.obj` |
| 6 | `SDL3` `ctest -L '^(?!.*interactive)'` errored; `testautomation --filter joystick` failed without audio; `git status` flagged `test/*.h`; `2/25` tests failed | CTest doesn't support PCRE lookahead `(?!...)`; headless host had 0 audio devices; Python SVG generator rewrote CRLF; `time_dateTimeConversion` failed (8 asserts) | Used `-E 'interactive|dialog'`, set `SDL_AUDIO_DRIVER=dummy` (`3/3` Joystick passed), checked `--ignore-cr-at-eol` (`0` real diffs), and ran `git restore .` |
| 7 | `dollarkillerx/NexaDesk` integration test build filled `D:` to `0 GB` (`13.1 GB` target dir -> MSVC `LNK1140`/`LNK1318`, OS `error 112`); `dotnet test` rejected `--no-launch-profile` and hung in `HeadlessUiTests`/`AgentLinkTests` | Default `debug` PDBs across `e2e`/`mcp`/`weak_network` test binaries exceeded `13.2 GB` `D:` free space; `MSBuild` failed unknown switch; upstream Avalonia/agent test issue | Archived verified `rustdesk-server` `.exe`s, cleared `13.1 GB` debug target cache, built Release + NativeAOT `NexaDesk.exe`, ran `cargo test --lib` (`544/544`) with `CARGO_PROFILE_TEST_DEBUG=0`, isolated `.NET` test hang via `--blame-hang-timeout 10s` (`374` pass / `1` fail / hang abort) |
| 8 | Windows Firewall accumulated `Public` `Query User` `Allow` rules on `sunshine.exe` while `Wi-Fi` was `Public` & Web UI bound `0.0.0.0:47990` | Interactive Windows Security Alert allowed `Public` profile; Sunshine defaults to `origin_web_ui_allowed = lan`; PowerShell `$null -notmatch` evaluated falsy on 0-byte `sunshine.conf` | Stopped `sunshine.exe`, got approval via plan artifact, removed `Public` rules, switched `Wi-Fi` to `Private`, added `Private` + `LocalSubnet` rules, verified `origin_web_ui_allowed = pc` (`127.0.0.1:47990 -> 307`, `10.227.248.12:47990 -> 403`) |
| 9 | Android ADB dropped back to `unauthorized` (`authorizing`) across turns; Moonlight showed `"Already exists"` error during pairing | Ephemeral turn shells killed `adb` server (`5037`) forcing re-handshake; Sunshine mDNS auto-added `DESKTOP-IRV97TL`, so tapping `+` duplicated `10.227.248.12` | Kept `adb nodaemon server` running cleanly, confirmed `DESKTOP-IRV97TL` via `uiautomator dump` + `logcat`, paired directly by tapping `DESKTOP-IRV97TL` (`1080p hevc_nvenc` -> `59.54 fps` worked immediately) |
| 10 | Sunshine reported `Error: Couldn't get default audio endpoint [0x80070490]` (`Found 0 audio devices`) & missing `ViGEmBus` | No speaker/headphone/virtual audio sink is active on Windows PC; no virtual HID driver installed per policy | Documented honestly first, then resolved via user-approved WHQL `VB-CABLE` (`virtual_sink = CABLE Input (VB-Audio Virtual Cable)`) for headless audio + user-approved EOL `ViGEmBus v1.22.0` (`PAD-02` `PASS`) |
| 11 | After reboot/hotspot toggle, Windows created `Jio fiber 5G 182` (`Public`) and `WSASendMsg() failed: 10022` occurred; Android SoftAP BSSID rotation keeps spawning new profiles (`Jio fiber 5G N`) | Windows assigns `Public` to new Wi-Fi BSSID profiles while NexaDesk Sunshine rules require `Private`; Windows Firewall prompt can also re-create `Public` `Sunshine` rules (`Any`) | Switched `Jio fiber 5G 182` to `Private` (`Set-NetConnectionProfile`); keep WPA2 password enabled on hotspot, use `Private + LocalSubnet` rules only, and periodically clean up `Public` auto rules |

---

## 3. Clean Restart Checklist (What We Need Before Starting Next Session)

1. **Disk Space Hygiene (`C:` `13.87 GB`, `D:` `11.91 GB` free):**
   - Keep `.phase2-work/builds/bin/` (`hbbr.exe`, `hbbs.exe`, `rustdesk-utils.exe`, `nexadesk-dist/`) and `.phase2-work/builds/sdl/` (`60 MB`).
   - Whenever running heavy Rust test suites on `D:`, pass `CARGO_PROFILE_TEST_DEBUG=0` and clear intermediate `target/` folders afterward.
   - Review disk headroom (`~12 GB` on `D:`) before installing deferred SDKs (`Flutter 3.24.5` + `vcpkg` + `LLVM`, `MSYS2 UCRT64`, or `Qt 6.11+`).
2. **Hardware Readiness for Phase 2 Sign-off:**
   - **Audio:** Plug in headphones, speakers, or an active HDMI/DP audio output so Windows has a valid default WASAPI playback/loopback endpoint.
   - **Controller:** Plug in or pair a physical Xbox (USB + Bluetooth), PlayStation, or generic HID controller to PC and Android (`moto g34 5G` already has `com.limelight.debug` installed).
   - **Driver Policy Decision:** Approve which host virtual gamepad backend (`VIIPER` vs `HIDMaestro` vs `ViGEmBus` vs `libvirtualhid`) to test next.
3. **Quick Safe Resumption Commands (PowerShell on `phase-2/engine-poc`):**
   - Start ADB locally: `D:\Android\Sdk\platform-tools\adb.exe nodaemon server`
   - Start Sunshine as user (no service, firewall already `Private` + `LocalSubnet`, Web UI already `pc`-only): `D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\sunshine.exe`
   - Re-verify preflight anytime: `.\scripts\phase2_preflight.ps1`
