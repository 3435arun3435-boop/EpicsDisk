$ErrorActionPreference = 'Continue'
$Root = Split-Path -Parent $PSScriptRoot
$OutDir = Join-Path $Root 'artifacts/phase-2'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutFile = Join-Path $OutDir 'phase2-preflight.txt'

"NexaDesk Phase 2 Preflight" | Set-Content -Path $OutFile -Encoding UTF8
"Date: $(Get-Date -Format o)" | Add-Content $OutFile
"Computer: $env:COMPUTERNAME" | Add-Content $OutFile
"User profile path intentionally omitted." | Add-Content $OutFile

function Add-Section($Title) { "`r`n=== $Title ===" | Add-Content $OutFile }
function Add-CommandVersion($Name, $ArgList = @('--version')) {
  Add-Content $OutFile "`r`n[$Name]"
  $cmd = Get-Command $Name -ErrorAction SilentlyContinue
  if ($cmd) {
    try { (& $Name @ArgList 2>&1 | Select-Object -First 8 | Out-String).Trim() | Add-Content $OutFile }
    catch { "Present, version check failed: $($_.Exception.Message)" | Add-Content $OutFile }
  } else { 'NOT FOUND' | Add-Content $OutFile }
}

Add-Section 'Operating system'
Get-CimInstance Win32_OperatingSystem | Select-Object Caption, Version, BuildNumber, OSArchitecture | Format-List | Out-String | Add-Content $OutFile

Add-Section 'Hardware summary (no serial numbers)'
Get-CimInstance Win32_Processor | Select-Object -First 1 Name | Format-List | Out-String | Add-Content $OutFile
$ram = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)
"RAM_GB: $ram" | Add-Content $OutFile
Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion, VideoModeDescription | Format-List | Out-String | Add-Content $OutFile

Add-Section 'Developer tools'
Add-CommandVersion git
Add-CommandVersion gh @('--version')
Add-CommandVersion rustc
Add-CommandVersion cargo
Add-CommandVersion cmake
Add-CommandVersion ninja
Add-CommandVersion python
Add-CommandVersion node
Add-CommandVersion npm
Add-CommandVersion java
Add-CommandVersion adb
Add-CommandVersion flutter
Add-CommandVersion qmake @('--version')

Add-Section 'Visual Studio installations'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
if (Test-Path $vswhere) {
  & $vswhere -all -products * -property installationVersion 2>&1 | Add-Content $OutFile
} else { 'vswhere not found' | Add-Content $OutFile }

Add-Section 'Android environment'
foreach ($v in 'ANDROID_HOME','ANDROID_SDK_ROOT','ANDROID_NDK_HOME') {
  $value = [Environment]::GetEnvironmentVariable($v)
  if ($value) { "$v is configured (path omitted)" | Add-Content $OutFile } else { "$v is not configured" | Add-Content $OutFile }
}
if (Get-Command adb -ErrorAction SilentlyContinue) {
  'ADB devices (serials hidden):' | Add-Content $OutFile
  (& adb devices 2>&1 | Select-Object -Skip 1 | ForEach-Object { if ($_ -match '\s+device$') { 'device connected' } elseif ($_ -match '\s+unauthorized$') { 'device connected but unauthorized' } }) | Add-Content $OutFile
}

Add-Section 'Git state (remote URL may identify repository; no credentials are queried)'
Push-Location $Root
try {
  (& git status --short --branch 2>&1 | Out-String).Trim() | Add-Content $OutFile
  (& git log -5 --oneline 2>&1 | Out-String).Trim() | Add-Content $OutFile
  $remote = & git remote get-url origin 2>$null
  if ($LASTEXITCODE -eq 0 -and $remote) { "origin: $remote" | Add-Content $OutFile } else { 'origin: NOT CONFIGURED' | Add-Content $OutFile }
} finally { Pop-Location }

Add-Section 'GitHub CLI authentication status (token values are never requested)'
if (Get-Command gh -ErrorAction SilentlyContinue) {
  (& gh auth status --hostname github.com 2>&1 | ForEach-Object { $_ -replace '(?i)(token\s+)[^\s]+','$1[REDACTED]' } | Out-String).Trim() | Add-Content $OutFile
} else { 'GitHub CLI unavailable' | Add-Content $OutFile }

Add-Section 'Mac / Xcode environment'
'Windows preflight cannot validate macOS/Xcode. Run the following on the Mac and append results:' | Add-Content $OutFile
' sw_vers; xcodebuild -version; xcrun --show-sdk-version; uname -m' | Add-Content $OutFile

Write-Host "Phase 2 preflight complete: $OutFile"
Write-Host 'This script only inspects the environment. It does not install software or change settings.'
