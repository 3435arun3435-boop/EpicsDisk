<#
.SYNOPSIS
    Read-only NexaDesk Phase 7 software release & security hygiene verification check.
.DESCRIPTION
    Verifies workspace SBOM structure, confirms no secrets/vaults/keys are tracked in git,
    validates license policy guardrails (root LICENSE remains pending owner approval), and
    checks desktop Tauri packaging posture honestly.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot '..\..')
Push-Location $RepoRoot

try {
    $failures = [System.Collections.Generic.List[string]]::new()

    # 1. Verify license policy honesty (do not fabricate top-level LICENSE without owner approval)
    $licensePolicy = Join-Path $RepoRoot 'compliance\LICENSE_POLICY.md'
    if (-not (Test-Path $licensePolicy)) {
        $failures.Add("Missing compliance\LICENSE_POLICY.md")
    }
    $rootLicense = Join-Path $RepoRoot 'LICENSE'
    if (Test-Path $rootLicense) {
        $failures.Add("Unexpected root LICENSE file found before owner GPL-3.0-only vs GPL-3.0-or-later decision")
    }

    # 2. Verify SBOM artifacts exist and parse cleanly
    $sbomPath = Join-Path $RepoRoot 'compliance\SBOM\nexadesk-workspace-sbom.json'
    if (-not (Test-Path $sbomPath)) {
        $failures.Add("Missing compliance\SBOM\nexadesk-workspace-sbom.json")
    } else {
        $sbom = Get-Content -Raw -Path $sbomPath | ConvertFrom-Json
        if ($sbom.schema -ne 'nexadesk-workspace-sbom-v1' -or [int]$sbom.total_components -lt 100) {
            $failures.Add("SBOM schema or component count invalid ($($sbom.total_components))")
        }
    }

    # 3. Verify Tauri desktop bundling honesty (`bundle.active: false` until MSI/NSIS signing)
    $tauriConfPath = Join-Path $RepoRoot 'apps\desktop\src-tauri\tauri.conf.json'
    if (Test-Path $tauriConfPath) {
        $tauriConf = Get-Content -Raw -Path $tauriConfPath | ConvertFrom-Json
        if ($tauriConf.bundle.active -ne $false) {
            $failures.Add("tauri.conf.json bundle.active is true without signed release pipeline")
        }
    }

    # 4. Verify no private keys or encrypted vaults are tracked in git
    $trackedFiles = git ls-files
    $sensitiveTracked = $trackedFiles | Where-Object {
        $_ -match '\.(vault|pem|key|p12|pfx|keystore|jks)$' -and $_ -notmatch 'fixture|test'
    }
    if ($sensitiveTracked) {
        $failures.Add("Tracked key/vault artifacts detected: $($sensitiveTracked -join ', ')")
    }

    if ($failures.Count -gt 0) {
        foreach ($f in $failures) {
            Write-Error "HYGIENE_FAIL: $f"
        }
        exit 1
    }

    Write-Output "RELEASE_HYGIENE_PASS components=$($sbom.total_components) license_policy=PENDING_OWNER_DECISION desktop_bundle_active=false"
}
finally {
    Pop-Location
}
