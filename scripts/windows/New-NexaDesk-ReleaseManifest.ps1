<#
.SYNOPSIS
    Generates deterministic NexaDesk Phase 7 Release Candidate metadata manifest.
.DESCRIPTION
    Captures exact workspace versions, packaging posture (`bundle.active: false`),
    pending root LICENSE status, canonical LF SHA-256 digests, and update-channel
    compatibility rules without ever signing or publishing unapproved binaries.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot '..\..')
Push-Location $RepoRoot

function Get-CanonicalLfSha256([string]$Path) {
    $raw = [System.IO.File]::ReadAllText((Resolve-Path $Path), [System.Text.Encoding]::UTF8)
    $normalized = $raw.Replace("`r`n", "`n")
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($normalized)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $hashBytes = $sha.ComputeHash($bytes)
        return ([System.BitConverter]::ToString($hashBytes)).Replace('-', '').ToLowerInvariant()
    }
    finally {
        $sha.Dispose()
    }
}

try {
    $desktopPkg = Get-Content -Raw 'apps\desktop\package.json' | ConvertFrom-Json
    $macosPkg = Get-Content -Raw 'apps\macos\package.json' | ConvertFrom-Json
    $tauriConf = Get-Content -Raw 'apps\desktop\src-tauri\tauri.conf.json' | ConvertFrom-Json
    $cargoRaw = Get-Content -Raw 'Cargo.toml'
    $wsVersion = if ($cargoRaw -match 'version\s*=\s*"([^"]+)"') { $Matches[1] } else { 'unknown' }

    $gradleRaw = Get-Content -Raw 'apps\android\app\build.gradle.kts'
    $androidVerName = if ($gradleRaw -match 'versionName\s*=\s*"([^"]+)"') { $Matches[1] } else { 'unknown' }
    $androidVerCode = if ($gradleRaw -match 'versionCode\s*=\s*(\d+)') { [int]$Matches[1] } else { 0 }

    $sbomJsonHash = Get-CanonicalLfSha256 'compliance\SBOM\nexadesk-workspace-sbom.json'
    $sbomCsvHash = Get-CanonicalLfSha256 'compliance\DEPENDENCY_LICENSES.csv'
    $migrationHash = Get-CanonicalLfSha256 'services\control-plane\migrations\0001_initial_control_plane.sql'

    $manifest = [ordered]@{
        schema = 'nexadesk-release-manifest-v1'
        production_ready = $false
        release_channel = 'internal-pre-release-software-rc'
        versions = [ordered]@{
            rust_workspace = $wsVersion
            control_plane = $wsVersion
            desktop_ui = $desktopPkg.version
            macos_ui = $macosPkg.version
            android_version_name = $androidVerName
            android_version_code = $androidVerCode
        }
        packaging_posture = [ordered]@{
            desktop_bundle_active = [bool]$tauriConf.bundle.active
            android_release_minify_enabled = $false
            root_license_status = 'PENDING_OWNER_DECISION'
            update_rollback_contract = [ordered]@{
                vault_magic = 'NDV1'
                control_plane_schema_version = 1
                unmanaged_process_protection = $true
            }
        }
        integrity_sha256 = [ordered]@{
            workspace_sbom_json = $sbomJsonHash
            dependency_licenses_csv = $sbomCsvHash
            control_plane_migration_0001 = $migrationHash
        }
        physical_gates_blocking_production = @(
            'G-1', 'G-2', 'G-3', 'G-4',
            'D-1', 'D-2', 'D-3',
            'N-1', 'V-1',
            'MOTO_G34_PHYSICAL_MAESTRO',
            'PHYSICAL_CONTROLLERS',
            'APPLE_HARDWARE_VALIDATION'
        )
    }

    $outPath = Join-Path $RepoRoot 'compliance\SBOM\nexadesk-release-manifest.json'
    $jsonOut = ($manifest | ConvertTo-Json -Depth 6).Replace("`r`n", "`n") + "`n"
    [System.IO.File]::WriteAllText($outPath, $jsonOut, [System.Text.UTF8Encoding]::new($false))
    Write-Output "RELEASE_MANIFEST_WRITTEN path=$outPath sbom_sha256=$sbomJsonHash"
}
finally {
    Pop-Location
}
