<#
.SYNOPSIS
    Starts a 30-minute (configurable) real-gameplay Gaming Stability & Network Soak Diagnostic session.
.DESCRIPTION
    Measures live Windows CPU, RAM, NVIDIA GTX 1650 GPU/VRAM/NVENC/Thermal/Clock telemetry,
    Wi-Fi/VPN network metrics (RTT/median/P95/jitter/loss when -ClientIp is supplied),
    Sunshine TCP/UDP stream state, VB-CABLE audio readiness, and XInput/controller checks.
    Never fabricates game-rendered FPS or Moonlight Android client overlay telemetry.
#>
[CmdletBinding()]
param(
    [int]$DurationMinutes = 30,
    [int]$DurationSeconds = 0,
    [int]$IntervalSeconds = 5,
    [string]$ClientIp = '',
    [string]$GameProcess = '',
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
    if ($ClientIp) { $argList += @('-ClientIp', ('"' + $ClientIp + '"')) }
    if ($GameProcess) { $argList += @('-GameProcess', ('"' + $GameProcess + '"')) }

    $bgProc = Start-Process -FilePath 'powershell.exe' -ArgumentList ($argList -join ' ') -WindowStyle Hidden -PassThru
    Start-Sleep -Seconds 1
    Write-Host ("NEXADESK SOAK TEST STARTED (Background PID {0}, Target {1} min)." -f $bgProc.Id, $DurationMinutes)
    Write-Host 'Stop anytime cleanly with: .\scripts\windows\Stop-NexaDesk-Gaming-SoakTest.ps1'
    exit 0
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
    gameProcess    = $GameProcess
    startedAtUtc   = (Get-Date).ToUniversalTime().ToString('o')
} | ConvertTo-Json -Depth 3 | Set-Content -Path $soakStateFile -Encoding UTF8

Write-Host '======================================================='
Write-Host '       NEXADESK 30-MIN GAMING STABILITY SOAK TEST      '
Write-Host '======================================================='
Write-Host "Report Directory : $reportDir"
Write-Host ("Target Duration  : {0} minute(s) | Interval: {1}s" -f $DurationMinutes, $IntervalSeconds)
Write-Host ("Client IP Probe  : {0}" -f $(if ($ClientIp) { $ClientIp } else { 'Not supplied (Host-only metrics; supply -ClientIp for RTT/jitter/loss)' }))
Write-Host ("Target Game      : {0}" -f $(if ($GameProcess) { $GameProcess } else { 'Auto-scan non-host session' }))
Write-Host ''
Write-Host 'Play your game naturally on Android Moonlight. Stop early anytime via Ctrl+C or Stop-NexaDesk-Gaming-SoakTest.ps1.'

'timestamp_utc,elapsed_s,cpu_pct,ram_used_mb,ram_total_mb,gpu_temp_c,gpu_util_pct,nvenc_util_pct,vram_used_mb,vram_total_mb,vram_pressure_pct,gpu_clock_mhz,gpu_power_w,sunshine_pid,sunshine_udp_active,game_alive,game_rendered_fps,stream_target_fps,wifi_band,wifi_link_mbps,wifi_signal_pct,client_rtt_ms,vb_cable_ok,controller_present_count' |
    Set-Content -Path $csvPath -Encoding UTF8

$samples = New-Object System.Collections.Generic.List[object]
$stutters = New-Object System.Collections.Generic.List[object]
$rtts = New-Object System.Collections.Generic.List[double]
$pingFailCount = 0
$pingTotalCount = 0

$startTime = Get-Date
$deadline = if ($DurationSeconds -gt 0) { $startTime.AddSeconds($DurationSeconds) } else { $startTime.AddMinutes($DurationMinutes) }

