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

    # Detect active VPN default routes that could capture local or Internet paths unexpectedly,
    # and detect competing 0.0.0.0/0 default routes (e.g. USB RNDIS + Wi-Fi metric 0 tie).
    $allDefaultRoutes = @(Get-NetRoute -AddressFamily IPv4 -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue)
    $vpnRoutes = @($allDefaultRoutes | Where-Object { $_.InterfaceAlias -match 'VPN|WireGuard|Tailscale|ZeroTier|TAP|TUN|Proton|Nord|Express|OpenVPN' })
    $lanDefaultRoutes = @($allDefaultRoutes | Where-Object { $_.InterfaceAlias -notmatch 'VPN|WireGuard|Tailscale|ZeroTier|TAP|TUN|Proton|Nord|Express|OpenVPN|Loopback' })

    # Check Windows Firewall rules for Sunshine.
    $sunRules = @(Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object {
        $_.Enabled -eq 'True' -and $_.DisplayName -match 'Sunshine'
    })
    $hasPrivateRule = [bool]($sunRules | Where-Object { $_.Profile -match 'Private' -and $_.Action -eq 'Allow' })
    $hasPublicAllowRule = [bool]($sunRules | Where-Object { $_.Profile -match 'Public' -and $_.Action -eq 'Allow' })

    return [pscustomobject]@{
        HasLan                   = [bool]($null -ne $primary)
        Primary                  = $primary
        AllLanInterfaces         = @($ordered)
        WifiDetails              = $wifiDetails
        HasEthernetAdapter       = [bool](Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.InterfaceDescription -match 'Ethernet|GbE|PCIe.*Network|LAN' -and $_.InterfaceDescription -notmatch 'Virtual|Loopback|WAN|Bluetooth|Remote NDIS' })
        EthernetUp               = [bool]($ordered | Where-Object { -not $_.IsWifi -and -not $_.IsUsbRndis })
        HasDualUsbRndis          = [bool](($ordered | Where-Object { $_.IsUsbRndis }) -and ($ordered | Where-Object { -not $_.IsUsbRndis }))
        DualDefaultRoutesWarning = [bool]($lanDefaultRoutes.Count -ge 2)
        VpnWarning               = [bool]($vpnRoutes.Count -gt 0)
        HasPrivateFirewall       = $hasPrivateRule
        HasPublicFirewall        = $hasPublicAllowRule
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
        [string[]]$IpCommandOutput = @(),
        [switch]$PreferRndis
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
    $currentIface = ''
    $rndisCandidate = ''
    $wlanCandidate = ''
    $genericCandidate = ''
    $routeCandidate = ''

    foreach ($line in $IpCommandOutput) {
        if ($line -match '^\d+:\s+([^:\s@]+)') {
            $currentIface = $Matches[1].Trim()
        }
        if ($line -match 'inet\s+(\d+\.\d+\.\d+\.\d+)/') {
            $cand = $Matches[1]
            if ($cand -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $cand)) {
                if ($currentIface -match '^(rndis|usb)' -or $line -match '\brndis\d*\b') {
                    if (-not $rndisCandidate) { $rndisCandidate = $cand }
                } elseif ($currentIface -match '^wlan') {
                    if (-not $wlanCandidate) { $wlanCandidate = $cand }
                } elseif (-not $genericCandidate) {
                    $genericCandidate = $cand
                }
            }
        }
        if ($line -match '\bsrc\s+(\d+\.\d+\.\d+\.\d+)\b') {
            $cand = $Matches[1]
            if ($cand -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $cand) -and -not $routeCandidate) {
                $routeCandidate = $cand
            }
        }
    }

    if ($PreferRndis -and $rndisCandidate) {
        return [pscustomobject]@{ ClientIp = $rndisCandidate; Source = 'adb-rndis-autodiscovered'; Serial = $targetSerial }
    }
    if ($wlanCandidate) {
        return [pscustomobject]@{ ClientIp = $wlanCandidate; Source = 'adb-wlan0-autodiscovered'; Serial = $targetSerial }
    }
    if ($genericCandidate) {
        return [pscustomobject]@{ ClientIp = $genericCandidate; Source = 'adb-wlan0-autodiscovered'; Serial = $targetSerial }
    }
    if ($rndisCandidate) {
        return [pscustomobject]@{ ClientIp = $rndisCandidate; Source = 'adb-rndis-autodiscovered'; Serial = $targetSerial }
    }
    if ($routeCandidate) {
        return [pscustomobject]@{ ClientIp = $routeCandidate; Source = 'adb-route-autodiscovered'; Serial = $targetSerial }
    }
    return [pscustomobject]@{ ClientIp = ''; Source = 'none'; Serial = $targetSerial }
}

function Test-NexaDeskAdbConnected {
    param([string]$AdbExePath = '')
    $adb = if ($AdbExePath) { $AdbExePath } else { Resolve-NexaDeskAdbPath }
    if (-not $adb -or -not (Test-Path $adb -PathType Leaf)) {
        return $false
    }
    try {
        $devCap = Invoke-NativeCapture -ExePath $adb -ArgList @('devices', '-l')
        $authorized = @(Parse-AdbDevicesLines -Lines $devCap.Lines | Where-Object { $_.Authorized })
        return ($authorized.Count -gt 0)
    } catch {
        return $false
    }
}

function Resolve-NexaDeskActiveTransport {
    param(
        $LanStatus = $null,
        [string]$ClientIp = ''
    )
    if ($null -eq $LanStatus) {
        return [pscustomobject]@{ AdapterName = ''; ConnectionType = 'Unknown'; EthernetStatus = 'NotChecked' }
    }
    $ethStatus = if ($LanStatus.EthernetUp) { 'Up' } elseif ($LanStatus.HasEthernetAdapter) { 'Disconnected' } else { 'NotPresent' }
    $selected = $LanStatus.Primary

    if ($ClientIp -and $ClientIp -ne '127.0.0.1' -and $LanStatus.AllLanInterfaces) {
        $clientOctets = $ClientIp.Split('.')
        if ($clientOctets.Count -eq 4) {
            $clientPrefix24 = "$($clientOctets[0]).$($clientOctets[1]).$($clientOctets[2])."
            foreach ($iface in @($LanStatus.AllLanInterfaces)) {
                if ($iface.IPAddress -and $iface.IPAddress.StartsWith($clientPrefix24)) {
                    $selected = $iface
                    break
                }
            }
        }
    }

    if (-not $selected) {
        return [pscustomobject]@{ AdapterName = ''; ConnectionType = 'Unknown'; EthernetStatus = $ethStatus }
    }
    $connType = if ($selected.IsUsbRndis) { 'USB-RNDIS' } elseif ($selected.IsWifi) { 'Wi-Fi' } else { 'Ethernet' }
    return [pscustomobject]@{
        AdapterName    = [string]$selected.Description
        ConnectionType = $connType
        EthernetStatus = $ethStatus
    }
}

