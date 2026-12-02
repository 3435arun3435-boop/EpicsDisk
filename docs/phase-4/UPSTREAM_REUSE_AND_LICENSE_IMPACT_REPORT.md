# NexaDesk — Upstream Reuse & License Impact Report

**Date:** 2026-12-03  
**Active Branch:** `phase-4/android-real-gaming-integration`  
**Audit Scope:** Six requested upstream candidates (`moonlight-android`, `moonlight-common-c`, `Sunshine`, `Maestro`, `WebdriverIO Tauri Service`, `CapSoftware/scap`) plus `hamzalgh/Virtual-Gamepad`, reconciled against `Cargo.toml`, `README.md`, `UPSTREAMS.md`, `compliance/LICENSE_POLICY.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/`, and `ADR-0004`.

---

## 1. Executive Licensing Gate & Repository Contradictions

1. **CRITICAL CONTRADICTION — `Cargo.toml` vs. `README.md` / `compliance/`:**
   - Root `Cargo.toml` (`[workspace.package]`) declares `license = "GPL-3.0-or-later"` across all 5 Rust workspace crates (`nexadesk-host-manager`, `nexadesk-client-core`, `nexadesk-controller-core`, `nexadesk-desktop`, `nexadesk-macos-client`).
   - Meanwhile, `README.md`, `compliance/LICENSE_POLICY.md`, and `compliance/THIRD_PARTY_LICENSE_AUDIT.md` state that the final top-level project license is **pending / not yet selected**, and there is currently **no root `LICENSE` file** in the repository.
   - **Why this matters legally:** `SunshineStream/Sunshine` is licensed **`GPL-3.0-only`** (`LICENSE`), whereas `Cargo.toml` currently declares **`GPL-3.0-or-later`**, and Desktop Mode candidates (`dollarkillerx/NexaDesk`, `rustdesk/rustdesk`) use **`AGPL-3.0` / `AGPL-3.0-or-later`**. Combining `GPL-3.0-only`, `GPL-3.0-or-later`, and `AGPL-3.0` into a single linked binary is incompatible or triggers copyleft redistribution conflicts.
2. **Blocking Gate (`ADR-0004`, `compliance/LICENSE_POLICY.md`, `.agents/skills/nexadesk-project-guardrails/SKILL.md`):**
   - **No GPL-3.0 upstream source or static/JNI library (`moonlight-common-c`, `moonlight-android`) may be vendored or statically linked into `apps/android` (`dev.nexadesk.client`)** until the project owner explicitly approves NexaDesk's final top-level license, root `LICENSE` file, and distribution model, AND generates `compliance/THIRD_PARTY_NOTICES.md`, `compliance/DEPENDENCY_LICENSES.csv`, and compiled SPDX/CycloneDX SBOMs.
   - Process/IPC isolation (`ShortcutTrampoline` OS `Intent` boundary on Android; separate user-session child process + Named Pipe / local HTTP on Windows) remains mandatory today.
3. **Additional Contradictions Reconciled:**
   - `UPSTREAMS.md` (`2026-11-28`) and `compliance/SBOM/README.md` noted toolchains (`cargo`, Gradle, CMake) as unconfigured; `DEVELOPMENT_STATUS.md` confirms Windows 11 Stage A & B toolchains (`rustc/cargo 1.100.1`, `MSVC 14.44`, `cmake 4.4.4`, `ninja 1.13.2`, `JDK 17`, Android SDK/NDK `29.0.14206865`) ARE now installed and building locally, though transitive `cargo-license` / `syft` SBOM outputs remain pending.
   - `README.md` has been reconciled to reflect Phase 1–5 status (`phase-2-frozen-2026-11-29`, Phase 3 software complete w/ 9 pending physical gates, Phase 4 Milestone 2 / Phase 5 Milestone 1 software verified).

---

## 2. Upstream Target Evaluations

