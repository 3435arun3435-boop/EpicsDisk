param(
    [string]$RepositoryName = "nexadesk-personal-control",
    [switch]$Private
)

$ErrorActionPreference = "Stop"

function Require-Command([string]$Name) {
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Required command '$Name' was not found. Install GitHub CLI (gh) and Git, then retry."
    }
}

Require-Command "git"
Require-Command "gh"

git rev-parse --is-inside-work-tree *> $null
if ($LASTEXITCODE -ne 0) {
    throw "Run this script from the NexaDesk repository root."
}

gh auth status *> $null
if ($LASTEXITCODE -ne 0) {
    throw "GitHub CLI is not authenticated. Run 'gh auth login' and retry."
}

$visibility = if ($Private) { "--private" } else { "--public" }
$owner = gh api user --jq .login
if ($LASTEXITCODE -ne 0 -or -not $owner) { throw "Could not determine the authenticated GitHub account." }
$fullName = "$owner/$RepositoryName"
$description = "Personal remote desktop and game streaming platform with adaptive UI, controller detection and haptics."

# Create the repository if it does not already exist under the authenticated account.
gh repo view $fullName *> $null
$repoExists = ($LASTEXITCODE -eq 0)

if (-not $repoExists) {
    gh repo create $RepositoryName $visibility --source . --remote origin --push --description $description
    if ($LASTEXITCODE -ne 0) {
        throw "GitHub repository creation or initial push failed. Review the gh output and retry."
    }
} else {
    $remoteUrl = gh repo view $fullName --json url --jq .url
    if ($LASTEXITCODE -ne 0 -or -not $remoteUrl) {
        throw "Could not resolve the existing GitHub repository URL."
    }

    $origin = git remote get-url origin 2>$null
    if ($LASTEXITCODE -eq 0 -and $origin -and $origin -ne ($remoteUrl + ".git") -and $origin -ne $remoteUrl) {
        throw "The existing 'origin' remote points somewhere else: $origin. Refusing to overwrite it."
    }

    if (-not $origin) {
        git remote add origin $remoteUrl
        if ($LASTEXITCODE -ne 0) { throw "Could not add the GitHub origin remote." }
    }

    git push -u origin main
    if ($LASTEXITCODE -ne 0) { throw "Push failed. Resolve the Git error and retry." }
}

Write-Host "GitHub repository is ready:" -ForegroundColor Green
gh repo view $fullName --json url --jq .url
