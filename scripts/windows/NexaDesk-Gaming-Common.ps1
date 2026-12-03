# Shared helpers for NexaDesk One-Click Gaming Host launchers (PowerShell 5.1+)
Set-StrictMode -Version Latest

function Get-NexaDeskStateDir {
    $base = Join-Path $env:LOCALAPPDATA 'NexaDesk'
    $logs = Join-Path $base 'logs'
    if (-not (Test-Path $logs)) {
        New-Item -ItemType Directory -Path $logs -Force | Out-Null
    }
    return $base
}

function Write-NexaDeskLog {
    param(
        [Parameter(Mandatory = $true)][string]$Message,
        [ValidateSet('INFO', 'WARN', 'ERROR')][string]$Level = 'INFO'
    )
    try {
        $dir = Get-NexaDeskStateDir
        $logFile = Join-Path $dir 'logs\gaming-launcher.log'
        $ts = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss')
        Add-Content -Path $logFile -Value ("[$ts] [$Level] $Message") -Encoding UTF8
    } catch {
        # Logging failure must never break launcher control flow.
    }
}

function Get-NexaDeskStateFile {
    return (Join-Path (Get-NexaDeskStateDir) 'gaming-host-state.json')
}

function Get-NexaDeskManagedState {
    $file = Get-NexaDeskStateFile
    if (-not (Test-Path $file)) { return $null }
    try {
        return (Get-Content -Path $file -Raw -Encoding UTF8 | ConvertFrom-Json)
    } catch {
        return $null
    }
}

function Save-NexaDeskManagedState {
    param(
        [Parameter(Mandatory = $true)][int]$ProcessId,
        [Parameter(Mandatory = $true)][string]$SunshineExe,
        [string]$StartTimeUtc = ''
    )
    $file = Get-NexaDeskStateFile
    $payload = [ordered]@{
        managedPid    = $ProcessId
        sunshineExe   = $SunshineExe
        startTimeUtc  = $StartTimeUtc
        startedAtUtc  = (Get-Date).ToUniversalTime().ToString('o')
        managedBy     = 'NexaDesk-Gaming-Launcher'
    }
    $payload | ConvertTo-Json -Depth 3 | Set-Content -Path $file -Encoding UTF8
}

function Clear-NexaDeskManagedState {
    $file = Get-NexaDeskStateFile
    if (Test-Path $file) {
        Remove-Item -Path $file -Force -ErrorAction SilentlyContinue
    }
}

