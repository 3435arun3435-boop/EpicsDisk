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
    [string]$SunshineLogPath = '',
    [switch]$AsBackground
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'NexaDesk-Gaming-Common.ps1')

$stateDir = Get-NexaDeskStateDir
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
        MEMORYSTATUSEX st = new MEMORYSTATUSEX();
        st.dwLength = (uint)Marshal.SizeOf(typeof(MEMORYSTATUSEX));
        if (GlobalMemoryStatusEx(ref st)) {
            totalMb = (int)(st.ullTotalPhys / (1024UL * 1024UL));
            ulong used = st.ullTotalPhys - st.ullAvailPhys;
            usedMb = (int)(used / (1024UL * 1024UL));
        } else {
            totalMb = 0;
            usedMb = 0;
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
if (-not $ClientIp) {
    try {
        $adbProbe = Get-NexaDeskAdbClientIp
        if ($adbProbe.ClientIp) {
            $ClientIp = $adbProbe.ClientIp
            $clientIpSource = $adbProbe.Source
        }
    } catch { }
}

$runStamp = (Get-Date).ToString('yyyyMMdd-HHmmss')
$reportDir = Join-Path (Join-Path $stateDir 'soak-reports') $runStamp
New-Item -ItemType Directory -Path $reportDir -Force | Out-Null

$stopFlagFile = Join-Path $reportDir 'soak-stop.flag'
$csvPath = Join-Path $reportDir 'samples.csv'
$eventsJsonPath = Join-Path $reportDir 'stutter_events.json'
$summaryJsonPath = Join-Path $reportDir 'summary.json'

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
Write-Host ("Target Game      : {0}" -f $(if ($GameProcess) { $GameProcess } else { 'Auto-scan non-host session' }))
Write-Host ''
Write-Host 'Play your game naturally on Android Moonlight. Tap Mark-NexaDesk-Incident.ps1 whenever you feel a stutter.'

'timestamp_utc,elapsed_s,cpu_pct,ram_used_mb,ram_total_mb,gpu_temp_c,gpu_util_pct,nvenc_util_pct,vram_used_mb,vram_total_mb,vram_pressure_pct,gpu_clock_mhz,gpu_power_w,sunshine_pid,sunshine_udp_active,game_alive,game_rendered_fps,stream_target_fps,wifi_band,wifi_link_mbps,wifi_signal_pct,client_rtt_ms,vb_cable_ok,controller_present_count,sample_gap_ms,loop_overhead_ms,nvenc_timeouts_delta,wsasend_enobufs_delta,active_sessions,hdr_4125_delta' |
    Set-Content -Path $csvPath -Encoding UTF8

$samples = New-Object System.Collections.Generic.List[object]
$stutterTracker = New-NexaDeskStutterTracker -CooldownSeconds 30
$stutters = $stutterTracker.Events
$rtts = New-Object System.Collections.Generic.List[double]
$loopOverheads = New-Object System.Collections.Generic.List[double]
$pingFailCount = 0
$pingTotalCount = 0
$consecutivePingFails = 0
$collectionGapCount = 0
$maxSampleGapMs = 0.0
$totalNvencTimeouts = 0
$totalWsaEnobufs = 0
$maxObservedSessions = 0
$totalHdr4125 = 0

[long]$prevIdle = 0; [long]$prevKernel = 0; [long]$prevUser = 0
try { [NexaDeskNativePerf]::ReadTimes([ref]$prevIdle, [ref]$prevKernel, [ref]$prevUser) } catch { }

$sunLogOffset = 0L
if ($SunshineLogPath -and (Test-Path $SunshineLogPath -PathType Leaf)) {
    try { $sunLogOffset = (Get-Item $SunshineLogPath).Length } catch { }
}
$lastHdrCheck = Get-Date
$tick = 0
$vbCableOk = $false
$ctrlCount = 0
$sunExeInfo = Find-NexaDeskSunshine
$startTime = Get-Date
$prevSampleAt = $null
$nextTickAt = $startTime.AddSeconds($IntervalSeconds)
$deadline = if ($DurationSeconds -gt 0) { $startTime.AddSeconds($DurationSeconds) } else { $startTime.AddMinutes($DurationMinutes) }

# Run slow WMI (Get-PnpDevice) and EventLog (Get-WinEvent) checks asynchronously outside the 1s sample loop
$slowProbeScript = {
    param([datetime]$SinceTime)
    $probeStartedAt = Get-Date
    $vb = $false
    $ctrl = 0
    $hdr = 0
    try {
        $vb = [bool](Get-PnpDevice -Class MEDIA -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'VB-Audio|Virtual Cable' })
    } catch { }
    try {
        $ctrl = @(Get-PnpDevice -Class HIDClass,System,Xbox360Peripherals -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'Xbox 360 Controller|XINPUT' }).Count
    } catch { }
    try {
        $hdr = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Display'; Id=4125; StartTime=$SinceTime} -ErrorAction SilentlyContinue).Count
    } catch { }
    return [pscustomobject]@{
        VbCableOk      = $vb
        CtrlCount      = $ctrl
        Hdr4125Delta   = $hdr
        ProbeStartedAt = $probeStartedAt
    }
}
$slowRunspace = [runspacefactory]::CreateRunspace()
$slowRunspace.Open()
$slowPs = [powershell]::Create()
$slowPs.Runspace = $slowRunspace
$slowHandle = $null
$lastSlowStartAt = [datetime]::MinValue

