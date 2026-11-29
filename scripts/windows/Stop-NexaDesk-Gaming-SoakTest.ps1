<#
.SYNOPSIS
    Gracefully stops an active NexaDesk Gaming Soak Diagnostic session and prints report paths.
#>
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$stateDir = Get-NexaDeskStateDir
$soakStateFile = Join-Path $stateDir 'soak-test-state.json'

if (-not (Test-Path $soakStateFile -PathType Leaf)) {
    Write-Host 'No active NexaDesk Gaming Soak Test was found.'
    exit 0
}

$state = Get-Content -Path $soakStateFile -Raw -Encoding UTF8 | ConvertFrom-Json
if ($state.stopFlagFile) {
    'STOP' | Set-Content -Path $state.stopFlagFile -Encoding UTF8
    Write-Host ("Signaled Soak Test PID {0} to flush and stop cleanly..." -f $state.pid)
}

$deadline = (Get-Date).AddSeconds(15)
while ((Get-Date) -lt $deadline) {
    if (-not (Get-Process -Id ([int]$state.pid) -ErrorAction SilentlyContinue)) {
        break
    }
    Start-Sleep -Milliseconds 300
}

$summaryPath = Join-Path $state.reportDir 'summary.json'
if (Test-Path $summaryPath -PathType Leaf) {
    Write-Host 'Soak Test stopped cleanly. Executive Summary:'
    Get-Content -Path $summaryPath -Raw -Encoding UTF8
} else {
    Write-Host ("Soak Test stop signal sent; check report folder: {0}" -f $state.reportDir)
}