function Find-NexaDeskSunshine {
    $candidates = New-Object System.Collections.Generic.List[string]

    if ($env:NEXADESK_SUNSHINE_EXE) {
        $candidates.Add($env:NEXADESK_SUNSHINE_EXE)
    }

    $repoRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
    $repoToolMatches = Get-ChildItem -Path (Join-Path $repoRoot 'tools\Sunshine*\*\sunshine.exe') -File -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending
    foreach ($m in $repoToolMatches) { $candidates.Add($m.FullName) }

    # Dynamic fixed-drive scan for portable NexaDesk Sunshine layouts without hardcoded drive letters.
    $drives = [System.IO.DriveInfo]::GetDrives() | Where-Object { $_.DriveType -eq 'Fixed' -and $_.IsReady }
    $preferredDrive = ([System.IO.Path]::GetPathRoot($repoRoot)).TrimEnd('\')
    $orderedDrives = @(
        $drives | Where-Object { $_.Name.TrimEnd('\') -eq $preferredDrive }
        $drives | Where-Object { $_.Name.TrimEnd('\') -ne $preferredDrive }
    )
    foreach ($drv in $orderedDrives) {
        $rootPath = Join-Path $drv.Name 'NexaDesk\Tools\Sunshine'
        if (Test-Path $rootPath) {
            $found = Get-ChildItem -Path $rootPath -Filter 'sunshine.exe' -Recurse -File -ErrorAction SilentlyContinue |
                Sort-Object FullName -Descending
            foreach ($f in $found) { $candidates.Add($f.FullName) }
        }
    }

    if ($env:ProgramFiles) {
        $candidates.Add((Join-Path $env:ProgramFiles 'Sunshine\sunshine.exe'))
    }
    if (${env:ProgramFiles(x86)}) {
        $candidates.Add((Join-Path ${env:ProgramFiles(x86)} 'Sunshine\sunshine.exe'))
    }
    if ($env:LOCALAPPDATA) {
        $candidates.Add((Join-Path $env:LOCALAPPDATA 'Programs\Sunshine\sunshine.exe'))
    }

    $cmd = Get-Command 'sunshine.exe' -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source) {
        $candidates.Add($cmd.Source)
    }

    foreach ($c in ($candidates | Select-Object -Unique)) {
        if ($c -and (Test-Path $c -PathType Leaf)) {
            return [pscustomobject]@{
                Found     = $true
                Path      = (Resolve-Path $c).Path
                Directory = Split-Path (Resolve-Path $c).Path -Parent
            }
        }
    }

    return [pscustomobject]@{
        Found     = $false
        Path      = $null
        Directory = $null
    }
}

function Test-PrivateIPv4 {
    param([string]$Ip)
    if (-not $Ip) { return $false }
    if ($Ip -match '^10\.') { return $true }
    if ($Ip -match '^192\.168\.') { return $true }
    if ($Ip -match '^172\.(1[6-9]|2[0-9]|3[0-1])\.') { return $true }
    return $false
}

function Get-NexaDeskLanStatus {
    $adapters = Get-NetAdapter -ErrorAction SilentlyContinue |
        Where-Object {
            $_.Status -eq 'Up' -and
            $_.InterfaceDescription -notmatch 'Loopback|VirtualBox|VMware|Hyper-V|WSL|Tailscale|ZeroTier|WireGuard|TAP|TUN|Bluetooth|WAN Miniport'
        }

    $profiles = @{}
    foreach ($p in (Get-NetConnectionProfile -ErrorAction SilentlyContinue)) {
        $profiles[$p.InterfaceIndex] = $p
    }

    $ipRows = New-Object System.Collections.Generic.List[object]
    foreach ($ad in $adapters) {
        $addrs = Get-NetIPAddress -InterfaceIndex $ad.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue |
            Where-Object {
                $_.IPAddress -ne '127.0.0.1' -and
                $_.IPAddress -notmatch '^169\.254\.' -and
                (Test-PrivateIPv4 -Ip $_.IPAddress)
            }
        foreach ($a in $addrs) {
            $prof = if ($profiles.ContainsKey($ad.ifIndex)) { $profiles[$ad.ifIndex] } else { $null }
            $isRndis = ($ad.InterfaceDescription -match 'Remote NDIS|RNDIS')
            $isWifi = ($ad.Name -match 'Wi-Fi|WLAN' -or $ad.InterfaceDescription -match 'Wireless|Wi-Fi|802\.11')
            $priority = if ($isWifi) { 1 } elseif (-not $isRndis) { 2 } else { 3 }
            $ipRows.Add([pscustomobject]@{
                Priority       = $priority
                AdapterName    = $ad.Name
                Description    = $ad.InterfaceDescription
                IPAddress      = $a.IPAddress
                PrefixLength   = $a.PrefixLength
                LinkSpeed      = $ad.LinkSpeed
                NetworkName    = if ($prof) { $prof.Name } else { 'Unknown' }
                NetworkProfile = if ($prof) { [string]$prof.NetworkCategory } else { 'Unknown' }
                IsWifi         = $isWifi
                IsUsbRndis     = $isRndis
            })
        }
    }

    $ordered = $ipRows | Sort-Object Priority, AdapterName
    $primary = $ordered | Select-Object -First 1

    # Inspect Wi-Fi radio band / link details without printing credentials.
    $wifiDetails = $null
    try {
        $wlanOut = netsh wlan show interfaces 2>$null
        if ($wlanOut) {
            $ssid = ($wlanOut | Select-String '^\s*SSID\s*:\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value.Trim()
            $band = ($wlanOut | Select-String '^\s*Band\s*:\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value.Trim()
            $radio = ($wlanOut | Select-String '^\s*Radio type\s*:\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value.Trim()
            $rx = ($wlanOut | Select-String '^\s*Receive rate \(Mbps\)\s*:\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value.Trim()
            $signal = ($wlanOut | Select-String '^\s*Signal\s*:\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value.Trim()
            $wifiDetails = [pscustomobject]@{
                SSID        = $ssid
                Band        = $band
                RadioType   = $radio
                LinkRateMbps = $rx
                Signal      = $signal
            }
        }
    } catch { }

    # Detect active VPN default routes that could capture local or Internet paths unexpectedly.
    $vpnRoutes = @(Get-NetRoute -AddressFamily IPv4 -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue |
        Where-Object { $_.InterfaceAlias -match 'VPN|WireGuard|Tailscale|ZeroTier|TAP|TUN|Proton|Nord|Express|OpenVPN' })

    # Check Windows Firewall rules for Sunshine.
    $sunRules = @(Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object {
        $_.Enabled -eq 'True' -and $_.DisplayName -match 'Sunshine'
    })
    $hasPrivateRule = [bool]($sunRules | Where-Object { $_.Profile -match 'Private' -and $_.Action -eq 'Allow' })
    $hasPublicAllowRule = [bool]($sunRules | Where-Object { $_.Profile -match 'Public' -and $_.Action -eq 'Allow' })

    return [pscustomobject]@{
        HasLan             = [bool]($null -ne $primary)
        Primary            = $primary
        AllLanInterfaces   = @($ordered)
        WifiDetails        = $wifiDetails
        HasDualUsbRndis    = [bool](($ordered | Where-Object { $_.IsUsbRndis }) -and ($ordered | Where-Object { -not $_.IsUsbRndis }))
        VpnWarning         = [bool]($vpnRoutes.Count -gt 0)
        HasPrivateFirewall = $hasPrivateRule
        HasPublicFirewall  = $hasPublicAllowRule
    }
}

function Test-LocalTcpPort {
    param(
        [Parameter(Mandatory = $true)][string]$Address,
        [Parameter(Mandatory = $true)][int]$Port,
        [int]$TimeoutMs = 1500
    )
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $iar = $client.BeginConnect($Address, $Port, $null, $null)
        if (-not $iar.AsyncWaitHandle.WaitOne($TimeoutMs, $false)) {
            return $false
        }
        $client.EndConnect($iar)
        return $true
    } catch {
        return $false
    } finally {
        $client.Dispose()
    }
}

function Get-NexaDeskSunshineStatus {
    param([string]$CheckIp = '127.0.0.1')

    $procs = @(Get-Process -Name 'sunshine' -ErrorAction SilentlyContinue)
    $proc = $procs | Select-Object -First 1
    $managedState = Get-NexaDeskManagedState

    $isManaged = $false
    if ($proc -and $managedState -and ($proc.Id -eq [int]$managedState.managedPid)) {
        if (-not $managedState.startTimeUtc) {
            $isManaged = $true
        } else {
            try {
                $procStart = $proc.StartTime.ToUniversalTime()
                $recStart = [DateTime]::Parse($managedState.startTimeUtc).ToUniversalTime()
                if ([math]::Abs(($procStart - $recStart).TotalSeconds) -lt 3) {
                    $isManaged = $true
                }
            } catch {
                $isManaged = $true
            }
        }
    }

    $tcpPorts = @()
    $udpPorts = @()
    $lanPortReachable = $false
    $loopbackPortReachable = $false

    if ($proc) {
        $tcpPorts = @(Get-NetTCPConnection -OwningProcess $proc.Id -State Listen -ErrorAction SilentlyContinue |
            Select-Object -ExpandProperty LocalPort | Sort-Object -Unique)
        $udpPorts = @(Get-NetUDPEndpoint -OwningProcess $proc.Id -ErrorAction SilentlyContinue |
            Select-Object -ExpandProperty LocalPort | Sort-Object -Unique)
        $loopbackPortReachable = Test-LocalTcpPort -Address '127.0.0.1' -Port 47989 -TimeoutMs 1200
        if ($CheckIp -and $CheckIp -ne '127.0.0.1') {
            $lanPortReachable = Test-LocalTcpPort -Address $CheckIp -Port 47989 -TimeoutMs 1500
        }
    }

    $expectedTcpReady = (($tcpPorts -contains 47984) -and ($tcpPorts -contains 47989) -and ($tcpPorts -contains 48010))
    # UDP media ports 47998-48000 are bound dynamically only while a stream is active.
    $streamUdpActive = (($udpPorts -contains 47998) -and ($udpPorts -contains 47999) -and ($udpPorts -contains 48000))

    $procPath = $null
    if ($proc) {
        try { $procPath = $proc.Path } catch { }
    }

    return [pscustomobject]@{
        Running               = [bool]($null -ne $proc)
        ProcessCount          = $procs.Count
        ProcessId             = if ($proc) { $proc.Id } else { $null }
        ProcessPath           = $procPath
        IsManaged             = $isManaged
        TcpPorts              = $tcpPorts
        UdpPorts              = $udpPorts
        StreamUdpActive       = $streamUdpActive
        ExpectedPortsReady    = $expectedTcpReady
        LoopbackReachable     = $loopbackPortReachable
        LanReachable          = $lanPortReachable
    }
}

function Get-NexaDeskSunshineWebConfig {
    param([string]$SunshineExePath)

    $port = 47990
    $origin = 'pc'
    $virtualSink = $null
    $confPath = $null

    if ($SunshineExePath) {
        $dir = Split-Path $SunshineExePath -Parent
        $candidate = Join-Path $dir 'config\sunshine.conf'
        if (Test-Path $candidate -PathType Leaf) {
            $confPath = $candidate
            foreach ($line in (Get-Content -Path $candidate -ErrorAction SilentlyContinue)) {
                $t = $line.Trim()
                if (-not $t -or $t.StartsWith('#')) { continue }
                if ($t -match '^([^=]+)=(.*)$') {
                    $k = $matches[1].Trim()
                    $v = $matches[2].Trim()
                    if ($k -eq 'port' -and ($v -as [int])) {
                        $port = [int]$v
                    } elseif ($k -eq 'origin_web_ui_allowed' -and $v) {
                        $origin = $v
                    } elseif ($k -eq 'virtual_sink' -and $v) {
                        $virtualSink = $v
                    }
                }
            }
        }
    }

    # Security boundary: prefer localhost when origin_web_ui_allowed is 'pc'; never mutate config.
    $webUrl = "https://127.0.0.1:$port"
    return [pscustomobject]@{
        ConfigPath            = $confPath
        WebPort               = $port
        OriginWebUiAllowed    = $origin
        VirtualSink           = $virtualSink
        WebUiUrl              = $webUrl
    }
}

function Open-NexaDeskSunshineWebUi {
    param(
        [Parameter(Mandatory = $true)][string]$Url,
        [int]$DebounceSeconds = 20,
        [switch]$Force
    )

    if (-not ($Url -match '^https://(127\.0\.0\.1|localhost):\d+$')) {
        return [pscustomobject]@{
            Opened  = $false
            Skipped = $true
            Reason  = 'Refused non-localhost Web UI URL per local security policy.'
        }
    }

    $marker = Join-Path (Get-NexaDeskStateDir) 'last-webui-open.txt'
    if (-not $Force -and (Test-Path $marker -PathType Leaf)) {
        try {
            $lastRaw = (Get-Content -Path $marker -Raw -Encoding UTF8).Trim()
            if ($lastRaw) {
                $lastUtc = [DateTime]::Parse($lastRaw).ToUniversalTime()
                $ageSec = ((Get-Date).ToUniversalTime() - $lastUtc).TotalSeconds
                if ($ageSec -lt $DebounceSeconds) {
                    return [pscustomobject]@{
                        Opened  = $false
                        Skipped = $true
                        Reason  = "Skipped duplicate browser launch (opened $([int]$ageSec)s ago)."
                    }
                }
            }
        } catch { }
    }

    try {
        Start-Process $Url -ErrorAction Stop | Out-Null
        (Get-Date).ToUniversalTime().ToString('o') | Set-Content -Path $marker -Encoding UTF8
        return [pscustomobject]@{
            Opened  = $true
            Skipped = $false
            Reason  = "Opened Sunshine Web UI at $Url"
        }
    } catch {
        return [pscustomobject]@{
            Opened  = $false
            Skipped = $false
            Reason  = "Failed to launch browser: $($_.Exception.Message)"
        }
    }
}

function Show-NexaDeskBalloon {
    param(
        [Parameter(Mandatory = $true)][string]$Title,
        [Parameter(Mandatory = $true)][string]$Text,
        [ValidateSet('Info', 'Warning', 'Error')][string]$Icon = 'Info'
    )
    try {
        Add-Type -AssemblyName System.Windows.Forms -ErrorAction Stop
        Add-Type -AssemblyName System.Drawing -ErrorAction Stop
        $ni = New-Object System.Windows.Forms.NotifyIcon
        $ni.Icon = [System.Drawing.SystemIcons]::Information
        $ni.BalloonTipIcon = [System.Windows.Forms.ToolTipIcon]::$Icon
        $ni.BalloonTipTitle = $Title
        $ni.BalloonTipText = $Text
        $ni.Visible = $true
        $ni.ShowBalloonTip(5000)
        Start-Sleep -Milliseconds 3500
        $ni.Visible = $false
        $ni.Dispose()
    } catch {
        # Ignore UI notification failures in non-interactive sessions.
    }
}

function Resolve-NexaDeskAdbPath {
    $cmd = Get-Command adb -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = @()
    if ($env:ANDROID_HOME) { $candidates += (Join-Path $env:ANDROID_HOME 'platform-tools\adb.exe') }
    if ($env:ANDROID_SDK_ROOT) { $candidates += (Join-Path $env:ANDROID_SDK_ROOT 'platform-tools\adb.exe') }
    $candidates += 'D:\Android\Sdk\platform-tools\adb.exe'
    $candidates += (Join-Path $env:LOCALAPPDATA 'Android\Sdk\platform-tools\adb.exe')
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c -PathType Leaf)) { return $c }
    }
    return $null
}

function Invoke-NativeCapture {
    param(
        [Parameter(Mandatory = $true)][string]$ExePath,
        [string[]]$ArgList = @()
    )
    $prevPref = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $lines = @(& $ExePath @ArgList 2>&1 | ForEach-Object { [string]$_ })
        return [pscustomobject]@{
            ExitCode = $LASTEXITCODE
            Lines    = $lines
        }
    } finally {
        $ErrorActionPreference = $prevPref
    }
}

function Parse-AdbDevicesLines {
    param([string[]]$Lines)
    $rows = @()
    foreach ($line in $Lines) {
        $t = $line.Trim()
        if (-not $t -or $t.StartsWith('List of devices') -or $t.StartsWith('*')) { continue }
        $parts = $t -split '\s+'
        if ($parts.Count -ge 2) {
            $serial = $parts[0]
            $state = $parts[1]
            $modelMatch = [regex]::Match($t, 'model:(\S+)')
            $model = if ($modelMatch.Success) { $modelMatch.Groups[1].Value } else { '' }
            $rows += [pscustomobject]@{
                Serial     = $serial
                State      = $state
                Authorized = ($state -eq 'device')
                ModelHint  = $model
            }
        }
    }
    return $rows
}

function Resolve-NexaDeskAdbIpFromLines {
    param(
        [string[]]$DevicesOutput = @(),
        [string[]]$IpCommandOutput = @()
    )
    $authorized = @(Parse-AdbDevicesLines -Lines $DevicesOutput | Where-Object { $_.Authorized })
    if ($authorized.Count -eq 0) {
        return [pscustomobject]@{ ClientIp = ''; Source = 'none'; Serial = '' }
    }
    foreach ($dev in $authorized) {
        if ($dev.Serial -match '^(\d+\.\d+\.\d+\.\d+):\d+$') {
            $cand = $Matches[1]
            if ($cand -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $cand)) {
                return [pscustomobject]@{ ClientIp = $cand; Source = 'adb-wireless-autodiscovered'; Serial = $dev.Serial }
            }
        }
    }
    $targetSerial = $authorized[0].Serial
    foreach ($line in $IpCommandOutput) {
        if ($line -match 'inet\s+(\d+\.\d+\.\d+\.\d+)/') {
            $cand = $Matches[1]
            if ($cand -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $cand)) {
                return [pscustomobject]@{ ClientIp = $cand; Source = 'adb-wlan0-autodiscovered'; Serial = $targetSerial }
            }
        }
        if ($line -match '\bsrc\s+(\d+\.\d+\.\d+\.\d+)\b') {
            $cand = $Matches[1]
            if ($cand -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $cand)) {
                return [pscustomobject]@{ ClientIp = $cand; Source = 'adb-route-autodiscovered'; Serial = $targetSerial }
            }
        }
    }
    return [pscustomobject]@{ ClientIp = ''; Source = 'none'; Serial = $targetSerial }
}

function Get-NexaDeskAdbClientIp {
    param([string]$AdbExePath = '')
    $adb = if ($AdbExePath) { $AdbExePath } else { Resolve-NexaDeskAdbPath }
    if (-not $adb -or -not (Test-Path $adb -PathType Leaf)) {
        return [pscustomobject]@{ ClientIp = ''; Source = 'none'; Serial = '' }
    }
    $null = Invoke-NativeCapture -ExePath $adb -ArgList @('start-server')
    $devCap = Invoke-NativeCapture -ExePath $adb -ArgList @('devices', '-l')
    $first = Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devCap.Lines -IpCommandOutput @()
    if ($first.ClientIp) { return $first }
    if (-not $first.Serial) { return $first }

    $ipCap = Invoke-NativeCapture -ExePath $adb -ArgList @('-s', $first.Serial, 'shell', 'ip -4 addr show wlan0; ip -4 route get 1.1.1.1')
    return (Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devCap.Lines -IpCommandOutput $ipCap.Lines)
}

function New-NexaDeskStutterTracker {
    param([int]$CooldownSeconds = 30)
    return [pscustomobject]@{
        CooldownSeconds = $CooldownSeconds
        SustainedCauses = @('VRAM_PRESSURE', 'THERMAL_OR_POWER_THROTTLING', 'NVENC_UTIL_HIGH')
        LastEmittedUtc  = @{}
        Events          = (New-Object System.Collections.Generic.List[object])
        SuppressedCount = 0
    }
}

function Add-NexaDeskStutterWithCooldown {
    param(
        [Parameter(Mandatory = $true)]$Tracker,
        [Parameter(Mandatory = $true)][datetime]$Timestamp,
        [Parameter(Mandatory = $true)][string]$Cause,
        [Parameter(Mandatory = $true)][string]$Confidence,
        [Parameter(Mandatory = $true)][string]$Observed,
        [Parameter(Mandatory = $true)][string]$Recommendation,
        [switch]$Sustained
    )
    $utc = $Timestamp.ToUniversalTime()
    $isSustained = [bool]$Sustained -or ($Tracker.SustainedCauses -contains $Cause)
    $cooldownKey = "$Cause`:sustained"
    if ($isSustained -and $Tracker.LastEmittedUtc.ContainsKey($cooldownKey)) {
        $elapsed = ($utc - $Tracker.LastEmittedUtc[$cooldownKey]).TotalSeconds
        if ($elapsed -lt $Tracker.CooldownSeconds) {
            $Tracker.SuppressedCount++
            return $false
        }
    }
    if ($isSustained) {
        $Tracker.LastEmittedUtc[$cooldownKey] = $utc
    }
    $Tracker.Events.Add([ordered]@{
        timestampUtc   = $utc.ToString('o')
        cause          = $Cause
        confidence     = $Confidence
        observed       = $Observed
        recommendation = $Recommendation
    })
    return $true
}
