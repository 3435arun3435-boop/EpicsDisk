# Phase 2 Security & Firewall Hardening Audit

- **Date:** 2026-11-29
- **Status:** `PASS` (Host firewall hardened for Phase 2 LAN testing; hotspot secured with WPA2-Personal)

---

## 1. Windows Firewall Backup & Rule Cleanup

- **Backup Created:** `.phase2-work/backups/firewall-backup-2026-11-29.wfw` (`368,640` bytes, excluded from Git).
- **Removed Unwanted `Public` Rules (`RemoteAddress: Any`):**
  1. `TCP Query User{3A89FAA9-9F59-4C6F-B5C6-853D0736A8C1}D:\nexadesk\tools\sunshine\2026.914.233613\sunshine\sunshine.exe`
  2. `UDP Query User{E075A6F1-1665-4908-875E-C0B6C9F5340D}D:\nexadesk\tools\sunshine\2026.914.233613\sunshine\sunshine.exe`
- **Verified Active Private LocalSubnet Rules (`Get-NetFirewallApplicationFilter`):**

| Rule Name | Profile | Action | Direction | Protocol | LocalPort | RemoteAddress |
| --- | --- | --- | --- | --- | --- | --- |
| `NexaDesk Phase2 Sunshine Private (TCP)` | `Private` | `Allow` | `Inbound` | `TCP` | `Any` | `LocalSubnet` |
| `NexaDesk Phase2 Sunshine Private (UDP)` | `Private` | `Allow` | `Inbound` | `UDP` | `Any` | `LocalSubnet` |
| `NexaDesk Phase2 NexaAgent Private (TCP)` | `Private` | `Allow` | `Inbound` | `TCP` | `19443` | `LocalSubnet` |
| `NexaDesk Phase2 NexaAgent Private (UDP)` | `Private` | `Allow` | `Inbound` | `UDP` | `Any` | `LocalSubnet` |

- **Remaining Host Notes (Left Untouched / Explicitly Recorded):**
  - Historical cargo test binary rules `nexa_web-3a07b84517cdfee2` (`Public`, `TCP`/`UDP`, `Any`) remain on host untouched from earlier Rust test execution.
  - USB RNDIS adapter (`Ethernet 3` / `Network 254`) remains `Public` (not used for Sunshine/NexaAgent `Private` firewall rules).
  - `sunshine.conf` retains `origin_web_ui_allowed = pc` (localhost Web UI only).

---

## 2. Wi-Fi Hotspot Security & Network Profile

- **SSID:** `Jio fiber 5G` (`BSSID: 26:6b:33:df:05:89`)
- **Security Upgrade:** Changed from Open to **WPA2-Personal (`CCMP`)**.
- **Windows Profile:** `Jio fiber 5G 182` (`Wi-Fi`, `10.227.248.12/24`, Category: `Private`, Signal: `100%`, Link: `72.2 Mbps` 2.4 GHz).
