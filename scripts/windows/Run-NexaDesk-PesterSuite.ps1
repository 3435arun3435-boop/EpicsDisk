<#
.SYNOPSIS
    Runs the NexaDesk PowerShell Pester suite and exits non-zero on any failure.
#>
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$testFile = Join-Path $repoRoot 'tests\powershell\Start-NexaDesk-Gaming-SoakTest.Tests.ps1'

$res = Invoke-Pester -Path $testFile -PassThru
if (-not $res -or $res.FailedCount -gt 0 -or $res.PassedCount -eq 0) {
    $p = if ($res) { $res.PassedCount } else { 0 }
    $f = if ($res) { $res.FailedCount } else { 1 }
    Write-Error ("PESTER_SUITE_FAILED passed={0} failed={1}" -f $p, $f)
    exit 1
}

Write-Output ("PESTER_SUITE_PASS passed={0} failed={1}" -f $res.PassedCount, $res.FailedCount)
exit 0