| Project | License | Overlap with NexaDesk | Integration Complexity | Performance Impact | Verdict & Recommended Strategy |
|---|---|---|---|---|---|
| **`moonlight-stream/moonlight-android`** (`b48494cb`, `v12.2`) | `GPL-3.0` (`com.limelight` ID restricted in release builds) | High if embedded (`SunshineProtocolClient.kt`, `AndroidKeystoreVault.kt`, `AndroidControllerBridge.kt` already exist in `apps/android/`) | **High** if embedded (~15k+ LOC Java/C, no AAR/Maven SDK); **Low** via OS `Intent` (`ShortcutTrampoline`) | Preserves native `MediaCodec` (`hevcDLowLat` ~0.07 ms), `AudioTrack` Opus 48 kHz, `InputManager`, and `VibratorManager` | **Selected Option C (Interim `ADR-0004`):** Keep external `com.limelight` / `com.limelight.debug` process boundary via `MoonlightNativeBridge` until licensing is resolved. *UX limitation: requires separate pairing in Moonlight APK until Option B/A is licensed.* |
| **`moonlight-stream/moonlight-common-c`** (`874ac954`) | `GPL-3.0` + bundled modified `cgutman/enet` (`MIT`) | Partial overlap on HTTP/HTTPS control; fills RTP/ENet/FEC transport gap | **High** (requires NDK CMake, `MoonBridge` JNI, `libopus`, OpenSSL, and **exact pinned `cgutman/enet` submodule** — system `libenet` breaks IPv6/retransmit ABI) | Optimal zero-JS-bridge C packet/FEC (`nanors`) streaming core | **Deferred to Milestone 3+ (Option B candidate):** Do not JNI-link today due to GPL-3.0 license gate. If approved later, MUST preserve pinned `cgutman/enet` submodule verbatim (`add_subdirectory(enet)`). |
| **`SunshineStream/Sunshine`** (`738edb64`, prebuilt `v2026.914.233613`) | `GPL-3.0-only` + `NOTICE` + **`LizardByte/libvirtualhid`** (`LizardByte Source-Available License`, paid machine license on macOS/Win) + EOL `ViGEmBus` fallback | Core Windows Gaming Host (`GamingSunshineAdapter` in `adapters.rs`, `Start-NexaDesk-Gaming.ps1`) | **High** to build from source (`MSYS2 UCRT64` + 14 CPM deps — `BLOCKED`); **Low** as prebuilt out-of-process host | `DXGI` + `hevc_nvenc` + `VB-CABLE` `1080p @ 56–60 FPS` verified (`PHASE_2_FINAL_FREEZE.md`). GTX 1650 4 GB VRAM sensitive to Windows Auto HDR (`Display 4125`) | **Keep out-of-process:** Do not rebuild or rewrite Sunshine. Disclose paid `libvirtualhid` & EOL `ViGEmBus` clearly (`compliance/LICENSE_POLICY.md`); target `Alia5/VIIPER` for Phase 3/5 `V-1`. |
| **`mobile-dev-inc/Maestro`** | `Apache-2.0` | Complements `apps/android` JUnit4 unit suite (zero runtime overlap) | **Low** (declarative YAML flows using Compose `testTag` -> `resource-id`) | **Zero** runtime overhead (external ADB test runner only) | **ADOPTED for UI E2E (`apps/android/.maestro/`):** Automates UI/state-machine/error/pairing screens ONLY; never reported as video/audio/controller stream validation. |
| **`@wdio/tauri-service` + `tauri-driver`** | `MIT` / `Apache-2.0 OR MIT` | Dev/test-only E2E for `apps/desktop/` (Tauri 2 + React 19) | **Moderate** (`tauri-driver` + matching `msedgedriver.exe` + close-to-tray process exit handling) | **Zero** runtime overhead (dev-tool only) | **Recommended for Windows CI E2E only:** **NOT supported on macOS** (`WKWebView` has no `tauri-driver`). Isolate outside `apps/desktop/src/` so existing `9/9` + `3/3` Node tests & Vite builds stay unaffected. |
| **`CapSoftware/scap`** | `MIT` standalone (`Cargo.toml`); monorepo `scap-*` crates `MIT` | Raw OS frame capture only (overlaps `capture.rs`, NOT encoding/audio/network/input) | **Low** for capture alone; **Very High** if mistaken for a Desktop Mode engine | Native OS frame grab; lacks GPU NVENC/HDR->SDR shader pipeline | **Evaluation Only / NOT Adopted for Gaming Sprint:** It is NOT a remote-desktop engine. Keep Desktop Mode gated (`CONDITIONAL_NOT_IMPLEMENTED`) until Gaming gates pass. |
| **`hamzalgh/Virtual-Gamepad`** | Depends on archived/EOL `nefarius/ViGEmBus` (`BSD-3-Clause`, EOL `2023-11-02`) | Redundant with `LegacyVigemBackend` (`DetectedTestOnly`); superseded by `VIIPER` | N/A | N/A | **REJECTED:** Repository is unavailable/dead-end and relies on retired kernel driver (`ViGEmBus`) lacking DualSense trigger rumble/gyro parity. |

---

## 3. Recommended Android Gaming Architecture Decision (`Option A` vs `Option B` vs `Option C`)

- **Today (Milestone 2/3 prep):** Continue **Option C** (`ADR-0004` clean-room GameStream control + encrypted Keystore vault + separate-process `ShortcutTrampoline` Intent) with our newly hardened TDD fixes (bounded `/serverinfo` stream-confirmation polling, `ERROR`/`DISCOVERING` recovery, deduplicated host merge, safe hex/XML parsing, non-blocking executor pool) AND explicit user guidance regarding Moonlight's separate pairing store.
- **Next Strategic Gate (Owner Decision):** If single-APK UX without dual-pairing (`Option B`: clean NexaDesk Compose UI + `moonlight-common-c` JNI + pinned `cgutman/enet` + `MediaCodec`/`AudioTrack`/`ControllerHandler`) is desired, the project owner must formally approve publishing `apps/android` (and combined artifacts) under **`GPL-3.0`** with full corresponding source + SBOM artifacts before any native JNI code is added.

---

## 4. `compliance/SBOM/` Gap Checklist (Required Before Any Release)

1. Generate workspace transitive SPDX/CycloneDX SBOMs (`cargo license --json`, Gradle dependency report, npm lockfile audit) covering `crates/*`, `apps/desktop`, `apps/macos`, and `apps/android`.
2. Create `compliance/THIRD_PARTY_NOTICES.md` and `compliance/DEPENDENCY_LICENSES.csv`.
3. Resolve `Cargo.toml` (`GPL-3.0-or-later`) vs. root `LICENSE` vs. `compliance/LICENSE_POLICY.md` before Phase 7 packaging.
