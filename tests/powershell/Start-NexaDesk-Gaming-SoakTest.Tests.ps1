# Pester 3.4+ / 5.x compatible test suite for NexaDesk Gaming Soak Telemetry & Diagnostics
Set-StrictMode -Version Latest

Describe 'NexaDesk Gaming Soak Collector and Diagnostics' {
    BeforeAll {
        $testBase = if ($PSScriptRoot) { $PSScriptRoot } else { Join-Path (Get-Location) 'tests\powershell' }
        $repoRoot = Resolve-Path (Join-Path $testBase '..\..')
        $commonPath = Join-Path $repoRoot 'scripts\windows\NexaDesk-Gaming-Common.ps1'
        $soakScriptPath = Join-Path $repoRoot 'scripts\windows\Start-NexaDesk-Gaming-SoakTest.ps1'
        . $commonPath

        function Assert-NexaCondition {
            param([bool]$Condition, [string]$Message)
            if (-not $Condition) {
                throw "ASSERTION_FAILED: $Message"
            }
        }
    }

    Context 'Scheduling and Configuration (Bug B1 & Validation)' {
        It '01. Schedules exactly one sample per second on monotonic clock without drift' {
            $clockState = [pscustomobject]@{ Ms = 0.0 }
            $provider = { $clockState.Ms }.GetNewClosure()
            $sched = New-NexaDeskSampleScheduler -IntervalSeconds 1 -ClockMsProvider $provider
            $ticks = @()
            foreach ($ms in @(0.0, 1005.0, 2003.0, 3001.0)) {
                $clockState.Ms = $ms
                $ticks += (Step-NexaDeskSampleScheduler -Scheduler $sched)
            }
            Assert-NexaCondition ($ticks.Count -eq 4) 'Expected 4 samples across 0..3s'
            Assert-NexaCondition ($ticks[0].SequenceNumber -eq 0 -and $ticks[3].SequenceNumber -eq 3) 'Sequence increments 0..3'
            Assert-NexaCondition ($sched.MissedIntervals -eq 0) 'No missed intervals on timely ticks'
            Assert-NexaCondition ($ticks[1].RecommendedSleepMs -ge 990 -and $ticks[1].RecommendedSleepMs -le 1000) 'Subtracted 5ms jitter from sleep budget'
        }

        It '02. Records delayed sample delay and explicit missed intervals without duplicate rows' {
            $sched = New-NexaDeskSampleScheduler -IntervalSeconds 1
            $t0 = Step-NexaDeskSampleScheduler -Scheduler $sched -ObservedNowMs 0.0
            $t1 = Step-NexaDeskSampleScheduler -Scheduler $sched -ObservedNowMs 2550.0
            Assert-NexaCondition ($t0.SlotIndex -eq 0) 'First slot should be 0'
            Assert-NexaCondition ($t1.SlotIndex -eq 2) 'Slot jumps cleanly to 2'
            Assert-NexaCondition ($t1.MissedIntervalsDelta -eq 1) 'Exactly 1 missed interval recorded'
            Assert-NexaCondition ($t1.SchedulingDelayMs -eq 550.0) 'Scheduling delay 550.0 ms recorded'
            Assert-NexaCondition ($sched.MissedIntervals -eq 1) 'Total missed intervals equals 1'
        }

        It '03. Prevents duplicate scheduled timestamps when woken early' {
            $sched = New-NexaDeskSampleScheduler -IntervalSeconds 1
            $a = Step-NexaDeskSampleScheduler -Scheduler $sched -ObservedNowMs 0.0
            $b = Step-NexaDeskSampleScheduler -Scheduler $sched -ObservedNowMs 150.0
            $c = Step-NexaDeskSampleScheduler -Scheduler $sched -ObservedNowMs 300.0
            Assert-NexaCondition ($a.SlotIndex -lt $b.SlotIndex -and $b.SlotIndex -lt $c.SlotIndex) 'SlotIndex stays strictly increasing'
            Assert-NexaCondition ($a.ScheduledTimestampUtc -ne $b.ScheduledTimestampUtc -and $b.ScheduledTimestampUtc -ne $c.ScheduledTimestampUtc) 'Scheduled UTC timestamps never duplicate'
        }

        It '04. Calculates accurate elapsed duration and writes 1s samples in real dry run' {
            $tmp = Join-Path $env:TEMP ("nexadesk-pester-soak-" + $PID + "-" + (Get-Random))
            try {
                & $soakScriptPath -DurationSeconds 2 -IntervalSeconds 1 -StateDirOverride $tmp -SkipHardwareProbes | Out-Null
                $rep = Get-ChildItem (Join-Path $tmp 'soak-reports') -Directory | Select-Object -First 1
                Assert-NexaCondition ($null -ne $rep) 'Created isolated soak report dir'
                $sum = Get-Content (Join-Path $rep.FullName 'summary.json') -Raw | ConvertFrom-Json
                $csv = @(Import-Csv (Join-Path $rep.FullName 'samples.csv'))
                Assert-NexaCondition ($sum.sampleCount -eq 2 -and $csv.Count -eq 2) "Expected 2 samples for 2s @ 1s interval (got $($csv.Count))"
                Assert-NexaCondition ($sum.actualDurationSec -ge 1.8 -and $sum.actualDurationSec -le 6.0) "Elapsed duration realistic: $($sum.actualDurationSec)"
                Assert-NexaCondition ([int]$csv[0].sample_seq -eq 0 -and [int]$csv[1].sample_seq -eq 1) 'Sample sequence is 0,1'
            } finally {
                Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
            }
        }

        It '18. Rejects invalid interval, duration, loopback, and non-LAN ClientIp config' {
            $threwInterval = $false; try { Test-NexaDeskSoakConfig -IntervalSeconds 0 } catch { $threwInterval = $true }
            $threwNegDur = $false; try { Test-NexaDeskSoakConfig -DurationMinutes -1 } catch { $threwNegDur = $true }
            $threwZeroDur = $false; try { Test-NexaDeskSoakConfig -DurationMinutes 0 -DurationSeconds 0 } catch { $threwZeroDur = $true }
            $threwLoopback = $false; try { Test-NexaDeskSoakConfig -ClientIp '127.0.0.1' } catch { $threwLoopback = $true }
            $threwBadIp = $false; try { Test-NexaDeskSoakConfig -ClientIp '8.8.8.8' } catch { $threwBadIp = $true }
            Assert-NexaCondition ($threwInterval -and $threwNegDur -and $threwZeroDur -and $threwLoopback -and $threwBadIp) 'All invalid config variants must throw'
        }
    }

    Context 'Controller Discovery (Bug B2)' {
        It '05. Recognizes virtual Xbox 360 controllers in XnaComposite and distinguishes present vs connected' {
            $mockDevs = @(
                [pscustomobject]@{ Class = 'XnaComposite'; FriendlyName = 'Xbox 360 Controller for Windows'; Status = 'OK'; InstanceId = 'USB\VID_045E&PID_028E\01' },
                [pscustomobject]@{ Class = 'HIDClass'; FriendlyName = 'HID-compliant game controller'; Status = 'OK'; InstanceId = 'HID\VID_045E&PID_028E&IG_00\3&8968588&0&0000' },
                [pscustomobject]@{ Class = 'XnaComposite'; FriendlyName = 'Xbox 360 Controller for Windows'; Status = 'Unknown'; InstanceId = 'USB\VID_045E&PID_028E\02' },
                [pscustomobject]@{ Class = 'System'; FriendlyName = 'Nefarius Virtual Gamepad Emulation Bus'; Status = 'OK'; InstanceId = 'ROOT\SYSTEM\0001' }
            )
            $res = Resolve-NexaDeskControllersFromDevices -Devices $mockDevs
            Assert-NexaCondition ($res.PresentCount -eq 2) "Expected 2 present Xbox 360 controllers (got $($res.PresentCount))"
            Assert-NexaCondition ($res.ConnectedCount -eq 1) "Expected 1 OK/connected Xbox 360 controller (got $($res.ConnectedCount))"
            Assert-NexaCondition ($res.BusDevices.Count -eq 1) 'Virtual bus tracked separately in BusDevices'
            Assert-NexaCondition ($res.Controllers[0].DetectionSource -eq 'PnP:XnaComposite') 'Detection source preserves PnP:XnaComposite'
        }

        It '06. Detects physical HID DualSense and Bluetooth Xbox controllers' {
            $mockDevs = @(
                [pscustomobject]@{ Class = 'HIDClass'; FriendlyName = 'DualSense Wireless Controller'; Status = 'OK'; InstanceId = 'HID\VID_054C&PID_0CE6\01' },
                [pscustomobject]@{ Class = 'Bluetooth'; FriendlyName = 'Xbox Wireless Controller'; Status = 'OK'; InstanceId = 'BTHENUM\DEV_001122334455' }
            )
            $res = Resolve-NexaDeskControllersFromDevices -Devices $mockDevs
            Assert-NexaCondition ($res.PresentCount -eq 2 -and $res.ConnectedCount -eq 2) 'Detects physical HID and Bluetooth controllers cleanly'
        }

        It '07. Rejects false positives from audio, storage, network, keyboard, and system controllers' {
            $mockDevs = @(
                [pscustomobject]@{ Class = 'System'; FriendlyName = 'High Definition Audio Controller'; Status = 'OK'; InstanceId = 'PCI\VEN_8086' },
                [pscustomobject]@{ Class = 'HIDClass'; FriendlyName = 'HID-compliant system controller'; Status = 'OK'; InstanceId = 'HID\VID_2A7A' },
                [pscustomobject]@{ Class = 'HIDClass'; FriendlyName = 'HID Keyboard Device'; Status = 'OK'; InstanceId = 'HID\KBD' },
                [pscustomobject]@{ Class = 'System'; FriendlyName = 'Standard NVM Express Controller'; Status = 'OK'; InstanceId = 'PCI\NVME' }
            )
            $res = Resolve-NexaDeskControllersFromDevices -Devices $mockDevs
            Assert-NexaCondition ($res.PresentCount -eq 0 -and $res.ConnectedCount -eq 0) 'Zero false positives from non-gamepad devices'
        }
    }

    Context 'Automatic Game-Process Discovery (Bug B3)' {
        It '08. Auto-detects multiple game candidates and game library paths while ignoring host apps' {
            $procs = @(
                [pscustomobject]@{ ProcessName = 'sunshine'; Id = 10; WorkingSet64 = 120MB; Path = 'D:\NexaDesk\Tools\Sunshine\sunshine.exe' },
                [pscustomobject]@{ ProcessName = 'TLOU-I'; Id = 1968; WorkingSet64 = 6200MB; Path = 'D:\Games\The Last of Us - Part I\tlou-i.exe' }
            )
            $tlou = Resolve-NexaDeskGameProcessStatus -Processes $procs
            Assert-NexaCondition ($tlou.GameAlive -eq $true -and $tlou.ProcessId -eq 1968) 'Auto-detects TLOU-I case-insensitively'

            $otherGameProcs = @(
                [pscustomobject]@{ ProcessName = 'SpaceAdventure'; Id = 444; WorkingSet64 = 3500MB; Path = 'D:\Steam\steamapps\common\SpaceAdventure\SpaceAdventure.exe' }
            )
            $other = Resolve-NexaDeskGameProcessStatus -Processes $otherGameProcs
            Assert-NexaCondition ($other.GameAlive -eq $true -and $other.DetectionMode -eq 'AutoGamePath') 'Supports non-TLOU games via install path heuristic'

            $idleProcs = @([pscustomobject]@{ ProcessName = 'sunshine'; Id = 10; WorkingSet64 = 120MB; Path = 'D:\Tools\sunshine.exe' })
            $none = Resolve-NexaDeskGameProcessStatus -Processes $idleProcs
            Assert-NexaCondition ($none.GameAlive -eq $false) 'Reports GameAlive=$false when no game is running'
        }

        It '09. Honors explicit GameProcess override' {
            $procs = @(
                [pscustomobject]@{ ProcessName = 'tlou-i'; Id = 100; WorkingSet64 = 4000MB },
                [pscustomobject]@{ ProcessName = 'CustomBench'; Id = 200; WorkingSet64 = 500MB }
            )
            $res = Resolve-NexaDeskGameProcessStatus -Processes $procs -ExplicitGameProcess 'custombench.exe'
            Assert-NexaCondition ($res.GameAlive -eq $true -and $res.ProcessId -eq 200 -and $res.DetectionMode -eq 'Explicit') 'Explicit override selects custombench.exe'
        }

        It '10. Tracks game Started, Exited, and Restarted transitions accurately' {
            $life = [pscustomobject]@{ IsAlive = $false; LastPid = $null; LastName = ''; Transitions = (New-Object System.Collections.Generic.List[object]) }
            $up = [pscustomobject]@{ GameAlive = $true; ProcessName = 'eldenring'; ProcessId = 100 }
            $down = [pscustomobject]@{ GameAlive = $false; ProcessName = ''; ProcessId = $null }
            $restarted = [pscustomobject]@{ GameAlive = $true; ProcessName = 'eldenring'; ProcessId = 200 }

            $e1 = Update-NexaDeskGameLifecycle -State $life -GameStatus $up
            $e2 = Update-NexaDeskGameLifecycle -State $life -GameStatus $restarted
            $e3 = Update-NexaDeskGameLifecycle -State $life -GameStatus $down
            Assert-NexaCondition ($e1 -eq 'Started' -and $e2 -eq 'Restarted' -and $e3 -eq 'Exited') 'Lifecycle detects Start -> Restart -> Exit cleanly'
            Assert-NexaCondition ($life.Transitions.Count -eq 3) 'All 3 lifecycle transitions logged'
        }
    }

    Context 'Concurrent-Read Safe CSV Writing (Bug B4)' {
        It '11. Supports concurrent FileShare.ReadWrite reads while writing rows' {
            $tmpCsv = Join-Path $env:TEMP ("nexadesk-csv-conc-" + $PID + "-" + (Get-Random) + ".csv")
            try {
                $writer = New-NexaDeskSafeCsvWriter -Path $tmpCsv -Headers @('a', 'b')
                $readFs = [System.IO.File]::Open($tmpCsv, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
                try {
                    $ok = Write-NexaDeskCsvLineSafe -Writer $writer -Line '1,ok'
                    Assert-NexaCondition ($ok -eq $true -and $writer.FailureCount -eq 0) 'Write succeeds while concurrent reader holds ReadWrite share'
                    $sr = New-Object System.IO.StreamReader($readFs)
                    $content = $sr.ReadToEnd()
                    $sr.Dispose()
                    Assert-NexaCondition ($content -match 'a,b' -and $content -match '1,ok') 'Concurrent reader observes flushed header and row'
                } finally {
                    $readFs.Dispose()
                }
            } finally {
                Remove-Item -Path $tmpCsv -Force -ErrorAction SilentlyContinue
            }
        }

        It '12. Escapes commas, embedded quotes, and newlines according to RFC 4180' {
            $escaped = Format-NexaDeskCsvField -Value 'Wi-Fi, "5G" Test'
            Assert-NexaCondition ($escaped -eq '"Wi-Fi, ""5G"" Test"') "Unexpected CSV escaping: $escaped"
            $parsed = ("col`n$escaped" | ConvertFrom-Csv)
            Assert-NexaCondition ($parsed[0].col -eq 'Wi-Fi, "5G" Test') 'Roundtrip ConvertFrom-Csv preserves value'
        }

        It '13. Retries transient IOException file locks and buffers failed rows without silent loss' {
            $tmpCsv = Join-Path $env:TEMP ("nexadesk-csv-retry-" + $PID + "-" + (Get-Random) + ".csv")
            try {
                $writer = New-NexaDeskSafeCsvWriter -Path $tmpCsv -Headers @('seq', 'val') -MaxRetries 3 -RetryDelayMs 10
                $writer.OpenStreamOverride = {
                    param($p, $att)
                    if ($att -lt 2) { throw [System.IO.IOException]::new('Simulated external lock') }
                    return [System.IO.File]::Open($p, [System.IO.FileMode]::Append, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)
                }
                $ok = Write-NexaDeskCsvLineSafe -Writer $writer -Line '0,recovered'
                Assert-NexaCondition ($ok -eq $true -and $writer.RetryCount -eq 2 -and $writer.FailureCount -eq 0) 'Succeeded after 2 retries'

                $writer.OpenStreamOverride = { param($p, $att) throw [System.IO.IOException]::new('Persistent lock') }
                $failOk = Write-NexaDeskCsvLineSafe -Writer $writer -Line '1,buffered'
                Assert-NexaCondition ($failOk -eq $false -and $writer.FailureCount -eq 1 -and $writer.PendingLines.Count -eq 1 -and $writer.Errors.Count -eq 1) 'Buffers failed row and logs error without silent loss'

                $writer.OpenStreamOverride = $null
                $flushOk = Write-NexaDeskCsvLineSafe -Writer $writer -Line '2,flushed'
                $rows = @(Import-Csv $tmpCsv)
                Assert-NexaCondition ($flushOk -eq $true -and $writer.PendingLines.Count -eq 0 -and $rows.Count -eq 3) 'Pending row flushed once lock cleared'
            } finally {
                Remove-Item -Path $tmpCsv -Force -ErrorAction SilentlyContinue
            }
        }
    }

    Context 'Telemetry Honesty and Diagnostics (Phases C-F)' {
        It '14. Marks missing client telemetry unavailable instead of substituting zero' {
            $ct = New-NexaDeskClientTelemetryState -AdbConnected $false -Reason 'ADB_NOT_CONNECTED'
            Assert-NexaCondition ($ct.status -eq 'UNAVAILABLE' -and $ct.reason -eq 'ADB_NOT_CONNECTED') 'Explicit UNAVAILABLE status and reason'
            Assert-NexaCondition ($null -eq $ct.avg_fps -and $null -eq $ct.decode_latency_ms -and $null -eq $ct.frame_drops -and $null -eq $ct.skin_temp_c) 'Never substitutes 0 for missing client metrics'
        }

        It '15. Handles unavailable ADB cleanly without throwing or fabricating LAN IPs' {
            $parsed = Resolve-NexaDeskAdbIpFromLines -DevicesOutput @('List of devices attached') -IpCommandOutput @()
            Assert-NexaCondition ($parsed.ClientIp -eq '' -and $parsed.Source -eq 'none') 'Returns empty ClientIp when ADB has zero devices'
        }

        It '16. Emits SUNSHINE_PROCESS_FAILURE with epistemic metadata when sunshine_pid is missing' {
            $samples = @([pscustomobject]@{ timestamp_utc = '2026-12-04T00:00:00Z'; sunshine_pid = $null; vram_pressure_pct = 30; gpu_util_pct = 10; client_rtt_ms = 3; sample_gap_ms = 0; nvenc_timeouts_delta = 0; hdr_4125_delta = 0 })
            $diag = Resolve-NexaDeskDiagnosticEvents -Samples $samples
            $sunFail = $diag | Where-Object { $_.cause -eq 'SUNSHINE_PROCESS_FAILURE' } | Select-Object -First 1
            Assert-NexaCondition ($null -ne $sunFail -and $sunFail.epistemic_status -eq 'MEASURED' -and $sunFail.confidence -eq 'HIGH') 'Detects missing Sunshine PID cleanly'
        }

        It '17. Emits COLLECTION_GAP, NVENC_TIMEOUT, VRAM_PRESSURE, GPU_RESOURCE_PRESSURE, NETWORK_JITTER, NETWORK_TIMEOUT, and UNKNOWN' {
            $emptyDiag = Resolve-NexaDeskDiagnosticEvents -Samples @()
            Assert-NexaCondition ($emptyDiag[0].cause -eq 'UNKNOWN') 'Empty sample list reports UNKNOWN'

            $samples = @(
                [pscustomobject]@{ timestamp_utc = '2026-12-04T00:00:00Z'; sunshine_pid = 123; nvenc_timeouts_delta = 1; hdr_4125_delta = 1; vram_pressure_pct = 90.5; gpu_util_pct = 98; client_rtt_ms = 88; sample_gap_ms = 4729.5; ping_timed_out = $false },
                [pscustomobject]@{ timestamp_utc = '2026-12-04T00:00:02Z'; sunshine_pid = 123; nvenc_timeouts_delta = 0; hdr_4125_delta = 0; vram_pressure_pct = 50.0; gpu_util_pct = 50; client_rtt_ms = ''; sample_gap_ms = 1000; ping_timed_out = 'True' }
            )
            $diag = Resolve-NexaDeskDiagnosticEvents -Samples $samples
            $causes = @($diag | ForEach-Object { $_.cause })
            foreach ($expected in @('NVENC_TIMEOUT', 'VRAM_PRESSURE', 'GPU_RESOURCE_PRESSURE', 'NETWORK_JITTER', 'NETWORK_TIMEOUT', 'COLLECTION_GAP')) {
                Assert-NexaCondition ($causes -contains $expected) "Missing expected classification: $expected"
            }
            $nv = $diag | Where-Object { $_.cause -eq 'NVENC_TIMEOUT' } | Select-Object -First 1
            Assert-NexaCondition ($nv.epistemic_status -eq 'INFERRED' -and $null -ne $nv.supporting_telemetry) 'Overlapping AutoHDR+VRAM NVENC event labeled INFERRED, not sole causation'
        }

        It '19. Generates non-mutating GTX 1650 Sunshine profiles and honest Network/Memory reports' {
            $recs = Get-NexaDeskSunshineProfileRecommendations -NvencTimeoutsObserved $true -IsWifi24Ghz $true
            Assert-NexaCondition ($recs.sunshineConfMutated -eq $false -and $recs.requiresOwnerApproval -eq $true) 'Profiles never mutate sunshine.conf'
            Assert-NexaCondition ($recs.proposedProfiles.Count -eq 4 -and (@($recs.proposedProfiles | Where-Object { $_.validated }).Count -eq 4)) 'All 4 encoder profiles validated against Sunshine schema'

            $net = Resolve-NexaDeskNetworkProfileComparison -LanStatus ([pscustomobject]@{
                EthernetUp = $false; HasEthernetAdapter = $true; Primary = [pscustomobject]@{ Description = 'Realtek RTL8188ETV' }
                WifiDetails = [pscustomobject]@{ SSID = 'Jio fiber 5G'; Band = '2.4 GHz'; RadioType = '802.11n'; LinkRateMbps = '72.2' }
            })
            Assert-NexaCondition ($net.observedAdapter.ethernetStatus -eq 'Disconnected') 'Detects disconnected Gigabit Ethernet'
            Assert-NexaCondition ($net.profiles[2].status -match 'UNAVAILABLE_HARDWARE') 'Refuses to claim 5 GHz tested on 802.11n adapter'
        }

        It '20. Discovers ADB rndis0 USB-tethered IP when PreferRndis is set and maps active transport by client subnet' {
            $devLines = @('List of devices attached', 'ZA222JHFMZ device usb:1-1 product:fogos model:moto_g34_5G transport_id:4')
            $ipLines = @(
                '21: rndis0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc pfifo_fast state UP',
                '    inet 10.163.36.27/24 brd 10.163.36.255 scope global rndis0',
                '22: wlan0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc mq state UP',
                '    inet 10.179.80.12/24 brd 10.179.80.255 scope global wlan0'
            )
            $rndisRes = Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devLines -IpCommandOutput $ipLines -PreferRndis
            Assert-NexaCondition ($rndisRes.ClientIp -eq '10.163.36.27' -and $rndisRes.Source -eq 'adb-rndis-autodiscovered') "Expected rndis0 IP, got $($rndisRes.ClientIp) ($($rndisRes.Source))"
            $wlanRes = Resolve-NexaDeskAdbIpFromLines -DevicesOutput $devLines -IpCommandOutput $ipLines
            Assert-NexaCondition ($wlanRes.ClientIp -eq '10.179.80.12' -and $wlanRes.Source -eq 'adb-wlan0-autodiscovered') "Expected wlan0 IP without PreferRndis, got $($wlanRes.ClientIp)"

            $lanMock = [pscustomobject]@{
                HasLan = $true
                EthernetUp = $false
                HasEthernetAdapter = $true
                Primary = [pscustomobject]@{ Description = 'Realtek RTL8188ETV'; IPAddress = '10.179.80.30'; IsWifi = $true; IsUsbRndis = $false }
                AllLanInterfaces = @(
                    [pscustomobject]@{ Description = 'Realtek RTL8188ETV'; IPAddress = '10.179.80.30'; IsWifi = $true; IsUsbRndis = $false },
                    [pscustomobject]@{ Description = 'Remote NDIS Compatible Device #3'; IPAddress = '10.163.36.196'; IsWifi = $false; IsUsbRndis = $true }
                )
            }
            $trRndis = Resolve-NexaDeskActiveTransport -LanStatus $lanMock -ClientIp '10.163.36.27'
            Assert-NexaCondition ($trRndis.ConnectionType -eq 'USB-RNDIS' -and $trRndis.AdapterName -match 'Remote NDIS') 'Matches USB-RNDIS adapter when probing RNDIS client IP'
            $trWifi = Resolve-NexaDeskActiveTransport -LanStatus $lanMock -ClientIp '10.179.80.12'
            Assert-NexaCondition ($trWifi.ConnectionType -eq 'Wi-Fi' -and $trWifi.AdapterName -match 'RTL8188ETV') 'Matches Wi-Fi adapter when probing Wi-Fi client IP'
        }

        It '21. Counts each NVENC timeout encoder restart once even when timeout, Creating encoder, and teardown appear together or across chunks' {
            $logState = New-NexaDeskSunshineLogState
            $chunk1 = @(
                '[2026-12-09 20:17:30.940]: Info: Creating encoder [hevc_nvenc]',
                '[2026-12-09 20:31:17.699]: Error: NvEnc: frame 55161 encode wait timeout',
                '[2026-12-09 20:31:17.699]: Info: Creating encoder [hevc_nvenc]',
                '[2026-12-09 20:31:17.700]: Info: Starting async encoder teardown',
                '[2026-12-09 20:31:18.777]: Error: NvEnc: frame 55176 encode wait timeout',
                '[2026-12-09 20:31:18.778]: Info: Creating encoder [hevc_nvenc]'
            )
            $chunk2 = @(
                '[2026-12-09 20:31:19.100]: Info: Starting async encoder teardown'
            )
            $nvTotal = 0; $restartTotal = 0
            foreach ($line in ($chunk1 + $chunk2)) {
                $r = Step-NexaDeskSunshineEncoderLogLine -State $logState -Line $line
                $nvTotal += $r.NvencTimeoutDelta
                $restartTotal += $r.EncoderRestartsDelta
            }
            Assert-NexaCondition ($nvTotal -eq 2) "Expected 2 NVENC timeouts, got $nvTotal"
            Assert-NexaCondition ($restartTotal -eq 2) "Expected 2 encoder restarts without double-counting, got $restartTotal"
        }
    }
}
