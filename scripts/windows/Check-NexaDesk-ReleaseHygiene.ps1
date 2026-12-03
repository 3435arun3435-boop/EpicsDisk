<#
.SYNOPSIS
    Read-only NexaDesk Phase 7 software release & security hygiene verification check.
.DESCRIPTION
    Verifies workspace SBOM reproducibility and license inventory, confirms zero private keys
    or accidental secret patterns exist in tracked sources, validates license policy guardrails
    (root LICENSE remains pending owner approval), validates release manifest digests, and checks
    desktop Tauri packaging posture honestly.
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

    # 2. Verify SBOM reproducibility and license posture
    $sbomPath = Join-Path $RepoRoot 'compliance\SBOM\nexadesk-workspace-sbom.json'
    if (-not (Test-Path $sbomPath)) {
        $failures.Add("Missing compliance\SBOM\nexadesk-workspace-sbom.json")
    } else {
        $sbom = Get-Content -Raw -Path $sbomPath | ConvertFrom-Json
        if ($sbom.schema -ne 'nexadesk-workspace-sbom-v1' -or [int]$sbom.total_components -lt 100) {
            $failures.Add("SBOM schema or component count invalid ($($sbom.total_components))")
        }
        $badLicenses = $sbom.components | Where-Object {
            $_.license -match '(UNSPECIFIED|AGPL|GPL-3\.0-only)'
        }
        if ($badLicenses) {
            $failures.Add("Disallowed/unspecified workspace dependency licenses: $($badLicenses.name -join ', ')")
        }
    }

    $pythonCmd = Get-Command python -ErrorAction SilentlyContinue
    if ($pythonCmd) {
        & $pythonCmd.Source 'compliance\SBOM\generate_workspace_sbom.py' '--check'
        if ($LASTEXITCODE -ne 0) {
            $failures.Add("SBOM reproducibility --check failed")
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

    # 4. Verify no private keys or encrypted vaults are tracked in git + scan for accidental key material
    $trackedFiles = git ls-files
    $sensitiveTracked = $trackedFiles | Where-Object {
        $_ -match '\.(vault|pem|key|p12|pfx|keystore|jks)$' -and $_ -notmatch 'fixture|test'
    }
    if ($sensitiveTracked) {
        $failures.Add("Tracked key/vault artifacts detected: $($sensitiveTracked -join ', ')")
    }

    $codeFiles = $trackedFiles | Where-Object {
        $_ -match '^(crates|apps|services|scripts)/' -and $_ -notmatch 'test|Test|Check-NexaDesk-ReleaseHygiene'
    }
    $secretPattern = '(BEGIN (RSA|EC|OPENSSH) PRIVATE KEY|AKIA[0-9A-Z]{16})'
    foreach ($file in $codeFiles) {
        $full = Join-Path $RepoRoot $file
        if (Test-Path $full) {
            $hit = Select-String -Path $full -Pattern $secretPattern -Quiet
            if ($hit) {
                $failures.Add("Secret key pattern detected in $file")
            }
        }
    }

    # 5. Verify Release Candidate manifest SHA-256 checksums if manifest exists
    $manifestPath = Join-Path $RepoRoot 'compliance\SBOM\nexadesk-release-manifest.json'
    if (-not (Test-Path $manifestPath)) {
        $failures.Add("Missing compliance\SBOM\nexadesk-release-manifest.json")
    } else {
        $manifest = Get-Content -Raw -Path $manifestPath | ConvertFrom-Json
        if ($manifest.production_ready -ne $false) {
            $failures.Add("Release manifest cannot mark production_ready=true while physical/license gates remain open")
        }
        $actualSbomHash = (Get-FileHash -Algorithm SHA256 $sbomPath).Hash.ToLowerInvariant()
        if ($manifest.integrity_sha256.workspace_sbom_json -ne $actualSbomHash) {
            $failures.Add("Release manifest workspace_sbom_json SHA-256 mismatch")
        }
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
