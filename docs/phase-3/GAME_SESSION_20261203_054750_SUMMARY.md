# Sanitized Gameplay Session & CI Diagnostic Summary (`20261203-054750`)

**Classification Discipline:** `OBSERVED` | `CORRELATED` | `HYPOTHESIS` | `NOT MEASURED` | `BLOCKED`  
**Security Note:** Raw captures remain local under `%LOCALAPPDATA%\NexaDesk\game-session-reports\20261203-054750\`. All device serials, client IPs, SSIDs, PINs, tokens, and keys are excluded or redacted here.

---

## 1. Real Gameplay Capture Summary (`20261203-054750`)

| Metric | Value | Label |
| --- | --- | --- |
| Total capture window | `1251.7 s` (`1191` CSV rows, ~20m 51.7s) | `OBSERVED` |
| Active `tlou-i.exe` window | `1039` samples (~17.3 minutes) | `OBSERVED` |
| Moonlight active sessions | `1` (`maxConcurrentSessions = 1`) | `OBSERVED` |
| VB-CABLE health | `True` in `1191/1191` samples | `OBSERVED` |
| Owner incident markers | `0` | `OBSERVED` |
| Host GPU util / temp | Avg `76.84%`, max `99%`; Temp avg `63.25°C`, max `67.8°C` | `OBSERVED` |
| GTX 1650 VRAM (`4096 MB`) | Avg `3579.8 MB` (`87.4%`), peak `3747 MB` (`91.5%`) | `OBSERVED` |
| Client LAN RTT (`<MOTO_G34_LAN_IP>`) | Avg `5.97 ms`, p95 `11 ms`, max `265 ms`, `9/1191` failed (`0.76%`) | `OBSERVED` |
| Sunshine startup `NvEnc` timeouts | `5` timeouts in `~7.3 s` near game start (`00:20:01Z–00:20:09Z`), then `0` for remaining ~18m; `0` `WSAENOBUFS 10055` | `OBSERVED` |
| Display Auto-HDR Event `4125` | `1` event right after startup timeouts (`00:20:12Z`) | `CORRELATED` / `HYPOTHESIS` |
| Previous soak collector flaws | `886` duplicate `VRAM_PRESSURE` rows; `4` collection gaps (`max 3046.8 ms`) from synchronous WMI/EventLog polling | `OBSERVED` |
| Client device post-session snapshot | Battery `18%`, cached skin temp `42.995°C` vs `43.0°C` HAL threshold; logcat audio queue `40–130 ms`, MediaCodec bursts `21–27 fps`, `41.976 ms` GC pause | `OBSERVED` *(post-session point-in-time; continuous throttling `NOT MEASURED`)* |
| `game_rendered_fps` & Moonlight overlay FPS/decode/drops | Not collected | `NOT MEASURED` |

**Honest Gate Verdict:** Formal **G-1 remains `INCONCLUSIVE / DIAGNOSTIC PASS-PARTIAL`** (do not mark `PASS`: active duration was ~17.3 min diagnostic capture rather than a controlled clean pass, `collectionGapCount = 4`, `5` startup `NvEnc` timeouts occurred, and overlay stats are `NOT MEASURED`).

---

## 2. Android CI Failure Root Cause (`#47006391819` on `dd7da2ba`)

- **Failing Job:** `android-client` (`ubuntu-26.04`, image `20261129.15.1`, `centralus`) failed after 14s on `Plugin [id: 'org.jetbrains.kotlin.plugin.compose', version: '2.2.20', apply: false] was not found`.
- **Verified Root Cause (`OBSERVED`):**
  1. Zero files in `apps/android/` or `.github/` changed between passing run `#46999318994` (`b0a758e`, `BUILD SUCCESSFUL in 2m 28s`) and failing run `#47006391819` (`dd7da2b`, 48 min later on identical `ubuntu-26.04` image).
  2. Artifact `org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.2.20` is valid (`HTTP 200` on `repo.maven.apache.org` and `plugins.gradle.org`; expected `HTTP 404` on `dl.google.com`) and resolved cleanly from zeroed `GRADLE_USER_HOME` (`./gradlew :help --no-daemon --stacktrace --info` -> `BUILD SUCCESSFUL in 1m 48s`).
  3. Unfiltered `google()` first in `pluginManagement.repositories`, missing `gradle/actions/setup-gradle@v4`, `networkTimeout=10000`, and lack of `--stacktrace --info` + single transient retry left cold CI runners vulnerable to transient repository/CDN resolution errors and suppressed root HTTP diagnostics.

## 3. Hardening Changes Applied (Non-Destructive)

1. **`apps/android/settings.gradle.kts`:** Scoped `google()` plugin lookups strictly to `com.android.*`, `com.google.*`, and `androidx.*` (preserving `2.2.20` and `9.4.0` unchanged).
2. **`apps/android/gradle/wrapper/gradle-wrapper.properties`:** Increased wrapper `networkTimeout` from `10000` to `30000` ms (`validateDistributionUrl=true` kept).
3. **`.github/workflows/ci-nexadesk.yml`:** Added `gradle/actions/setup-gradle@v4`, deterministic `:help --stacktrace --info` plugin resolution check with one bounded retry + curl HTTP `HEAD` diagnostics on failure, and `--stacktrace` on unit test + debug APK build.
4. **Soak Collector (`Start-NexaDesk-Gaming-SoakTest.ps1`, `NexaDesk-Gaming-Common.ps1`):** Reused single persistent Runspace with clean `Stop()`/`Dispose()` teardown, `try/finally` disposal for `Ping`/`FileStream`/`StreamReader`, `-SinceTime` capture before `Get-WinEvent`, and explicit `-Sustained` switch on `Add-NexaDeskStutterWithCooldown` so sustained `VRAM_PRESSURE`/`NVENC_UTIL_HIGH` cooldown never masks acute `NVENC_ENCODING_BOTTLENECK` timeouts.
5. **Next Step:** Run the formal controlled **G-1** validation using [CONTROLLED_G1_G4_VALIDATION_PROTOCOL.md](./CONTROLLED_G1_G4_VALIDATION_PROTOCOL.md) once CI confirms 4/4 green.
