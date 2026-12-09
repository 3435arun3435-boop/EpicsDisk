<#
.SYNOPSIS
    Automated self-tests for NexaDesk Windows Gaming Launcher, Web UI helper security, and soak scripts.
    Zero mutation of real sunshine.conf, zero termination of live running Sunshine.
#>
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = $PSScriptRoot
. (Join-Path $scriptDir 'NexaDesk-Gaming-Common.ps1')

$passed = 0
$failed = 0

function Assert-True {
    param([bool]$Cond, [string]$Message)
    if ($Cond) {
        Write-Host "PASS: $Message"
        $script:passed++
    } else {
        Write-Host "FAIL: $Message"
        $script:failed++
    }
}

# 1. PowerShell AST syntax parse across all scripts/windows/*.ps1
$allPs1 = Get-ChildItem -Path $scriptDir -Filter '*.ps1' -File
foreach ($file in $allPs1) {
    $tokens = $null; $errors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$errors)
    Assert-True ($errors.Count -eq 0) "PS1 syntax valid: $($file.Name)"
}

# 2. Sunshine config parsing uses configured Web UI port and preserves origin_web_ui_allowed=pc without secret logging
$tempRoot = Join-Path $env:TEMP ("nexadesk-launcher-test-" + $PID)
$sunDir = Join-Path $tempRoot 'Sunshine'
$confDir = Join-Path $sunDir 'config'
New-Item -ItemType Directory -Path $confDir -Force | Out-Null
$fakeExe = Join-Path $sunDir 'sunshine.exe'
'dummy' | Set-Content -Path $fakeExe -Encoding Ascii
$fakeConf = Join-Path $confDir 'sunshine.conf'
@(
    'port = 48190',
    'origin_web_ui_allowed = pc',
    'virtual_sink = CABLE Input (VB-Audio Virtual Cable)'
) | Set-Content -Path $fakeConf -Encoding UTF8

$cfgBefore = Get-Content -Path $fakeConf -Raw
$parsedCfg = Get-NexaDeskSunshineWebConfig -SunshineExePath $fakeExe
$cfgAfter = Get-Content -Path $fakeConf -Raw

Assert-True ($parsedCfg.WebPort -eq 48190) 'Reads configured custom Sunshine Web UI port (48190)'
Assert-True ($parsedCfg.OriginWebUiAllowed -eq 'pc') 'Preserves origin_web_ui_allowed=pc'
Assert-True ($parsedCfg.WebUiUrl -eq 'https://127.0.0.1:48190') 'Builds localhost Web UI URL using configured port'
Assert-True ($cfgBefore -eq $cfgAfter) 'Never mutates sunshine.conf on read'

# 3. Web UI browser security policy & debounce checks
$nonLocal = Open-NexaDeskSunshineWebUi -Url 'https://10.227.248.12:47990'
Assert-True (($nonLocal.Opened -eq $false) -and ($nonLocal.Skipped -eq $true)) 'Refuses non-localhost browser launch'

$marker = Join-Path (Get-NexaDeskStateDir) 'last-webui-open.txt'
$prevMarker = if (Test-Path $marker) { Get-Content -Path $marker -Raw } else { $null }
(Get-Date).ToUniversalTime().ToString('o') | Set-Content -Path $marker -Encoding UTF8
$debounced = Open-NexaDeskSunshineWebUi -Url 'https://127.0.0.1:47990' -DebounceSeconds 60
Assert-True (($debounced.Opened -eq $false) -and ($debounced.Skipped -eq $true)) 'Debounces repeated duplicate browser launch retries'

if ($null -ne $prevMarker) {
    $prevMarker | Set-Content -Path $marker -Encoding UTF8
} else {
    Remove-Item -Path $marker -Force -ErrorAction SilentlyContinue
}
Remove-Item -Path $tempRoot -Recurse -Force -ErrorAction SilentlyContinue

