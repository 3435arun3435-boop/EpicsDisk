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
    Remove-Item -Path $latestReport.FullName -Recurse -Force -ErrorAction SilentlyContinue
} else {
    Assert-True $false 'Soak collector produced summary.json'
}
Remove-Item -Path $soakTestStateDir -Recurse -Force -ErrorAction SilentlyContinue

Write-Host ''
Write-Host ("POWERSHELL_TESTS_SUMMARY: PASSED={0} FAILED={1}" -f $passed, $failed)
if ($failed -gt 0) { exit 1 } else { exit 0 }
