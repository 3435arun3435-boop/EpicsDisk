# NexaDesk Phase 3 Report

**Date:** 2026-11-29  
**Branch:** `phase-3/native-host-manager` (branched from `phase-2-frozen-2026-11-29` @ `10bcb2c`)  
**Phase 3 execution status:** **IN PROGRESS — COMMON RUST HOST MANAGER, NAMED PIPE IPC, CAPABILITY PROBES & GAMING ADAPTER FOUNDATION IMPLEMENTED**

---

## 1. Entry Gate & Frozen Baseline
- **Phase 1:** Closed on `main` (`6af6d4e`).
- **Phase 2 Freeze:** Formally frozen on `phase-2/final-poc-closeout` @ `10bcb2c`, tagged `phase-2-frozen-2026-11-29` ([PHASE_2_FINAL_FREEZE.md](../releases/PHASE_2_FINAL_FREEZE.md)).
- **Engine Decisions ([ADR-0003-engine-selection.md](../decisions/ADR-0003-engine-selection.md)):** Gaming Stack (`Sunshine` + `Moonlight` + `SDL3` + `VB-CABLE`) **Accepted**; Desktop Stack (`dollarkillerx/NexaDesk` vs `RustDesk`) **Conditional**; macOS **Formally Deferred**.
- **Gate Status:** Cleared ([PHASE_3_GATE_REPORT.md](PHASE_3_GATE_REPORT.md)).

---

## 2. Implemented Native Architecture (`crates/host-manager/`)

1. **Workspace & Crate Structure (`Cargo.toml`, `crates/host-manager/`):**
   - `model.rs` & `error.rs`: Versioned host lifecycle state machine (`Stopped -> Starting -> AwaitingPermission -> Ready -> SessionActive -> Stopping -> Stopped`, `Failed`), stable `ErrorCode`s, `CapabilityStatus` (`SUPPORTED`, `UNSUPPORTED`, `AVAILABLE`, `UNAVAILABLE`, `DETECTED`, `NOT_TESTED`, `ERROR`), and preserved Gaming baseline (`1920x1080`, `60 fps`, `10 Mbps`, `balanced`, `Audio FX ON`, `HDR OFF`).
   - `process.rs`: `ProcessController`, `OwnershipRegistry`, and secret/PIN/home-path redaction (`redact_sensitive_text`). Never terminates unmanaged manual/third-party processes.
   - `ipc.rs`: Restricted local Windows Named Pipe (`\\.\pipe\nexadesk-host-manager`) guarded by a kernel current-user SID DACL (`D:(A;;GA;;;<USER_SID>)`), 64 KiB frame cap, `protocol_version = "1.0"`, and strict `IpcCommand` allowlist (`GetHostStatus`, `GetCapabilities`, `StartGaming`, `StopGaming`, `StartDesktop`, `StopDesktop`, `GetSessionStatus`, `SetSessionPermissions`, `EmergencyDisconnect`) — zero arbitrary shell/PowerShell execution.
   - `capabilities.rs`: Non-mutating Windows 11 probe (`GlobalMemoryStatusEx`, `GetSystemInfo`, `nvidia-smi`, `MonitorDataStore` + `dxgi-info.exe`, `audio-info.exe` `VB-CABLE`, `sc query ViGEmBus`, `netsh wlan`, `Get-NetAdapter`, `Get-NetFirewallRule`).
   - `adapters.rs`: `GamingSunshineAdapter` (dynamic Sunshine locator, read-only `sunshine.conf`, reuse existing, managed-only stop) & `DesktopNexaAdapter` (explicit private LAN IP required, `0.0.0.0` rejected, honest conditional gaps).
   - `manager.rs` & `main.rs`: `HostManager` coordinator, bounded crash backoff (`RestartPolicy`), honest permission enforcement reporting, `EmergencyDisconnect`, and CLI (`--status`, `--capabilities`, `--serve-pipe-once`).

---

## 3. Verified Build & Tests

- **`cargo test --workspace` (`CARGO_PROFILE_TEST_DEBUG=0`):** **`6 passed; 0 failed`** (`0.40s`) — covers lifecycle & duplicate prevention, unmanaged process protection, Desktop private-IP/wildcard rejection, IPC allowlist/authorization/oversized-frame rejection, live Windows Named Pipe current-user SID ACL roundtrip, permission honesty, and secret redaction.
- **Live Windows 11 CLI Probes (`nexadesk-host-manager.exe`):**
  - `--capabilities`: Detected `NVIDIA GeForce GTX 1650` (`621.40`, `4096 MB`, `nvenc_status: SUPPORTED`), `dxgi_hdr_support: AVAILABLE`, `display_hdr_active: DETECTED` (`display_count: 1`), `Wi-Fi` `10.227.248.12` (`2.4 GHz`, `72.2 Mbps`), `vb_cable_status: AVAILABLE` (`CABLE In 16ch`, `CABLE Input`), `ViGEmBus v1.22.0` (`DETECTED`), and `Public` Wi-Fi/firewall exposure warnings accurately.
  - `--status`: Accurately detected live running Sunshine `PID 9624` as `gaming_managed_by_nexadesk: false` and preserved fallback `Check-NexaDesk-Gaming.ps1`.

---

## 4. Remaining Work Before Phase 3 Completion (`NOT COMPLETE`)

1. Desktop HDR `DXGI_FORMAT_R16G16B16A16_FLOAT` tone-mapping & desktop audio solution (or `RustDesk` IPC adapter resolution).
2. `Alia5/VIIPER` (`127.0.0.1`) controller backend prototype replacing EOL `ViGEmBus`.
3. Persistent Host Manager UI/tray shell consuming `\\.\pipe\nexadesk-host-manager`.
4. Controlled WAN-disconnected LAN verification & 20-minute sustained audio listening verification on `moto g34 5G`.
5. `macOS` Host & Client implementation remains formally **`DEFERRED`**.

---

## 5. Phase 4 Readiness
**NOT READY YET.** Complete remaining Windows Desktop HDR/audio fixes, `Alia5/VIIPER` prototype, and full Windows->Android Phase 3 acceptance testing first.