# 4. Sunshine executable discovery & private IP validator
$sun = Find-NexaDeskSunshine
Assert-True ($sun.Found -eq $true) 'Locates live Sunshine installation dynamically'
Assert-True ((Test-PrivateIPv4 -Ip '10.227.248.12') -eq $true) 'Accepts RFC1918 private LAN IP'
Assert-True ((Test-PrivateIPv4 -Ip '0.0.0.0') -eq $false) 'Rejects wildcard 0.0.0.0'

# 5. Soak collector & non-blocking incident marker regression (isolated state dir, never touches active Sunshine)
$soakTestStateDir = Join-Path $env:TEMP ("nexadesk-soak-unit-" + $PID)
if (Test-Path $soakTestStateDir) { Remove-Item -Path $soakTestStateDir -Recurse -Force }
$markScript = Join-Path $scriptDir 'Mark-NexaDesk-Incident.ps1'
& $markScript -Note 'Unit test marker check' -StateDirOverride $soakTestStateDir | Out-Null
$markerFile = Join-Path $soakTestStateDir 'incident-markers.jsonl'
Assert-True (Test-Path $markerFile -PathType Leaf) 'Mark-NexaDesk-Incident creates incident-markers.jsonl'
$markerRaw = Get-Content -Path $markerFile -Raw
Assert-True ($markerRaw -match 'Unit test marker check') 'Incident marker preserves note text cleanly'

$fakeLog = Join-Path $soakTestStateDir 'fake-sunshine.log'
@(
    '[2026-11-30 00:13:45.642]: Warning: WSASendMsg() failed: 10055',
    '[2026-11-30 00:25:47.796]: Error: NvEnc: frame 27567 encode wait timeout'
) | Set-Content -Path $fakeLog -Encoding UTF8
$soakScript = Join-Path $scriptDir 'Start-NexaDesk-Gaming-SoakTest.ps1'
& $soakScript -DurationSeconds 2 -IntervalSeconds 1 -SunshineLogPath $fakeLog | Out-Null
$latestReport = Get-ChildItem (Join-Path (Get-NexaDeskStateDir) 'soak-reports') -Directory | Sort-Object Name -Descending | Select-Object -First 1
if ($latestReport -and (Test-Path (Join-Path $latestReport.FullName 'summary.json'))) {
    $sum = Get-Content (Join-Path $latestReport.FullName 'summary.json') -Raw | ConvertFrom-Json
    Assert-True ($sum.schemaVersion -eq 'nexadesk.soak.v2') 'Soak collector emits nexadesk.soak.v2 schema'
    Assert-True ($sum.networkStats.clientIpProbe -ne '127.0.0.1') 'Soak collector never fabricates 127.0.0.1 as ClientIp'
    Assert-True ($sum.sampleCount -ge 1) 'Soak collector records >= 1 sample at 1s interval'
    Assert-True ($sum.collectionGapCount -eq 0 -and $sum.stutterCooldownSeconds -eq 30) 'Soak collector achieves zero collection gaps and records cooldown metadata'
    Assert-True ($sum.writerStats.failureCount -eq 0 -and $sum.samplingStats.missedIntervals -ge 0) 'Soak collector exposes writerStats and monotonic samplingStats'
    Assert-True (($sum.clientTelemetry.status -in @('UNAVAILABLE', 'OVERLAY_CAPTURE_UNAVAILABLE')) -and ($null -eq $sum.clientTelemetry.avg_fps) -and $sum.sunshineProfileRecommendations.sunshineConfMutated -eq $false) 'Soak collector marks unavailable client telemetry honestly and never mutates sunshine.conf'
    Remove-Item -Path $latestReport.FullName -Recurse -Force -ErrorAction SilentlyContinue
} else {
    Assert-True $false 'Soak collector produced summary.json'
}
$diagJson = & (Join-Path $scriptDir 'Get-NexaDeskGamingDiagnostics.ps1') -Json | ConvertFrom-Json
Assert-True ($diagJson.schemaVersion -eq 'nexadesk.gaming-diagnostics.v1' -and $diagJson.readOnly -eq $true -and $diagJson.sunshineConfMutated -eq $false) 'Diagnostics CLI outputs read-only JSON without mutating sunshine.conf'
$checkJsonRaw = powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $scriptDir 'Check-NexaDesk-Gaming.ps1') -Json
$checkJson = $checkJsonRaw | ConvertFrom-Json
Assert-True ($null -ne $checkJson.State -and $null -ne $checkJson.SunshineFound) 'Check-NexaDesk-Gaming returns valid structured readiness JSON'
Remove-Item -Path $soakTestStateDir -Recurse -Force -ErrorAction SilentlyContinue

