# NexaDesk — கேமிங் Telemetry, Stutter ஆய்வு & தீர்வு வழிகாட்டி (தமிழ்)

**புதுப்பிக்கப்பட்ட தேதி:** `2026-12-04` (`phase-6/telemetry-soak-hardening`)  
**முக்கிய குறிப்பு:** இந்த வழிகாட்டியில் **அளவிடப்பட்ட உண்மைகள் (Measured Facts)** மற்றும் **பரிந்துரைகள் / கருதுகோள்கள் (Recommendations / Hypotheses)** தனித்தனியாகப் பிரிக்கப்பட்டுள்ளன. உங்கள் அனுமதியின்றி Windows Registry, Auto HDR, Sunshine `sunshine.conf`, Firewall அல்லது Drivers எதுவும் தானாக மாற்றப்படவில்லை.

---

## 1. கடந்த கேமிங் செஷன் (`~55.6` நிமிடங்கள்) — அளவிடப்பட்ட உண்மைகள்
(`20261204-051107`, `20261204-054231`, `20261204-060318` கோப்புகள் அடிப்படையில்):
- **கேம் & ஸ்ட்ரீமிங்:** `The Last of Us Part I` (`tlou-i.exe`, `~6.2 GB` RAM), ஒரே `1` Moonlight client, Sunshine `PID 17928` crash இன்றி இயங்கியது.
- **CPU / RAM:** CPU சராசரி `33.91%`; System RAM சராசரி `13,560 MB` (`~83.7%`), உச்சம் **`16,081 MB` (`~99.2%`)** (`Memory Compression ~1.2 GB`).
- **GPU (GTX 1650 4 GB):** GPU Load சராசரி `86.52%` (`99%` உச்சம்), வெப்பநிலை சராசரி `66.93°C` (உச்சம் **`69.7°C`** — வெப்ப throttling இல்லை).
- **VRAM (`4 GB`):** சராசரி `3,439 MB` (`83.96%`), உச்சம் **`3,742 MB` (`91.4%`)**.
- **Sunshine NVENC:** **`12` முறை `NvEnc: frame encode wait timeout`** + encoder மறு-தொடக்கம் (`0` `WSASendMsg 10055` பிழை).
- **Wi-Fi (`10.179.80.30`):** Median RTT `3 ms`, சராசரி `4.78 ms`, P95 `9 ms`, P99 `22 ms`, உச்சம் **`218 ms`**, **`27` ping timeouts** (தொடர்ந்து `7` timeouts உட்பட). SSID `Jio fiber 5G` என்றாலும், PC-யின் `Realtek RTL8188ETV` USB adapter **`2.4 GHz` (`802.11n`, `72.2 Mbps`)** மட்டுமே ஆதரிக்கிறது; `Realtek PCIe GbE` Ethernet இணைக்கப்படவில்லை.
- **Mobile ADB:** போன் ADB இணைக்கப்படாததால் (`0` devices), Moonlight client FPS / decode latency / போன் வெப்பநிலை அளவிடப்படவில்லை (**UNAVAILABLE**).

---

## 2. மென்பொருளில் சரி செய்யப்பட்ட Telemetry பிழைகள் (Implemented & Tested)
1. **வினாடிக்கு 1 Sample (Bug B1):** முன்பு இருந்த sleep கணக்கீட்டுப் பிழையால் `~2 rows/sec` எழுதப்பட்டது; இப்போது monotonic clock scheduler மூலம் துல்லியமாக வினாடிக்கு `1` sample + `scheduling_delay_ms` & missed ticks பதிவாகும்.
2. **Controller கண்டறிதல் (Bug B2):** Virtual Xbox 360 controllers உள்ள **`XnaComposite`** PnP class சேர்க்கப்பட்டு, தவறான system/audio HID சாதனங்கள் நீக்கப்பட்டு, `Present` vs `Connected` தனித்தனியாகப் பதிவாகும்.
3. **தானியங்கி கேம் கண்டறிதல் (Bug B3):** `-GameProcess` கொடுக்காவிட்டாலும் `tlou-i.exe` மட்டுமின்றி பல கேம்கள் மற்றும் Steam/Games folder-களில் ஓடும் கேம்களும் கண்டறியப்படும்; கேம் Exit/Restart நிகழ்வுகளும் பதிவாகும்.
4. **பாதுகாப்பான CSV எழுத்து (Bug B4):** `FileShare.ReadWrite` + retry + buffering சேர்க்கப்பட்டதால், நீங்கள் கேம் ஓடும்போது `samples.csv`-ஐப் படித்தாலும் collector crash ஆகாது.

