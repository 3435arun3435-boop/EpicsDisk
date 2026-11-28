# NexaDesk SBOM & Dependency Inventory

## Phase 2 status
Because Rust (`cargo` / `cargo-license` / `cargo-about`), Gradle, CMake, and Syft are not installed on the current Windows inspection host, a compiled binary CycloneDX/SPDX SBOM has **not** yet been generated.

## Current manifest inventory
[upstream-manifests-inventory.json](upstream-manifests-inventory.json) was generated directly from the unmodified upstream clones in `.phase2-work/upstream/` using [generate_upstream_sbom.py](generate_upstream_sbom.py). It records:
- Exact tested commit SHAs and branches for all 7 upstream repositories.
- Full `Cargo.lock` dependency lists for `dollarkillerx/NexaDesk` (372 packages), `rustdesk/rustdesk` (1,026 packages, including 61 git-sourced crates), and `rustdesk/rustdesk-server` (574 packages).
- `vcpkg.json` native C/C++ packages for `rustdesk/rustdesk`.
- `package-lock.cmake` CPM declarations for `SunshineStream/Sunshine`.
- `app/build.gradle` dependencies and `.gitmodules` for `moonlight-stream/moonlight-android` and `moonlight-stream/moonlight-qt`.
- `CMakeLists.txt` version metadata for `libsdl-org/SDL`.

## Reproducible SBOM generation procedure (once build toolchains are installed)
1. Re-run manifest inventory after updating `.phase2-work/upstream/`:
   ```powershell
   python compliance/SBOM/generate_upstream_sbom.py
   ```
2. Generate SPDX/CycloneDX per selected engine in the build environment:
   - Rust engines: `cargo license --json > compliance/SBOM/rust-licenses.json` and `syft dir:.phase2-work/upstream/<repo> -o cyclonedx-json=compliance/SBOM/<repo>.cdx.json`
   - Android (Moonlight): `./gradlew app:dependencies` + CycloneDX Gradle plugin or Syft on built APK/source tree.
   - CMake / Qt (Sunshine / Moonlight Qt / SDL3): Syft on source + `package-lock.cmake` / `setup-deps` archive manifests.
3. Combine verified outputs into `compliance/THIRD_PARTY_NOTICES.md` and `DEPENDENCY_LICENSES.csv` before any binary distribution.
