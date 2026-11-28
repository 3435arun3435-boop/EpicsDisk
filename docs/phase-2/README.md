# Phase 2 — Upstream Engine Proof-of-Concepts

## Objective
Prove that the selected upstream projects build and perform their advertised functions on the target OS/device combinations before deeper integration is designed.

## Workstreams
- Build unmodified RustDesk and the existing `dollarkillerx/NexaDesk` project; compare architecture, capture, input, audio, files, clipboard, network, Windows maturity and integration APIs.
- Build RustDesk Server OSS and assess whether it remains the preferred self-hosted desktop rendezvous/relay option.
- Build unmodified Sunshine on supported Windows and macOS versions; test capture, encoding, host input backend and audio.
- Build Moonlight Android and Moonlight Qt; test decode, streaming, automatic controller detection, input, controller rumble and trigger rumble where supported.
- Evaluate SDL3 Gamepad, Apple GameController and Android InputDevice discovery/mapping/rumble APIs.
- Verify Sunshine virtual gamepad requirements, including any paid or deprecated host-side drivers; define a free/open-source baseline or clearly label optional proprietary requirements.
- Validate Android InputDevice + KeyEvent/MotionEvent hot-plug and layout handling.
- Record exact upstream commits, build dependencies, driver requirements, license files and transitive dependency licenses.

## Deliverables
- `ENGINE_COMPATIBILITY_REPORT.md`
- POC build scripts and reproducible build notes.
- Controller and rumble test matrix with real device results.
- Desktop-engine selection record: RustDesk vs existing NexaDesk project.
- Pinned upstream commit manifest.
- Updated license/SBOM inventory.

## Exit gate
Each engine has a reproducible build record and at least one real end-to-end stream/input test on each platform claimed as supported. Unsupported combinations are explicitly marked and removed from the supported matrix.
