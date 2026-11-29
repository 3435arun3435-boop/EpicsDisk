# NexaDesk — Master Progress, Error/Fix Playbook & Continuation Plan (Phases 1–7)

**Date:** 2026-11-29  
**Active Branch:** `phase-2/engine-poc` (remote: `https://github.com/3435arun3435-boop/EpicsDisk.git`)  
**Other Preserved Branches:** `main` (`6af6d4e`, closed Phase 1) and `phase-3/gate-and-contracts` (`6f62614`, Phase 3 static entry gate & contracts)  
**Overall Engineering Progress (Estimate across 7 Phases):** **~28%** *(Phase 1 `100%`, Phase 2 `~84%`, Phase 3 `~10%` static specs / `0%` native code, Phases 4–7 `0%` implementation / spec & compliance baseline only)*

> [!NOTE]
> Custom NexaDesk application source directories (`apps/`, `crates/`, `platform/`) intentionally hold `0` NexaDesk source-code files right now. Project governance requires closing Phase 2 engine builds, real LAN/hardware proof-of-concepts, and `ADR-0003` engine selection before writing NexaDesk host/client integration code in Phase 3.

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
- **Remaining in Phase 2 (`~16%`):**
  1. Run a live client-to-host `dollarkillerx/NexaDesk` desktop viewer session (HTTPS web client or `NexaDesk.exe`) over LAN/Wi-Fi.
  2. Optional/hardware-gated remaining controller tests (`PAD-01` BT Xbox, `PAD-03`/`PAD-09` Generic HID, `PAD-04` DualShock/DualSense, `PAD-08` Win BT, `PAD-10` mid-session unplug cleanup, separate phone-vibration fallback logging).
  3. Security cleanup: remove the 2 Windows auto-added `Public` `Sunshine` (`RemoteAddress: Any`) firewall rules and enable WPA2 password on phone hotspot (`Jio fiber 5G`).
  4. Formalize macOS deferral, update [ENGINE_SELECTION_DECISION.md](phase-2/ENGINE_SELECTION_DECISION.md) and [ADR-0003-engine-selection.md](decisions/ADR-0003-engine-selection.md) to `Accepted`, pass [PHASE_2_ACCEPTANCE.md](phase-2/PHASE_2_ACCEPTANCE.md), and merge `phase-2/engine-poc` -> `main`.

---

### Phase 3 — Host Development (`~10%` Specs / `0%` Code on `phase-3/gate-and-contracts`)
- **Done:** Static specs, permission matrix, lifecycle/IPC contracts, and Windows host preflight staged on `phase-3/gate-and-contracts` (`6f62614`, halted cleanly at entry gate).
- **Remaining:** Rebase/sync `phase-3/gate-and-contracts` after Phase 2 closes; implement common Rust Host Manager, engine lifecycle supervision (Desktop + Sunshine behind process/IPC boundaries), capability probes (GPU/HDR/Audio/Controller driver), diagnostic permission checks, visible active-session indicator, and emergency disconnect for Windows 11 (and macOS if in scope).

---

### Phase 4 — Client Development (`0%` Implementation)
- **Done:** Architecture scope (`Android` gaming-first, `macOS` desktop-first, mode precedence, manual override) and `apps/` scaffold docs.
- **Remaining:** Build unified **NexaDesk Android** (`Kotlin + Jetpack Compose` wrapping native Moonlight video/controller pipeline + Desktop adapter) and **NexaDesk macOS** (`Tauri 2 / Swift` + Moonlight Qt/native path), replacing Phase 2 manual PIN/IP/Web UI flows with 1-tap trusted-device auto-connect.

---

### Phase 5 — Gaming & Controller (`~5%` Spec / `0%` Hardware & Passthrough)
- **Done:** [CONTROLLER_AND_HAPTICS_SPEC.md](../controllers/CONTROLLER_AND_HAPTICS_SPEC.md) + Phase 2 SDL3/Moonlight/Sunshine/driver source audits.
- **Remaining:** Implement runtime capability detection (`SDL3` HIDAPI vs XInput limits, Android `InputManager` + `VibratorManager`, macOS `GCController`), dead-zone/stick calibration, hot-plug disconnect cleanup (anti-stuck buttons), split dual-rumble vs. trigger-haptics vs. phone-vibration fallback, touchscreen virtual overlay, and execute full `PAD-01`..`PAD-10` acceptance matrix.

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
