<#
.SYNOPSIS
    Repeatable read-only preflight + approved physical Android test harness for NexaDesk (Moto G34 5G).
.DESCRIPTION
    Reuses NexaDesk-Gaming-Common.ps1 helpers without hardcoding stale IPs (10.227.248.12 / 10.0.2.2)
    and without modifying firewall, Wi-Fi, services, registry, or drivers.

    Device Safety Gate:
    - Never installs or modifies anything on the phone until the connected ADB device is confirmed as Moto G34,
      APK SHA-256 + package metadata are displayed, and -ApproveInstall is explicitly passed.
#>
[CmdletBinding()]
param(
    [string]$HostIp = '',
    [switch]$ApproveInstall,
    [ValidateSet('offline', 'all', 'none')][string]$MaestroScope = 'offline',
    [string]$StateDirOverride = '',
    [switch]$HelpersOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = $PSScriptRoot
. (Join-Path $scriptDir 'NexaDesk-Gaming-Common.ps1')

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

function Redact-NexaDeskSensitiveText {
    param([AllowEmptyString()][string]$Text)
    if ([string]::IsNullOrEmpty($Text)) { return '' }
    $redacted = $Text
    $redacted = [regex]::Replace($redacted, '(?i)(pin|token|secret|password|uniqueid|rikey|clientchallenge|serverchallengeresp|pairingsecret)=([^\s&"''<>]+)', '$1=[REDACTED]')
    $redacted = [regex]::Replace($redacted, '-----BEGIN [A-Z0-9 ]+-----[\s\S]*?-----END [A-Z0-9 ]+-----', '[REDACTED_PEM_BLOCK]')
    $redacted = [regex]::Replace($redacted, '(?i)(Pairing PIN:\s*)\d{4,6}', '$1[REDACTED]')
    return $redacted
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

function Test-IsTargetMotoG34 {
    param(
        [AllowEmptyString()][string]$Manufacturer,
        [AllowEmptyString()][string]$Model,
        [AllowEmptyString()][string]$ModelHint
    )
    $combined = "$Manufacturer $Model $ModelHint"
    return ($combined -match '(?i)moto\s*g34|moto_g34|g34\s*5g')
}

function Test-ApprovedAndroidHostIp {
    param([AllowEmptyString()][string]$Ip)
    if ([string]::IsNullOrWhiteSpace($Ip)) { return $false }
    if ($Ip.Trim() -eq '10.0.2.2') { return $false } # Disallow emulator alias for physical runs
    return (Test-PrivateIPv4 -Ip $Ip.Trim())
}

function Get-AndroidApkMetadata {
    param([Parameter(Mandatory = $true)][string]$RepoRoot)

    $apkPath = Join-Path $RepoRoot 'apps\android\app\build\outputs\apk\debug\app-debug.apk'
    $metaPath = Join-Path $RepoRoot 'apps\android\app\build\outputs\apk\debug\output-metadata.json'
    $gradlePath = Join-Path $RepoRoot 'apps\android\app\build.gradle.kts'

    $exists = Test-Path $apkPath -PathType Leaf
    $sha256 = $null
    $sizeBytes = 0L
    if ($exists) {
        $sha256 = (Get-FileHash -Path $apkPath -Algorithm SHA256).Hash.ToLowerInvariant()
        $sizeBytes = (Get-Item -Path $apkPath).Length
    }

    $packageName = 'dev.nexadesk.client'
    $versionName = ''
    $versionCode = $null
    if (Test-Path $metaPath -PathType Leaf) {
        try {
            $meta = Get-Content -Path $metaPath -Raw | ConvertFrom-Json
            if ($meta.applicationId) { $packageName = [string]$meta.applicationId }
            $el = $meta.elements | Select-Object -First 1
            if ($el) {
                $versionName = [string]$el.versionName
                $versionCode = $el.versionCode
            }
        } catch { }
    } elseif (Test-Path $gradlePath -PathType Leaf) {
        $gradleRaw = Get-Content -Path $gradlePath -Raw
        if ($gradleRaw -match 'applicationId\s*=\s*"([^"]+)"') { $packageName = $matches[1] }
        if ($gradleRaw -match 'versionName\s*=\s*"([^"]+)"') { $versionName = $matches[1] }
    }

    return [pscustomobject]@{
        Exists      = $exists
        ApkPath     = $apkPath
        Sha256      = $sha256
        SizeBytes   = $sizeBytes
        PackageName = $packageName
        VersionName = $versionName
        VersionCode = $versionCode
    }
}

function Invoke-NexaDeskAndroidPhysicalHarness {
    param(
        [string]$TargetHostIp = '',
        [switch]$InstallApproved,
        [string]$MaestroRunScope = 'offline',
        [string]$ReportStateDirOverride = ''
    )

    $repoRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
    $baseDir = if ($ReportStateDirOverride) { $ReportStateDirOverride } else { Get-NexaDeskStateDir }
    $ts = (Get-Date).ToString('yyyyMMdd-HHmmss')
    $outDir = Join-Path $baseDir ("android-physical-reports\" + $ts)
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null

    $logLines = New-Object System.Collections.Generic.List[string]
    $addLog = {
        param([string]$msg)
        $clean = Redact-NexaDeskSensitiveText -Text $msg
        $stamp = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss')
        $entry = "[$stamp] $clean"
        $logLines.Add($entry)
        Write-Host $entry
    }

    & $addLog 'Starting NexaDesk Physical Android Test Harness (Moto G34 5G)'

    # 1. ADB availability
    $adbPath = Resolve-NexaDeskAdbPath
    if (-not $adbPath) {
        & $addLog 'BLOCKER: adb.exe not found on PATH or standard Android SDK directories.'
    } else {
        & $addLog "ADB found: $adbPath"
    }

    # 2-4. Connected devices, authorization & Moto G34 verification
    $devices = @()
    $targetDevice = $null
    $isMotoG34 = $false
    $androidVersion = ''
    $androidSdk = ''
    $deviceModel = ''
    $deviceManufacturer = ''
    $installedPackages = @()

    if ($adbPath) {
        $devCap = Invoke-NativeCapture -ExePath $adbPath -ArgList @('devices', '-l')
        $devices = @(Parse-AdbDevicesLines -Lines $devCap.Lines)
        & $addLog ("ADB devices detected: " + $devices.Count)
        foreach ($d in $devices) {
            & $addLog ("  - Serial=$($d.Serial) State=$($d.State) Authorized=$($d.Authorized) Hint=$($d.ModelHint)")
        }

        $authorizedDevices = @($devices | Where-Object { $_.Authorized })
        if ($authorizedDevices.Count -ge 1) {
            $targetDevice = $authorizedDevices[0]
            $deviceManufacturer = ((Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'shell', 'getprop', 'ro.product.manufacturer')).Lines -join "`n").Trim()
            $deviceModel = ((Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'shell', 'getprop', 'ro.product.model')).Lines -join "`n").Trim()
            $androidVersion = ((Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'shell', 'getprop', 'ro.build.version.release')).Lines -join "`n").Trim()
            $androidSdk = ((Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'shell', 'getprop', 'ro.build.version.sdk')).Lines -join "`n").Trim()
            $isMotoG34 = Test-IsTargetMotoG34 -Manufacturer $deviceManufacturer -Model $deviceModel -ModelHint $targetDevice.ModelHint
            & $addLog "Authorized device props: Manufacturer='$deviceManufacturer' Model='$deviceModel' Android=$androidVersion (SDK $androidSdk) IsMotoG34=$isMotoG34"

            $pmCap = Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'shell', 'pm', 'list', 'packages')
            $installedPackages = @($pmCap.Lines | ForEach-Object { ([string]$_).Replace('package:', '').Trim() })
        }
    }

    # 5-6. APK verification & SHA-256
    $apkInfo = Get-AndroidApkMetadata -RepoRoot $repoRoot
    & $addLog ("APK Exists=$($apkInfo.Exists) Package=$($apkInfo.PackageName) Version=$($apkInfo.VersionName) ($($apkInfo.VersionCode)) SHA256=$($apkInfo.Sha256)")

    # 7. Moonlight packages + NexaDesk package on device
    $moonlightInstalled = ($installedPackages -contains 'com.limelight')
    $moonlightDebugInstalled = ($installedPackages -contains 'com.limelight.debug')
    $nexadeskInstalled = ($installedPackages -contains $apkInfo.PackageName)
    & $addLog "Phone packages: com.limelight=$moonlightInstalled, com.limelight.debug=$moonlightDebugInstalled, $($apkInfo.PackageName)=$nexadeskInstalled"

    # 8-10. Dynamic LAN IP discovery + Sunshine process/port checks (read-only)
    $lan = Get-NexaDeskLanStatus
    $candidateIps = @($lan.AllLanInterfaces | ForEach-Object { $_.IPAddress } | Where-Object { Test-ApprovedAndroidHostIp -Ip $_ })
    $selectedHostIp = if ($TargetHostIp) { $TargetHostIp.Trim() } else { ($candidateIps | Select-Object -First 1) }
    $hostIpValid = Test-ApprovedAndroidHostIp -Ip $selectedHostIp
    $sunshineExe = Find-NexaDeskSunshine
    $sunStatus = Get-NexaDeskSunshineStatus -CheckIp $(if ($hostIpValid) { $selectedHostIp } else { '127.0.0.1' })
    & $addLog ("Dynamic private IPv4 candidates: " + ($(if ($candidateIps.Count -gt 0) { $candidateIps -join ', ' } else { 'none' })) + " | Selected='$selectedHostIp' Valid=$hostIpValid")
    & $addLog ("Sunshine Running=$($sunStatus.Running) PID=$($sunStatus.ProcessId) TcpPorts=$($sunStatus.TcpPorts -join ',') ExpectedPortsReady=$($sunStatus.ExpectedPortsReady) LanReachable=$($sunStatus.LanReachable)")

    # 11. Device Safety Gate + Approved ADB checks
    $installStatus = 'NOT_REQUESTED_AWAITING_APPROVAL'
    $adbLogcatCapture = $null
    if (-not $adbPath -or $devices.Count -eq 0) {
        $installStatus = 'BLOCKED_NO_ADB_DEVICE'
    } elseif (-not $targetDevice) {
        $installStatus = 'BLOCKED_DEVICE_UNAUTHORIZED_OR_OFFLINE'
    } elseif (-not $isMotoG34) {
        $installStatus = 'BLOCKED_DEVICE_NOT_MOTO_G34'
        & $addLog "SAFETY STOP: Connected phone '$deviceManufacturer $deviceModel' did NOT confirm as Moto G34."
    } elseif (-not $apkInfo.Exists) {
        $installStatus = 'BLOCKED_APK_MISSING'
    } elseif (-not $InstallApproved) {
        $installStatus = 'AWAITING_OWNER_INSTALL_APPROVAL'
        & $addLog 'SAFETY GATE: Moto G34 confirmed & APK SHA-256 displayed. Re-run with -ApproveInstall after owner approval to install APK.'
    } else {
        & $addLog 'Installing approved debug APK onto confirmed Moto G34 via adb install -r...'
        $instCap = Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'install', '-r', $apkInfo.ApkPath)
        $instOut = ($instCap.Lines -join "`n").Trim()
        & $addLog ("adb install output: " + $instOut)
        if ($instOut -match 'Success' -and $instCap.ExitCode -eq 0) {
            $installStatus = 'INSTALLED_VERIFIED'
            $nexadeskInstalled = $true
            $adbLogcatCapture = Join-Path $outDir 'adb-logcat-redacted.txt'
            $logCap = Invoke-NativeCapture -ExePath $adbPath -ArgList @('-s', $targetDevice.Serial, 'logcat', '-d', '-t', '250')
            $rawLogcat = ($logCap.Lines -join "`n")
            (Redact-NexaDeskSensitiveText -Text $rawLogcat) | Set-Content -Path $adbLogcatCapture -Encoding UTF8
            & $addLog "Saved redacted adb logcat slice -> $adbLogcatCapture"
        } else {
            $installStatus = 'INSTALL_FAILED'
        }
    }

    # 12. Maestro UI E2E runner (only if maestro CLI exists and device authorized)
    $maestroCmd = Get-Command maestro -ErrorAction SilentlyContinue
    $maestroStatus = 'SKIPPED_NOT_INSTALLED'
    $maestroExecuted = @()
    if (-not $maestroCmd) {
        & $addLog 'Maestro CLI not installed on PATH; skipping flow execution cleanly.'
    } elseif ($MaestroRunScope -eq 'none') {
        $maestroStatus = 'SKIPPED_BY_OPTION'
    } elseif (-not $targetDevice -or -not $isMotoG34 -or -not $nexadeskInstalled) {
        $maestroStatus = 'BLOCKED_PHONE_OR_APP_NOT_READY'
    } else {
        $maestroDir = Join-Path $repoRoot 'apps\android\.maestro'
        $flows = if ($MaestroRunScope -eq 'offline') {
            @('01_app_launch_and_navigation.yaml', '02_manual_ip_validation_and_error_states.yaml')
        } else {
            @(
                '01_app_launch_and_navigation.yaml',
                '02_manual_ip_validation_and_error_states.yaml',
                '03_host_discovery_and_manual_probe.yaml',
                '04_pairing_pin_ui_and_wrong_pin_error.yaml',
                '05_session_status_and_moonlight_missing_error.yaml',
                '06_disconnect_reconnect_and_revoke.yaml'
            )
        }
        $allMaestroOk = $true
        foreach ($flowName in $flows) {
            $flowPath = Join-Path $maestroDir $flowName
            if (-not (Test-Path $flowPath -PathType Leaf)) { continue }
            & $addLog "Running Maestro flow: $flowName (HOST_IP=$selectedHostIp)"
            $envArg = if ($hostIpValid) { @('-e', "HOST_IP=$selectedHostIp") } else { @() }
            $mArgs = @('test', '--device', $targetDevice.Serial) + $envArg + @($flowPath)
            $mCap = Invoke-NativeCapture -ExePath $maestroCmd.Source -ArgList $mArgs
            $mExit = $mCap.ExitCode
            $maestroExecuted += [pscustomobject]@{ Flow = $flowName; ExitCode = $mExit }
            & $addLog ("Maestro $flowName exit=$mExit")
            if ($mExit -ne 0) { $allMaestroOk = $false }
        }
        $maestroStatus = if ($allMaestroOk) { 'PASS' } else { 'FAIL' }
    }

    $overallGate = if ($installStatus -eq 'INSTALLED_VERIFIED' -and $sunStatus.Running -and $hostIpValid -and ($moonlightInstalled -or $moonlightDebugInstalled)) {
        'READY_FOR_LIVE_MANUAL_STREAM_AND_MAESTRO'
    } else {
        'BLOCKED_PREREQUISITES_OR_APPROVAL'
    }

    $resultObj = [ordered]@{
        schemaVersion      = 'nexadesk.android.physical.v1'
        timestampUtc       = (Get-Date).ToUniversalTime().ToString('o')
        overallStatus      = $overallGate
        adb                = [ordered]@{
            available          = [bool]($null -ne $adbPath)
            path               = $adbPath
            connectedCount     = $devices.Count
            devices            = $devices
            authorizedSerial   = if ($targetDevice) { $targetDevice.Serial } else { $null }
            manufacturer       = $deviceManufacturer
            model              = $deviceModel
            androidVersion     = $androidVersion
            androidSdk         = $androidSdk
            confirmedMotoG34   = $isMotoG34
        }
        apk                = $apkInfo
        phonePackages      = [ordered]@{
            nexadeskInstalled      = $nexadeskInstalled
            moonlightInstalled     = $moonlightInstalled
            moonlightDebugInstalled = $moonlightDebugInstalled
        }
        windowsHost        = [ordered]@{
            candidatePrivateIps = $candidateIps
            selectedHostIp      = $selectedHostIp
            hostIpValid         = $hostIpValid
            sunshineExeFound    = $sunshineExe.Found
            sunshineRunning     = $sunStatus.Running
            sunshinePid         = $sunStatus.ProcessId
            tcpPorts            = $sunStatus.TcpPorts
            expectedPortsReady  = $sunStatus.ExpectedPortsReady
            lanReachable        = $sunStatus.LanReachable
        }
        installGate        = $installStatus
        maestro            = [ordered]@{
            installed = [bool]($null -ne $maestroCmd)
            scope     = $MaestroRunScope
            status    = $maestroStatus
            flows     = $maestroExecuted
        }
        redactedLogPath    = (Join-Path $outDir 'harness-redacted.log')
        adbLogcatPath      = $adbLogcatCapture
    }

    $logPath = Join-Path $outDir 'harness-redacted.log'
    $jsonPath = Join-Path $outDir 'result.json'
    $tamilPath = Join-Path $outDir 'summary-ta.txt'

    $logLines | Set-Content -Path $logPath -Encoding UTF8
    $resultObj | ConvertTo-Json -Depth 6 | Set-Content -Path $jsonPath -Encoding UTF8

    $tamilSummary = @(
        "NexaDesk Moto G34 5G Physical Test Harness சுருக்கம் ($ts)",
        "------------------------------------------------------------",
        "1. ADB நிலை: Available=$($null -ne $adbPath) | சாதனங்கள்=$($devices.Count) | MotoG34=$isMotoG34 ($deviceManufacturer $deviceModel, Android $androidVersion)",
        "2. APK சரிபார்ப்பு: Exists=$($apkInfo.Exists) | Package=$($apkInfo.PackageName) | Version=$($apkInfo.VersionName) | SHA256=$($apkInfo.Sha256)",
        "3. Phone Moonlight: com.limelight=$moonlightInstalled | com.limelight.debug=$moonlightDebugInstalled | NexaDesk=$nexadeskInstalled",
        "4. Windows Host: SelectedIP=$selectedHostIp (Valid=$hostIpValid) | SunshineRunning=$($sunStatus.Running) | ExpectedPortsReady=$($sunStatus.ExpectedPortsReady)",
        "5. Install Gate: $installStatus | Maestro: $maestroStatus",
        "6. ஒட்டுமொத்த நிலை: $overallGate",
        "7. Log & JSON: $outDir"
    )
    $tamilSummary | Set-Content -Path $tamilPath -Encoding UTF8

    Write-Host ''
    $tamilSummary | ForEach-Object { Write-Host $_ }
    return [pscustomobject]$resultObj
}

if (-not $HelpersOnly -and $MyInvocation.InvocationName -ne '.') {
    Invoke-NexaDeskAndroidPhysicalHarness `
        -TargetHostIp $HostIp `
        -InstallApproved:$ApproveInstall `
        -MaestroScope $MaestroScope `
        -ReportStateDirOverride $StateDirOverride
}
