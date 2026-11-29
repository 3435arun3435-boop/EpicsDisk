<#
.SYNOPSIS
    Records an instant, non-blocking timestamped stutter/incident marker during live gameplay
    without restarting Sunshine, closing games, or interrupting streaming.
#>
[CmdletBinding()]
param(
    [string]$Note = 'Owner observed stutter/freeze during gameplay',
    [string]$StateDirOverride = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$stateDir = if ($StateDirOverride) { $StateDirOverride } else { Get-NexaDeskStateDir }
if (-not (Test-Path $stateDir)) {
    New-Item -ItemType Directory -Path $stateDir -Force | Out-Null
}

$nowUtc = (Get-Date).ToUniversalTime().ToString('o')
$epochMs = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
$activeSoakDir = $null

$soakStateFile = Join-Path $stateDir 'soak-test-state.json'
if (Test-Path $soakStateFile -PathType Leaf) {
    try {
        $st = Get-Content -Path $soakStateFile -Raw -Encoding UTF8 | ConvertFrom-Json
        if ($st.reportDir -and (Test-Path $st.reportDir -PathType Container)) {
            $activeSoakDir = [string]$st.reportDir
        }
    } catch { }
}

$entry = [ordered]@{
    timestampUtc          = $nowUtc
    timestampEpochMs      = $epochMs
    note                  = $Note
    activeSoakReportDir   = $activeSoakDir
}
$jsonLine = $entry | ConvertTo-Json -Compress

Add-Content -Path (Join-Path $stateDir 'incident-markers.jsonl') -Value $jsonLine -Encoding UTF8
if ($activeSoakDir) {
    Add-Content -Path (Join-Path $activeSoakDir 'incident_markers.jsonl') -Value $jsonLine -Encoding UTF8
}

Write-Host ("INCIDENT MARKER RECORDED @ {0}: {1}" -f $nowUtc, $Note)
if ($activeSoakDir) {
    Write-Host ("  Attached to active soak report: {0}" -f $activeSoakDir)
} else {
    Write-Host ("  Recorded globally (no active soak collector): {0}" -f (Join-Path $stateDir 'incident-markers.jsonl'))
}
