# NexaDesk One-Click Gaming Guide (Windows Host + Android Moonlight)

Start your local-network gaming host with a single Desktop double-click — no PowerShell commands, no manual Sunshine browsing, and no cloud relays.

---

## 1. One-Time Setup: Install the Desktop Shortcuts

Run the shortcut installer once from the repository (no Administrator privileges required, and it does **not** add Sunshine to Windows startup):

- Right-click `scripts/windows/Install-NexaDesk-Shortcuts.ps1` -> **Run with PowerShell** (or run in PowerShell):

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Install-NexaDesk-Shortcuts.ps1"
```

This creates two shortcuts on your current Windows user's Desktop:
- **`START NEXADESK GAMING`**
- **`STOP NEXADESK GAMING`**

If you ever move the NexaDesk folder to a different path, re-run `Install-NexaDesk-Shortcuts.ps1` to refresh both shortcuts cleanly.

---

## 2. Starting the Host: Double-Click `START NEXADESK GAMING`

Double-click **`START NEXADESK GAMING`** on your Windows Desktop.

The launcher automatically runs these checks in sequence:
1. `INITIALIZING` — locates your portable or installed `sunshine.exe` cleanly.
2. `CHECKING NETWORK` — detects your active local Wi-Fi or Ethernet private IPv4 address (`10.x.x.x` / `192.168.x.x` / `172.16–31.x.x`) and checks your Windows network profile & firewall status.
3. `STARTING SUNSHINE` / `HOST ALREADY RUNNING` — starts Sunshine if stopped, or safely reuses an already-running Sunshine instance without creating duplicate processes or interrupting active sessions.
4. `CHECKING HOST PORTS` — verifies Sunshine is listening on expected local TCP ports (`47984`, `47989`, `47990`, `48010`) and reachable at `<Local IP>:47989`.
5. **Auto-Opens Local Sunshine Web UI** — once Web UI port `47990` (or configured `port` in `sunshine.conf`) is ready, NexaDesk opens `https://127.0.0.1:47990` in your default Windows browser (including when reusing an already-running Sunshine instance, debounced to prevent tab spam). Keep `-NoBrowser` if automating headlessly.

---

## 3. Understanding `HOST READY` and Other Status Messages

When ready, you will see a clear status window and Windows tray notification:

```text
NEXADESK GAMING HOST: READY
Local IP: <Detected local IP>
Status: Sunshine Running (PID <pid>)
Network: Local LAN (<Adapter> | Private)

Open Moonlight on your Android phone and select your NexaDesk PC.
Manual fallback IP in Moonlight (+ Add PC): <Detected local IP>
```

Sunshine continues running in the background after the launcher window closes.

Other status states you may see:
- **`HOST ALREADY RUNNING`** — Sunshine is already active; NexaDesk reused it safely.
- **`CONNECTION NEEDS ATTENTION`** — Sunshine is running, but Windows set your Wi-Fi/Ethernet profile to **Public** (or needs a Private + LocalSubnet rule, or a VPN route is overriding local traffic). See Troubleshooting below.
- **`NETWORK UNAVAILABLE`** — No active private Wi-Fi or Ethernet connection was found.
- **`SUNSHINE STARTUP FAILED`** — `sunshine.exe` could not be found or exited unexpectedly; check `%LOCALAPPDATA%\NexaDesk\logs\gaming-launcher.log`.

---

## 4. Opening Moonlight on Your Android Phone

1. Connect your Android phone (`moto g34 5G` / Android 15) and Windows PC to the **same local Wi-Fi network** (or phone hotspot).
2. Open **Moonlight** on your Android phone.
3. Your Windows PC (`DESKTOP-IRV97TL`) should appear automatically via local mDNS discovery.
4. **Manual LAN IP Fallback:** If your PC does not appear automatically, tap **`+` (Add PC)** in Moonlight and enter the **`Local IP`** printed by `START NEXADESK GAMING`.

**Recommended Tested Starting Profile in Moonlight Settings (especially on 2.4 GHz Wi-Fi):**
- Resolution: **`1920 x 1080`**
- Bitrate: **`10 Mbps`** (`8–10 Mbps` on 72.2 Mbps 2.4 GHz Wi-Fi)
- Frame Pacing: **`Balanced`**
- Audio FX / Equalizer: **`ON`** (reduces Wi-Fi audio buffer drops)
- Audio: **Opus 48 kHz Stereo** (`VB-CABLE` `virtual_sink`)
- HDR: **`OFF`** (unless both Windows display and client panel are tuned for HDR)

---

## 5. Pairing Your First or Second Android Device

