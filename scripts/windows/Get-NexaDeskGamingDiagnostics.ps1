<#
.SYNOPSIS
    Read-only NexaDesk Gaming Diagnostics, GTX 1650 NVENC Profile Recommender, RAM/VRAM Analyzer, and Network Comparison.
.DESCRIPTION
    Evaluates captured soak reports (samples.csv / summary.json), installed Sunshine logs/config/options,
    16 GB RAM / 4 GB VRAM pressure thresholds, and Wi-Fi vs Ethernet vs 5 GHz hardware readiness.
    NEVER modifies sunshine.conf, Windows registry, Auto HDR, firewall rules, services, or drivers.
#>
[CmdletBinding()]
param(
    [string]$SoakReportDir = '',
    [string]$SunshineLogPath = '',
    [switch]$Json
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$sunInfo = Find-NexaDeskSunshine
$sunAssetsWeb = if ($sunInfo.Directory) { Join-Path $sunInfo.Directory 'assets\web' } else { '' }
$sunConfPath = if ($sunInfo.Directory) { Join-Path $sunInfo.Directory 'config\sunshine.conf' } else { '' }
if (-not $SunshineLogPath -and $sunInfo.Directory) {
    $cand = Join-Path $sunInfo.Directory 'config\sunshine.log'
    if (Test-Path $cand -PathType Leaf) { $SunshineLogPath = $cand }
}

$samples = @()
if ($SoakReportDir -and (Test-Path (Join-Path $SoakReportDir 'samples.csv') -PathType Leaf)) {
    $fs = [System.IO.File]::Open((Join-Path $SoakReportDir 'samples.csv'), [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    $sr = New-Object System.IO.StreamReader($fs)
    try {
        $csvRaw = $sr.ReadToEnd()
    } finally {
        $sr.Dispose()
        $fs.Dispose()
    }
    if ($csvRaw) {
        $samples = @($csvRaw | ConvertFrom-Csv)
    }
}

$logTimeouts = 0
$logRestarts = 0
$logWsa10055 = 0
if ($SunshineLogPath -and (Test-Path $SunshineLogPath -PathType Leaf)) {
    $fs = [System.IO.File]::Open($SunshineLogPath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    $sr = New-Object System.IO.StreamReader($fs)
    try {
        $logText = $sr.ReadToEnd()
        foreach ($line in ($logText -split "`r?`n")) {
            if ($line -match 'NvEnc: frame .* encode wait timeout') { $logTimeouts++ }
            if ($line -match 'Starting async encoder teardown') { $logRestarts++ }
            if ($line -match 'WSASendMsg\(\) failed: 10055') { $logWsa10055++ }
        }
    } finally {
        $sr.Dispose()
        $fs.Dispose()
    }
}

$lanStatus = Get-NexaDeskLanStatus
$isWifi24 = [bool]($lanStatus.WifiDetails -and $lanStatus.WifiDetails.Band -match '2\.4')
$memCompMb = 0.0
try {
    $mc = Get-Process -Name 'Memory Compression' -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($mc) { $memCompMb = [math]::Round(([double]$mc.WorkingSet64 / 1MB), 1) }
} catch { }

$diagEvents = Resolve-NexaDeskDiagnosticEvents -Samples $samples
$memReport = Get-NexaDeskMemoryPressureReport -Samples $samples -LatestMemoryCompressionMb $memCompMb
$sunProfiles = Get-NexaDeskSunshineProfileRecommendations -SunshineAssetsWebDir $sunAssetsWeb -SunshineConfPath $sunConfPath `
    -NvencTimeoutsObserved ($logTimeouts -gt 0) -AutoHdrObserved $false -IsWifi24Ghz $isWifi24
$netComparison = Resolve-NexaDeskNetworkProfileComparison -LanStatus $lanStatus -NetworkStats $null
$controllers = Get-NexaDeskControllers

$payload = [ordered]@{
    schemaVersion                  = 'nexadesk.gaming-diagnostics.v1'
    generatedAtUtc                 = (Get-Date).ToUniversalTime().ToString('o')
    readOnly                       = $true
    sunshineConfMutated            = $false
    soakReportDir                  = $SoakReportDir
    sunshineSummary                = [ordered]@{
        found                 = $sunInfo.Found
        logPath               = $SunshineLogPath
        nvencTimeoutsInLog    = $logTimeouts
        encoderTeardownsInLog = $logRestarts
        wsasend10055InLog     = $logWsa10055
    }
    diagnosticEvents               = $diagEvents
    memoryPressureReport           = $memReport
    networkComparison              = $netComparison
    controllerInventory            = $controllers
    sunshineProfileRecommendations = $sunProfiles
}

if ($Json) {
    $payload | ConvertTo-Json -Depth 7
    exit 0
}

Write-Host '=== NEXADESK GAMING DIAGNOSTICS (READ-ONLY) ==='
Write-Host ("Sunshine Found      : {0}" -f $sunInfo.Found)
Write-Host ("Log NVENC Timeouts  : {0} | Encoder Teardowns: {1} | WSAENOBUFS 10055: {2}" -f $logTimeouts, $logRestarts, $logWsa10055)
Write-Host ("Controllers Found   : Present={0}, Connected={1}" -f $controllers.PresentCount, $controllers.ConnectedCount)
Write-Host ("Wi-Fi Band / Link   : {0} ({1}) @ {2} Mbps | Ethernet: {3}" -f $netComparison.observedAdapter.actualWifiBand, $netComparison.observedAdapter.wifiProtocol, $netComparison.observedAdapter.linkSpeedMbps, $netComparison.observedAdapter.ethernetStatus)
Write-Host ("Sunshine Conf Edited: {0} (Owner approval required)" -f $sunProfiles.sunshineConfMutated)
exit 0
