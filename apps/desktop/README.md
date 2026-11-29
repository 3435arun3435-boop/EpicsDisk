# NexaDesk Desktop App (`Tauri 2 + React + TypeScript + Rust`)

Windows System Tray and Native Host Control Dashboard for NexaDesk Phase 3 Milestone 3.

## Architecture
- **Frontend (`src/`):** React 19 + TypeScript dashboard (`Overview`, `Gaming`, `Desktop`, `Hardware`, `Diagnostics`, `Settings`, `About`) with dark/light theme support.
- **Native Shell (`src-tauri/`):** Tauri 2 application embedding Windows System Tray controls (`Open NexaDesk`, live `Gaming Host Status`, `Start Gaming`, `Stop Gaming`, `Emergency Disconnect`, `Desktop Status`, `Open Diagnostics`, `Exit UI`) and minimize-to-tray close behavior so closing the UI never disrupts active Sunshine streams.
- **IPC Security Boundary:** Communicates strictly via `\\.\pipe\nexadesk-host-manager` (`crates/host-manager`) using a typed Tauri command layer (`src-tauri/src/bridge.rs`). Zero shell execution (`plugin-shell`), zero arbitrary executable invocation, and zero unauthenticated HTTP/TCP control servers.

## Scripts
```powershell
npm install
npm test
npm run build
npm run tauri build -- --no-bundle
```
