<#
.SYNOPSIS
    Safely stops only the Sunshine process started by the NexaDesk Gaming launcher.
#>
[CmdletBinding()]
param(
    [switch]$NoPause
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

function Wait-StopPrompt {
    param([int]$Seconds = 8)
    if ($NoPause) { return }
    Write-Host ''
    Write-Host "Closing in $Seconds seconds (or press Enter)..."
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        try {
            if ([Console]::KeyAvailable) {
                $null = [Console]::ReadKey($true)
                break
            }
        } catch {
            break
        }
        Start-Sleep -Milliseconds 250
    }
}

Write-Host '======================================================='
Write-Host '              STOP NEXADESK GAMING HOST                '
Write-Host '======================================================='

$state = Get-NexaDeskManagedState
$running = @(Get-Process -Name 'sunshine' -ErrorAction SilentlyContinue)

if ($running.Count -eq 0) {
    Clear-NexaDeskManagedState
    Write-Host 'NexaDesk Gaming Host is already stopped.'
    Write-NexaDeskLog -Message 'Stop requested: no running Sunshine process.'
    Wait-StopPrompt
    exit 0
}

if (-not $state -or -not $state.managedPid) {
    Write-Host ("Found running Sunshine process(es) (PID: {0}), but no NexaDesk launcher ownership record exists." -f (($running.Id) -join ', '))
    Write-Host 'Refusing to terminate an external or manually started Sunshine instance.'
    Write-NexaDeskLog -Level 'WARN' -Message 'Stop aborted: running Sunshine has no managed ownership record.'
    Wait-StopPrompt -Seconds 10
    exit 2
}

$target = $running | Where-Object { $_.Id -eq [int]$state.managedPid } | Select-Object -First 1
if (-not $target) {
    Write-Host ("Recorded NexaDesk Sunshine PID {0} is no longer running." -f $state.managedPid)
    Write-Host ("Another unmanaged Sunshine instance (PID: {0}) is running and will NOT be stopped." -f (($running.Id) -join ', '))
    Clear-NexaDeskManagedState
    Write-NexaDeskLog -Level 'WARN' -Message 'Stop skipped: recorded PID absent; external Sunshine left untouched.'
    Wait-StopPrompt -Seconds 10
    exit 2
}

$identityMatch = $true
if ($state.startTimeUtc) {
    try {
        $procStart = $target.StartTime.ToUniversalTime()
        $recStart = [DateTime]::Parse($state.startTimeUtc).ToUniversalTime()
        if ([math]::Abs(($procStart - $recStart).TotalSeconds) -ge 3) {
            $identityMatch = $false
        }
    } catch { }
}
try {
    if ($state.sunshineExe -and $target.Path -and ($target.Path -ine $state.sunshineExe)) {
        $identityMatch = $false
    }
} catch { }

if (-not $identityMatch) {
    Write-Host ("PID {0} does not match the original NexaDesk-started Sunshine process; refusing to stop it." -f $target.Id)
    Write-NexaDeskLog -Level 'WARN' -Message ("Stop refused: PID {0} identity mismatch." -f $target.Id)
    Wait-StopPrompt -Seconds 10
    exit 2
}

Write-Host ("Stopping NexaDesk-managed Sunshine host (PID {0})..." -f $target.Id)
try {
    $null = $target.CloseMainWindow()
    Start-Sleep -Milliseconds 800
    if (-not $target.HasExited) {
        Stop-Process -Id $target.Id -ErrorAction Stop
    }
    $waitUntil = (Get-Date).AddSeconds(8)
    while ((Get-Process -Id $target.Id -ErrorAction SilentlyContinue) -and ((Get-Date) -lt $waitUntil)) {
        Start-Sleep -Milliseconds 300
    }
    if (Get-Process -Id $target.Id -ErrorAction SilentlyContinue) {
        Write-Host 'ERROR: Managed Sunshine process did not exit cleanly.'
        Write-NexaDeskLog -Level 'ERROR' -Message ("Managed Sunshine PID {0} failed to exit cleanly." -f $target.Id)
        Wait-StopPrompt
        exit 1
    }
    Clear-NexaDeskManagedState
    Write-Host 'NEXADESK GAMING HOST: STOPPED'
    Write-NexaDeskLog -Message ("Stopped managed Sunshine PID {0} cleanly." -f $target.Id)
    if (-not $NoPause) {
        Show-NexaDeskBalloon -Title 'NexaDesk Gaming Host' -Text 'Managed NexaDesk Gaming Host stopped cleanly.' -Icon 'Info'
    }
    Wait-StopPrompt
    exit 0
} catch {
    Write-Host ("ERROR: Failed to stop managed Sunshine host: {0}" -f $_.Exception.Message)
    Write-NexaDeskLog -Level 'ERROR' -Message ("Failed to stop managed Sunshine PID {0}: {1}" -f $target.Id, $_.Exception.Message)
    Wait-StopPrompt
    exit 1
}
