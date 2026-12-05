<#
.SYNOPSIS
    Check NexaDesk Gaming Host (Sunshine + LAN + Firewall) readiness.
#>
[CmdletBinding()]
param(
    [switch]$Json,
    [switch]$Quiet
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$sunInstall = Find-NexaDeskSunshine
$lan = Get-NexaDeskLanStatus
$checkIp = if ($lan.HasLan) { $lan.Primary.IPAddress } else { '127.0.0.1' }
$sunStatus = Get-NexaDeskSunshineStatus -CheckIp $checkIp

$issues = New-Object System.Collections.Generic.List[string]
$recommendations = New-Object System.Collections.Generic.List[string]

if (-not $sunInstall.Found) {
    $issues.Add('Sunshine executable was not found.')
}
if (-not $lan.HasLan) {
    $issues.Add('No active local Private IPv4 Wi-Fi or Ethernet connection detected.')
} else {
    if ($lan.Primary.NetworkProfile -eq 'Public') {
        $issues.Add("Active network '$($lan.Primary.NetworkName)' ($($lan.Primary.AdapterName)) is set to Public; Sunshine Private firewall rules require Private.")
        $recommendations.Add('Set your active Wi-Fi or Ethernet connection profile to Private in Windows Network Settings.')
    }
    if (-not $lan.HasPrivateFirewall) {
        $issues.Add('No Private Windows Firewall Allow rule detected for Sunshine.')
    }
    if ($lan.HasPublicFirewall) {
        $recommendations.Add('Unrestricted Public Sunshine firewall rules detected; prefer Private + LocalSubnet rules only.')
    }
    if ($lan.VpnWarning) {
        $recommendations.Add('Active VPN default route detected; ensure local LAN traffic bypasses VPN.')
    }
    if ($lan.HasDualUsbRndis) {
        $recommendations.Add('USB tethering (RNDIS) and Wi-Fi are both active; Moonlight may prefer USB RNDIS IP unless tested over Wi-Fi alone.')
    }
    if ($lan.PSObject.Properties['DualDefaultRoutesWarning'] -and $lan.DualDefaultRoutesWarning) {
        $recommendations.Add('Multiple competing IPv4 0.0.0.0/0 default routes detected (for example USB RNDIS + Wi-Fi); prefer one active client link during gaming to prevent Ping Timeout drops.')
    }
    if ($lan.WifiDetails -and $lan.WifiDetails.Band -match '2\.4' -and ([double]$lan.WifiDetails.LinkRateMbps -le 75)) {
        $recommendations.Add("Wi-Fi is 2.4 GHz ($($lan.WifiDetails.LinkRateMbps) Mbps PHY); keep Moonlight at 1080p, 8-10 Mbps, Balanced pacing, Audio FX ON, HDR OFF.")
    }
}

if (-not $sunStatus.Running) {
    $issues.Add('Sunshine host process is not currently running.')
} elseif (-not ($sunStatus.ExpectedPortsReady -and ($lan.HasLan -and $sunStatus.LanReachable))) {
    $issues.Add('Sunshine is running, but expected local TCP ports (47984, 47989, 48010) are not all reachable yet.')
}

$state = 'HOST READY'
$exitCode = 0
if (-not $sunInstall.Found) {
    $state = 'SUNSHINE STARTUP FAILED'
    $exitCode = 1
} elseif (-not $lan.HasLan) {
    $state = 'NETWORK UNAVAILABLE'
    $exitCode = 1
} elseif (-not $sunStatus.Running) {
    $state = 'SUNSHINE NOT RUNNING'
    $exitCode = 2
} elseif ($issues.Count -gt 0) {
    $state = 'CONNECTION NEEDS ATTENTION'
    $exitCode = 2
} elseif ($sunStatus.Running) {
    $state = 'HOST READY'
    $exitCode = 0
}

$result = [pscustomobject]@{
    State           = $state
    ExitCode        = $exitCode
    SunshineFound   = $sunInstall.Found
    SunshinePath    = $sunInstall.Path
    SunshineRunning = $sunStatus.Running
    SunshinePid     = $sunStatus.ProcessId
    SunshineCount   = $sunStatus.ProcessCount
    SunshineManaged = $sunStatus.IsManaged
    LocalIp         = if ($lan.HasLan) { $lan.Primary.IPAddress } else { $null }
    AdapterName     = if ($lan.HasLan) { $lan.Primary.AdapterName } else { $null }
    NetworkProfile  = if ($lan.HasLan) { $lan.Primary.NetworkProfile } else { $null }
    NetworkName     = if ($lan.HasLan) { $lan.Primary.NetworkName } else { $null }
    WifiDetails     = $lan.WifiDetails
    TcpPorts        = $sunStatus.TcpPorts
    UdpPorts        = $sunStatus.UdpPorts
    LanReachable    = $sunStatus.LanReachable
    Issues          = @($issues)
    Recommendations = @($recommendations)
}

if ($Json) {
    $result | ConvertTo-Json -Depth 5
    exit $exitCode
}

if (-not $Quiet) {
    Write-Host "NEXADESK GAMING CHECK : $($result.State)"
    Write-Host ("Sunshine Path         : {0}" -f ($result.SunshinePath -replace '^$','<not found>'))
    Write-Host ("Sunshine Process      : {0}" -f $(if ($result.SunshineRunning) { "Running (PID $($result.SunshinePid), Managed=$($result.SunshineManaged))" } else { 'Stopped' }))
    if ($result.LocalIp) {
        Write-Host "Local IP              : $($result.LocalIp)"
        Write-Host "Active Adapter        : $($result.AdapterName) ($($result.NetworkName) / $($result.NetworkProfile))"
    } else {
        Write-Host "Local IP              : <unavailable>"
    }
    Write-Host ("LAN Port 47989 Check  : {0}" -f $(if ($result.LanReachable) { 'Reachable' } else { 'Not Reachable' }))
    if ($result.Issues.Count -gt 0) {
        Write-Host 'Issues:'
        foreach ($i in $result.Issues) { Write-Host "  - $i" }
    }
    if ($result.Recommendations.Count -gt 0) {
        Write-Host 'Recommendations:'
        foreach ($r in $result.Recommendations) { Write-Host "  - $r" }
    }
}

exit $exitCode