---

## 3. கண்டறியப்பட்ட 3 முக்கிய கேமிங் சவால்கள் & பரிந்துரைகள் (Owner Approval தேவை)

> **கவனம்:** Auto HDR (`Event 4125`) முதல் `4` timeouts-உடன் நேரத்தில் ஒன்றினாலும், அதுவே *ஒரே* காரணம் என்று உறுதியாகக் கூற முடியாது; அதேபோல் VRAM அழுத்தம் (`84–91.4%`) மட்டுமே எல்லா timeouts-க்கும் காரணம் என்றும் அனுமானிக்கக் கூடாது. ஒவ்வொன்றையும் **A/B சோதனை (`GAMING_AB_TEST_PROTOCOL.md`)** மூலம் தனித்தனியாகச் சோதிக்க வேண்டும்.

1. **NVENC Timeouts குறைக்க (பரிந்துரை மட்டும்):**
   - `Get-NexaDeskGamingDiagnostics.ps1` கருவி உங்கள் Sunshine பதிப்புக்கு (`v2026.914.233613`) ஏற்ற 4 safe profiles-ஐக் காட்டும் (`nvenc_twopass=disabled`, `H.264 Low-Latency` vs `HEVC Low-Latency`). `sunshine.conf`-ஐ backup எடுத்த பிறகே உங்கள் ஒப்புதலுடன் மாற்ற வேண்டும்.
   - Windows-ல் `tlou-i.exe`-க்கு மட்டும் **Auto HDR OFF** செய்து `EXP-B` சோதனை செய்யலாம்.
2. **RAM `99%` & VRAM `91.4%` அழுத்தம் குறைக்க:**
   - ஆட்டத்திற்கு முன் GPU/RAM அதிகம் எடுக்கும் browser tabs மூடவும்.
   - கேமில் Texture Quality `Medium`-க்கு குறைத்து VRAM `< 80%` (`< 3276 MB`) வருகிறதா எனச் சோதிக்கலாம் (`EXP-F`).
3. **Wi-Fi Latency (`218 ms` spike & drops) சரிசெய்ய:**
   - முடிந்தால் PC-க்கு **Ethernet cable (`Realtek PCIe GbE`)** அல்லது **`5 GHz` ஆதரவுள்ள Wi-Fi adapter** பயன்படுத்தவும் (`RTL8188ETV` `2.4 GHz` மட்டுமே).
   - `2.4 GHz`-ல் விளையாடும்போது Moonlight Bitrate-ஐ `8–10 Mbps` மற்றும் `Audio FX = ON`-ல் வைக்கவும்.

---

## 4. பரிசோதனை கட்டளைகள் (Read-Only Diagnostic Commands)
```powershell
# 1. தற்போதைய host + log + GTX 1650 profile பரிந்துரைகளைப் பார்க்க (எதையும் மாற்றாது):
powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Get-NexaDeskGamingDiagnostics.ps1"

# 2. புதிய 20-நிமிட A/B soak test இயக்க (போன் IP உடன்):
powershell -NoProfile -ExecutionPolicy Bypass -File ".\scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1" -DurationMinutes 20 -IntervalSeconds 1 -ClientIp 10.179.80.30
```
