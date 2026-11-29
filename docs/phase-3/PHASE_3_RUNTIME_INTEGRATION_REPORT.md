# Phase 3 — Milestone 2: Native Host Manager Live Runtime & IPC Integration Report

**Date:** 2026-11-29  
**Branch:** `phase-3/native-host-manager`  
**Verified Commits (Runtime & Tests):** `cb5924c` (runtime, pipe server, atomic state store, anti-PID-reuse, thin CLI), `fe2d1b4` (expanded unit & IPC integration tests), `e1c80ad` (live polish)  
**Frozen Phase 2 Baseline:** `phase-2/final-poc-closeout` @ `10bcb2c`, tag `phase-2-frozen-2026-11-29`

---

## 1. Architecture Summary (`--serve` Runtime + Thin Named Pipe CLI)

`crates/host-manager/` (`nexadesk-host-manager`) now separates a **persistent current-user runtime server** (`--serve`) from a **thin Native Named Pipe IPC client** (`--status`, `--capabilities`, `--start-gaming`, `--stop-gaming`, `--desktop-status`, `--start-desktop`, `--stop-desktop`, `--session-status`, `--emergency-disconnect`, `--shutdown-manager`).

- All CLI management/status subcommands traverse `\\.\pipe\nexadesk-host-manager` directly — no fake local bypass or spoofed IPC.
- When the `--serve` runtime is not active, `--status` cleanly prints `runtime_state: "NOT_RUNNING"` with start guidance (`nexadesk-host-manager --serve`) and exit code `0`.

## 2. Named Pipe IPC Security & Resilience Design

Implemented in [ipc.rs](../../crates/host-manager/src/ipc.rs):
- **Single-Instance Server Guard (`SingleInstanceGuard`):** Acquires Windows Named Mutex `Local\NexaDeskHostManagerRuntimeMutex` + `FILE_FLAG_FIRST_PIPE_INSTANCE`. Duplicate `--serve` invocation immediately fails with `ErrorCode::DuplicateServer` (`DUPLICATE_SERVER`).
- **Kernel Security Boundary:**
  - Current-user SID DACL via `OpenProcessToken` + `GetTokenInformation(TokenUser)` + `ConvertSidToStringSidW` -> `D:(A;;GA;;;<USER_SID>)`.
  - `PIPE_REJECT_REMOTE_CLIENTS` enabled in `CreateNamedPipeW` mode flags.
  - Message-mode pipe (`PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT`) bounded at `MAX_IPC_MESSAGE_BYTES = 64 * 1024`.
- **Multi-Client Persistence & Disconnect Recovery:** Reuses pipe handle cleanly across sequential client requests (`ConnectNamedPipe` -> `ReadFile` -> `WriteFile` -> `FlushFileBuffers` -> `DisconnectNamedPipe`); recovers without crashing on immediate client close / `ERROR_BROKEN_PIPE` / `ERROR_NO_DATA`.
- **Graceful Shutdown:** `IpcCommand::ShutdownManager` (`--shutdown-manager`) transitions `ManagerRuntimeState` (`READY -> STOPPING -> STOPPED`), replies cleanly over the pipe, releases the mutex, and leaves active game streams untouched.

## 3. Atomic State Persistence & Anti-PID-Reuse Verification

Implemented in [process.rs](../../crates/host-manager/src/process.rs):
- **Isolated Native State Path:** Persisted exclusively at `%LOCALAPPDATA%\NexaDesk\native-host-state.json` (`nexadesk.native_state.v1`). Writes use temp file `<name>.tmp.<pid>` + `sync_all()` + `fs::rename()` so truncated files never overwrite good state.
- **Dual-Manager Boundary Protection:** PowerShell's `%LOCALAPPDATA%\NexaDesk\gaming-host-state.json` is opened strictly read-only (`read_powershell_launcher_state()`) solely to classify `OwnershipKind::PowershellLauncher` vs `OwnershipKind::ExternalUnmanaged` vs `OwnershipKind::ManagedByNative`.
- **Anti-PID-Reuse Kernel Verification (`verify_record_identity`):** Every managed spawn records `executable_path` (normalized) AND Win32 `GetProcessTimes` kernel `creation_time_100ns`. Before `terminate_owned` or state recovery on restart, live `QueryFullProcessImageNameW` + `GetProcessTimes` must match — otherwise stale/reused PIDs are refused (`ErrorCode::UnmanagedProcessProtected`) and dropped safely. Corrupt JSON recovers cleanly with a warning.

## 4. Capability Probe Telemetry (Real Windows 11 Evidence)