1. Double-click **`START NEXADESK GAMING`** on your Windows PC.
   - Your default browser automatically opens Sunshine's local Web UI (`https://127.0.0.1:47990`). Because `origin_web_ui_allowed = pc`, always use `127.0.0.1` / `localhost` on the PC itself rather than exposing the admin panel on LAN/WAN. Accept the local self-signed HTTPS certificate prompt and log in using your existing Sunshine username & password.
2. On your Android phone (`moto g34 5G` or a second Android phone), open **Moonlight** on the same LAN/Wi-Fi and tap your PC card (or **`+`** with `Local IP`). Moonlight shows a temporary **4-digit pairing PIN**.
3. In the authenticated Sunshine Web UI in your PC browser (`PIN` tab), enter the 4-digit **PIN** and a device name, then submit.
4. Repeat anytime to pair a second Android device. Wait until Moonlight unlocks the PC icon, then test **Desktop** or **Steam Big Picture**.
   - **Important Security Boundary:** Keep **Sunshine Web UI credentials** (browser login) separate from **Moonlight pairing PINs** (one-time prompt) and **Local LAN connection IPs**. Never commit passwords or PINs to files or Git. For complete multi-phone performance testing instructions, see [ANDROID_GAMEPLAY_TESTING_GUIDE.md](ANDROID_GAMEPLAY_TESTING_GUIDE.md).

---

## 6. Connecting After First Pairing

1. Double-click **`START NEXADESK GAMING`** on your Windows Desktop.
2. Open **Moonlight** on your Android phone and tap your already-paired Windows PC.
3. Tap **Desktop** or **Steam Big Picture** to begin streaming immediately over your local network.

---

## 7. Launching Steam Big Picture or a PC Game

- Tap **Steam Big Picture** inside Moonlight, or tap **Desktop** and open your game directly.
- For heavy PC games on a **4 GB VRAM GPU (e.g. GTX 1650 + 16 GB RAM)**:
  - Close heavy browser video tabs (e.g., YouTube) before launching the game.
  - Use **720p / Low–Very Low + FSR Performance/Balanced** and disable in-game **HDR** if you observe `2–10 FPS` caused by GPU VRAM spilling into system RAM.

---

## 8. Using Your USB OTG XInput Controller

1. Plug your Xbox 360 / XInput controller into your Android phone using your **USB OTG adapter**.
2. Moonlight forwards controller inputs directly over LAN to Sunshine (`ViGEmBus` Phase 2 test setup on Windows).
3. If Steam/the game prompts, ensure controller input is active in Moonlight settings (**USB driver** enabled).

---

## 9. Safely Stopping the Gaming Host: `STOP NEXADESK GAMING`

When you finish playing:
1. Exit your game and disconnect in Moonlight.
2. Double-click **`STOP NEXADESK GAMING`** on your Windows Desktop.

`Stop-NexaDesk-Gaming.ps1` verifies its process ownership file (`%LOCALAPPDATA%\NexaDesk\gaming-host-state.json`) and stops **only** the Sunshine instance launched by `START NEXADESK GAMING`. If Sunshine was started manually outside NexaDesk, it warns you and leaves the unmanaged process running safely.

---

## 10. Troubleshooting Network & Startup Errors

- **Phone cannot reach PC (`CONNECTION NEEDS ATTENTION` / `Network profile is Public`):**
  Mobile hotspots frequently rotate BSSIDs, causing Windows to treat the Wi-Fi connection as a brand-new **Public** network (`Wi-Fi 24`, etc.). Switch that connection to **Private** in **Windows Settings -> Network & internet -> Wi-Fi -> Properties -> Private network** so NexaDesk's `Private + LocalSubnet` firewall rules allow Moonlight traffic.
- **Audio crackles or stutters over 2.4 GHz Wi-Fi:**
  Confirm Moonlight **Enable Audio FX = ON**, lower bitrate to **`8–10 Mbps`**, and confirm `sunshine.conf` uses `virtual_sink = CABLE Input (VB-Audio Virtual Cable)`. *(Note: short A/B tests verified this dramatically cuts buffer drops, though sustained 20-minute human audio stability tests remain `PARTIAL`.)*
- **USB Tethering (`Ethernet 3`) and Wi-Fi both plugged in:**
  Moonlight may pick the USB RNDIS IP instead of Wi-Fi when both are connected. Unplug USB tethering when gaming on Wi-Fi with your USB OTG controller.
- **Standalone Diagnostics Check:**
  Run `scripts/windows/Check-NexaDesk-Gaming.ps1` to view Sunshine status, local IP, active network profile, TCP/UDP port readiness, and diagnostic tips. Logs are stored locally at `%LOCALAPPDATA%\NexaDesk\logs\gaming-launcher.log`.