function Get-NexaDeskAdbClientIp {
    param(
        [string]$AdbExePath = '',
        [switch]$PreferRndis
    )
    $adb = if ($AdbExePath) { $AdbExePath } else { Resolve-NexaDeskAdbPath }
    if (-not $adb -or -not (Test-Path $adb -PathType Leaf)) {
        return [pscustomobject]@{ ClientIp = ''; Source = 'none'; Serial = '' }
    }
    $null = Invoke-NativeCapture -ExePath $adb -ArgList @('start-server')
    $devCap = Invoke-NativeCapture -ExePath $adb -ArgList @('devices', '-l')
    $first = Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devCap.Lines -IpCommandOutput @() -PreferRndis:$PreferRndis
    if ($first.ClientIp) { return $first }
    if (-not $first.Serial) { return $first }

    $useRndisPref = [bool]$PreferRndis
    if (-not $useRndisPref) {
        try {
            $lan = Get-NexaDeskLanStatus
            if ($lan -and $lan.Primary -and $lan.Primary.IsUsbRndis) {
                $useRndisPref = $true
            }
        } catch { }
    }

    $ipCap = Invoke-NativeCapture -ExePath $adb -ArgList @('-s', $first.Serial, 'shell', 'ip -4 addr show rndis0; ip -4 addr show wlan0; ip -4 route get 1.1.1.1')
    return (Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devCap.Lines -IpCommandOutput $ipCap.Lines -PreferRndis:$useRndisPref)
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

# ==============================================================================
# Hardened Soak Telemetry Helpers (Phases B-F)
# ==============================================================================

$script:NexaDeskDefaultGameCandidates = @(
    'tlou-i', 'tlou-i-l', 'tlou-ii', 'rdr2', 'cyberpunk2077', 'eldenring',
    'witcher3', 'bg3', 'bg3_dx11', 'gta5', 'cs2', 'dota2', 're4',
    'helldivers2', 'b1-win64-shipping', 'gow', 'gowr', 'spider-man',
    'forzahorizon5', 'starfield', 'valorant-win64-shipping'
)

$script:NexaDeskGameIgnoreNames = @(
    'sunshine', 'powershell', 'pwsh', 'cmd', 'conhost', 'explorer', 'svchost',
    'system', 'idle', 'memory compression', 'antigravity', 'language_server',
    'code', 'chrome', 'msedge', 'firefox', 'steam', 'steamwebhelper',
    'epicgameslauncher', 'crashhandler', 'crashreporter', 'unitycrashhandler64'
)

function Test-NexaDeskSoakConfig {
    <#
    .SYNOPSIS
        Validates soak collector parameters cleanly before creating output folders.
    #>
    param(
        [int]$DurationMinutes = 30,
        [int]$DurationSeconds = 0,
        [int]$IntervalSeconds = 1,
        [string]$ClientIp = ''
    )
    if ($IntervalSeconds -lt 1 -or $IntervalSeconds -gt 300) {
        throw [System.ArgumentOutOfRangeException]::new('IntervalSeconds', "IntervalSeconds must be between 1 and 300 (got $IntervalSeconds).")
    }
    if ($DurationMinutes -lt 0) {
        throw [System.ArgumentOutOfRangeException]::new('DurationMinutes', "DurationMinutes cannot be negative (got $DurationMinutes).")
    }
    if ($DurationSeconds -lt 0) {
        throw [System.ArgumentOutOfRangeException]::new('DurationSeconds', "DurationSeconds cannot be negative (got $DurationSeconds).")
    }
    if ($DurationMinutes -eq 0 -and $DurationSeconds -eq 0) {
        throw [System.ArgumentException]::new('Either DurationMinutes or DurationSeconds must be greater than zero.')
    }
    if ($ClientIp) {
        if ($ClientIp -eq '127.0.0.1' -or -not (Test-PrivateIPv4 -Ip $ClientIp)) {
            throw [System.ArgumentException]::new("Invalid ClientIp '$ClientIp': supply a valid RFC1918 private LAN IPv4 address.")
        }
    }
    return $true
}

function New-NexaDeskSampleScheduler {
    <#
    .SYNOPSIS
        Creates a monotonic-clock sample scheduler that prevents double-sampling and cumulative drift.
    #>
    param(
        [int]$IntervalSeconds = 1,
        [datetime]$AnchorUtc = [datetime]::UtcNow,
        [scriptblock]$ClockMsProvider = $null
    )
    if ($IntervalSeconds -lt 1) {
        throw [System.ArgumentOutOfRangeException]::new('IntervalSeconds', 'IntervalSeconds must be >= 1.')
    }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    return [pscustomobject]@{
        IntervalSeconds   = $IntervalSeconds
        IntervalMs        = [double]($IntervalSeconds * 1000.0)
        AnchorUtc         = $AnchorUtc.ToUniversalTime()
        Stopwatch         = $sw
        ClockMsProvider   = $ClockMsProvider
        SequenceNumber    = 0
        LastSlotIndex     = -1L
        MissedIntervals   = 0L
        MaxDelayMs        = 0.0
    }
}

function Get-NexaDeskSchedulerNowMs {
    param([Parameter(Mandatory = $true)]$Scheduler)
    if ($null -ne $Scheduler.ClockMsProvider) {
        return [double](& $Scheduler.ClockMsProvider)
    }
    return [double]$Scheduler.Stopwatch.Elapsed.TotalMilliseconds
}

function Step-NexaDeskSampleScheduler {
    <#
    .SYNOPSIS
        Advances the monotonic scheduler for the current sample and computes the exact sleep until the next future slot.
    #>
    param(
        [Parameter(Mandatory = $true)]$Scheduler,
        [double]$ObservedNowMs = -1.0
    )
    $nowMs = if ($ObservedNowMs -ge 0.0) { $ObservedNowMs } else { Get-NexaDeskSchedulerNowMs -Scheduler $Scheduler }
    $intervalMs = $Scheduler.IntervalMs
    $slotIndex = [long][math]::Floor($nowMs / $intervalMs)
    if ($Scheduler.LastSlotIndex -ge 0 -and $slotIndex -le $Scheduler.LastSlotIndex) {
        # Guarantee strictly unique scheduled slots even if woken early.
        $slotIndex = $Scheduler.LastSlotIndex + 1L
    }

    $missedNow = 0L
    if ($Scheduler.LastSlotIndex -ge 0 -and ($slotIndex - $Scheduler.LastSlotIndex) -gt 1) {
        $missedNow = ($slotIndex - $Scheduler.LastSlotIndex) - 1L
        $Scheduler.MissedIntervals += $missedNow
    }

    $scheduledMs = [double]$slotIndex * $intervalMs
    $delayMs = [math]::Round([math]::Max(0.0, ($nowMs - $scheduledMs)), 1)
    if ($delayMs -gt $Scheduler.MaxDelayMs) {
        $Scheduler.MaxDelayMs = $delayMs
    }

    $seq = $Scheduler.SequenceNumber
    $Scheduler.SequenceNumber = $seq + 1
    $Scheduler.LastSlotIndex = $slotIndex

    $scheduledTimestampUtc = $Scheduler.AnchorUtc.AddMilliseconds($scheduledMs).ToString('o')
    $nextTargetMs = [double]($slotIndex + 1L) * $intervalMs
    $sleepMs = [int][math]::Max(0.0, ($nextTargetMs - $nowMs))

    return [pscustomobject]@{
        SequenceNumber        = $seq
        SlotIndex             = $slotIndex
        ScheduledOffsetSec    = [math]::Round(($scheduledMs / 1000.0), 1)
        ActualElapsedSec      = [math]::Round(($nowMs / 1000.0), 1)
        ScheduledTimestampUtc = $scheduledTimestampUtc
        SchedulingDelayMs     = $delayMs
        MissedIntervalsDelta  = $missedNow
        RecommendedSleepMs    = $sleepMs
    }
}

function Format-NexaDeskCsvField {
    <#
    .SYNOPSIS
        Formats a scalar value cleanly according to RFC 4180 CSV escaping.
    #>
    param($Value)
    if ($null -eq $Value) { return '' }
    $s = [string]$Value
    if ($s.Contains('"') -or $s.Contains(',') -or $s.Contains("`n") -or $s.Contains("`r")) {
        return ('"' + $s.Replace('"', '""') + '"')
    }
    return $s
}

function New-NexaDeskSafeCsvWriter {
    <#
    .SYNOPSIS
        Initializes a concurrent-read-safe UTF-8 CSV writer with bounded lock retry and zero silent sample loss.
    #>
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Headers,
        [int]$MaxRetries = 5,
        [int]$RetryDelayMs = 40
    )
    $parent = Split-Path -Parent $Path
    if ($parent -and -not (Test-Path $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $writer = [pscustomobject]@{
        Path           = $Path
        HeaderLine     = ($Headers -join ',')
        MaxRetries     = $MaxRetries
        RetryDelayMs   = $RetryDelayMs
        AttemptCount   = 0
        RetryCount     = 0
        FailureCount   = 0
        SuccessCount   = 0
        PendingLines   = (New-Object System.Collections.Generic.List[string])
        Errors         = (New-Object System.Collections.Generic.List[string])
        Encoding       = [System.Text.UTF8Encoding]::new($false)
        OpenStreamOverride = $null
    }
    if (-not (Test-Path $Path -PathType Leaf) -or ((Get-Item $Path).Length -eq 0)) {
        Write-NexaDeskCsvRawLines -Writer $writer -Lines @($writer.HeaderLine) -IsHeader | Out-Null
    }
    return $writer
}

function Write-NexaDeskCsvRawLines {
    param(
        [Parameter(Mandatory = $true)]$Writer,
        [Parameter(Mandatory = $true)][string[]]$Lines,
        [switch]$IsHeader
    )
    $attempts = 0
    while ($attempts -le $Writer.MaxRetries) {
        if (-not $IsHeader) { $Writer.AttemptCount++ }
        $fs = $null
        $sw = $null
        try {
            if ($null -ne $Writer.OpenStreamOverride) {
                $fs = & $Writer.OpenStreamOverride $Writer.Path $attempts
            } else {
                $fs = [System.IO.File]::Open($Writer.Path, [System.IO.FileMode]::Append, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)
            }
            $sw = New-Object System.IO.StreamWriter($fs, $Writer.Encoding)
            foreach ($line in $Lines) {
                $sw.WriteLine($line)
            }
            $sw.Flush()
            $fs.Flush()
            if (-not $IsHeader) { $Writer.SuccessCount += $Lines.Count }
            return $true
        } catch [System.IO.IOException] {
            if ($attempts -lt $Writer.MaxRetries) {
                $Writer.RetryCount++
                $attempts++
                if ($Writer.RetryDelayMs -gt 0) { Start-Sleep -Milliseconds $Writer.RetryDelayMs }
            } else {
                if (-not $IsHeader) {
                    $Writer.FailureCount += $Lines.Count
                    foreach ($line in $Lines) { $Writer.PendingLines.Add($line) }
                    $Writer.Errors.Add("IOException after $($Writer.MaxRetries) retries: $($_.Exception.Message)")
                } else {
                    throw
                }
                return $false
            }
        } catch {
            if (-not $IsHeader) {
                $Writer.FailureCount += $Lines.Count
                foreach ($line in $Lines) { $Writer.PendingLines.Add($line) }
                $Writer.Errors.Add("Write error: $($_.Exception.Message)")
                return $false
            }
            throw
        } finally {
            if ($sw) { try { $sw.Dispose() } catch { } }
            elseif ($fs) { try { $fs.Dispose() } catch { } }
        }
    }
    return $false
}

function Write-NexaDeskCsvLineSafe {
    <#
    .SYNOPSIS
        Writes a single CSV line and flushes any previously buffered lines from transient lock conflicts.
    #>
    param(
        [Parameter(Mandatory = $true)]$Writer,
        [Parameter(Mandatory = $true)][string]$Line
    )
    $batch = New-Object System.Collections.Generic.List[string]
    if ($Writer.PendingLines.Count -gt 0) {
        foreach ($p in $Writer.PendingLines) { $batch.Add($p) }
    }
    $batch.Add($Line)
    $ok = Write-NexaDeskCsvRawLines -Writer $Writer -Lines ($batch.ToArray())
    if ($ok) {
        $Writer.PendingLines.Clear()
    }
    return $ok
}

function Resolve-NexaDeskControllersFromDevices {
    <#
    .SYNOPSIS
        Classifies physical and virtual game controllers cleanly while rejecting unrelated HID/system devices.
    #>
    param([object[]]$Devices = @())

    $controllers = New-Object System.Collections.Generic.List[object]
    $busDevices = New-Object System.Collections.Generic.List[object]
    $seenKeys = New-Object 'System.Collections.Generic.HashSet[string]'

    foreach ($d in $Devices) {
        if ($null -eq $d) { continue }
        $cls = if ($d.PSObject.Properties['Class']) { [string]$d.Class } else { '' }
        $name = if ($d.PSObject.Properties['FriendlyName']) { [string]$d.FriendlyName } elseif ($d.PSObject.Properties['Name']) { [string]$d.Name } else { '' }
        $status = if ($d.PSObject.Properties['Status']) { [string]$d.Status } else { 'Unknown' }
        $inst = if ($d.PSObject.Properties['InstanceId']) { [string]$d.InstanceId } elseif ($d.PSObject.Properties['HardwareId']) { [string]$d.HardwareId } else { '' }
        if (-not $name -and -not $inst) { continue }

        if ($name -match 'Nefarius Virtual Gamepad Emulation Bus|ViGEm Bus|VIIPER') {
            $busDevices.Add([pscustomobject]@{
                Name            = $name
                Class           = $cls
                HardwareId      = $inst
                Connected       = ($status -eq 'OK')
                Status          = $status
                DetectionSource = "PnP:$cls"
            })
            continue
        }

        # Reject unrelated audio, storage, USB hub, keyboard/mouse, or generic system controller devices.
        if ($name -match 'Audio Controller|Storage Spaces|NVM Express|Host Controller|Ethernet|GbE|Interrupt controller|DMA controller|system controller|Consumer Control|Keyboard|Mouse|Touchpad|Root Hub') {
            continue
        }

        $isKnownClass = ($cls -in @('XnaComposite', 'Xbox360Peripherals', 'HIDClass', 'Bluetooth', 'System'))
        if (-not $isKnownClass) { continue }

        $isXboxComposite = ($cls -in @('XnaComposite', 'Xbox360Peripherals') -or $name -match 'Xbox\s*(360|One|Wireless)?\s*Controller|XINPUT')
        $isHidGamepad = ($cls -in @('HIDClass', 'Bluetooth') -and ($name -match 'game controller|Gamepad|DualSense|DualShock|Pro Controller|Joystick' -or $inst -match 'VID_045E&PID_028E|VID_045E&PID_02FF|VID_054C&PID_0CE6|VID_054C&PID_09CC'))
        if (-not ($isXboxComposite -or $isHidGamepad)) { continue }

        # Avoid double-counting the HID child of an already-seen XnaComposite USB Xbox 360 device.
        $dedupKey = "$cls|$inst|$name"
        if (-not $seenKeys.Add($dedupKey)) { continue }

        $ctrlType = if ($cls -eq 'XnaComposite' -or $name -match 'Xbox 360 Controller') {
            'Xbox360Controller'
        } elseif ($cls -eq 'Bluetooth') {
            'BluetoothGamepad'
        } else {
            'HidGamepad'
        }

        $controllers.Add([pscustomobject]@{
            Name            = $name
            Class           = $cls
            HardwareId      = $inst
            Present         = $true
            Connected       = ($status -eq 'OK')
            Status          = $status
            ControllerType  = $ctrlType
            DetectionSource = "PnP:$cls"
        })
    }

    # Prefer composite controller devices cleanly if both XnaComposite and child HIDClass nodes exist for VID_045E&PID_028E.
    $ctrlArray = $controllers.ToArray()
    $busArray = $busDevices.ToArray()
    $hasXna = @($ctrlArray | Where-Object { $_.Class -in @('XnaComposite', 'Xbox360Peripherals') }).Count
    $effectiveControllers = if ($hasXna -gt 0) {
        @($ctrlArray | Where-Object { -not ($_.Class -eq 'HIDClass' -and $_.HardwareId -match 'VID_045E&PID_028E') })
    } else {
        $ctrlArray
    }

    $connectedCount = @($effectiveControllers | Where-Object { $_.Connected }).Count
    return [pscustomobject]@{
        PresentCount    = @($effectiveControllers).Count
        ConnectedCount  = $connectedCount
        Controllers     = @($effectiveControllers)
        BusDevices      = @($busArray)
    }
}

function Get-NexaDeskControllers {
    <#
    .SYNOPSIS
        Enumerates live Windows physical and virtual game controllers via PnP classes.
    #>
    param([scriptblock]$DeviceEnumerator = $null)
    $rawDevices = if ($null -ne $DeviceEnumerator) {
        & $DeviceEnumerator
    } else {
        Get-PnpDevice -Class 'XnaComposite', 'Xbox360Peripherals', 'HIDClass', 'System', 'Bluetooth' -ErrorAction SilentlyContinue
    }
    return (Resolve-NexaDeskControllersFromDevices -Devices @($rawDevices))
}

function Resolve-NexaDeskGameProcessStatus {
    <#
    .SYNOPSIS
        Detects active game process state via explicit parameter or configurable multi-game auto-discovery.
    #>
    param(
        [object[]]$Processes = @(),
        [string]$ExplicitGameProcess = '',
        [string[]]$Candidates = $script:NexaDeskDefaultGameCandidates
    )

    $explicitList = @()
    if ($ExplicitGameProcess) {
        $explicitList = @($ExplicitGameProcess.Split(',') | ForEach-Object { ($_.Trim() -replace '\.exe$', '').ToLowerInvariant() } | Where-Object { $_ })
    }
    $candSet = @($Candidates | ForEach-Object { ($_.Trim() -replace '\.exe$', '').ToLowerInvariant() } | Where-Object { $_ })
    $ignoreSet = @($script:NexaDeskGameIgnoreNames)

    $matched = $null
    $mode = 'None'

    $procRows = foreach ($p in $Processes) {
        if ($null -eq $p) { continue }
        $rawName = if ($p.PSObject.Properties['ProcessName']) { [string]$p.ProcessName } elseif ($p.PSObject.Properties['Name']) { [string]$p.Name } else { '' }
        if (-not $rawName) { continue }
        $norm = ($rawName.Trim() -replace '\.exe$', '').ToLowerInvariant()
        $path = ''
        if ($p.PSObject.Properties['Path'] -and $p.Path) { $path = [string]$p.Path }
        $wsMb = 0.0
        if ($p.PSObject.Properties['WorkingSet64'] -and $null -ne $p.WorkingSet64) {
            $wsMb = [math]::Round(([double]$p.WorkingSet64 / 1MB), 1)
        } elseif ($p.PSObject.Properties['MemoryMb'] -and $null -ne $p.MemoryMb) {
            $wsMb = [math]::Round([double]$p.MemoryMb, 1)
        }
        $procId = if ($p.PSObject.Properties['Id'] -and $null -ne $p.Id) { [int]$p.Id } else { 0 }
        [pscustomobject]@{
            RawName  = $rawName
            NormName = $norm
            Id       = $procId
            Path     = $path
            MemoryMb = $wsMb
        }
    }

    if ($explicitList.Count -gt 0) {
        $matched = $procRows | Where-Object { $explicitList -contains $_.NormName } | Sort-Object MemoryMb -Descending | Select-Object -First 1
        if ($matched) { $mode = 'Explicit' }
    } else {
        $matched = $procRows | Where-Object { $candSet -contains $_.NormName } | Sort-Object MemoryMb -Descending | Select-Object -First 1
        if ($matched) {
            $mode = 'AutoCandidate'
        } else {
            $matched = $procRows | Where-Object {
                ($ignoreSet -notcontains $_.NormName) -and
                $_.Path -match '\\(Steam\\steamapps\\common|Epic Games|Games|XboxGames|GOG Galaxy\\Games)\\' -and
                $_.Path -notmatch '(launcher|redist|unins|setup|crash|overlay|updater)'
            } | Sort-Object MemoryMb -Descending | Select-Object -First 1
            if ($matched) { $mode = 'AutoGamePath' }
        }
    }

    if ($matched) {
        return [pscustomobject]@{
            GameAlive        = $true
            ProcessName      = $matched.RawName
            ProcessId        = $matched.Id
            MemoryMb         = $matched.MemoryMb
            ExecutablePath   = $matched.Path
            DetectionMode    = $mode
        }
    }

    return [pscustomobject]@{
        GameAlive        = $false
        ProcessName      = ''
        ProcessId        = $null
        MemoryMb         = $null
        ExecutablePath   = ''
        DetectionMode    = 'None'
    }
}

function Update-NexaDeskGameLifecycle {
    <#
    .SYNOPSIS
        Tracks game process start, running, exit, and PID restart transitions cleanly.
    #>
    param(
        [Parameter(Mandatory = $true)]$State,
        [Parameter(Mandatory = $true)]$GameStatus,
        [datetime]$Timestamp = [datetime]::UtcNow
    )
    $utc = $Timestamp.ToUniversalTime().ToString('o')
    $prevAlive = [bool]$State.IsAlive
    $prevPid = $State.LastPid
    $transition = $null

    if (-not $prevAlive -and $GameStatus.GameAlive) {
        $transition = 'Started'
    } elseif ($prevAlive -and -not $GameStatus.GameAlive) {
        $transition = 'Exited'
    } elseif ($prevAlive -and $GameStatus.GameAlive -and $null -ne $prevPid -and $GameStatus.ProcessId -ne $prevPid) {
        $transition = 'Restarted'
    }

    if ($transition) {
        $State.Transitions.Add([ordered]@{
            timestampUtc = $utc
            event        = $transition
            processName  = $GameStatus.ProcessName
            processId    = $GameStatus.ProcessId
            previousPid  = $prevPid
        })
    }

    $State.IsAlive = [bool]$GameStatus.GameAlive
    $State.LastPid = $GameStatus.ProcessId
    $State.LastName = $GameStatus.ProcessName
    return $transition
}

function New-NexaDeskClientTelemetryState {
    <#
    .SYNOPSIS
        Returns an honest Moonlight/Android telemetry block without ever fabricating zeros.
    #>
    param(
        [bool]$AdbConnected = $false,
        [string]$Reason = 'ADB_NOT_CONNECTED'
    )
    return [ordered]@{
        status            = if ($AdbConnected) { 'OVERLAY_CAPTURE_UNAVAILABLE' } else { 'UNAVAILABLE' }
        reason            = $Reason
        avg_fps           = $null
        decode_latency_ms = $null
        frame_drops       = $null
        skin_temp_c       = $null
        adb_connected     = $AdbConnected
    }
}

function New-NexaDeskDiagnosticRecord {
    <#
    .SYNOPSIS
        Creates a structured diagnostic finding using the 8 canonical categories and epistemic status.
    #>
    param(
        [Parameter(Mandatory = $true)]
        [ValidateSet('NVENC_TIMEOUT', 'VRAM_PRESSURE', 'NETWORK_JITTER', 'NETWORK_TIMEOUT', 'SUNSHINE_PROCESS_FAILURE', 'GPU_RESOURCE_PRESSURE', 'COLLECTION_GAP', 'UNKNOWN')]
        [string]$Cause,
        [Parameter(Mandatory = $true)][datetime]$Timestamp,
        [ValidateSet('HIGH', 'MEDIUM', 'LOW')][string]$Confidence = 'MEDIUM',
        [ValidateSet('MEASURED', 'INFERRED', 'SUSPECTED')][string]$EpistemicStatus = 'MEASURED',
        [Parameter(Mandatory = $true)][string]$Evidence,
        $SupportingTelemetry = @{},
        [string]$Recommendation = ''
    )
    return [ordered]@{
        cause                = $Cause
        timestamp_utc        = $Timestamp.ToUniversalTime().ToString('o')
        confidence           = $Confidence
        epistemic_status     = $EpistemicStatus
        evidence             = $Evidence
        supporting_telemetry = $SupportingTelemetry
        recommendation       = $Recommendation
    }
}

function Resolve-NexaDeskDiagnosticEvents {
    <#
    .SYNOPSIS
        Classifies session telemetry into the 8 canonical NexaDesk diagnostic categories without assuming causation from correlation.
    #>
    param(
        [object[]]$Samples = @(),
        [datetime]$ReferenceTimestamp = [datetime]::UtcNow
    )
    $events = New-Object System.Collections.Generic.List[object]
    if (-not $Samples -or $Samples.Count -eq 0) {
        $events.Add((New-NexaDeskDiagnosticRecord -Cause 'UNKNOWN' -Timestamp $ReferenceTimestamp -Confidence 'LOW' -EpistemicStatus 'SUSPECTED' `
            -Evidence 'insufficient_samples=0' -SupportingTelemetry @{ sampleCount = 0 } `
            -Recommendation 'Collect at least one active soak sample before diagnosing root cause.'))
        return ,($events.ToArray())
    }

    $tracker = New-NexaDeskStutterTracker -CooldownSeconds 30
    foreach ($s in $Samples) {
        $ts = try { [datetime]::Parse([string]$s.timestamp_utc).ToUniversalTime() } catch { $ReferenceTimestamp }
        $vramPct = if ($s.PSObject.Properties['vram_pressure_pct'] -and $s.vram_pressure_pct -ne '') { [double]$s.vram_pressure_pct } else { $null }
        $gpuUtil = if ($s.PSObject.Properties['gpu_util_pct'] -and $s.gpu_util_pct -ne '') { [double]$s.gpu_util_pct } else { $null }
        $nvDelta = if ($s.PSObject.Properties['nvenc_timeouts_delta'] -and $s.nvenc_timeouts_delta -ne '') { [int]$s.nvenc_timeouts_delta } else { 0 }
        $rtt = if ($s.PSObject.Properties['client_rtt_ms'] -and $s.client_rtt_ms -ne '') { [double]$s.client_rtt_ms } else { $null }
        $gapMs = if ($s.PSObject.Properties['sample_gap_ms'] -and $s.sample_gap_ms -ne '') { [double]$s.sample_gap_ms } else { 0.0 }
        $sunPid = if ($s.PSObject.Properties['sunshine_pid'] -and $s.sunshine_pid -ne '') { $s.sunshine_pid } else { $null }
        $hdr4125 = if ($s.PSObject.Properties['hdr_4125_delta'] -and $s.hdr_4125_delta -ne '') { [int]$s.hdr_4125_delta } else { 0 }

        if ($nvDelta -gt 0) {
            $epistemic = if ($hdr4125 -gt 0 -or ($null -ne $vramPct -and $vramPct -ge 88.0)) { 'INFERRED' } else { 'MEASURED' }
            $events.Add((New-NexaDeskDiagnosticRecord -Cause 'NVENC_TIMEOUT' -Timestamp $ts -Confidence 'HIGH' -EpistemicStatus $epistemic `
                -Evidence "nvenc_timeouts_delta=$nvDelta (AutoHDR4125=$hdr4125, vram_pct=$vramPct)" `
                -SupportingTelemetry @{ nvencTimeoutsDelta = $nvDelta; hdr4125Delta = $hdr4125; vramPct = $vramPct } `
                -Recommendation 'Evaluate single-pass NVENC profile and disable per-game Auto HDR only via A/B test approval.'))
        }
        if (-not $sunPid) {
            if (Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp $ts -Cause 'SUNSHINE_PROCESS_FAILURE' -Confidence 'HIGH' -Observed 'sunshine_pid=missing' -Recommendation 'Inspect Sunshine process crash/stderr logs.' -Sustained) {
                $events.Add((New-NexaDeskDiagnosticRecord -Cause 'SUNSHINE_PROCESS_FAILURE' -Timestamp $ts -Confidence 'HIGH' -EpistemicStatus 'MEASURED' `
                    -Evidence 'sunshine_pid missing during sample' -SupportingTelemetry @{ sunshinePid = $null } `
                    -Recommendation 'Check Sunshine stderr/stdout logs and port listeners.'))
            }
        }
        if ($null -ne $vramPct -and $vramPct -ge 88.0) {
            if (Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp $ts -Cause 'VRAM_PRESSURE' -Confidence 'HIGH' -Observed "vram_pressure_pct=$vramPct%" -Recommendation 'Reduce game textures/resolution to keep 4 GB GTX 1650 VRAM < 85%.' -Sustained) {
                $events.Add((New-NexaDeskDiagnosticRecord -Cause 'VRAM_PRESSURE' -Timestamp $ts -Confidence 'HIGH' -EpistemicStatus 'MEASURED' `
                    -Evidence "vram_pressure_pct=$vramPct%" -SupportingTelemetry @{ vramPct = $vramPct } `
                    -Recommendation 'Lower texture quality or resolution to free VRAM headroom.'))
            }
        }
        if ($null -ne $gpuUtil -and $gpuUtil -ge 97.0) {
            if (Add-NexaDeskStutterWithCooldown -Tracker $tracker -Timestamp $ts -Cause 'GPU_RESOURCE_PRESSURE' -Confidence 'MEDIUM' -Observed "gpu_util_pct=$gpuUtil%" -Recommendation 'Cap game FPS cleanly below 99% GPU saturation so NVENC/DXGI share GPU time.' -Sustained) {
                $events.Add((New-NexaDeskDiagnosticRecord -Cause 'GPU_RESOURCE_PRESSURE' -Timestamp $ts -Confidence 'MEDIUM' -EpistemicStatus 'INFERRED' `
                    -Evidence "gpu_util_pct=$gpuUtil% near full saturation" -SupportingTelemetry @{ gpuUtilPct = $gpuUtil; vramPct = $vramPct } `
                    -Recommendation 'Cap in-game framerate or lower volumetric/shadow settings.'))
            }
        }
        if ($null -ne $rtt -and $rtt -ge 50.0) {
            $events.Add((New-NexaDeskDiagnosticRecord -Cause 'NETWORK_JITTER' -Timestamp $ts -Confidence 'MEDIUM' -EpistemicStatus 'MEASURED' `
                -Evidence "client_rtt_ms=$rtt ms" -SupportingTelemetry @{ clientRttMs = $rtt } `
                -Recommendation 'Prefer wired Ethernet or 5 GHz capable NIC over 2.4 GHz 802.11n USB Wi-Fi.'))
        } elseif ($null -eq $rtt -and $s.PSObject.Properties['ping_timed_out'] -and [string]$s.ping_timed_out -eq 'True') {
            $events.Add((New-NexaDeskDiagnosticRecord -Cause 'NETWORK_TIMEOUT' -Timestamp $ts -Confidence 'HIGH' -EpistemicStatus 'MEASURED' `
                -Evidence 'client ICMP ping timed out' -SupportingTelemetry @{ clientRttMs = $null; pingTimedOut = $true } `
                -Recommendation 'Inspect Wi-Fi power saving or transient interference on 2.4 GHz link.'))
        }
        if ($gapMs -gt 2500.0) {
            $events.Add((New-NexaDeskDiagnosticRecord -Cause 'COLLECTION_GAP' -Timestamp $ts -Confidence 'HIGH' -EpistemicStatus 'MEASURED' `
                -Evidence "sample_gap_ms=$gapMs" -SupportingTelemetry @{ sampleGapMs = $gapMs } `
                -Recommendation 'Check host CPU/scheduling contention during soak interval.'))
        }
    }
    return ,($events.ToArray())
}

function Get-NexaDeskMemoryPressureReport {
    <#
    .SYNOPSIS
        Evaluates 16 GB host RAM and 4 GB GPU VRAM pressure without applying invasive OS mutations.
    #>
    param(
        [object[]]$Samples = @(),
        [double]$RamWarnPct = 80.0,
        [double]$RamCriticalPct = 90.0,
        [double]$VramWarnPct = 80.0,
        [double]$VramCriticalPct = 88.0,
        [double]$LatestMemoryCompressionMb = 0.0
    )

    $ramPcts = New-Object System.Collections.Generic.List[double]
    $vramPcts = New-Object System.Collections.Generic.List[double]
    $gpuUtils = New-Object System.Collections.Generic.List[double]
    $gameMbs = New-Object System.Collections.Generic.List[double]
    $sunMbs = New-Object System.Collections.Generic.List[double]
    $nvTimeoutsUnderHighVram = 0
    $nvTimeoutsTotal = 0
    $gapsUnderHighRam = 0
    $gapsTotal = 0

    foreach ($s in $Samples) {
        $ramTotal = if ($s.PSObject.Properties['ram_total_mb'] -and $s.ram_total_mb -ne '') { [double]$s.ram_total_mb } else { 0.0 }
        $ramUsed = if ($s.PSObject.Properties['ram_used_mb'] -and $s.ram_used_mb -ne '') { [double]$s.ram_used_mb } else { 0.0 }
        $rPct = $null
        if ($ramTotal -gt 0) {
            $rPct = [math]::Round(($ramUsed / $ramTotal) * 100.0, 1)
            $ramPcts.Add($rPct)
        }

        $vPct = if ($s.PSObject.Properties['vram_pressure_pct'] -and $s.vram_pressure_pct -ne '') { [double]$s.vram_pressure_pct } else { $null }
        if ($null -ne $vPct) { $vramPcts.Add($vPct) }

        if ($s.PSObject.Properties['gpu_util_pct'] -and $s.gpu_util_pct -ne '') { $gpuUtils.Add([double]$s.gpu_util_pct) }
        if ($s.PSObject.Properties['game_memory_mb'] -and $s.game_memory_mb -ne '' -and $null -ne $s.game_memory_mb) { $gameMbs.Add([double]$s.game_memory_mb) }
        if ($s.PSObject.Properties['sunshine_memory_mb'] -and $s.sunshine_memory_mb -ne '' -and $null -ne $s.sunshine_memory_mb) { $sunMbs.Add([double]$s.sunshine_memory_mb) }

        $nvD = if ($s.PSObject.Properties['nvenc_timeouts_delta'] -and $s.nvenc_timeouts_delta -ne '') { [int]$s.nvenc_timeouts_delta } else { 0 }
        if ($nvD -gt 0) {
            $nvTimeoutsTotal += $nvD
            if ($null -ne $vPct -and $vPct -ge $VramCriticalPct) { $nvTimeoutsUnderHighVram += $nvD }
        }
        $gapMs = if ($s.PSObject.Properties['sample_gap_ms'] -and $s.sample_gap_ms -ne '') { [double]$s.sample_gap_ms } else { 0.0 }
        if ($gapMs -gt 2500.0) {
            $gapsTotal++
            if ($null -ne $rPct -and $rPct -ge $RamCriticalPct) { $gapsUnderHighRam++ }
        }
    }

    $ramMax = if ($ramPcts.Count -gt 0) { ($ramPcts | Measure-Object -Maximum).Maximum } else { $null }
    $ramAvg = if ($ramPcts.Count -gt 0) { [math]::Round(($ramPcts | Measure-Object -Average).Average, 2) } else { $null }
    $vramMax = if ($vramPcts.Count -gt 0) { ($vramPcts | Measure-Object -Maximum).Maximum } else { $null }
    $vramAvg = if ($vramPcts.Count -gt 0) { [math]::Round(($vramPcts | Measure-Object -Average).Average, 2) } else { $null }

    return [ordered]@{
        schemaVersion                  = 'nexadesk.memory-pressure.v1'
        thresholds                     = [ordered]@{
            ramWarnPct      = $RamWarnPct
            ramCriticalPct  = $RamCriticalPct
            vramWarnPct     = $VramWarnPct
            vramCriticalPct = $VramCriticalPct
        }
        observed                       = [ordered]@{
            ramAvgPct                 = $ramAvg
            ramPeakPct                = $ramMax
            vramAvgPct                = $vramAvg
            vramPeakPct               = $vramMax
            gpuUtilAvgPct             = if ($gpuUtils.Count -gt 0) { [math]::Round(($gpuUtils | Measure-Object -Average).Average, 2) } else { $null }
            gameProcessPeakMemoryMb   = if ($gameMbs.Count -gt 0) { ($gameMbs | Measure-Object -Maximum).Maximum } else { $null }
            sunshineAvgMemoryMb       = if ($sunMbs.Count -gt 0) { [math]::Round(($sunMbs | Measure-Object -Average).Average, 1) } else { $null }
            memoryCompressionMb       = $LatestMemoryCompressionMb
            nvencTimeoutsTotal        = $nvTimeoutsTotal
            nvencTimeoutsAtCritVram   = $nvTimeoutsUnderHighVram
            collectionGapsTotal       = $gapsTotal
            collectionGapsAtCritRam   = $gapsUnderHighRam
        }
        correlationNote                = 'Co-occurrence counts indicate observed overlap only (INFERRED), not standalone causal proof.'
        reversibleRecommendations      = @(
            'Lower in-game Texture Quality from High/Ultra to Medium to target < 80% VRAM (< 3276 MB on 4 GB GTX 1650).',
            'Close GPU-accelerated browsers or background overlays before starting heavy 16 GB RAM titles.',
            'Test one setting at a time using docs/GAMING_AB_TEST_PROTOCOL.md.'
        )
        unsafeActionsSkipped           = @('No automatic process kills', 'No pagefile edits', 'No registry changes', 'No service disables')
    }
}

function Get-NexaDeskSunshineProfileRecommendations {
    <#
    .SYNOPSIS
        Generates validated GTX 1650 Sunshine encoder profile recommendations without modifying sunshine.conf.
    #>
    param(
        [string]$SunshineAssetsWebDir = '',
        [string]$SunshineConfPath = '',
        [bool]$NvencTimeoutsObserved = $false,
        [bool]$AutoHdrObserved = $false,
        [bool]$IsWifi24Ghz = $true
    )

    # Known valid Sunshine keys verified against Sunshine v2026.914.233613 config UI schema.
    $supportedSchema = @{
        hevc_mode                  = @('0', '1', '2', '3')
        nvenc_preset               = @('1', '2', '3', '4', '5', '6', '7')
        nvenc_twopass              = @('disabled', 'quarter_res', 'full_res')
        nvenc_spatial_aq           = @('disabled', 'enabled')
        nvenc_realtime_hags        = @('disabled', 'enabled')
        nvenc_split_encode         = @('disabled', 'driver_decides', 'enabled')
        nvenc_vbv_increase         = '0..400'
        nvenc_latency_over_power   = @('disabled', 'enabled')
        nvenc_h264_cavlc           = @('disabled', 'enabled')
        fec_percentage             = '1..255'
    }

    $validatedAgainstInstalledAssets = $false
    if ($SunshineAssetsWebDir -and (Test-Path $SunshineAssetsWebDir -PathType Container)) {
        $cfgJs = Get-ChildItem -Path $SunshineAssetsWebDir -Recurse -Filter 'config-*.js' -File -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($cfgJs) {
            $rawJs = Get-Content -Path $cfgJs.FullName -Raw -ErrorAction SilentlyContinue
            if ($rawJs -and ($rawJs -match 'nvenc_preset') -and ($rawJs -match 'nvenc_twopass')) {
                $validatedAgainstInstalledAssets = $true
            }
        }
    }

    $currentConfSummary = @{}
    if ($SunshineConfPath -and (Test-Path $SunshineConfPath -PathType Leaf)) {
        foreach ($line in (Get-Content -Path $SunshineConfPath -ErrorAction SilentlyContinue)) {
            $t = $line.Trim()
            if (-not $t -or $t.StartsWith('#')) { continue }
            if ($t -match '^([^=]+)=(.*)$') {
                $k = $Matches[1].Trim()
                $v = $Matches[2].Trim()
                if ($k -notin @('password', 'salt', 'origin_web_ui_allowed')) {
                    $currentConfSummary[$k] = $v
                }
            }
        }
    }

    $profiles = @(
        [ordered]@{
            id          = 'h264-low-latency'
            name        = 'H.264 Low-Latency Profile'
            tradeOff    = 'Fastest encode/decode compatibility and minimal NVENC pipeline stall risk; slightly softer detail at low bitrates compared to HEVC.'
            settings    = [ordered]@{
                hevc_mode                = 1
                nvenc_preset             = 1
                nvenc_twopass            = 'disabled'
                nvenc_spatial_aq         = 'disabled'
                nvenc_realtime_hags      = 'enabled'
                nvenc_split_encode       = 'disabled'
                nvenc_latency_over_power = 'enabled'
            }
            validated   = $true
        },
        [ordered]@{
            id          = 'hevc-low-latency'
            name        = 'HEVC Low-Latency Profile'
            tradeOff    = 'Better compression clarity at 8-12 Mbps (helpful on 2.4 GHz Wi-Fi) while disabling two-pass overhead.'
            settings    = [ordered]@{
                hevc_mode                = 2
                nvenc_preset             = 1
                nvenc_twopass            = 'disabled'
                nvenc_spatial_aq         = 'disabled'
                nvenc_realtime_hags      = 'enabled'
                nvenc_split_encode       = 'disabled'
            }
            validated   = $true
        },
        [ordered]@{
            id          = 'conservative-gpu-load'
            name        = 'Conservative GPU-Load Profile'
            tradeOff    = 'Minimizes CUDA/NVENC contention on GTX 1650 when GPU utilization stays near 95-99%.'
            settings    = [ordered]@{
                hevc_mode                = 1
                nvenc_preset             = 1
                nvenc_twopass            = 'disabled'
                nvenc_spatial_aq         = 'disabled'
                nvenc_vbv_increase       = 0
                nvenc_realtime_hags      = 'enabled'
                nvenc_h264_cavlc         = 'disabled'
            }
            validated   = $true
        },
        [ordered]@{
            id          = 'conservative-vram'
            name        = 'Conservative VRAM Profile (GTX 1650 4 GB)'
            tradeOff    = 'Pairs SDR 8-bit encode settings (hevc_mode=2, two-pass disabled) with recommended 1080p60 stream & Medium in-game textures to stay under 85% VRAM.'
            settings    = [ordered]@{
                hevc_mode                = 2
                nvenc_preset             = 1
                nvenc_twopass            = 'disabled'
                nvenc_spatial_aq         = 'disabled'
                nvenc_vbv_increase       = 0
                fec_percentage           = 20
            }
            validated   = $true
        }
    )

    foreach ($p in $profiles) {
        foreach ($k in $p.settings.Keys) {
            if (-not $supportedSchema.ContainsKey($k)) {
                $p.validated = $false
            }
        }
    }

    return [ordered]@{
        schemaVersion                   = 'nexadesk.sunshine-profiles.v1'
        sunshineConfMutated             = $false
        requiresOwnerApproval           = $true
        validatedAgainstInstalledAssets = $validatedAgainstInstalledAssets
        observedTriggers                = [ordered]@{
            nvencTimeoutsObserved = $NvencTimeoutsObserved
            autoHdrObserved       = $AutoHdrObserved
            isWifi24Ghz           = $IsWifi24Ghz
        }
        currentNonSecretSettings        = $currentConfSummary
        backupAndRollback               = [ordered]@{
            backupCommand   = 'Copy-Item "D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\config\sunshine.conf" "D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\config\sunshine.conf.bak-$(Get-Date -Format yyyyMMdd-HHmmss)"'
            rollbackCommand = 'Copy-Item "<backup-file>" "D:\NexaDesk\Tools\Sunshine\2026.914.233613\Sunshine\config\sunshine.conf" -Force'
            securityNote    = 'Never change origin_web_ui_allowed away from pc or expose Sunshine Web UI externally.'
        }
        proposedProfiles                = $profiles
    }
}

function Resolve-NexaDeskNetworkProfileComparison {
    <#
    .SYNOPSIS
        Compares current Wi-Fi, Wired Ethernet, and 5 GHz Wi-Fi paths honestly based on detected hardware.
    #>
    param(
        $LanStatus = $null,
        $NetworkStats = $null
    )
    $ssid = if ($LanStatus -and $LanStatus.WifiDetails) { $LanStatus.WifiDetails.SSID } else { '' }
    $band = if ($LanStatus -and $LanStatus.WifiDetails -and $LanStatus.WifiDetails.Band) { $LanStatus.WifiDetails.Band } else { 'UNAVAILABLE' }
    $proto = if ($LanStatus -and $LanStatus.WifiDetails) { $LanStatus.WifiDetails.RadioType } else { 'UNAVAILABLE' }
    $linkMbps = if ($LanStatus -and $LanStatus.WifiDetails) { $LanStatus.WifiDetails.LinkRateMbps } else { $null }
    $adapterDesc = if ($LanStatus -and $LanStatus.Primary) { $LanStatus.Primary.Description } else { 'Unknown' }
    $ethUp = if ($LanStatus) { [bool]$LanStatus.EthernetUp } else { $false }
    $hasEthHw = if ($LanStatus) { [bool]$LanStatus.HasEthernetAdapter } else { $false }
    $supports5Ghz = [bool]($proto -match '802\.11(a|ac|ax|be)' -or $band -match '5\s*GHz|6\s*GHz')

    return [ordered]@{
        schemaVersion = 'nexadesk.network-comparison.v1'
        observedAdapter = [ordered]@{
            adapterDescription = $adapterDesc
            ssidName           = if ($ssid) { $ssid } else { 'UNAVAILABLE' }
            actualWifiBand     = $band
            wifiProtocol       = $proto
            linkSpeedMbps      = $linkMbps
            ethernetPresent    = $hasEthHw
            ethernetStatus     = if ($ethUp) { 'Up' } elseif ($hasEthHw) { 'Disconnected' } else { 'NotPresent' }
            ssidCaveat         = if ($ssid -match '5G' -and $band -match '2\.4') { 'SSID name contains "5G" while active radio band is 2.4 GHz.' } else { '' }
        }
        profiles = @(
            [ordered]@{
                profile      = 'Profile A: Current Wi-Fi Connection'
                status       = if ($ssid) { 'MEASURED' } else { 'UNAVAILABLE' }
                transport    = "$band ($proto)"
                measuredRtt  = $NetworkStats
                note         = 'Subject to 2.4 GHz half-duplex contention and periodic latency spikes if using 802.11n USB hardware.'
            },
            [ordered]@{
                profile      = 'Profile B: Wired Ethernet'
                status       = if ($ethUp) { 'MEASURED_READY' } elseif ($hasEthHw) { 'UNAVAILABLE_NOT_CONNECTED (NOT_TESTED)' } else { 'UNAVAILABLE_HARDWARE' }
                transport    = 'Gigabit Ethernet (when cable connected)'
                measuredRtt  = $null
                note         = 'Do not claim wired throughput/RTT improvement until an Ethernet cable test run is executed.'
            },
            [ordered]@{
                profile      = 'Profile C: 5 GHz Wi-Fi'
                status       = if ($supports5Ghz) { 'SUPPORTED' } else { 'UNAVAILABLE_HARDWARE (NOT_TESTED)' }
                transport    = if ($supports5Ghz) { '5 GHz Wi-Fi' } else { "Adapter '$proto' lacks 5 GHz radio support" }
                measuredRtt  = $null
                note         = 'Requires 5 GHz-capable host NIC/dongle (802.11ac/ax); RTL8188ETV is 2.4 GHz 802.11n only.'
            }
        )
        mutatedSystemNetwork = $false
    }
}

function New-NexaDeskSunshineLogState {
    <#
    .SYNOPSIS
        Initializes cross-chunk state for pairing Sunshine NVENC timeouts with encoder recreate/teardown lines.
    #>
    return [pscustomobject]@{
        InTimeoutWindow     = $false
        PendingPairExpected = ''
    }
}

function Step-NexaDeskSunshineEncoderLogLine {
    <#
    .SYNOPSIS
        Parses one Sunshine log line without double-counting paired recreate + teardown recovery lines.
    #>
    param(
        [Parameter(Mandatory = $true)]$State,
        [AllowEmptyString()][string]$Line = ''
    )
    $nvDelta = 0
    $restartDelta = 0
    if ($Line -match 'NvEnc: frame .* encode wait timeout') {
        $nvDelta = 1
        $State.InTimeoutWindow = $true
        $State.PendingPairExpected = ''
    } elseif ($Line -match 'Starting async encoder teardown') {
        if ($State.PendingPairExpected -eq 'Teardown') {
            $State.PendingPairExpected = ''
        } else {
            $restartDelta = 1
            $State.PendingPairExpected = if ($State.InTimeoutWindow) { 'Create' } else { '' }
        }
        $State.InTimeoutWindow = $false
    } elseif ($Line -match 'Info: Creating encoder') {
        if ($State.PendingPairExpected -eq 'Create') {
            $State.PendingPairExpected = ''
        } elseif ($State.InTimeoutWindow) {
            $restartDelta = 1
            $State.PendingPairExpected = 'Teardown'
        }
        $State.InTimeoutWindow = $false
    }
    return [pscustomobject]@{
        NvencTimeoutDelta    = $nvDelta
        EncoderRestartsDelta = $restartDelta
    }
}

