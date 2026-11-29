<#
.SYNOPSIS
    One-click launcher for the NexaDesk Gaming Host (Sunshine LAN).
#>
[CmdletBinding()]
param(
    [switch]$NoPause,
    [switch]$NoBrowser,
    [switch]$ForceBrowser,
    [int]$TimeoutSeconds = 45
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

function Wait-ExitPrompt {
    param([int]$Seconds = 12)
    if ($NoPause) { return }
    Write-Host ''
    Write-Host "Sunshine stays running in the background. Closing this window in $Seconds seconds (or press Enter now)..."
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
Write-Host '                 NEXADESK GAMING HOST                  '
Write-Host '======================================================='
Write-Host '[STATE] INITIALIZING'
Write-NexaDeskLog -Message 'Start-NexaDesk-Gaming invoked.'

$sunInstall = Find-NexaDeskSunshine
if (-not $sunInstall.Found) {
    Write-Host '[STATE] SUNSHINE STARTUP FAILED'
    Write-Host 'ERROR: Could not find Sunshine installation.'
    Write-Host 'Set NEXADESK_SUNSHINE_EXE or install Sunshine under <Drive>:\NexaDesk\Tools\Sunshine\...'
    Write-NexaDeskLog -Level 'ERROR' -Message 'Sunshine executable not found.'
    Show-NexaDeskBalloon -Title 'NexaDesk Gaming Host' -Text 'SUNSHINE STARTUP FAILED: Sunshine executable not found.' -Icon 'Error'
    Wait-ExitPrompt -Seconds 15
    exit 1
}

Write-Host '[STATE] CHECKING NETWORK'
$lan = Get-NexaDeskLanStatus
if (-not $lan.HasLan) {
    Write-Host '[STATE] NETWORK UNAVAILABLE'
    Write-Host 'ERROR: No active local Wi-Fi or Ethernet private IPv4 connection detected.'
    Write-Host 'Connect Windows PC and your Android phone to the same Wi-Fi network, then retry.'
    Write-NexaDeskLog -Level 'ERROR' -Message 'Network unavailable: no active private IPv4 LAN adapter.'
    Show-NexaDeskBalloon -Title 'NexaDesk Gaming Host' -Text 'NETWORK UNAVAILABLE: Connect to local Wi-Fi or Ethernet first.' -Icon 'Error'
    Wait-ExitPrompt -Seconds 15
    exit 1
}

$localIp = $lan.Primary.IPAddress
$existing = Get-NexaDeskSunshineStatus -CheckIp $localIp
$hostModeLabel = 'HOST READY'

if ($existing.Running) {
    Write-Host '[STATE] HOST ALREADY RUNNING'
    Write-Host ("Reusing existing Sunshine host (PID {0}) without interruption." -f $existing.ProcessId)
    Write-NexaDeskLog -Message ("Reused existing Sunshine instance PID={0} count={1}" -f $existing.ProcessId, $existing.ProcessCount)
    $hostModeLabel = 'HOST ALREADY RUNNING'
} else {
    Write-Host '[STATE] STARTING SUNSHINE'
    try {
        $proc = Start-Process -FilePath $sunInstall.Path -WorkingDirectory $sunInstall.Directory -PassThru
        $startUtc = ''
        try { $startUtc = $proc.StartTime.ToUniversalTime().ToString('o') } catch { }
        Save-NexaDeskManagedState -ProcessId $proc.Id -SunshineExe $sunInstall.Path -StartTimeUtc $startUtc
        Write-NexaDeskLog -Message ("Started managed Sunshine PID={0} path={1}" -f $proc.Id, $sunInstall.Path)
    } catch {
        Write-Host '[STATE] SUNSHINE STARTUP FAILED'
        Write-Host ("ERROR: Failed to launch Sunshine: {0}" -f $_.Exception.Message)
        Write-NexaDeskLog -Level 'ERROR' -Message ("Failed to launch Sunshine: {0}" -f $_.Exception.Message)
        Show-NexaDeskBalloon -Title 'NexaDesk Gaming Host' -Text 'SUNSHINE STARTUP FAILED: Could not start Sunshine.' -Icon 'Error'
        Wait-ExitPrompt -Seconds 15
        exit 1
    }
}

Write-Host '[STATE] CHECKING HOST PORTS'
$webCfg = Get-NexaDeskSunshineWebConfig -SunshineExePath $sunInstall.Path
$deadline = (Get-Date).AddSeconds($TimeoutSeconds)
$status = $null
while ((Get-Date) -lt $deadline) {
    $status = Get-NexaDeskSunshineStatus -CheckIp $localIp
    $webReady = Test-LocalTcpPort -Address '127.0.0.1' -Port $webCfg.WebPort -TimeoutMs 500
    if ($status.Running -and $status.ExpectedPortsReady -and $status.LanReachable -and $webReady) {
        break
    }
    Start-Sleep -Milliseconds 500
}
if (-not $status) {
    $status = Get-NexaDeskSunshineStatus -CheckIp $localIp
}

if (-not $status.Running) {
    Write-Host '[STATE] SUNSHINE STARTUP FAILED'
    Write-Host 'ERROR: Sunshine exited unexpectedly after startup.'
    Write-NexaDeskLog -Level 'ERROR' -Message 'Sunshine exited unexpectedly during port readiness poll.'
    Clear-NexaDeskManagedState
    Show-NexaDeskBalloon -Title 'NexaDesk Gaming Host' -Text 'SUNSHINE STARTUP FAILED: Process exited unexpectedly.' -Icon 'Error'
    Wait-ExitPrompt -Seconds 15
    exit 1
}

$needsAttention = @()
if ($lan.Primary.NetworkProfile -eq 'Public') {
    $needsAttention += "Network profile '$($lan.Primary.NetworkName)' is Public; switch it to Private so Moonlight can connect."
}
if (-not $lan.HasPrivateFirewall) {
    $needsAttention += 'Missing Private + LocalSubnet Windows Firewall Allow rule for Sunshine.'
}
if ($lan.HasPublicFirewall) {
    $needsAttention += 'Unrestricted Public Sunshine firewall rules detected; prefer Private + LocalSubnet rules only.'
}
if (-not ($status.ExpectedPortsReady -and $status.LanReachable)) {
    $needsAttention += "Local LAN reachability check on ${localIp}:47989 did not complete cleanly."
}
if ($lan.VpnWarning) {
    $needsAttention += 'VPN default route detected; disable VPN or enable LAN bypass if Moonlight cannot reach the PC.'
}

Write-Host ''
if ($needsAttention.Count -eq 0) {
    if ($hostModeLabel -eq 'HOST ALREADY RUNNING') {
        Write-Host '[STATE] HOST ALREADY RUNNING'
    } else {
        Write-Host '[STATE] HOST READY'
    }
    Write-Host ''
    Write-Host 'NEXADESK GAMING HOST: READY'
    $exitCode = 0
    $balloonTitle = 'NEXADESK GAMING HOST: READY'
    $balloonIcon = 'Info'
} else {
    Write-Host '[STATE] CONNECTION NEEDS ATTENTION'
    Write-Host ''
    Write-Host 'NEXADESK GAMING HOST: CONNECTION NEEDS ATTENTION'
    $exitCode = 2
    $balloonTitle = 'NexaDesk Host: Connection Needs Attention'
    $balloonIcon = 'Warning'
}

Write-Host "Local IP: $localIp"
Write-Host ("Status: Sunshine Running (PID {0})" -f $status.ProcessId)
Write-Host ("Network: Local LAN ({0} | {1})" -f $lan.Primary.AdapterName, $lan.Primary.NetworkProfile)
$udpLabel = if ($status.UdpPorts.Count -gt 0) { ($status.UdpPorts -join ',') } else { 'on-demand per stream' }
Write-Host ("Ports Ready: TCP [{0}] | UDP [{1}]" -f ($status.TcpPorts -join ','), $udpLabel)
Write-Host ''
Write-Host 'Open Moonlight on your Android phone and select your NexaDesk PC.'
Write-Host "Manual fallback IP in Moonlight (+ Add PC): $localIp"
Write-Host ("Sunshine Local Web UI: {0} (origin_web_ui_allowed={1})" -f $webCfg.WebUiUrl, $webCfg.OriginWebUiAllowed)

$webPortReady = Test-LocalTcpPort -Address '127.0.0.1' -Port $webCfg.WebPort -TimeoutMs 1000
if (-not $NoBrowser) {
    if ($webPortReady) {
        $browserRes = Open-NexaDeskSunshineWebUi -Url $webCfg.WebUiUrl -Force:$ForceBrowser
        Write-Host ("Browser Launch: {0}" -f $browserRes.Reason)
        Write-NexaDeskLog -Message ("Browser launch: {0}" -f $browserRes.Reason)
    } else {
        Write-Host ("Browser Launch: Skipped because local Web UI port {0} is not ready yet." -f $webCfg.WebPort)
        Write-NexaDeskLog -Level 'WARN' -Message ("Skipped browser launch: Web UI port {0} not ready." -f $webCfg.WebPort)
    }
}

if ($needsAttention.Count -gt 0) {
    Write-Host ''
    Write-Host 'Attention required:'
    foreach ($n in $needsAttention) { Write-Host "  ! $n" }
    Write-NexaDeskLog -Level 'WARN' -Message ("Needs attention: {0}" -f ($needsAttention -join ' ; '))
}

if ($lan.WifiDetails -and $lan.WifiDetails.Band -match '2\.4' -and ([double]$lan.WifiDetails.LinkRateMbps -le 75)) {
    Write-Host ''
    Write-Host ("Wi-Fi Note: 2.4 GHz ({0} Mbps link). Recommended Moonlight profile: 1080p, 8-10 Mbps, Balanced, Audio FX ON, HDR OFF." -f $lan.WifiDetails.LinkRateMbps)
}
if ($lan.HasDualUsbRndis) {
    Write-Host 'Note: USB RNDIS tethering is also connected; unplug USB tethering or pick your Wi-Fi IP if using Wi-Fi.'
}

$balloonText = "Local IP: $localIp`nStatus: Sunshine Running`nNetwork: Local LAN ($($lan.Primary.NetworkProfile))`nOpen Moonlight on Android and select your NexaDesk PC."
Write-NexaDeskLog -Message ("Startup check complete: exit=$exitCode ip=$localIp pid=$($status.ProcessId) profile=$($lan.Primary.NetworkProfile)")

if (-not $NoPause) {
    Show-NexaDeskBalloon -Title $balloonTitle -Text $balloonText -Icon $balloonIcon
}
Wait-ExitPrompt -Seconds 12
exit $exitCode
