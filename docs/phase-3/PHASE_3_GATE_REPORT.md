# Phase 3 Mandatory Entry-Gate Report

**Date:** 2026-11-28  
**Gate verdict:** **BLOCKED — STOP BEFORE NATIVE ENGINE INTEGRATION**  
**Branch:** `phase-3/gate-and-contracts` (branched from `phase-2/engine-poc` @ `bf901e2`)  
**Policy basis:** `docs/phase-3/PHASE_3_ANTIGRAVITY_TASK.md` Section 0 and `docs/phase-3/PHASE_3_START_HERE.md`.

---

## 1. Gate verification results

| Prerequisite | Source Checked | Observed State | Result |
|---|---|---|---|
| Phase 1 completion report & acceptance | `docs/phase-1/PHASE_1_REPORT.md`, `docs/phase-1/PHASE_1_ACCEPTANCE.md` | Closed on `main` (`6af6d4e`) and pushed to `https://github.com/3435arun3435-boop/EpicsDisk.git` | **PASS** |
| Phase 2 completion report | `docs/phase-2/PHASE_2_REPORT.md` | Explicitly `IN PROGRESS / BLOCKED` (`phase-2/engine-poc` @ `bf901e2`) | **BLOCKED** |
| Phase 2 acceptance checklist | `docs/phase-2/PHASE_2_ACCEPTANCE.md` | Clean builds, LAN streams, and controller hardware tests unchecked / `BLOCKED` | **BLOCKED** |
| Approved engine selection decision | `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/decisions/ADR-0003-engine-selection.md` | `PROVISIONAL / NOT FINALIZED` (`Proposed (Provisional)`). Desktop Mode (`rustdesk` vs. `dollarkillerx/NexaDesk`) not yet finalized; Sunshine gamepad driver policy (`Virtual HID Broker` vs. EOL `ViGEmBus`) unresolved | **BLOCKED** |
| Unmodified upstream build & POC matrix | `docs/phase-2/ENGINE_POC_MATRIX.md`, `docs/phase-2/UPSTREAM_BUILD_LOG.md` | All 7 repos cloned in `.phase2-work/upstream/`; **0** builds compiled (`BLOCKED`), **0** LAN streams executed (`NOT RUN` / `BLOCKED`) | **BLOCKED** |
| Controller & haptics hardware results | `docs/phase-2/CONTROLLER_HAPTICS_TEST_RESULTS.md` | Source layers audited; `PAD-01`..`PAD-10` all `BLOCKED` or `NOT RUN` | **BLOCKED** |
| License & SBOM baseline | `compliance/LICENSE_POLICY.md`, `compliance/THIRD_PARTY_LICENSE_AUDIT.md`, `compliance/SBOM/upstream-manifests-inventory.json` | Root license pending; manifest inventory complete; transitive `cargo-license`/`syft` binary SBOM pending build tools | **PARTIAL / BLOCKED** |

Because Phase 2 has **not passed**, NexaDesk **stopped native Phase 3 host engine integration** (`crates/host-manager`, `crates/host-protocol`, Windows/macOS adapters, services, and drivers were **not** created or integrated).

---

## 2. Missing prerequisites & failed/blocked items

### 2.1 Missing Windows 11 development toolchains (confirmed by `scripts/phase3_host_preflight.ps1` & `phase2_preflight.ps1`)
- **Rust / MSVC C++:** `rustc`, `cargo`, `cmake`, `ninja`, `vswhere` / Visual Studio 2022–2026 C++ Build Tools — **NOT FOUND**
- **Desktop engine extra tools:** `.NET 10 SDK` (for `dollarkillerx/NexaDesk`), `vcpkg` + `Flutter 3.24.5` + `LLVM 15.0.6` (for `rustdesk`) — **NOT FOUND**
- **Gaming client/host build tools:** JDK `17` (host currently has Java `1.8.0_251`), Android Studio + Android SDK `37` + Android NDK `29.0.14206865` + `adb` (for `moonlight-android`), `Qt 6.11+` MSVC (for `moonlight-qt`), `ffmpeg` / MSYS2 `UCRT64` (if building Sunshine from source) — **NOT FOUND**
- **Optional CLI:** `gh` (`GitHub CLI`) — **NOT FOUND** (HTTPS Git push works via Git Credential Manager)

### 2.2 Missing user approvals & policy decisions
- Explicit approval to install/run the official Sunshine Windows build (including Windows service/firewall rules if tested).
- Policy decision for Gaming Mode host virtual gamepads: Sunshine at `738edb64` requires paid `Virtual HID Broker` (`libvirtualhid`) on macOS (mandatory) and Windows (full controller features), or Windows-only end-of-life `ViGEmBus` (`x360` + `ds4` only).

### 2.3 Missing test devices & target environments
- Physical Android phone with USB debugging (`adb`) for Moonlight Android and Desktop Mode LAN tests.
- Physical Xbox 360/One/Series (USB + Bluetooth), PlayStation, or generic HID controllers for `PAD-01`..`PAD-10`.
- Real macOS host/client machine (`macOS 15.0+` + `Xcode 15+` for Sunshine DMG / Moonlight Qt) — currently **environment unavailable**.

---

## 3. Exact user actions required to unblock Phase 2 and proceed to Phase 3

1. **Install required build toolchains on Windows 11** for the engines you intend to build and test:
   - Rust (`rustup` MSVC toolchain) + Visual Studio Build Tools (C++ desktop workload, Windows SDK, CMake, Ninja)
   - `.NET 10 SDK` (for `dollarkillerx/NexaDesk`) and/or `vcpkg` + `Flutter 3.24.5` + `LLVM 15.0.6` (for `rustdesk`)
   - JDK `17`, Android Studio / SDK `37` / NDK `29.0.14206865` + `adb` (for `moonlight-android`)
2. **Return to branch `phase-2/engine-poc`**, run unmodified Phase 2 builds and Windows -> Android LAN stream tests for `rustdesk/rustdesk` vs. `dollarkillerx/NexaDesk` and `SunshineStream/Sunshine` + `moonlight-android`.
3. **Connect a physical controller and Android phone**, execute `PAD-01`..`PAD-10`, and explicitly approve (or reject) testing `ViGEmBus` / `Virtual HID Broker` on Windows.
4. **Run `scripts/phase3_host_preflight.sh` on a real Mac** (if macOS remains in Phase 3 scope) or formally defer macOS host support for Phase 3.
5. **Finalize `docs/phase-2/ENGINE_SELECTION_DECISION.md`, `docs/decisions/ADR-0003-engine-selection.md`, and `docs/phase-2/PHASE_2_ACCEPTANCE.md`**, then resume Phase 3 native implementation against those exact pinned commits.
