#Requires -Version 5.0
<#
.SYNOPSIS
    Creates a "NexaDesk Widget" shortcut on the Windows Desktop.
    Double-clicking it opens the floating Start/Stop control panel.
.USAGE
    Run once:
        powershell -ExecutionPolicy Bypass -File ".\Install-NexaDesk-Widget-Shortcut.ps1"
#>

$ErrorActionPreference = "Stop"

$ScriptDir   = Split-Path -Parent $MyInvocation.MyCommand.Path
$WidgetScript = Join-Path $ScriptDir "NexaDesk-Desktop-Widget.ps1"
$Desktop     = [Environment]::GetFolderPath("Desktop")
$ShortcutPath = Join-Path $Desktop "NexaDesk Widget.lnk"

if (-not (Test-Path $WidgetScript)) {
    Write-Error "Widget script not found at: $WidgetScript"
    exit 1
}

$WScript = New-Object -ComObject WScript.Shell
$Shortcut = $WScript.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath       = "powershell.exe"
$Shortcut.Arguments        = "-ExecutionPolicy Bypass -WindowStyle Hidden -File `"$WidgetScript`""
$Shortcut.WorkingDirectory = $ScriptDir
$Shortcut.Description      = "NexaDesk floating Start / Stop control panel"
$Shortcut.WindowStyle      = 7   # Minimised (hidden console)

# Use a system icon if Powershell default is not ideal
$IconPath = "$env:SystemRoot\System32\imageres.dll"
if (Test-Path $IconPath) {
    $Shortcut.IconLocation = "$IconPath,109"   # Monitor icon
}

$Shortcut.Save()

Write-Host "✅ Shortcut created: $ShortcutPath" -ForegroundColor Green
Write-Host "   Double-click 'NexaDesk Widget' on your Desktop to open the control panel." -ForegroundColor Cyan