Executed live via `nexadesk-host-manager.exe --capabilities` over Named Pipe IPC:
- **OS & Hardware:** `Microsoft Windows [Version 10.0.22621.4317]`, `x86_64`, `8` logical cores, `16209 MB` total / `8557 MB` available RAM.
- **GPU & HDR:** `NVIDIA GeForce GTX 1650`, driver `621.40`, `4096 MB` VRAM, `nvenc_status: SUPPORTED`, `dxgi_hdr_support: AVAILABLE`, `display_hdr_active: DETECTED`, `display_count: 1`.
- **LAN & Wi-Fi:** `active_lan_adapter: "Wi-Fi"`, `active_lan_ip: "10.227.248.12"`, `wifi_band: "2.4 GHz"`, `wifi_link_mbps: "72.2"`.
- **Firewall Profile:** `firewall_profile: "Public"`, `firewall_public_exposure_warning: true`, surfacing `CONNECTION_NEEDS_ATTENTION` cleanly **without mutating** Windows firewall or network category.
- **Audio & Controller:** `VB-CABLE` `AVAILABLE` (`CABLE Input (VB-Audio Virtual Cable)`, `CABLE In 16ch`), `ViGEmBus v1.22.0 (EOL Phase 2/3 test-only)` `DETECTED`, production target `Alia5/VIIPER v0.9.0 (127.0.0.1 loopback)`.

## 5. Gaming Lifecycle, Duplicate Protection & Unmanaged Process Safety

Verified against portable `D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\sunshine.exe`:
- **Managed Start & Warmup Readiness:** `--start-gaming` launched Sunshine `PID 15180` (`ownership: MANAGED_BY_NATIVE`), recorded kernel `creation_time_100ns` in `native-host-state.json`, preserved `sunshine.conf` untouched (`sunshine.conf defaults (read-only)`), and reported `tcp_ports: [47984, 47989, 47990, 48010]` with `gaming_health: "healthy"` once Sunshine finished NVENC/display init (~15s).
- **Duplicate Instance Prevention:** Calling `--start-gaming` a second time returned `outcome: "HOST_ALREADY_RUNNING"` reusing `PID 12080`, `SUNSHINE_PROCESS_COUNT=1`.
- **Managed Stop:** Calling `--stop-gaming` terminated only the verified native-owned Sunshine (`SUNSHINE_LEFT=0`, exit `0`).
- **Unmanaged Process Protection:** Launching external Sunshine `PID 952` -> `--start-gaming` reused `PID 952` as `EXTERNAL_UNMANAGED` (`EXT_START_EXIT=0`) -> `--stop-gaming` returned `code: "unmanaged_process_protected"` (`UNMANAGED_PROCESS_REFUSED`, exit `1`) and left `PID 952` alive (`EXT_STILL_ALIVE=True`).

## 6. Conditional Desktop Mode Enforcement

- `nexadesk-host-manager.exe --desktop-status` -> `status_code: "CONDITIONAL_NOT_IMPLEMENTED"`, `live_launch_supported: false`, documenting HDR `R16G16B16A16_FLOAT` tone-mapping, `<video muted>` desktop audio, and Android pointer ergonomics limits.
- `--start-desktop` and `--stop-desktop` -> explicit `ErrorCode::NotImplemented` (`"code": "not_implemented"`, exit `1`).

## 7. Automated & Live Verification Matrix

| Test | Verification Type | Status | Evidence |
|---|---|---|---|
| `cargo fmt --all -- --check` | Static formatting | **`PASS`** | Exit `0` |
| `cargo clippy --workspace --all-targets -- -D warnings` | Static lint (`-D warnings`) | **`PASS`** | Exit `0` |
| `cargo test --workspace` | Unit + Named Pipe integration | **`PASS`** | `10/10` passed in `host_manager_tests.rs` |
| CLI `--status` while stopped | Live Windows binary | **`PASS`** | Clean JSON `runtime_state: "NOT_RUNNING"`, exit `0` |
| Duplicate `--serve` guard | Live Windows Mutex/Pipe | **`PASS`** | `DuplicateServer` rejected (`DUP_EXIT=1`) |
| Live `--status` & `--capabilities` over IPC | Live Windows Named Pipe | **`PASS`** | JSON read-only probes over `\\.\pipe\nexadesk-host-manager` |
| Live `--desktop-status`, `--start-desktop`, `--stop-desktop` | Live Windows Named Pipe | **`PASS`** | `CONDITIONAL_NOT_IMPLEMENTED` & explicit `not_implemented` |
| Live Managed Start -> Reuse -> Healthy Ports -> Stop | Live Windows + Sunshine | **`PASS`** | `PID 12080` & `PID 15180` (`[47984, 47989, 47990, 48010]`, `SUNSHINE_LEFT=0`) |
| Live Unmanaged Stop Refusal (`PID 952`) | Live Windows + Sunshine | **`PASS`** | `UNMANAGED_PROCESS_REFUSED` (`EXT_STILL_ALIVE=True`) |
| Live `--shutdown-manager` | Live Windows Named Pipe | **`PASS`** | Clean daemon exit + `NOT_RUNNING` verified afterward |
| PowerShell `Check-NexaDesk-Gaming.ps1 -Json` | Existing One-Click Fallback | **`PASS`** | Reported `SUNSHINE NOT RUNNING`, `Public` warning (`ExitCode=2`) |
| End-to-End Android Moonlight stream under Native `--serve` | Physical Android + LAN | **`NOT TESTED`** | `Wi-Fi` currently `Public`; Android simultaneous session via `--serve` deferred cleanly |
