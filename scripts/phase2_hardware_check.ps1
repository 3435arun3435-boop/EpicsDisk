$ErrorActionPreference = 'Continue'
$RepoRoot = Split-Path -Parent $PSScriptRoot
$LogDir = Join-Path $RepoRoot '.phase2-work\logs'
New-Item -ItemType Directory -Force -Path $LogDir | Out-Null

$env:JAVA_HOME = [Environment]::GetEnvironmentVariable('JAVA_HOME', 'User')
$env:ANDROID_HOME = [Environment]::GetEnvironmentVariable('ANDROID_HOME', 'User')
$env:ANDROID_SDK_ROOT = [Environment]::GetEnvironmentVariable('ANDROID_SDK_ROOT', 'User')
$env:ANDROID_NDK_HOME = [Environment]::GetEnvironmentVariable('ANDROID_NDK_HOME', 'User')
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')

'=== 1. DISK BUDGET ==='
Get-Volume -DriveLetter C,D | Select-Object DriveLetter, @{Name='FreeGB';Expression={[math]::Round($_.SizeRemaining / 1GB, 2)}} | Format-Table -AutoSize

'=== 2. WINDOWS AUDIO OUTPUT ENDPOINTS ==='
$ep = Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPClass -eq 'AudioEndpoint' -and $_.Status -eq 'OK' }
if ($ep) { $ep | Select-Object Name, Status | Format-Table -AutoSize } else { 'NO active Windows AudioEndpoint devices detected.' }
$audioInfo = 'D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\tools\audio-info.exe'
if (Test-Path $audioInfo) { & $audioInfo 2>&1 }

'=== 3. CONNECTED GAME CONTROLLERS ==='
$pads = Get-CimInstance Win32_PnPEntity | Where-Object {
    $_.Status -eq 'OK' -and (
        $_.PNPClass -eq 'XnaComposite' -or
        ($_.PNPClass -in @('HIDClass', 'Bluetooth', 'USB') -and $_.Name -match 'Xbox|game controller|Gamepad|DualSense|DualShock|8BitDo|Switch Pro')
    )
}
if ($pads) { $pads | Select-Object Name, PNPClass, Service, Manufacturer | Format-Table -AutoSize } else { 'NO physical game controllers detected in Win32_PnPEntity.' }

'=== 4. ADB DEVICES (SERIALS REDACTED) ==='
if (Get-Command adb -ErrorAction SilentlyContinue) {
    adb devices -l 2>&1 | ForEach-Object { $_ -replace '^([^\s]+)\s+(device|unauthorized|authorizing|offline)', '[REDACTED_SERIAL]  $2' }
} else {
    'adb not found in PATH'
}

'=== 5. SUNSHINE FIREWALL & CONFIG CHECK ==='
Get-NetConnectionProfile | Select-Object Name, InterfaceAlias, NetworkCategory | Format-Table -AutoSize
Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -match 'Sunshine' } | Select-Object DisplayName, Profile, Enabled, Action | Format-Table -AutoSize

'=== 6. SDL3 HARDWARE PROBE ==='
$ProbeExe = Join-Path $RepoRoot '.phase2-work\builds\sdl-probe\phase2_sdl3_probe.exe'
$SdlBin = Join-Path $RepoRoot '.phase2-work\builds\sdl'
if ((Test-Path $ProbeExe) -and (Test-Path (Join-Path $SdlBin 'SDL3.dll'))) {
    $env:Path = "$SdlBin;$env:Path"
    & $ProbeExe
} else {
    "Probe not built yet: $ProbeExe"
}