# 6. Physical Android harness unit checks (secret redaction, ADB parsing, emulator IP ban, Moto G34 match, safe preflight)
. (Join-Path $scriptDir 'Test-NexaDesk-Android-Physical.ps1') -HelpersOnly
$rawSecretSample = "GET /pair?uniqueid=abc123&pin=4829&rikey=deadbeef -----BEGIN PRIVATE KEY-----`nSECRETKEYDATA`n-----END PRIVATE KEY----- Pairing PIN: 9182"
$redactedSample = Redact-NexaDeskSensitiveText -Text $rawSecretSample
Assert-True (-not ($redactedSample -match '4829|abc123|deadbeef|SECRETKEYDATA|9182')) 'Physical harness redacts PINs, uniqueid, rikey, and PEM private keys'

$adbParsed = @(Parse-AdbDevicesLines -Lines @(
    'List of devices attached',
    'ZY22H8XXXX device product:fogos_g model:moto_g34_5G device:fogos transport_id:1',
    'emulator-5554 unauthorized transport_id:2'
))
Assert-True ($adbParsed.Count -eq 2) 'Parses multiple ADB device states'
Assert-True ($adbParsed[0].Authorized -eq $true -and (Test-IsTargetMotoG34 -Manufacturer 'motorola' -Model 'moto g34 5G' -ModelHint $adbParsed[0].ModelHint)) 'Confirms authorized Moto G34 5G'
Assert-True ($adbParsed[1].Authorized -eq $false) 'Rejects unauthorized ADB devices'
Assert-True ((Test-ApprovedAndroidHostIp -Ip '10.0.2.2') -eq $false) 'Disallows emulator 10.0.2.2 for physical device runs'
Assert-True ((Test-ApprovedAndroidHostIp -Ip '10.89.21.12') -eq $true) 'Accepts dynamic RFC1918 LAN IPv4 for physical runs'

$physTemp = Join-Path $env:TEMP ("nexadesk-phys-unit-" + $PID)
if (Test-Path $physTemp) { Remove-Item -Path $physTemp -Recurse -Force }
$physRes = Invoke-NexaDeskAndroidPhysicalHarness -ReportStateDirOverride $physTemp
Assert-True ($physRes.schemaVersion -eq 'nexadesk.android.physical.v1') 'Physical harness produces v1 JSON schema'
Assert-True ($physRes.apk.Exists -eq $true -and $physRes.apk.Sha256.Length -eq 64) 'Physical harness verifies APK SHA-256'
Assert-True (Test-Path $physRes.redactedLogPath -PathType Leaf) 'Physical harness writes redacted log file'
Remove-Item -Path $physTemp -Recurse -Force -ErrorAction SilentlyContinue

