# NexaDesk — Gaming Performance Baseline (`2026-12-04` Historical Capture)

**Reference Hardware Host:** Windows 11 Pro (`i7-4790S`, `NVIDIA GTX 1650 4 GB VRAM`, `16 GB DDR3 RAM`, `Realtek RTL8188ETV 802.11n USB Wi-Fi`, `Realtek PCIe GbE Ethernet`)  
**Client Target:** `Motorola Moto G34 5G` (`10.179.80.30` LAN Wi-Fi; ADB `0` devices attached during run)  
**Workload:** `The Last of Us Part I` (`tlou-i.exe`) streamed via `Sunshine v2026.914.233613` (`PID 17928`)  
**Scope Note:** Metrics below summarize **historical observed telemetry (`20261204-051107`, `20261204-054231`, `20261204-060318`)**, collected *prior* to applying the soak-script sampling accuracy and concurrency fixes. Post-fix performance improvements remain **NOT YET MEASURED**.

---

## 1. Epistemic Distinction: Facts vs. Correlations vs. Hypotheses

| Category | Item | Epistemic Status | Evidence / Rationale |
|---|---|---|---|
| **Measured Fact** | Active streaming duration `~55.6 min` (`05:24:13`–`06:19:48 IST`), `1` concurrent session max, `0` Sunshine crashes | **MEASURED** | Observed in `samples.csv` (`sunshine_udp_active=True`) and `sunshine.log` (`PID 17928`). |
| **Measured Fact** | Host RAM avg `13,560 MB` (`~83.7%`), peak `16,081 MB` (`~99.2%`); `tlou-i.exe` `~6,214 MB`, `Memory Compression` `~1,199 MB` | **MEASURED** | `GlobalMemoryStatusEx` across `6,412` active samples + `Get-Process`. |
| **Measured Fact** | GTX 1650 avg load `86.52%` (`99%` peak), temp `66.93°C` avg (`69.7°C` peak), VRAM avg `3,439 MB` (`83.96%`), peak `3,742 MB` (`91.4%`), NVENC avg `6.94%` (`12%` peak) | **MEASURED** | `nvidia-smi` telemetry across `6,412` active samples. Thermal throttling (`>= 84°C`) did **NOT** occur. |
| **Measured Fact** | `12` Sunshine `NvEnc: frame <N> encode wait timeout` errors + `hevc_nvenc` rebuilds; `0` `WSASendMsg 10055` | **MEASURED** | Recorded directly in `sunshine.log` between `05:25:04` and `06:16:33 IST`. |
| **Measured Fact** | Wi-Fi RTT median `3 ms`, avg `4.78 ms`, P95 `9 ms`, P99 `22 ms`, max `218 ms`, `27` timeouts (incl. `7` consecutive at `00:47:58–00:48:00Z`), link `71.22 Mbps` avg (`2.4 GHz 802.11n` on SSID `Jio fiber 5G`) | **MEASURED** | `netsh wlan show interfaces` + ICMP probe to `10.179.80.30`. |
| **Measured Fact** | Windows Auto HDR active (`AutoHDREnable=1` global, `2097` for `tlou-i.exe`) & Display Event `4125` at `05:25:08 IST` | **MEASURED** | Windows Registry read + System Event Log (`Id=4125`). |
| **Inferred / Correlation** | First 4 `NvEnc` timeouts (`05:25:04–05:25:11`) overlapped Display `4125` Auto HDR activation; remaining 8 occurred during `83–91.4%` VRAM + default `quarter_res` two-pass HEVC | **INFERRED** | Temporal overlap established; timing correlation alone does **not** prove Auto HDR or VRAM was the sole cause of every timeout. |
| **Hypothesis** | Disabling two-pass (`nvenc_twopass=disabled`), testing per-game Auto HDR OFF, or switching to Wired Ethernet (`Realtek PCIe GbE`) will reduce stutters | **SUSPECTED / HYPOTHESIS** | Requires controlled single-variable A/B tests ([GAMING_AB_TEST_PROTOCOL.md](GAMING_AB_TEST_PROTOCOL.md)). |
| **Unmeasured / Unavailable** | Moonlight Android Avg FPS, Decode latency, Frame drops, Phone skin temperature, Host `game_rendered_fps` | **UNAVAILABLE** | `0` ADB devices connected; external FPS hook not attached. **Never fabricated or set to `0`.** |

---

## 2. Historical Telemetry Summary Table (`6,412` Active Samples, Pre-B1 Fix Rate)

*(Note: Historical sample counts reflect the `~2 samples/sec` loop timing bug fixed afterward in `phase-6/telemetry-soak-hardening`.)*

- **CPU Usage:** Avg `33.91%`, Min `0.0%`, Max `100.0%`
- **Host RAM (`16,209 MB`):** Avg `13,560.19 MB` (`~83.7%`), Max `16,081 MB` (`~99.2%`)
- **GPU Temperature (`GTX 1650`):** Avg `66.93°C`, Max `69.7°C` *(healthy thermal headroom)*
- **GPU Utilization / Power:** Avg `86.52%` / `83.78 W`, Max `99.0%` / `93.5 W`
- **Dedicated VRAM (`4,096 MB`):** Avg `3,439.12 MB` (`83.96%`), Max `3,742 MB` (`91.4%`)
- **NVENC Engine Load:** Avg `6.94%`, Max `12.0%` *(throughput headroom normal; timeouts reflect frame-wait/pipeline stalls rather than NVENC % saturation)*
- **Wi-Fi Adapter:** `Realtek RTL8188ETV Wireless LAN 802.11n USB 2.0 Network Adapter`, Band `2.4 GHz`, Channel `5`, Avg PHY `71.22 Mbps` (`57.8–72.2 Mbps`), Signal `92.39%` (`71–100%`)
- **Client RTT (`10.179.80.30`):** `6,385` replies, `27` timeouts (`avg 4.78 ms`, `median 3 ms`, `P95 9 ms`, `P99 22 ms`, `max 218 ms`, `22` spikes `>= 50 ms`, `12` spikes `>= 100 ms`)
- **Stutter Classifications Logged (`72`):** `30` `VRAM_PRESSURE`, `22` `NETWORK_JITTER`, `10` `NVENC_ENCODING_BOTTLENECK`, `8` `NETWORK_PACKET_LOSS`, `2` `COLLECTION_GAP`
