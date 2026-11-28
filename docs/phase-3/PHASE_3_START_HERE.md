# NexaDesk Phase 3 — Start Here

## Goal
Build the **Windows and macOS Host layer** only after Phase 2 has produced an accepted, evidence-backed engine selection. Phase 3 is not the Android/Mac client phase and does not implement the complete controller UI.

## Important gate before starting
1. Open `DEVELOPMENT_STATUS.md`.
2. Confirm Phase 1 is closed with an actual report and GitHub publication evidence (or a documented decision to keep the repository local/private).
3. Confirm `docs/phase-2/PHASE_2_REPORT.md` exists and is reviewed.
4. Confirm `docs/phase-2/ENGINE_SELECTION_DECISION.md` lists the exact engine, version/tag, commit SHA, license, supported OS versions, build evidence, and known limitations.
5. Confirm the Phase 2 acceptance checklist is marked PASS for each Phase 3 target host feature.

If any of these are missing or failing, do **not** pretend Phase 2 passed and do not integrate an unverified engine. Produce a concise blocker report and only complete safe host design/preflight documentation until the gate is cleared.

## What to prepare on Windows
- Windows 11 x64 development PC.
- Git and GitHub CLI if using the remote repository.
- Google Antigravity opened at the NexaDesk repository root.
- Phase 2 upstream build results and exact pinned commits.
- Optional target hardware: the user's GTX 1650 PC is a candidate for encoder testing, but hardware encoder availability must be queried at runtime.

Run the read-only preflight from the repository root:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\scripts\phase3_host_preflight.ps1
```

This script only reads OS/build/Git/tool information. It must not install dependencies, alter firewall rules, install drivers, start services, or request elevated privileges.

## What to prepare on macOS
- A real Mac for native build and permission testing.
- Xcode and Command Line Tools matching the selected upstream requirements.
- A supported macOS version as recorded by Phase 2.
- Screen Recording and Accessibility permissions granted interactively by the user when testing.

Run the read-only preflight from the repository root:

```bash
bash scripts/phase3_host_preflight.sh
```

The current product's macOS Monterey/Hackintosh environment must not be assumed to support every modern host feature. Test and record each feature by exact OS version. ScreenCaptureKit has been the recommended screen-capture framework since macOS 12.3; Sunshine's current documentation describes native system-audio capture on macOS 14+.

## Phase 3 workstreams
1. Phase 2 gate and upstream pin verification.
2. Common host lifecycle/capability contracts.
3. Windows Host Manager and selected engine adapters.
4. macOS Host Manager, native permission diagnostics, and selected engine adapters.
5. Host capabilities manifest and truthful status reporting.
6. Secure local IPC, visible session indicator, approval and emergency stop.
7. Real host-session tests, logs and acceptance report.

## Required reports
- `docs/phase-3/PHASE_3_REPORT.md`
- `docs/phase-3/HOST_ENGINE_COMPATIBILITY.md`
- `docs/phase-3/HOST_PERMISSION_TEST_RESULTS.md`
- `docs/phase-3/HOST_SESSION_TEST_RESULTS.md`
- `docs/phase-3/PHASE_3_ACCEPTANCE.md`
- Updated `DEVELOPMENT_STATUS.md` and `CHANGELOG.md`

## Rule
Do not start Phase 4. Do not build fake streaming. Do not show `Online`, `Ready`, or `Streaming` unless a real host process and/or actual engine session has been verified. Do not install a driver, privileged helper, system service, launch daemon, firewall rule, or startup task without explicit user approval.
