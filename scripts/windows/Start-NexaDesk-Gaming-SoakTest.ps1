<#
.SYNOPSIS
    Starts a sustained real-gameplay Gaming Stability & Network Soak Diagnostic session (~1s low-overhead loop).
.DESCRIPTION
    Measures live Windows CPU (zero-wait GetSystemTimes delta), RAM, NVIDIA GTX 1650 GPU/VRAM/NVENC/Thermal/Clock telemetry,
    Wi-Fi/LAN network RTT/median/P95/jitter/loss, Sunshine TCP/UDP stream state, Sunshine log anomalies
    (NvEnc encode-wait timeouts, WSASendMsg 10055 WSAENOBUFS, concurrent active sessions), Display Event 4125 Auto-HDR transitions,
    collection gaps, and owner incident markers.
    Never fabricates game-rendered FPS or Moonlight Android client overlay telemetry, and never uses 127.0.0.1 as a fake client probe.
#>
[CmdletBinding()]
param(
    [int]$DurationMinutes = 30,
    [int]$DurationSeconds = 0,
    [int]$IntervalSeconds = 1,
    [string]$ClientIp = '',
    [string]$GameProcess = '',
    [string[]]$GameCandidates = @(),
    [string]$SunshineLogPath = '',
    [string]$StateDirOverride = '',
    [switch]$SkipHardwareProbes,
    [switch]$AsBackground
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

[void](Test-NexaDeskSoakConfig -DurationMinutes $DurationMinutes -DurationSeconds $DurationSeconds -IntervalSeconds $IntervalSeconds -ClientIp $ClientIp)

$stateDir = if ($StateDirOverride) {
    if (-not (Test-Path $StateDirOverride)) { New-Item -ItemType Directory -Path $StateDirOverride -Force | Out-Null }
    $StateDirOverride
} else {
    Get-NexaDeskStateDir
}
$soakStateFile = Join-Path $stateDir 'soak-test-state.json'

if ($AsBackground) {
    if (Test-Path $soakStateFile) {
        try {
            $prev = Get-Content -Path $soakStateFile -Raw | ConvertFrom-Json
            if ($prev.pid -and (Get-Process -Id ([int]$prev.pid) -ErrorAction SilentlyContinue)) {
                Write-Host ("Soak test is already running (PID {0}). Report dir: {1}" -f $prev.pid, $prev.reportDir)
                exit 0
            }
        } catch { }
    }

    $argList = @(
        '-NoProfile',
        '-ExecutionPolicy', 'Bypass',
        '-File', ('"' + $PSCommandPath + '"'),
        '-DurationMinutes', $DurationMinutes,
        '-IntervalSeconds', $IntervalSeconds
    )
    if ($DurationSeconds -gt 0) { $argList += @('-DurationSeconds', $DurationSeconds) }
    if ($ClientIp) { $argList += @('-ClientIp', ('"' + $ClientIp + '"')) }
    if ($GameProcess) { $argList += @('-GameProcess', ('"' + $GameProcess + '"')) }
    if ($SunshineLogPath) { $argList += @('-SunshineLogPath', ('"' + $SunshineLogPath + '"')) }

    $bgProc = Start-Process -FilePath 'powershell.exe' -ArgumentList ($argList -join ' ') -WindowStyle Hidden -PassThru
    Start-Sleep -Seconds 1
    Write-Host ("NEXADESK SOAK TEST STARTED (Background PID {0}, Target {1} min, {2}s interval)." -f $bgProc.Id, $DurationMinutes, $IntervalSeconds)
    Write-Host 'Mark a live stutter anytime without stopping play: .\scripts\windows\Mark-NexaDesk-Incident.ps1 -Note "stutter"'
    Write-Host 'Stop anytime cleanly with: .\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1'
    exit 0
}

# Lightweight Win32 CPU + Memory helper (0 ms blocking vs 1000 ms Get-Counter)
if (-not ('NexaDeskNativePerf' -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public static class NexaDeskNativePerf {
    [StructLayout(LayoutKind.Sequential)]
    public struct MEMORYSTATUSEX {
        public uint dwLength;
        public uint dwMemoryLoad;
        public ulong ullTotalPhys;
        public ulong ullAvailPhys;
        public ulong ullTotalPageFile;
        public ulong ullAvailPageFile;
        public ulong ullTotalVirtual;
        public ulong ullAvailVirtual;
        public ulong ullAvailExtendedVirtual;
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX lpBuffer);

    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GetSystemTimes(out long idleTime, out long kernelTime, out long userTime);

    public static void ReadTimes(out long idle, out long kernel, out long user) {
        GetSystemTimes(out idle, out kernel, out user);
    }

    public static void ReadMemoryMb(out int totalMb, out int usedMb) {
        int avail = 0;
        ReadMemoryMb(out totalMb, out usedMb, out avail);
    }

    public static void ReadMemoryMb(out int totalMb, out int usedMb, out int availMb) {
        MEMORYSTATUSEX st = new MEMORYSTATUSEX();
        st.dwLength = (uint)Marshal.SizeOf(typeof(MEMORYSTATUSEX));
        if (GlobalMemoryStatusEx(ref st)) {
            totalMb = (int)(st.ullTotalPhys / (1024UL * 1024UL));
            ulong used = st.ullTotalPhys - st.ullAvailPhys;
            usedMb = (int)(used / (1024UL * 1024UL));
            availMb = (int)(st.ullAvailPhys / (1024UL * 1024UL));
        } else {
            totalMb = 0;
            usedMb = 0;
            availMb = 0;
        }
    }
}
"@ -ErrorAction SilentlyContinue | Out-Null
}

# Resolve Sunshine log path if not supplied explicitly
if (-not $SunshineLogPath) {
    try {
        $sunInfo = Find-NexaDeskSunshine
        if ($sunInfo.Found -and $sunInfo.Path) {
            $cfgDir = Join-Path (Split-Path -Parent $sunInfo.Path) 'config'
            foreach ($cand in @('sunshine.log', 'sunshine.log.1')) {
                $p = Join-Path $cfgDir $cand
                if ((Test-Path $p -PathType Leaf) -and ((Get-Item $p).Length -gt 0)) {
                    $SunshineLogPath = $p
                    break
                }
            }
        }
    } catch { }
}

# Discover LAN client IP only from explicit parameter or connected ADB device (NEVER hang on detached USB, NEVER fabricate 127.0.0.1!)
$clientIpSource = if ($ClientIp) { 'explicit' } else { 'none' }
if (-not $ClientIp -and -not $SkipHardwareProbes) {
    try {
        $adbProbe = Get-NexaDeskAdbClientIp
        if ($adbProbe.ClientIp) {
            $ClientIp = $adbProbe.ClientIp
            $clientIpSource = $adbProbe.Source
        }
    } catch { }
}
$adbConnected = ($clientIpSource -match '^adb-')
if (-not $adbConnected -and -not $SkipHardwareProbes) {
    try {
        $adbConnected = Test-NexaDeskAdbConnected
    } catch { }
}
$clientTelemetry = New-NexaDeskClientTelemetryState -AdbConnected $adbConnected -Reason $(if ($adbConnected) { 'MOONLIGHT_OVERLAY_NOT_ATTACHED' } else { 'ADB_NOT_CONNECTED' })

$runStamp = (Get-Date).ToString('yyyyMMdd-HHmmss')
$reportDir = Join-Path (Join-Path $stateDir 'soak-reports') $runStamp
New-Item -ItemType Directory -Path $reportDir -Force | Out-Null

$stopFlagFile = Join-Path $reportDir 'soak-stop.flag'
$csvPath = Join-Path $reportDir 'samples.csv'
$eventsJsonPath = Join-Path $reportDir 'stutter_events.json'
$summaryJsonPath = Join-Path $reportDir 'summary.json'
$summaryCheckpointPath = Join-Path $reportDir 'summary_checkpoint.json'

@{
    pid            = $PID
    reportDir      = $reportDir
    stopFlagFile   = $stopFlagFile
    durationMin    = $DurationMinutes
    intervalSec    = $IntervalSeconds
    clientIp       = $ClientIp
    clientIpSource = $clientIpSource
    gameProcess    = $GameProcess
    startedAtUtc   = (Get-Date).ToUniversalTime().ToString('o')
} | ConvertTo-Json -Depth 3 | Set-Content -Path $soakStateFile -Encoding UTF8

Write-Host '======================================================='
Write-Host '       NEXADESK GAMING STABILITY SOAK COLLECTOR        '
Write-Host '======================================================='
Write-Host "Report Directory : $reportDir"
Write-Host ("Target Duration  : {0} minute(s) ({1}s override) | Interval: {2}s" -f $DurationMinutes, $DurationSeconds, $IntervalSeconds)
Write-Host ("Client IP Probe  : {0} ({1})" -f $(if ($ClientIp) { $ClientIp } else { 'NOT_SUPPLIED' }), $clientIpSource)
Write-Host ("Sunshine Log     : {0}" -f $(if ($SunshineLogPath) { $SunshineLogPath } else { 'Not found' }))
Write-Host ("Target Game      : {0}" -f $(if ($GameProcess) { $GameProcess } else { 'Auto-detect configured/game paths' }))
Write-Host ''
Write-Host 'Play your game naturally on Android Moonlight. Tap Mark-NexaDesk-Incident.ps1 whenever you feel a stutter.'

$csvHeaders = @(
    'timestamp_utc', 'elapsed_s', 'cpu_pct', 'ram_used_mb', 'ram_total_mb', 'gpu_temp_c',
    'gpu_util_pct', 'nvenc_util_pct', 'vram_used_mb', 'vram_total_mb', 'vram_pressure_pct',
    'gpu_clock_mhz', 'gpu_power_w', 'sunshine_pid', 'sunshine_udp_active', 'game_alive',
    'game_rendered_fps', 'stream_target_fps', 'wifi_band', 'wifi_link_mbps', 'wifi_signal_pct',
    'client_rtt_ms', 'vb_cable_ok', 'controller_present_count', 'sample_gap_ms',
    'loop_overhead_ms', 'nvenc_timeouts_delta', 'wsasend_enobufs_delta', 'active_sessions',
    'hdr_4125_delta', 'sample_seq', 'scheduled_elapsed_s', 'scheduling_delay_ms',
    'missed_intervals_delta', 'ram_available_mb', 'memory_compression_mb', 'game_process_name',
    'game_pid', 'game_memory_mb', 'sunshine_memory_mb', 'encoder_restarts_delta',
    'client_disconnects_delta', 'ping_timed_out', 'controller_connected_count',
    'adapter_name', 'connection_type', 'wifi_ssid', 'wifi_protocol', 'ethernet_status',
    'client_telemetry_status'
)
$csvWriter = New-NexaDeskSafeCsvWriter -Path $csvPath -Headers $csvHeaders

$samples = New-Object System.Collections.Generic.List[object]
$stutterTracker = New-NexaDeskStutterTracker -CooldownSeconds 30
$stutters = $stutterTracker.Events
$rtts = New-Object System.Collections.Generic.List[double]
$loopOverheads = New-Object System.Collections.Generic.List[double]
$pingFailCount = 0
$pingTotalCount = 0
$consecutivePingFails = 0
$maxConsecutivePingFails = 0
$collectionGapCount = 0
$maxSampleGapMs = 0.0
$totalNvencTimeouts = 0
$totalEncoderRestarts = 0
$totalClientDisconnects = 0
$totalPingTimeoutsLog = 0
$totalWsaEnobufs = 0
$totalWsa10022 = 0
$maxObservedSessions = 0
$totalHdr4125 = 0
$effectiveCandidates = if ($GameCandidates.Count -gt 0) { $GameCandidates } else { $script:NexaDeskDefaultGameCandidates }
$gameLifecycle = [pscustomobject]@{
    IsAlive     = $false
    LastPid     = $null
    LastName    = ''
    Transitions = (New-Object System.Collections.Generic.List[object])
}

[long]$prevIdle = 0; [long]$prevKernel = 0; [long]$prevUser = 0
try { [NexaDeskNativePerf]::ReadTimes([ref]$prevIdle, [ref]$prevKernel, [ref]$prevUser) } catch { }

$sunLogOffset = 0L
if ($SunshineLogPath -and (Test-Path $SunshineLogPath -PathType Leaf)) {
    try { $sunLogOffset = (Get-Item $SunshineLogPath).Length } catch { }
}
$lastHdrCheck = Get-Date
$vbCableOk = $false
$ctrlPresentCount = 0
$ctrlConnectedCount = 0
$latestControllers = @()
$latestEthernetStatus = 'NotChecked'
$latestConnectionType = 'Unknown'
$latestAdapterName = ''
$latestWifiSsid = ''
$latestWifiProto = ''
$latestLanStatus = $null
$latestMemCompMb = 0.0
$wifiBand = ''; $wifiMbps = ''; $wifiSig = ''

if (-not $SkipHardwareProbes) {
    try {
        $latestLanStatus = Get-NexaDeskLanStatus
        $initTransport = Resolve-NexaDeskActiveTransport -LanStatus $latestLanStatus -ClientIp $ClientIp
        $latestAdapterName = $initTransport.AdapterName
        $latestConnectionType = $initTransport.ConnectionType
        $latestEthernetStatus = $initTransport.EthernetStatus
        if ($latestLanStatus -and $latestLanStatus.WifiDetails) {
            $latestWifiSsid = [string]$latestLanStatus.WifiDetails.SSID
            $latestWifiProto = [string]$latestLanStatus.WifiDetails.RadioType
            if ($latestLanStatus.WifiDetails.Band) { $wifiBand = [string]$latestLanStatus.WifiDetails.Band }
            if ($latestLanStatus.WifiDetails.LinkRateMbps) { $wifiMbps = [string]$latestLanStatus.WifiDetails.LinkRateMbps }
        }
    } catch { }
}

$sunExeInfo = if ($SkipHardwareProbes) { [pscustomobject]@{ Found = $false; Path = $null; Directory = $null } } else { Find-NexaDeskSunshine }
$startTime = Get-Date
$scheduler = New-NexaDeskSampleScheduler -IntervalSeconds $IntervalSeconds -AnchorUtc ($startTime.ToUniversalTime())
$prevSampleAt = $null
$deadline = if ($DurationSeconds -gt 0) { $startTime.AddSeconds($DurationSeconds) } else { $startTime.AddMinutes($DurationMinutes) }

# Run slow WMI (Get-PnpDevice), controller enumeration, EventLog 4125, and adapter discovery asynchronously (~12s cadence)
$commonScriptPath = Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1'
$slowProbeScript = {
    param([datetime]$SinceTime, [string]$CommonPath)
    . $CommonPath
    $probeStartedAt = Get-Date
    $vb = $false
    $ctrl = [pscustomobject]@{ PresentCount = 0; ConnectedCount = 0; Controllers = @() }
    $hdr = 0
    $lan = $null
    try {
        $vb = [bool](Get-PnpDevice -Class MEDIA -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'VB-Audio|Virtual Cable' })
    } catch { }
    try {
        $ctrl = Get-NexaDeskControllers
    } catch { }
    try {
        $hdr = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Display'; Id=4125; StartTime=$SinceTime} -ErrorAction SilentlyContinue).Count
    } catch { }
    try {
        $lan = Get-NexaDeskLanStatus
    } catch { }
    return [pscustomobject]@{
        VbCableOk      = $vb
        Controllers    = $ctrl
        Hdr4125Delta   = $hdr
        LanStatus      = $lan
        ProbeStartedAt = $probeStartedAt
    }
}
$slowRunspace = $null
$slowPs = $null
$slowHandle = $null
$lastSlowStartAt = [datetime]::MinValue
if (-not $SkipHardwareProbes) {
    $slowRunspace = [runspacefactory]::CreateRunspace()
    $slowRunspace.Open()
    $slowPs = [powershell]::Create()
    $slowPs.Runspace = $slowRunspace
}

$targetDurationSec = if ($DurationSeconds -gt 0) { [double]$DurationSeconds } else { [double]$DurationMinutes * 60.0 }
$targetDurationMs = $targetDurationSec * 1000.0

try {
    while ((Get-NexaDeskSchedulerNowMs -Scheduler $scheduler) -lt $targetDurationMs) {
        if (Test-Path $stopFlagFile) {
            Write-Host 'Stop signal received; finalizing soak report...'
            break
        }

        $loopSw = [System.Diagnostics.Stopwatch]::StartNew()
        $now = Get-Date
        $tickMeta = Step-NexaDeskSampleScheduler -Scheduler $scheduler
        $nowUtc = $now.ToUniversalTime().ToString('o')
        $elapsed = $tickMeta.ActualElapsedSec

        $gapMs = 0.0
        if ($null -ne $prevSampleAt) {
            $gapMs = [math]::Round(($now - $prevSampleAt).TotalMilliseconds, 1)
            if ($gapMs -gt $maxSampleGapMs) { $maxSampleGapMs = $gapMs }
            if ($gapMs -gt ([double]$IntervalSeconds * 2500.0)) {
                $collectionGapCount++
                [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'COLLECTION_GAP' -Confidence 'HIGH' `
                    -Observed "sample_gap_ms=$gapMs (expected <= $($IntervalSeconds * 1000) ms)" `
                    -Recommendation 'Check Windows CPU contention or blocking probe during soak loop.')
            }
        }
        $prevSampleAt = $now

        # 1. Fast zero-blocking CPU + RAM (with available MB)
        $cpuPct = $null; $ramTotalMb = 0; $ramUsedMb = 0; $ramAvailMb = 0
        try {
            [NexaDeskNativePerf]::ReadMemoryMb([ref]$ramTotalMb, [ref]$ramUsedMb, [ref]$ramAvailMb)
        } catch {
            try {
                [NexaDeskNativePerf]::ReadMemoryMb([ref]$ramTotalMb, [ref]$ramUsedMb)
                $ramAvailMb = [math]::Max(0, $ramTotalMb - $ramUsedMb)
            } catch { }
        }
        try {
            [long]$curIdle = 0; [long]$curKernel = 0; [long]$curUser = 0
            [NexaDeskNativePerf]::ReadTimes([ref]$curIdle, [ref]$curKernel, [ref]$curUser)
            $dIdle = $curIdle - $prevIdle
            $dTot = ($curKernel - $prevKernel) + ($curUser - $prevUser)
            $prevIdle = $curIdle; $prevKernel = $curKernel; $prevUser = $curUser
            if ($dTot -gt 0) {
                $cpuPct = [math]::Round((($dTot - $dIdle) / [double]$dTot) * 100.0, 1)
                if ($cpuPct -lt 0.0) { $cpuPct = 0.0 }
                if ($cpuPct -gt 100.0) { $cpuPct = 100.0 }
            }
        } catch { }

        # 2. Fast GPU + NVENC + VRAM + Thermals (~50 ms)
        $gpuTemp = $null; $gpuUtil = $null; $nvencUtil = $null; $vramUsed = $null; $vramTotal = $null; $vramPct = $null; $gpuClock = $null; $gpuPower = $null
        if (-not $SkipHardwareProbes) {
            try {
                $nvOut = & nvidia-smi --query-gpu=temperature.gpu,utilization.gpu,utilization.encoder,memory.used,memory.total,clocks.gr,power.draw --format=csv,noheader,nounits 2>$null
                if ($nvOut) {
                    $p = ($nvOut | Select-Object -First 1).Split(',') | ForEach-Object { $_.Trim() }
                    if ($p.Count -ge 7) {
                        $gpuTemp = [double]$p[0]
                        $gpuUtil = [int]$p[1]
                        $nvencUtil = [int]$p[2]
                        $vramUsed = [int]$p[3]
                        $vramTotal = [int]$p[4]
                        if ($vramTotal -gt 0) { $vramPct = [math]::Round(($vramUsed / $vramTotal) * 100.0, 1) }
                        $gpuClock = [int]$p[5]
                        $gpuPower = [double]$p[6]
                    }
                }
            } catch { }
        }

        # 3 & 5. Single fast process snapshot for Sunshine, Memory Compression, and configurable/auto game process
        $sunPid = $null; $sunMemMb = $null; $sunUdpActive = $false
        $allProcs = @()
        if (-not $SkipHardwareProbes) {
            try {
                $allProcs = @(Get-Process -ErrorAction SilentlyContinue)
            } catch { }
        }
        $sunProc = $allProcs | Where-Object { $_.ProcessName -eq 'sunshine' } | Select-Object -First 1
        if ($sunProc) {
            $sunPid = [int]$sunProc.Id
            $sunMemMb = [math]::Round(([double]$sunProc.WorkingSet64 / 1MB), 1)
            try {
                $udpEps = [System.Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveUdpListeners()
                $sunUdpActive = [bool]($udpEps | Where-Object { $_.Port -in 47998, 47999, 48000 })
            } catch { }
        }
        $memCompProc = $allProcs | Where-Object { $_.ProcessName -eq 'Memory Compression' } | Select-Object -First 1
        if ($memCompProc) {
            $latestMemCompMb = [math]::Round(([double]$memCompProc.WorkingSet64 / 1MB), 1)
        }

        $gameStatus = if ($SkipHardwareProbes) {
            [pscustomobject]@{ GameAlive = $false; ProcessName = ''; ProcessId = $null; MemoryMb = $null; ExecutablePath = ''; DetectionMode = 'None' }
        } else {
            Resolve-NexaDeskGameProcessStatus -Processes $allProcs -ExplicitGameProcess $GameProcess -Candidates $effectiveCandidates
        }
        $gameAlive = [bool]$gameStatus.GameAlive
        [void](Update-NexaDeskGameLifecycle -State $gameLifecycle -GameStatus $gameStatus -Timestamp $now)

        # 4. Non-blocking background poll of slow WMI PnP + Event 4125 + LAN comparison checks (~12s cadence)
        $hdr4125Delta = 0
        if ($null -ne $slowHandle -and $slowHandle.IsCompleted) {
            try {
                $probeOut = $slowPs.EndInvoke($slowHandle) | Select-Object -Last 1
                if ($probeOut) {
                    $vbCableOk = [bool]$probeOut.VbCableOk
                    if ($probeOut.Controllers) {
                        $ctrlPresentCount = [int]$probeOut.Controllers.PresentCount
                        $ctrlConnectedCount = [int]$probeOut.Controllers.ConnectedCount
                        $latestControllers = @($probeOut.Controllers.Controllers)
                    }
                    $hdr4125Delta = [int]$probeOut.Hdr4125Delta
                    $totalHdr4125 += $hdr4125Delta
                    if ($probeOut.LanStatus) {
                        $latestLanStatus = $probeOut.LanStatus
                        $activeTransport = Resolve-NexaDeskActiveTransport -LanStatus $latestLanStatus -ClientIp $ClientIp
                        $latestAdapterName = $activeTransport.AdapterName
                        $latestConnectionType = $activeTransport.ConnectionType
                        $latestEthernetStatus = $activeTransport.EthernetStatus
                        if ($latestLanStatus.WifiDetails) {
                            $latestWifiSsid = [string]$latestLanStatus.WifiDetails.SSID
                            $latestWifiProto = [string]$latestLanStatus.WifiDetails.RadioType
                        }
                    }
                    $lastHdrCheck = $probeOut.ProbeStartedAt
                }
            } catch { }
            finally {
                $slowHandle = $null
            }
        }
        if (-not $SkipHardwareProbes -and $null -eq $slowHandle -and ($now - $lastSlowStartAt).TotalSeconds -ge 12) {
            try {
                $lastSlowStartAt = $now
                $slowPs.Commands.Clear()
                [void]$slowPs.AddScript($slowProbeScript).AddArgument($lastHdrCheck).AddArgument($commonScriptPath)
                $slowHandle = $slowPs.BeginInvoke()
            } catch {
                $slowHandle = $null
            }
        }

        # 6. Wi-Fi PHY stats (~54 ms) + real client Ping RTT (only when valid non-loopback IP exists)
        $wifiBand = ''; $wifiMbps = ''; $wifiSig = ''
        if (-not $SkipHardwareProbes) {
            try {
                $wlanOut = netsh wlan show interfaces 2>$null
                if ($wlanOut) {
                    $mBand = ($wlanOut | Select-String '^\s*Band\s*:\s*(.+)$' | Select-Object -First 1)
                    $mRx = ($wlanOut | Select-String '^\s*Receive rate \(Mbps\)\s*:\s*(.+)$' | Select-Object -First 1)
                    $mSig = ($wlanOut | Select-String '^\s*Signal\s*:\s*(.+)$' | Select-Object -First 1)
                    $mSsid = ($wlanOut | Select-String '^\s*SSID\s*:\s*(.+)$' | Select-Object -First 1)
                    $mProto = ($wlanOut | Select-String '^\s*Radio type\s*:\s*(.+)$' | Select-Object -First 1)
                    if ($mBand) { $wifiBand = $mBand.Matches.Groups[1].Value.Trim() }
                    if ($mRx) { $wifiMbps = $mRx.Matches.Groups[1].Value.Trim() }
                    if ($mSig) { $wifiSig = ($mSig.Matches.Groups[1].Value.Trim() -replace '%', '') }
                    if ($mSsid) { $latestWifiSsid = $mSsid.Matches.Groups[1].Value.Trim() }
                    if ($mProto) { $latestWifiProto = $mProto.Matches.Groups[1].Value.Trim() }
                }
            } catch { }
        }
        if (-not $wifiBand -and -not $SkipHardwareProbes) { $wifiBand = 'UNAVAILABLE' }

        $clientRtt = $null
        $pingTimedOut = $false
        if ($ClientIp -and $ClientIp -ne '127.0.0.1') {
            $pingTotalCount++
            $ping = $null
            try {
                $ping = New-Object System.Net.NetworkInformation.Ping
                $reply = $ping.Send($ClientIp, 450)
                if ($reply.Status -eq [System.Net.NetworkInformation.IPStatus]::Success) {
                    $clientRtt = [double]$reply.RoundtripTime
                    $rtts.Add($clientRtt)
                    $consecutivePingFails = 0
                } else {
                    $pingTimedOut = $true
                    $pingFailCount++
                    $consecutivePingFails++
                }
            } catch {
                $pingTimedOut = $true
                $pingFailCount++
                $consecutivePingFails++
            } finally {
                if ($ping) { $ping.Dispose() }
            }
            if ($consecutivePingFails -gt $maxConsecutivePingFails) {
                $maxConsecutivePingFails = $consecutivePingFails
            }
        }

        # 7. Read-only tail of Sunshine log anomalies + encoder restarts + client disconnects
        $nvTimeoutDelta = 0; $wsa10055Delta = 0; $wsa10022Delta = 0; $pingTimeoutLogDelta = 0; $encoderRestartsDelta = 0; $disconnectsDelta = 0
        $activeSess = if ($sunUdpActive) { 1 } else { 0 }
        if ($sunUdpActive -and $maxObservedSessions -lt 1) { $maxObservedSessions = 1 }
        if ($SunshineLogPath -and (Test-Path $SunshineLogPath -PathType Leaf)) {
            $fs = $null; $sr = $null
            try {
                $len = (Get-Item $SunshineLogPath).Length
                if ($len -lt $sunLogOffset) { $sunLogOffset = 0L }
                if ($len -gt $sunLogOffset) {
                    $fs = [System.IO.File]::Open($SunshineLogPath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
                    [void]$fs.Seek($sunLogOffset, [System.IO.SeekOrigin]::Begin)
                    $sr = New-Object System.IO.StreamReader($fs)
                    $chunk = $sr.ReadToEnd()
                    $sunLogOffset = $len
                    $sawTimeoutInChunk = $false
                    foreach ($l in ($chunk -split "`r?`n")) {
                        if ($l -match 'NvEnc: frame .* encode wait timeout') { $nvTimeoutDelta++; $sawTimeoutInChunk = $true }
                        if ($l -match 'Starting async encoder teardown' -or ($sawTimeoutInChunk -and $l -match 'Info: Creating encoder')) { $encoderRestartsDelta++ }
                        if ($l -match 'CLIENT DISCONNECTED') { $disconnectsDelta++ }
                        if ($l -match ':\s*Ping Timeout') { $pingTimeoutLogDelta++ }
                        if ($l -match 'WSASendMsg\(\) failed: 10055') { $wsa10055Delta++ }
                        if ($l -match 'WSASendMsg\(\) failed: 10022') { $wsa10022Delta++ }
                        if ($l -match '\[active sessions:\s*(\d+)\]') {
                            $cnt = [int]$Matches[1]
                            $activeSess = $cnt
                            if ($cnt -gt $maxObservedSessions) { $maxObservedSessions = $cnt }
                        }
                    }
                    $totalNvencTimeouts += $nvTimeoutDelta
                    $totalEncoderRestarts += $encoderRestartsDelta
                    $totalClientDisconnects += $disconnectsDelta
                    $totalPingTimeoutsLog += $pingTimeoutLogDelta
                    $totalWsaEnobufs += $wsa10055Delta
                    $totalWsa10022 += $wsa10022Delta
                }
            } catch { }
            finally {
                if ($sr) { $sr.Dispose() }
                if ($fs) { $fs.Dispose() }
            }
        }

        if ($pingTimeoutLogDelta -gt 0) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NETWORK_PACKET_LOSS' -Confidence 'HIGH' `
                -Observed "sunshine_ping_timeout_delta=$pingTimeoutLogDelta, wsasend_10022_delta=$wsa10022Delta" `
                -Recommendation 'Sunshine dropped client with Ping Timeout; avoid competing dual 0.0.0.0/0 routes (USB RNDIS + Wi-Fi) or 2.4 GHz congestion.')
        }

        # 8. Event classification (acute spikes recorded immediately; sustained thresholds deduplicated via 30s cooldown)
        if ($nvTimeoutDelta -gt 0) {
            $nvRec = if ($activeSess -le 1) {
                'Single-client NvEnc timeout (evaluate single-pass NVENC preset and per-game Auto HDR A/B check; requires owner approval).'
            } else {
                'Limit stream to 1 active client on GTX 1650 and check Windows Auto HDR if Event 4125 coincides.'
            }
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' `
                -Observed "nvenc_encode_wait_timeout_delta=$nvTimeoutDelta, active_sessions=$activeSess" `
                -Recommendation $nvRec)
        }
        if ($wsa10055Delta -gt 0) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NETWORK_CONGESTION' -Confidence 'HIGH' `
                -Observed "wsasend_10055_delta=$wsa10055Delta" `
                -Recommendation 'Kernel UDP send buffer exhausted (WSAENOBUFS 10055): ensure single client and cap 2.4 GHz bitrate <= 8 Mbps.')
        }
        if ($consecutivePingFails -ge 2) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NETWORK_PACKET_LOSS' -Confidence 'HIGH' `
                -Observed "consecutive_ping_timeouts=$consecutivePingFails on $ClientIp" `
                -Recommendation 'Client Wi-Fi temporarily unresponsive; move to 5 GHz / Ethernet or lower stream bitrate.')
        }
        if ($null -ne $vramPct -and $vramPct -ge 88.0) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'VRAM_PRESSURE' -Confidence 'HIGH' `
                -Observed "vram_pressure_pct=$vramPct% (${vramUsed}/${vramTotal} MB)" `
                -Recommendation 'Lower in-game textures/resolution or close browser GPU tabs.')
        }
        if ($null -ne $gpuTemp -and $gpuTemp -ge 84.0) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'THERMAL_OR_POWER_THROTTLING' -Confidence 'HIGH' `
                -Observed "gpu_temp_c=$gpuTemp" `
                -Recommendation 'Improve cooling or cap game FPS.')
        }
        if ($null -ne $nvencUtil -and $nvencUtil -ge 85) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NVENC_ENCODING_BOTTLENECK' -Confidence 'HIGH' `
                -Observed "nvenc_util_pct=$nvencUtil%" `
                -Recommendation 'Lower stream target resolution/FPS cleanly.' -Sustained)
        }
        if ($null -ne $clientRtt -and $clientRtt -ge 50.0) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'NETWORK_JITTER' -Confidence 'MEDIUM' `
                -Observed "client_rtt_ms=$clientRtt on $ClientIp" `
                -Recommendation 'Enable Audio FX ON, keep bitrate 8-10 Mbps on 2.4 GHz Wi-Fi, or move closer/use Ethernet.')
        }
        if (-not $sunPid -and -not $SkipHardwareProbes) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'UNKNOWN' -Confidence 'HIGH' `
                -Observed 'sunshine_running=false' `
                -Recommendation 'Sunshine exited or was stopped during soak test.')
        }

        $loopSw.Stop()
        $loopOverMs = [math]::Round($loopSw.Elapsed.TotalMilliseconds, 1)
        $loopOverheads.Add($loopOverMs)

        $row = [pscustomobject]@{
            timestamp_utc              = $nowUtc
            elapsed_s                  = $elapsed
            cpu_pct                    = $cpuPct
            ram_used_mb                = $ramUsedMb
            ram_total_mb               = $ramTotalMb
            ram_available_mb           = $ramAvailMb
            memory_compression_mb      = $latestMemCompMb
            gpu_temp_c                 = $gpuTemp
            gpu_util_pct               = $gpuUtil
            nvenc_util_pct             = $nvencUtil
            vram_used_mb               = $vramUsed
            vram_total_mb              = $vramTotal
            vram_pressure_pct          = $vramPct
            sunshine_pid               = $sunPid
            sunshine_memory_mb         = $sunMemMb
            streamUdp                  = $sunUdpActive
            game_alive                 = $gameAlive
            game_process_name          = $gameStatus.ProcessName
            game_pid                   = $gameStatus.ProcessId
            game_memory_mb             = $gameStatus.MemoryMb
            client_rtt_ms              = $clientRtt
            ping_timed_out             = $pingTimedOut
            vb_cable_ok                = $vbCableOk
            controller_present_count   = $ctrlPresentCount
            controller_connected_count = $ctrlConnectedCount
            sample_gap_ms              = $gapMs
            nvenc_timeouts_delta       = $nvTimeoutDelta
            hdr_4125_delta             = $hdr4125Delta
        }
        $samples.Add($row)

        $csvFields = @(
            $nowUtc, $elapsed, $cpuPct, $ramUsedMb, $ramTotalMb, $gpuTemp,
            $gpuUtil, $nvencUtil, $vramUsed, $vramTotal, $vramPct,
            $gpuClock, $gpuPower, $sunPid, $sunUdpActive, $gameAlive,
            'NOT_MEASURED', 60, $wifiBand, $wifiMbps, $wifiSig,
            $(if ($null -ne $clientRtt) { $clientRtt } else { '' }), $vbCableOk, $ctrlPresentCount, $gapMs,
            $loopOverMs, $nvTimeoutDelta, $wsa10055Delta, $activeSess,
            $hdr4125Delta, $tickMeta.SequenceNumber, $tickMeta.ScheduledOffsetSec, $tickMeta.SchedulingDelayMs,
            $tickMeta.MissedIntervalsDelta, $ramAvailMb, $latestMemCompMb, $gameStatus.ProcessName,
            $gameStatus.ProcessId, $gameStatus.MemoryMb, $sunMemMb, $encoderRestartsDelta,
            $disconnectsDelta, $pingTimedOut, $ctrlConnectedCount,
            $latestAdapterName, $latestConnectionType, $latestWifiSsid, $latestWifiProto, $latestEthernetStatus,
            $clientTelemetry.status
        )
        $csvLine = ($csvFields | ForEach-Object { Format-NexaDeskCsvField -Value $_ }) -join ','
        [void](Write-NexaDeskCsvLineSafe -Writer $csvWriter -Line $csvLine)

        # Write a recovery checkpoint every 60 samples so an unexpected OS reset preserves recent aggregates.
        if (($samples.Count % 60) -eq 0) {
            try {
                [ordered]@{
                    schemaVersion            = 'nexadesk.soak.checkpoint.v1'
                    updatedAtUtc             = $nowUtc
                    elapsedSec               = $elapsed
                    sampleCount              = $samples.Count
                    stutterEventCount        = $stutters.Count
                    clientIpProbe            = $ClientIp
                    adapterName              = $latestAdapterName
                    connectionType           = $latestConnectionType
                    nvencEncodeTimeoutsDelta = $totalNvencTimeouts
                    pingTimeoutsLogDelta     = $totalPingTimeoutsLog
                    clientDisconnectsDelta   = $totalClientDisconnects
                    wsasendEnobufsDelta      = $totalWsaEnobufs
                    wsasend10022Delta        = $totalWsa10022
                    pingTimeoutsCount        = $pingFailCount
                } | ConvertTo-Json -Depth 4 | Set-Content -Path $summaryCheckpointPath -Encoding UTF8
            } catch { }
        }

        $nextSlotTargetMs = [double]($tickMeta.SlotIndex + 1L) * $scheduler.IntervalMs
        if ($nextSlotTargetMs -ge $targetDurationMs) {
            $remToEndMs = [int][math]::Max(0.0, ($targetDurationMs - (Get-NexaDeskSchedulerNowMs -Scheduler $scheduler)))
            if ($remToEndMs -gt 20) { Start-Sleep -Milliseconds $remToEndMs }
            break
        }
        $sleepMs = [int][math]::Max(0.0, ($nextSlotTargetMs - (Get-NexaDeskSchedulerNowMs -Scheduler $scheduler)))
        if ($sleepMs -gt 20) { Start-Sleep -Milliseconds $sleepMs }
    }
} finally {
    if ($slowHandle -and -not $slowHandle.IsCompleted) { try { $slowPs.Stop() } catch { } }
    if ($slowPs) { try { $slowPs.Dispose() } catch { } }
    if ($slowRunspace) { try { $slowRunspace.Close(); $slowRunspace.Dispose() } catch { } }

    $avgRtt = $null; $medRtt = $null; $p95Rtt = $null; $p99Rtt = $null; $maxRtt = $null; $jitterRtt = $null; $lossPct = $null
    if ($pingTotalCount -gt 0) {
        $lossPct = [math]::Round(($pingFailCount / $pingTotalCount) * 100.0, 2)
    }
    if ($rtts.Count -gt 0) {
        $sortedRtt = @($rtts | Sort-Object)
        $avgRtt = [math]::Round([double]($sortedRtt | Measure-Object -Average).Average, 2)
        $midIdx = [int][math]::Floor($sortedRtt.Count / 2.0)
        $medRtt = [math]::Round([double]$sortedRtt[$midIdx], 2)
        $p95Idx = [math]::Min(($sortedRtt.Count - 1), [int][math]::Floor($sortedRtt.Count * 0.95))
        $p95Rtt = [math]::Round([double]$sortedRtt[$p95Idx], 2)
        $p99Idx = [math]::Min(($sortedRtt.Count - 1), [int][math]::Floor($sortedRtt.Count * 0.99))
        $p99Rtt = [math]::Round([double]$sortedRtt[$p99Idx], 2)
        $maxRtt = [math]::Round([double]$sortedRtt[-1], 2)
        if ($rtts.Count -gt 1) {
            $diffs = 0.0
            for ($i = 1; $i -lt $rtts.Count; $i++) { $diffs += [math]::Abs([double]$rtts[$i] - [double]$rtts[$i - 1]) }
            $jitterRtt = [math]::Round($diffs / ($rtts.Count - 1), 2)
        }
    }

    $sampleArr = $samples.ToArray()
    $vramVals = @($sampleArr | Where-Object { $null -ne $_.vram_pressure_pct } | ForEach-Object { [double]$_.vram_pressure_pct })
    $tempVals = @($sampleArr | Where-Object { $null -ne $_.gpu_temp_c } | ForEach-Object { [double]$_.gpu_temp_c })
    $nvVals   = @($sampleArr | Where-Object { $null -ne $_.nvenc_util_pct } | ForEach-Object { [double]$_.nvenc_util_pct })
    $cpuVals  = @($sampleArr | Where-Object { $null -ne $_.cpu_pct } | ForEach-Object { [double]$_.cpu_pct })
    $ramVals  = @($sampleArr | Where-Object { $null -ne $_.ram_used_mb } | ForEach-Object { [double]$_.ram_used_mb })
    $loopArr  = $loopOverheads.ToArray()
    $markerFile = Join-Path $reportDir 'incident_markers.jsonl'
    $markerCount = if (Test-Path $markerFile) { @(Get-Content $markerFile).Count } else { 0 }

    $netSummary = [ordered]@{
        clientIpProbe          = if ($ClientIp) { $ClientIp } else { 'NOT_SUPPLIED' }
        clientIpSource         = $clientIpSource
        avgRttMs               = $avgRtt
        medianRttMs            = $medRtt
        p95RttMs               = $p95Rtt
        p99RttMs               = $p99Rtt
        maxRttMs               = $maxRtt
        jitterMs               = $jitterRtt
        packetLossPct          = $lossPct
        pingTimeoutsCount      = $pingFailCount
        maxConsecutiveTimeouts = $maxConsecutivePingFails
        adapterName            = $latestAdapterName
        connectionType         = $latestConnectionType
        wifiSsid               = if ($latestWifiSsid) { $latestWifiSsid } else { 'UNAVAILABLE' }
        wifiBand               = if ($wifiBand) { $wifiBand } else { 'UNAVAILABLE' }
        wifiProtocol           = if ($latestWifiProto) { $latestWifiProto } else { 'UNAVAILABLE' }
        linkSpeedMbps          = $wifiMbps
        ethernetStatus         = $latestEthernetStatus
    }

    $diagnosticEvents = Resolve-NexaDeskDiagnosticEvents -Samples $sampleArr -ReferenceTimestamp $startTime
    $memPressureReport = Get-NexaDeskMemoryPressureReport -Samples $sampleArr -LatestMemoryCompressionMb $latestMemCompMb
    $networkComparison = Resolve-NexaDeskNetworkProfileComparison -LanStatus $latestLanStatus -NetworkStats $netSummary
    $sunAssetsWeb = if ($sunExeInfo.Directory) { Join-Path $sunExeInfo.Directory 'assets\web' } else { '' }
    $sunConfFile = if ($sunExeInfo.Directory) { Join-Path $sunExeInfo.Directory 'config\sunshine.conf' } else { '' }
    $sunProfileRecs = Get-NexaDeskSunshineProfileRecommendations -SunshineAssetsWebDir $sunAssetsWeb -SunshineConfPath $sunConfFile `
        -NvencTimeoutsObserved ($totalNvencTimeouts -gt 0) -AutoHdrObserved ($totalHdr4125 -gt 0) -IsWifi24Ghz ($wifiBand -match '2\.4')

    $summary = [ordered]@{
        schemaVersion                 = 'nexadesk.soak.v2'
        reportDir                     = $reportDir
        startedAtUtc                  = $startTime.ToUniversalTime().ToString('o')
        finishedAtUtc                 = (Get-Date).ToUniversalTime().ToString('o')
        actualDurationSec             = [math]::Round($scheduler.Stopwatch.Elapsed.TotalSeconds, 1)
        intervalSeconds               = $IntervalSeconds
        sampleCount                   = $samples.Count
        stutterEventCount             = $stutters.Count
        stutterCooldownSeconds        = $stutterTracker.CooldownSeconds
        suppressedDuplicateEvents     = $stutterTracker.SuppressedCount
        collectionGapCount            = $collectionGapCount
        maxSampleGapMs                = $maxSampleGapMs
        avgLoopOverheadMs             = if ($loopArr.Length -gt 0) { [math]::Round([double]($loopArr | Measure-Object -Average).Average, 1) } else { $null }
        samplingStats                 = [ordered]@{
            missedIntervals      = $scheduler.MissedIntervals
            maxSchedulingDelayMs = $scheduler.MaxDelayMs
        }
        writerStats                   = [ordered]@{
            attemptCount = $csvWriter.AttemptCount
            successCount = $csvWriter.SuccessCount
            retryCount   = $csvWriter.RetryCount
            failureCount = $csvWriter.FailureCount
            pendingCount = $csvWriter.PendingLines.Count
            errors       = $csvWriter.Errors.ToArray()
        }
        gameRenderedFpsStatus         = 'EXTERNAL_FPS_COLLECTOR_NOT_ATTACHED (never inferred from stream FPS)'
        clientTelemetryStatus         = 'CLIENT_TELEMETRY_UNAVAILABLE (record Moonlight Android stats overlay separately)'
        clientTelemetry               = $clientTelemetry
        networkStats                  = $netSummary
        networkComparison             = $networkComparison
        sunshineAnomalies             = [ordered]@{
            sunshineLogPath          = $SunshineLogPath
            nvencEncodeTimeoutsDelta = $totalNvencTimeouts
            encoderRestartsDelta     = $totalEncoderRestarts
            clientDisconnectsDelta   = $totalClientDisconnects
            pingTimeoutsLogDelta     = $totalPingTimeoutsLog
            wsasendEnobufsDelta      = $totalWsaEnobufs
            wsasend10022Delta        = $totalWsa10022
            maxConcurrentSessions    = $maxObservedSessions
            displayHdr4125Events     = $totalHdr4125
        }
        controllerInventory           = [ordered]@{
            presentCount   = $ctrlPresentCount
            connectedCount = $ctrlConnectedCount
            devices        = $latestControllers
        }
        gameLifecycleTransitions      = $gameLifecycle.Transitions.ToArray()
        incidentMarkersCount          = $markerCount
        vramPeakPct                   = if ($vramVals.Count -gt 0) { ($vramVals | Measure-Object -Maximum).Maximum } else { $null }
        gpuTempMaxC                   = if ($tempVals.Count -gt 0) { ($tempVals | Measure-Object -Maximum).Maximum } else { $null }
        nvencMaxPct                   = if ($nvVals.Count -gt 0) { ($nvVals | Measure-Object -Maximum).Maximum } else { $null }
        cpuAvgPct                     = if ($cpuVals.Count -gt 0) { [math]::Round(($cpuVals | Measure-Object -Average).Average, 2) } else { $null }
        ramPeakUsedMb                 = if ($ramVals.Count -gt 0) { ($ramVals | Measure-Object -Maximum).Maximum } else { $null }
        memoryPressureReport          = $memPressureReport
        diagnosticEvents              = $diagnosticEvents
        sunshineProfileRecommendations = $sunProfileRecs
    }

    if ($stutters.Count -eq 0) {
        '[]' | Set-Content -Path $eventsJsonPath -Encoding UTF8
    } else {
        ConvertTo-Json -InputObject ($stutters.ToArray()) -Depth 5 | Set-Content -Path $eventsJsonPath -Encoding UTF8
    }
    $summary | ConvertTo-Json -Depth 7 | Set-Content -Path $summaryJsonPath -Encoding UTF8
    Remove-Item -Path $soakStateFile -Force -ErrorAction SilentlyContinue

    Write-Host ''
    Write-Host 'NEXADESK SOAK TEST SUMMARY WRITTEN:'
    Write-Host "  Samples CSV : $csvPath"
    Write-Host "  Events JSON : $eventsJsonPath"
    Write-Host "  Summary JSON: $summaryJsonPath"
}