try {
    while ((Get-Date) -lt $deadline) {
        if (Test-Path $stopFlagFile) {
            Write-Host 'Stop signal received; finalizing soak report...'
            break
        }

        $loopSw = [System.Diagnostics.Stopwatch]::StartNew()
        $now = Get-Date
        $nowUtc = $now.ToUniversalTime().ToString('o')
        $elapsed = [math]::Round(($now - $startTime).TotalSeconds, 1)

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

        # 1. Fast zero-blocking CPU + RAM
        $cpuPct = $null; $ramTotalMb = 0; $ramUsedMb = 0
        try {
            [NexaDeskNativePerf]::ReadMemoryMb([ref]$ramTotalMb, [ref]$ramUsedMb)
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

        # 3. Sunshine process + UDP sockets
        $sunProc = Get-Process -Name 'sunshine' -ErrorAction SilentlyContinue | Select-Object -First 1
        $sunPid = if ($sunProc) { [int]$sunProc.Id } else { $null }
        $sunUdpActive = $false
        if ($sunPid) {
            try {
                $udpEps = [System.Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveUdpListeners()
                $sunUdpActive = [bool]($udpEps | Where-Object { $_.Port -in 47998, 47999, 48000 })
            } catch { }
        }

        # 4. Non-blocking background poll of slow WMI PnP + Event 4125 checks (~12s cadence on single reused Runspace)
        $hdr4125Delta = 0
        if ($null -ne $slowHandle -and $slowHandle.IsCompleted) {
            try {
                $probeOut = $slowPs.EndInvoke($slowHandle) | Select-Object -Last 1
                if ($probeOut) {
                    $vbCableOk = [bool]$probeOut.VbCableOk
                    $ctrlCount = [int]$probeOut.CtrlCount
                    $hdr4125Delta = [int]$probeOut.Hdr4125Delta
                    $totalHdr4125 += $hdr4125Delta
                    $lastHdrCheck = $probeOut.ProbeStartedAt
                }
            } catch { }
            finally {
                $slowHandle = $null
            }
        }
        if ($null -eq $slowHandle -and ($now - $lastSlowStartAt).TotalSeconds -ge 12) {
            try {
                $lastSlowStartAt = $now
                $slowPs.Commands.Clear()
                [void]$slowPs.AddScript($slowProbeScript).AddArgument($lastHdrCheck)
                $slowHandle = $slowPs.BeginInvoke()
            } catch {
                $slowHandle = $null
            }
        }

        # 5. Game process check (explicit only; never fabricates FPS)
        $gameAlive = $false
        if ($GameProcess) {
            $gameAlive = [bool](Get-Process -Name ($GameProcess -replace '\.exe$', '') -ErrorAction SilentlyContinue)
        }

        # 6. Wi-Fi PHY stats (~54 ms) + real client Ping RTT (only when valid non-loopback IP exists)
        $wifiBand = ''; $wifiMbps = ''; $wifiSig = ''
        try {
            $wlanOut = netsh wlan show interfaces 2>$null
            if ($wlanOut) {
                $mBand = ($wlanOut | Select-String '^\s*Band\s*:\s*(.+)$' | Select-Object -First 1)
                $mRx = ($wlanOut | Select-String '^\s*Receive rate \(Mbps\)\s*:\s*(.+)$' | Select-Object -First 1)
                $mSig = ($wlanOut | Select-String '^\s*Signal\s*:\s*(.+)$' | Select-Object -First 1)
                if ($mBand) { $wifiBand = $mBand.Matches.Groups[1].Value.Trim() }
                if ($mRx) { $wifiMbps = $mRx.Matches.Groups[1].Value.Trim() }
                if ($mSig) { $wifiSig = ($mSig.Matches.Groups[1].Value.Trim() -replace '%', '') }
            }
        } catch { }

        $clientRtt = $null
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
                    $pingFailCount++
                    $consecutivePingFails++
                }
            } catch {
                $pingFailCount++
                $consecutivePingFails++
            } finally {
                if ($ping) { $ping.Dispose() }
            }
        }

        # 7. Read-only tail of Sunshine log anomalies (Event 4125 checked asynchronously in step 4)
        $nvTimeoutDelta = 0; $wsa10055Delta = 0; $activeSess = if ($sunUdpActive) { 1 } else { 0 }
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
                    foreach ($l in ($chunk -split "`r?`n")) {
                        if ($l -match 'NvEnc: frame .* encode wait timeout') { $nvTimeoutDelta++ }
                        if ($l -match 'WSASendMsg\(\) failed: 10055') { $wsa10055Delta++ }
                        if ($l -match '\[active sessions:\s*(\d+)\]') {
                            $cnt = [int]$Matches[1]
                            $activeSess = $cnt
                            if ($cnt -gt $maxObservedSessions) { $maxObservedSessions = $cnt }
                        }
                    }
                    $totalNvencTimeouts += $nvTimeoutDelta
                    $totalWsaEnobufs += $wsa10055Delta
                }
            } catch { }
            finally {
                if ($sr) { $sr.Dispose() }
                if ($fs) { $fs.Dispose() }
            }
        }

        # 8. Event classification (acute spikes recorded immediately; sustained thresholds deduplicated via 30s cooldown)
        if ($nvTimeoutDelta -gt 0) {
            $nvRec = if ($activeSess -le 1) {
                'Single-client NvEnc timeout (often at game launch / Auto HDR DXGI transition): disable Windows Auto HDR and lower game VRAM below 85%.'
            } else {
                'Limit stream to 1 active client on GTX 1650 and disable Windows Auto HDR if Event 4125 coincides.'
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
        if (-not $sunPid) {
            [void](Add-NexaDeskStutterWithCooldown -Tracker $stutterTracker -Timestamp $now -Cause 'UNKNOWN' -Confidence 'HIGH' `
                -Observed 'sunshine_running=false' `
                -Recommendation 'Sunshine exited or was stopped during soak test.')
        }

        $loopSw.Stop()
        $loopOverMs = [math]::Round($loopSw.Elapsed.TotalMilliseconds, 1)
        $loopOverheads.Add($loopOverMs)

        $row = [pscustomobject]@{
            timestampUtc   = $nowUtc
            elapsedSec     = $elapsed
            cpuPct         = $cpuPct
            ramUsedMb      = $ramUsedMb
            gpuTempC       = $gpuTemp
            gpuUtilPct     = $gpuUtil
            nvencUtilPct   = $nvencUtil
            vramUsedMb     = $vramUsed
            vramPct        = $vramPct
            sunshinePid    = $sunPid
            streamUdp      = $sunUdpActive
            clientRttMs    = $clientRtt
            vbCableOk      = $vbCableOk
            ctrlCount      = $ctrlCount
        }
        $samples.Add($row)

        $csvLine = '{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10},{11},{12},{13},{14},{15},NOT_MEASURED,60,"{16}","{17}","{18}",{19},{20},{21},{22},{23},{24},{25},{26},{27}' -f `
            $nowUtc, $elapsed, $cpuPct, $ramUsedMb, $ramTotalMb, $gpuTemp, $gpuUtil, $nvencUtil, `
            $vramUsed, $vramTotal, $vramPct, $gpuClock, $gpuPower, $sunPid, `
            $sunUdpActive, $gameAlive, $wifiBand, $wifiMbps, $wifiSig, `
            $(if ($null -ne $clientRtt) { $clientRtt } else { '' }), $vbCableOk, $ctrlCount, `
            $gapMs, $loopOverMs, $nvTimeoutDelta, $wsa10055Delta, $activeSess, $hdr4125Delta
        Add-Content -Path $csvPath -Value $csvLine -Encoding UTF8

        $tick++
        $sleepMs = [int]($nextTickAt - (Get-Date)).TotalMilliseconds
        while ($nextTickAt -le (Get-Date)) { $nextTickAt = $nextTickAt.AddSeconds($IntervalSeconds) }
        if ($sleepMs -gt 50) { Start-Sleep -Milliseconds $sleepMs }
    }
} finally {
    if ($slowHandle -and -not $slowHandle.IsCompleted) { try { $slowPs.Stop() } catch { } }
    if ($slowPs) { try { $slowPs.Dispose() } catch { } }
    if ($slowRunspace) { try { $slowRunspace.Close(); $slowRunspace.Dispose() } catch { } }
    $avgRtt = $null; $medRtt = $null; $p95Rtt = $null; $jitterRtt = $null; $lossPct = $null
    if ($pingTotalCount -gt 0) {
        $lossPct = [math]::Round(($pingFailCount / $pingTotalCount) * 100.0, 2)
    }
    if ($rtts.Count -gt 0) {
        $sortedRtt = @($rtts | Sort-Object)
        $avgRtt = [math]::Round([double]($sortedRtt | Measure-Object -Average).Average, 2)
        $midIdx = [int][math]::Floor($sortedRtt.Count / 2.0)
        $medRtt = [math]::Round([double]$sortedRtt[$midIdx], 2)
        $p95Idx = [int][math]::Floor($sortedRtt.Count * 0.95)
        if ($p95Idx -ge $sortedRtt.Count) { $p95Idx = $sortedRtt.Count - 1 }
        $p95Rtt = [math]::Round([double]$sortedRtt[$p95Idx], 2)
        if ($rtts.Count -gt 1) {
            $diffs = 0.0
            for ($i = 1; $i -lt $rtts.Count; $i++) { $diffs += [math]::Abs([double]$rtts[$i] - [double]$rtts[$i - 1]) }
            $jitterRtt = [math]::Round($diffs / ($rtts.Count - 1), 2)
        }
    }

    $vramVals = @($samples | Where-Object { $null -ne $_.vramPct } | ForEach-Object { [double]$_.vramPct })
    $tempVals = @($samples | Where-Object { $null -ne $_.gpuTempC } | ForEach-Object { [double]$_.gpuTempC })
    $nvVals   = @($samples | Where-Object { $null -ne $_.nvencUtilPct } | ForEach-Object { [double]$_.nvencUtilPct })
    $cpuVals  = @($samples | Where-Object { $null -ne $_.cpuPct } | ForEach-Object { [double]$_.cpuPct })
    $markerFile = Join-Path $reportDir 'incident_markers.jsonl'
    $markerCount = if (Test-Path $markerFile) { @(Get-Content $markerFile).Count } else { 0 }

    $summary = [ordered]@{
        schemaVersion          = 'nexadesk.soak.v2'
        reportDir              = $reportDir
        startedAtUtc           = $startTime.ToUniversalTime().ToString('o')
        finishedAtUtc          = (Get-Date).ToUniversalTime().ToString('o')
        actualDurationSec      = [math]::Round(((Get-Date) - $startTime).TotalSeconds, 1)
        intervalSeconds        = $IntervalSeconds
        sampleCount            = $samples.Count
        stutterEventCount      = $stutters.Count
        stutterCooldownSeconds = $stutterTracker.CooldownSeconds
        suppressedDuplicateEvents = $stutterTracker.SuppressedCount
        collectionGapCount     = $collectionGapCount
        maxSampleGapMs         = $maxSampleGapMs
        avgLoopOverheadMs      = if ($loopOverheads.Count -gt 0) { [math]::Round([double]($loopOverheads | Measure-Object -Average).Average, 1) } else { $null }
        gameRenderedFpsStatus  = 'EXTERNAL_FPS_COLLECTOR_NOT_ATTACHED (never inferred from stream FPS)'
        clientTelemetryStatus  = 'CLIENT_TELEMETRY_UNAVAILABLE (record Moonlight Android stats overlay separately)'
        networkStats           = [ordered]@{
            clientIpProbe   = if ($ClientIp) { $ClientIp } else { 'NOT_SUPPLIED' }
            clientIpSource  = $clientIpSource
            avgRttMs        = $avgRtt
            medianRttMs     = $medRtt
            p95RttMs        = $p95Rtt
            jitterMs        = $jitterRtt
            packetLossPct   = $lossPct
        }
        sunshineAnomalies      = [ordered]@{
            sunshineLogPath          = $SunshineLogPath
            nvencEncodeTimeoutsDelta = $totalNvencTimeouts
            wsasendEnobufsDelta      = $totalWsaEnobufs
            maxConcurrentSessions    = $maxObservedSessions
            displayHdr4125Events     = $totalHdr4125
        }
        incidentMarkersCount   = $markerCount
        vramPeakPct            = if ($vramVals.Count -gt 0) { ($vramVals | Measure-Object -Maximum).Maximum } else { $null }
        gpuTempMaxC            = if ($tempVals.Count -gt 0) { ($tempVals | Measure-Object -Maximum).Maximum } else { $null }
        nvencMaxPct            = if ($nvVals.Count -gt 0) { ($nvVals | Measure-Object -Maximum).Maximum } else { $null }
        cpuAvgPct              = if ($cpuVals.Count -gt 0) { [math]::Round(($cpuVals | Measure-Object -Average).Average, 2) } else { $null }
    }

    if ($stutters.Count -eq 0) {
        '[]' | Set-Content -Path $eventsJsonPath -Encoding UTF8
    } else {
        ConvertTo-Json -InputObject ($stutters.ToArray()) -Depth 5 | Set-Content -Path $eventsJsonPath -Encoding UTF8
    }
    $summary | ConvertTo-Json -Depth 5 | Set-Content -Path $summaryJsonPath -Encoding UTF8
    Remove-Item -Path $soakStateFile -Force -ErrorAction SilentlyContinue

    Write-Host ''
    Write-Host 'NEXADESK SOAK TEST SUMMARY WRITTEN:'
    Write-Host "  Samples CSV : $csvPath"
    Write-Host "  Events JSON : $eventsJsonPath"
    Write-Host "  Summary JSON: $summaryJsonPath"
}
