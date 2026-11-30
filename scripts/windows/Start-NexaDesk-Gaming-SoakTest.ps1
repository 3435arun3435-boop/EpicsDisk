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
        $adbExe = if ($env:ANDROID_HOME) { Join-Path $env:ANDROID_HOME 'platform-tools\adb.exe' } else { '' }
        if (-not $adbExe -or -not (Test-Path $adbExe)) { $adbExe = 'D:\Android\Sdk\platform-tools\adb.exe' }
        if (Test-Path $adbExe -PathType Leaf) {
            $adbAttached = @(& $adbExe devices 2>$null | Where-Object { $_ -match '^\S+\s+device$' })
            if ($adbAttached.Count -ge 1) {
                $wlanLine = & $adbExe shell "ip addr show wlan0 2>/dev/null | grep 'inet '" 2>$null | Select-Object -First 1
                if ($wlanLine -and $wlanLine -match 'inet\s+(\d+\.\d+\.\d+\.\d+)/') {
                    $candIp = $Matches[1]
                    if ($candIp -ne '127.0.0.1' -and (Test-PrivateIPv4 -Ip $candIp)) {
                        $ClientIp = $candIp
                        $clientIpSource = 'adb-wlan0-autodiscovered'
                    }
                }
            }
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
$stutters = New-Object System.Collections.Generic.List[object]
$rtts = New-Object System.Collections.Generic.List[double]
$loopOverheads = New-Object System.Collections.Generic.List[double]
$pingFailCount = 0
$pingTotalCount = 0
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
$deadline = if ($DurationSeconds -gt 0) { $startTime.AddSeconds($DurationSeconds) } else { $startTime.AddMinutes($DurationMinutes) }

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
                $stutters.Add([ordered]@{
                    timestampUtc   = $nowUtc
                    cause          = 'COLLECTION_GAP'
                    confidence     = 'HIGH'
                    observed       = "sample_gap_ms=$gapMs (expected <= $($IntervalSeconds * 1000) ms)"
                    recommendation = 'Check Windows CPU contention or blocking probe during soak loop.'
                })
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

        # 4. Audio/controller PNP check throttled every 15 ticks (~15s) to keep 1s loop fast
        if (($tick % 15) -eq 0) {
            try {
                $vb = Get-PnpDevice -Class MEDIA -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'VB-Audio|Virtual Cable' }
                $vbCableOk = [bool]$vb
                $pads = @(Get-PnpDevice -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'Xbox 360 Controller|XINPUT' })
                $ctrlCount = $pads.Count
            } catch { }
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
            try {
                $ping = New-Object System.Net.NetworkInformation.Ping
                $reply = $ping.Send($ClientIp, 800)
                if ($reply.Status -eq [System.Net.NetworkInformation.IPStatus]::Success) {
                    $clientRtt = [double]$reply.RoundtripTime
                    $rtts.Add($clientRtt)
                } else {
                    $pingFailCount++
                }
                $ping.Dispose()
            } catch {
                $pingFailCount++
            }
        }

        # 7. Read-only tail of Sunshine log anomalies & Event 4125 Auto-HDR transitions
        $nvTimeoutDelta = 0; $wsa10055Delta = 0; $activeSess = if ($sunUdpActive) { 1 } else { 0 }; $hdr4125Delta = 0
        if ($sunUdpActive -and $maxObservedSessions -lt 1) { $maxObservedSessions = 1 }
        if ($SunshineLogPath -and (Test-Path $SunshineLogPath -PathType Leaf)) {
            try {
                $len = (Get-Item $SunshineLogPath).Length
                if ($len -lt $sunLogOffset) { $sunLogOffset = 0L }
                if ($len -gt $sunLogOffset) {
                    $fs = [System.IO.File]::Open($SunshineLogPath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
                    [void]$fs.Seek($sunLogOffset, [System.IO.SeekOrigin]::Begin)
                    $sr = New-Object System.IO.StreamReader($fs)
                    $chunk = $sr.ReadToEnd()
                    $sr.Close(); $fs.Close()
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
        }
        if (($tick % 10) -eq 0) {
            try {
                $ev = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Display'; Id=4125; StartTime=$lastHdrCheck} -ErrorAction SilentlyContinue)
                $hdr4125Delta = $ev.Count
                $totalHdr4125 += $hdr4125Delta
                $lastHdrCheck = $now
            } catch { }
        }

        # 8. Event classification
        if ($nvTimeoutDelta -gt 0) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'NVENC_ENCODING_BOTTLENECK'; confidence = 'HIGH'
                observed = "nvenc_encode_wait_timeout_delta=$nvTimeoutDelta, active_sessions=$activeSess"
                recommendation = 'Limit stream to 1 active client on GTX 1650 and disable Windows Auto HDR if Event 4125 coincides.'
            })
        }
        if ($wsa10055Delta -gt 0) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'NETWORK_CONGESTION'; confidence = 'HIGH'
                observed = "wsasend_10055_delta=$wsa10055Delta"
                recommendation = 'Kernel UDP send buffer exhausted (WSAENOBUFS 10055): ensure single client and cap 2.4 GHz bitrate <= 8 Mbps.'
            })
        }
        if ($null -ne $vramPct -and $vramPct -ge 88.0) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'VRAM_PRESSURE'; confidence = 'HIGH'
                observed = "vram_pressure_pct=$vramPct% (${vramUsed}/${vramTotal} MB)"
                recommendation = 'Lower in-game textures/resolution or close browser GPU tabs.'
            })
        }
        if ($null -ne $gpuTemp -and $gpuTemp -ge 84.0) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'THERMAL_OR_POWER_THROTTLING'; confidence = 'HIGH'
                observed = "gpu_temp_c=$gpuTemp"
                recommendation = 'Improve cooling or cap game FPS.'
            })
        }
        if ($null -ne $nvencUtil -and $nvencUtil -ge 85) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'NVENC_ENCODING_BOTTLENECK'; confidence = 'HIGH'
                observed = "nvenc_util_pct=$nvencUtil%"
                recommendation = 'Lower stream target resolution/FPS cleanly.'
            })
        }
        if ($null -ne $clientRtt -and $clientRtt -ge 50.0) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'NETWORK_JITTER'; confidence = 'MEDIUM'
                observed = "client_rtt_ms=$clientRtt on $ClientIp"
                recommendation = 'Enable Audio FX ON, keep bitrate 8-10 Mbps on 2.4 GHz Wi-Fi, or move closer/use Ethernet.'
            })
        }
        if (-not $sunPid) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'UNKNOWN'; confidence = 'HIGH'
                observed = 'sunshine_running=false'
                recommendation = 'Sunshine exited or was stopped during soak test.'
            })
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
        $sleepMs = [int]([math]::Max(100, ($IntervalSeconds * 1000) - [int]$loopOverMs))
        Start-Sleep -Milliseconds $sleepMs
    }
} finally {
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