try {
    while ((Get-Date) -lt $deadline) {
        if (Test-Path $stopFlagFile) {
            Write-Host 'Stop signal received; finalizing soak report...'
            break
        }

        $nowUtc = (Get-Date).ToUniversalTime().ToString('o')
        $elapsed = [math]::Round(((Get-Date) - $startTime).TotalSeconds, 1)

        # CPU + Memory (read-only WMI/CIM)
        $cpuPct = $null
        $ramTotalMb = 0
        $ramUsedMb = 0
        try {
            $os = Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue
            if ($os) {
                $ramTotalMb = [int]([double]$os.TotalVisibleMemorySize / 1024)
                $ramFreeMb = [int]([double]$os.FreePhysicalMemory / 1024)
                $ramUsedMb = $ramTotalMb - $ramFreeMb
            }
            $cpuSample = Get-Counter '\Processor(_Total)\% Processor Time' -ErrorAction SilentlyContinue
            if ($cpuSample) {
                $cpuPct = [math]::Round([double]$cpuSample.CounterSamples[0].CookedValue, 1)
            }
        } catch { }

        # GPU + NVENC + VRAM + Thermals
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

        # Sunshine & Audio & Controller
        $sunStatus = Get-NexaDeskSunshineStatus -CheckIp '127.0.0.1'
        $vbCableOk = $false
        $ctrlCount = 0
        try {
            $vb = Get-PnpDevice -Class MEDIA -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'VB-Audio|Virtual Cable' }
            $vbCableOk = [bool]$vb
            $pads = @(Get-PnpDevice -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'OK' -and $_.FriendlyName -match 'Xbox 360 Controller|XINPUT' })
            $ctrlCount = $pads.Count
        } catch { }

        # Game process check (explicit only; game_rendered_fps NOT fabricated)
        $gameAlive = $false
        if ($GameProcess) {
            $gameAlive = [bool](Get-Process -Name ($GameProcess -replace '\.exe$', '') -ErrorAction SilentlyContinue)
        }

        # Wi-Fi link & optional Client RTT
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
        if ($ClientIp) {
            $pingTotalCount++
            try {
                $ping = New-Object System.Net.NetworkInformation.Ping
                $reply = $ping.Send($ClientIp, 1000)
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

        # Root-cause event classification on threshold exceedance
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
                observed = "client_rtt_ms=$clientRtt"
                recommendation = 'Enable Audio FX ON, keep bitrate 8-10 Mbps on 2.4 GHz Wi-Fi, or move closer/use Ethernet.'
            })
        }
        if ($sunStatus.Running -eq $false) {
            $stutters.Add([ordered]@{
                timestampUtc = $nowUtc; cause = 'UNKNOWN'; confidence = 'HIGH'
                observed = 'sunshine_running=false'
                recommendation = 'Sunshine exited or was stopped during soak test.'
            })
        }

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
            sunshinePid    = $sunStatus.ProcessId
            streamUdp      = $sunStatus.StreamUdpActive
            clientRttMs    = $clientRtt
            vbCableOk      = $vbCableOk
            ctrlCount      = $ctrlCount
        }
        $samples.Add($row)

        $csvLine = '{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10},{11},{12},{13},{14},{15},NOT_MEASURED,60,"{16}","{17}","{18}",{19},{20},{21}' -f `
            $nowUtc, $elapsed, $cpuPct, $ramUsedMb, $ramTotalMb, $gpuTemp, $gpuUtil, $nvencUtil, `
            $vramUsed, $vramTotal, $vramPct, $gpuClock, $gpuPower, $sunStatus.ProcessId, `
            $sunStatus.StreamUdpActive, $gameAlive, $wifiBand, $wifiMbps, $wifiSig, `
            $(if ($null -ne $clientRtt) { $clientRtt } else { '' }), $vbCableOk, $ctrlCount
        Add-Content -Path $csvPath -Value $csvLine -Encoding UTF8

        Start-Sleep -Seconds $IntervalSeconds
    }
} finally {
    # Compute summary stats accurately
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

    $summary = [ordered]@{
        schemaVersion          = 'nexadesk.soak.v1'
        reportDir              = $reportDir
        startedAtUtc           = $startTime.ToUniversalTime().ToString('o')
        finishedAtUtc          = (Get-Date).ToUniversalTime().ToString('o')
        actualDurationSec      = [math]::Round(((Get-Date) - $startTime).TotalSeconds, 1)
        sampleCount            = $samples.Count
        stutterEventCount      = $stutters.Count
        gameRenderedFpsStatus  = 'EXTERNAL_FPS_COLLECTOR_NOT_ATTACHED (never inferred from stream FPS)'
        clientTelemetryStatus  = 'CLIENT_TELEMETRY_UNAVAILABLE (record Moonlight Android stats overlay separately)'
        networkStats           = [ordered]@{
            clientIpProbe   = if ($ClientIp) { $ClientIp } else { 'NOT_SUPPLIED' }
            avgRttMs        = $avgRtt
            medianRttMs     = $medRtt
            p95RttMs        = $p95Rtt
            jitterMs        = $jitterRtt
            packetLossPct   = $lossPct
        }
        vramPeakPct            = if ($vramVals.Count -gt 0) { ($vramVals | Measure-Object -Maximum).Maximum } else { $null }
        gpuTempMaxC            = if ($tempVals.Count -gt 0) { ($tempVals | Measure-Object -Maximum).Maximum } else { $null }
        nvencMaxPct            = if ($nvVals.Count -gt 0) { ($nvVals | Measure-Object -Maximum).Maximum } else { $null }
        cpuAvgPct              = if ($cpuVals.Count -gt 0) { [math]::Round(($cpuVals | Measure-Object -Average).Average, 2) } else { $null }
    }

    if ($stutters.Count -eq 0) {
        '[]' | Set-Content -Path $eventsJsonPath -Encoding UTF8
    } else {
        ConvertTo-Json -InputObject @($stutters) -Depth 5 | Set-Content -Path $eventsJsonPath -Encoding UTF8
    }
    $summary | ConvertTo-Json -Depth 5 | Set-Content -Path $summaryJsonPath -Encoding UTF8
    Remove-Item -Path $soakStateFile -Force -ErrorAction SilentlyContinue

    Write-Host ''
    Write-Host 'NEXADESK SOAK TEST SUMMARY WRITTEN:'
    Write-Host "  Samples CSV : $csvPath"
    Write-Host "  Events JSON : $eventsJsonPath"
    Write-Host "  Summary JSON: $summaryJsonPath"
}
