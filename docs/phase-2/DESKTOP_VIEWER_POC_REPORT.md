# Phase 2 Desktop Browser Viewer (`dollarkillerx/NexaDesk`) LAN POC Report

- **Date:** 2026-11-29
- **Status:** `PARTIAL` (LAN TLS + WebRTC live video verified in SDR; blocked/failed on Windows HDR black screen, missing browser audio, and poor mobile touch mouse ergonomics)
- **Host Binary:** `nexa-agent.exe` (`dollarkillerx/NexaDesk` v0.1.48, compiled clean in `.phase2-work`)
- **Bind Configuration:** `--listen 10.227.248.12:19400 --web 10.227.248.12:19443 --consent terminal` (verified NOT `0.0.0.0`)

---

## 1. Security & Transport Verification

- **HTTPS Self-Signed TLS Verified:**
  - `curl.exe -k https://10.227.248.12:19443/` returned `200 OK` (`<title>NexaDesk</title>`).
  - Certificate SHA-256 fingerprint (`web-selfsigned-cert.pem`):
    `0B:FD:39:9F:87:71:85:85:4F:28:EF:9A:20:8B:53:23:FF:81:DE:2B:98:28:7F:AB:6D:03:A9:19:31:0E:3A:03`
- **Live Client Connection Verified (`moto g34 5G` Chrome):**
  - Active socket observed: `TCP 10.227.248.12:19443 <-> 10.227.248.32:49858 ESTABLISHED` plus active WebRTC UDP media port (`51749`).

---

## 2. Black Screen Root Cause & Video Telemetry

| Test Condition | Windows Capture Format | Upstream Source Defect | Android `QC2Comp` Decoder Observed | Outcome |
| --- | --- | --- | --- | --- |
| **Windows HDR ON** (`AdvancedColorEnabled = 1`) | `DXGI_FORMAT_R16G16B16A16_FLOAT` | `capture.rs:205` captures `R16G16B16A16_FLOAT`, while `gpu.rs:326-390` allocates `DXGI_FORMAT_B8G8R8A8_UNORM`; D3D11 `CopyResource` silently fails on format mismatch | `[avcD_1263] Stream: 664.01fps 76.0Kbps` (pure black frames) | **FAIL** (Black screen) |
| **Windows HDR OFF** (SDR, `19:20:16` logcat) | `DXGI_FORMAT_B8G8R8A8_UNORM` | Format matches `gpu.rs` BGRA staging texture | `2.2 Mbps -> 194.6 Mbps` (~58 fps live desktop video) | **PASS** (Video visible; mobile quality reported low over 2.4 GHz Wi-Fi) |

---

## 3. Live Test Checklist (`DESK-01` .. `DESK-07`)

| ID | Check | Status | Notes |
| --- | --- | --- | --- |
| `DESK-01` | Chrome connects & shows live Windows desktop | `PARTIAL` | Black screen under Windows HDR (`76.0 Kbps`); SDR rendered `2.2-194.6 Mbps` @ ~58 fps |
| `DESK-02` | Mouse move, click & scroll via phone touch | `PARTIAL` | User reported mobile touch mouse control very difficult / poor ergonomics |
| `DESK-03` | Desktop audio in browser viewer | `FAIL (Not Implemented Upstream)` | `nexa-web` renders `<video id="screen" ... muted>` with no desktop audio stream |
| `DESK-04` | High quality with Windows HDR enabled | `FAIL` | Broken in upstream `gpu.rs` (`B8G8R8A8_UNORM` vs `R16G16B16A16_FLOAT`); requires Sunshine or Phase 3 tone-mapping |
| `DESK-05` | Notepad keyboard text entry | `NOT RUN` | Not completed cleanly due to HDR black screen + difficult mobile touch mouse UX |
| `DESK-06` | Clean disconnect / reconnect (no stuck keys) | `NOT RUN` | Deferred with `DESK-05` |
| `DESK-07` | Native client evaluation vs browser viewer | `PARTIAL` | Browser viewer alone is insufficient as Phase 3 Desktop Engine without HDR fix, audio pipeline, and mobile input UX overhaul |
