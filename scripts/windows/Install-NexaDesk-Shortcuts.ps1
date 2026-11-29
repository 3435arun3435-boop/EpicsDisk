<#
.SYNOPSIS
    Installs current-user Desktop shortcuts for START NEXADESK GAMING and STOP NEXADESK GAMING.
    Does not require Administrator privileges or modify Windows startup entries.
#>
[CmdletBinding()]
param(
    [string]$DesktopPath = [Environment]::GetFolderPath('Desktop'),
    [switch]$Quiet
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$startScript = (Resolve-Path (Join-Path $PSScriptRoot 'Start-NexaDesk-Gaming.ps1')).Path
$stopScript  = (Resolve-Path (Join-Path $PSScriptRoot 'Stop-NexaDesk-Gaming.ps1')).Path
$psExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
if (-not (Test-Path $psExe)) {
    $psExe = 'powershell.exe'
}

if (-not (Test-Path $DesktopPath)) {
    New-Item -ItemType Directory -Path $DesktopPath -Force | Out-Null
}

$sunInstall = Find-NexaDeskSunshine
$startIcon = if ($sunInstall.Found) { "$($sunInstall.Path),0" } else { "$env:SystemRoot\System32\shell32.dll,13" }
$stopIcon  = "$env:SystemRoot\System32\shell32.dll,27"

$wsh = New-Object -ComObject WScript.Shell

$startLnkPath = Join-Path $DesktopPath 'START NEXADESK GAMING.lnk'
$s1 = $wsh.CreateShortcut($startLnkPath)
$s1.TargetPath = $psExe
$s1.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$startScript`""
$s1.WorkingDirectory = $PSScriptRoot
$s1.IconLocation = $startIcon
$s1.Description = 'Start NexaDesk Gaming Host (Sunshine LAN) and show Local IP'
$s1.Save()

$stopLnkPath = Join-Path $DesktopPath 'STOP NEXADESK GAMING.lnk'
$s2 = $wsh.CreateShortcut($stopLnkPath)
$s2.TargetPath = $psExe
$s2.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$stopScript`""
$s2.WorkingDirectory = $PSScriptRoot
$s2.IconLocation = $stopIcon
$s2.Description = 'Safely Stop Managed NexaDesk Gaming Host'
$s2.Save()

if (-not $Quiet) {
    Write-Host 'Installed NexaDesk Gaming Desktop shortcuts:'
    Write-Host "  1. $startLnkPath -> $startScript"
    Write-Host "  2. $stopLnkPath -> $stopScript"
}
Write-NexaDeskLog -Message ("Installed shortcuts to $DesktopPath pointing to $PSScriptRoot")