# 7. Real-session regression checks: stutter cooldown deduplication + cold ADB IP parsing + zero-gap soak run
$tracker = New-NexaDeskStutterTracker -CooldownSeconds 30
$t0 = [datetime]'2026-12-03T00:20:00Z'
$added1 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp $t0 -Cause 'VRAM_PRESSURE' -Confidence 'HIGH' -Observed 'vram=89%' -Recommendation 'Lower textures'
$added2 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(1)) -Cause 'VRAM_PRESSURE' -Confidence 'HIGH' -Observed 'vram=90%' -Recommendation 'Lower textures'
$added3 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(31)) -Cause 'VRAM_PRESSURE' -Confidence 'HIGH' -Observed 'vram=91%' -Recommendation 'Lower textures'
$addedAcute1 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(2)) -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' -Observed 'nvenc_delta=1' -Recommendation 'Disable Auto HDR'
$addedAcute2 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(3)) -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' -Observed 'nvenc_delta=1' -Recommendation 'Disable Auto HDR'
$addedSustainedNvenc1 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(4)) -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' -Observed 'nvenc_util_pct=90%' -Recommendation 'Lower target FPS' -Sustained
$addedSustainedNvenc2 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(5)) -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' -Observed 'nvenc_util_pct=91%' -Recommendation 'Lower target FPS' -Sustained
$addedAcute3 = Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp ($t0.AddSeconds(6)) -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' -Observed 'nvenc_delta=2' -Recommendation 'Disable Auto HDR'
Assert-True ($added1 -eq $true -and $added2 -eq $false -and $added3 -eq $true) 'Sustained VRAM_PRESSURE deduplicates within 30s cooldown and re-emits after expiry'
Assert-True ($addedAcute1 -eq $true -and $addedAcute2 -eq $true -and $addedSustainedNvenc1 -eq $true -and $addedSustainedNvenc2 -eq $false -and $addedAcute3 -eq $true) 'Sustained NVENC high util deduplicates cleanly without ever hiding acute NVENC timeout events'
Assert-True ($tracker.SuppressedCount -eq 2 -and $tracker.Events.Count -eq 6) 'Tracker counts suppressed sustained duplicates accurately while preserving acute spikes'

$parsedWirelessIp = Resolve-NexaDeskAdbIpFromLines -DevicesOutput @(
    '* daemon not running; starting now at tcp:5037',
    '* daemon started successfully',
    'List of devices attached',
    '10.89.21.104:5555      device product:fogos_g model:moto_g34_5G device:fogos transport_id:4'
) -IpCommandOutput @()
Assert-True ($parsedWirelessIp.ClientIp -eq '10.89.21.104' -and $parsedWirelessIp.Source -eq 'adb-wireless-autodiscovered') 'Cold ADB daemon stderr does not block wireless ADB client IP auto-discovery'

$parsedUsbWlanIp = Resolve-NexaDeskAdbIpFromLines -DevicesOutput @(
    'ZA222JHFMZ device product:fogos_g model:moto_g34_5G'
) -IpCommandOutput @(
    '    inet 10.89.21.104/24 brd 10.89.21.255 scope global dynamic noprefixroute wlan0'
)
Assert-True ($parsedUsbWlanIp.ClientIp -eq '10.89.21.104' -and $parsedUsbWlanIp.Source -eq 'adb-wlan0-autodiscovered') 'Extracts private IPv4 cleanly from USB ADB wlan0 interface'

# 7b. SW-BUG-04 regression: paired timeout + Creating encoder + async teardown counts once
$sunState = New-NexaDeskSunshineLogState
$nvC = 0; $rstC = 0
foreach ($ln in @(
    '[2026-12-09 20:31:17.699]: Error: NvEnc: frame 55161 encode wait timeout',
    '[2026-12-09 20:31:17.699]: Info: Creating encoder [hevc_nvenc]',
    '[2026-12-09 20:31:17.700]: Info: Starting async encoder teardown'
)) {
    $d = Step-NexaDeskSunshineEncoderLogLine -State $sunState -Line $ln
    $nvC += $d.NvencTimeoutDelta
    $rstC += $d.EncoderRestartsDelta
}
Assert-True ($nvC -eq 1 -and $rstC -eq 1) 'Sunshine timeout + recreate + async teardown logs count 1 restart (not 2)'

# 8. Desktop widget ownership safety & shortcut documentation check
$widgetText = Get-Content -Path (Join-Path $scriptDir 'NexaDesk-Desktop-Widget.ps1') -Raw
Assert-True (-not ($widgetText -match 'Stop-Process\s+-Name\s+["\$_]')) 'Desktop widget never falls back to unconditional Stop-Process on unmanaged Sunshine'
Assert-True ($widgetText -match 'Install-NexaDesk-Widget-Shortcut\.ps1') 'Desktop widget documentation references Install-NexaDesk-Widget-Shortcut.ps1 accurately'

Write-Host ''
Write-Host ("POWERSHELL_TESTS_SUMMARY: PASSED={0} FAILED={1}" -f $passed, $failed)
if ($failed -gt 0) { exit 1 } else { exit 0 }
