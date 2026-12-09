# NexaDesk — Moto G34 5G Android WAN Preparation & Approval Steps

**Timestamp:** `2026-12-09 07:08:00 +05:30`  
**Branch:** `phase-8/secure-wan-remote-streaming`  
**Baseline Commit:** `dfafdb83be47924cff32d6f1c1fa1543f712d290` (`CI #48204321439` `4/4 success`)  
**Android Device Status:** **NOT INSTALLED / NO PHONE ACTIONS RUN (`PENDING OWNER APPROVAL`)**  
**Production Readiness Gate:** **`production_ready = false`**

---

## 1. Verified Local Android Artifact & ADB Readiness (Read-Only Check)

| Check | Measured Output (`2026-12-09`) | Match vs Prior Record |
|---|---|---|
| **Debug APK Path** | `apps/android/app/build/outputs/apk/debug/app-debug.apk` (`17,298,029` bytes) | **Exists (`assembleDebug` PASS)** |
| **Verified APK SHA-256** | `011455f434ab1023d9a4e8ab8e51e600c8d39f7a59895545e963a7460acf5839` | **Exact match** with prior Phase 8 APK digest |
| **Android Unit Tests** | `26/26 PASSED` (`0` failed, `0` skipped) via `gradlew testDebugUnitTest` | Includes offline USB/Wi-Fi regression & pinned TLS WAN E2E |
| **Read-Only ADB State** | `R9ZR903SPZB` detected as **`unauthorized` (`transport_id:1`)** | Requires owner USB debugging RSA approval on phone screen before `-ApproveInstall` |
| **Phone Tailscale & VPN State** | **Not checked/installed automatically** | Awaits owner Windows sign-in + explicit Moto G34 approvals |

---

## 2. Moto G34 5G Setup Procedure (Execute ONLY After Owner Approves)

### Step A — Windows Host Tailscale Status (`COMPLETED`)
- Windows 11 PC (`DESKTOP-IRV97TL`) is already signed in and online on your Tailnet (`BackendState: "Running"`, masked IPv4 `100.84.x.x`, masked IPv6 `fd7a:115c:a1e0:x::`, `PeerCount = 0`).

### Step B — Install Official Tailscale on Moto G34 5G (`OWNER APPROVAL REQUIRED`)
1. On Moto G34 5G, open **Google Play Store** and install the official **Tailscale** app (publisher: **Tailscale Inc.**).
2. Sign in with the **same Tailscale account** used on your Windows 11 host PC.
3. Tap **Connect** inside Tailscale -> Android will display the system **Connection request / VPN consent** prompt -> tap **OK** to authorize Android `VpnService`.
4. **Separate Network Rule:** Before starting the WAN test, **TURN OFF Wi-Fi completely on Moto G34 5G** and enable **Mobile Data (4G/5G)** so the phone is on cellular network rather than the PC's router/hotspot.

### Step C — Install Verified NexaDesk APK (`OWNER APPROVAL REQUIRED`)
1. Unlock Moto G34 5G, plug USB (or confirm authorized Wireless ADB), and accept **"Allow USB debugging"** (`R9ZR903SPZB` -> `device`).
2. Approve running the NexaDesk physical install harness (verifies SHA-256 before installing):
   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\windows\Test-NexaDesk-Android-Physical.ps1 -ApproveInstall
   ```
3. Keep `Balanced` (`720p60 @ 5 Mbps`, `~2.25 GB/hr` est.) or `Mobile Saver` (`720p30 @ 3 Mbps`, `~1.35 GB/hr` est.) with Mobile Data Cap set (`1.5–2.5 GB`) before connecting.

---

## 3. Rollback & Next Actions

- **Tests Verified (`2026-12-09`):** `67/67` Rust workspace, `18/18` Desktop TS, Android `26/26` JUnit4 + APK `011455f4...`, `20/20` Pester, `51/51` GamingLauncher, `583` SBOM.
- **Network Changes on Phone:** None yet (`0` installs, `0` VPN permissions granted).
- **Safe Rollback:** Disconnect Tailscale toggle in Android app or revoke Moto G34 from Tailscale admin / NexaDesk Desktop (`Revoke` button); remove test APK via `adb uninstall dev.nexadesk.client` or Android Settings.
- **Next Task:** Obtain owner approval for `OP-WAN-02..04` -> install Tailscale on Moto G34 -> switch Moto G34 to Mobile Data (`Wi-Fi OFF`) -> verify `PeerCount = 1` & run first real cross-network Desktop WAN test.
