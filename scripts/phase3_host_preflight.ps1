# Read-only NexaDesk Phase 3 Windows host preflight.
# Does not install software, modify permissions, start services, or change firewall rules.
$ErrorActionPreference = 'Continue'
Write-Host '=== NexaDesk Phase 3 Windows Host Preflight (READ ONLY) ==='
Write-Host "Date: $(Get-Date -Format o)"
Write-Host "Computer: $env:COMPUTERNAME"
try {
  $os = Get-CimInstance Win32_OperatingSystem
  Write-Host "OS: $($os.Caption) | Version: $($os.Version) | Build: $($os.BuildNumber)"
  Write-Host "OS Architecture: $($os.OSArchitecture)"
} catch { Write-Warning "Could not read OS details: $_" }
try {
  $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
  Write-Host "CPU: $($cpu.Name)"
} catch { Write-Warning "Could not read CPU: $_" }
try {
  Get-CimInstance Win32_VideoController | ForEach-Object { Write-Host "GPU: $($_.Name) | Driver: $($_.DriverVersion)" }
} catch { Write-Warning "Could not read GPU: $_" }
foreach ($tool in @('git','gh','rustc','cargo','node','npm','cmake','ninja','ffmpeg')) {
  $cmd = Get-Command $tool -ErrorAction SilentlyContinue
  if ($cmd) { Write-Host "$tool`: $($cmd.Source)" } else { Write-Host "$tool`: NOT FOUND" }
}
try {
  $status = git status --short 2>&1
  Write-Host 'Git status:'
  $status | ForEach-Object { Write-Host "  $_" }
  Write-Host "Git branch: $(git branch --show-current 2>$null)"
  Write-Host "Git latest commit: $(git log -1 --oneline 2>$null)"
} catch { Write-Warning 'Git repository status unavailable.' }
try { gh auth status 2>&1 | ForEach-Object { Write-Host "GitHub auth: $_" } } catch { Write-Host 'GitHub CLI authentication not available.' }
Write-Host 'NOTE: This is an environment inventory only. It does not prove host engine compatibility.'
