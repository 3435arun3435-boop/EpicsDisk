# Publish Phase 1 to GitHub (Windows PowerShell)

The intended repository slug is `nexadesk-personal-control`. This is deliberately distinct because another public remote-desktop project already uses the exact `NexaDesk` name. The authenticated GitHub account is selected by GitHub CLI; the repository will be created under that account.

## Prerequisites

1. Install Git for Windows.
2. Install GitHub CLI: https://cli.github.com/
3. Sign in: `gh auth login`
4. Open PowerShell in the extracted `NexaDesk` folder.

## Publish

```powershell
# Check GitHub CLI authentication
 gh auth status

# Review the local changes
 git status
 git log --oneline -1

# Create a PUBLIC open-source repository and push main
 .\scripts\publish_to_github.ps1
```

To use another repository name:

```powershell
.\scripts\publish_to_github.ps1 -RepositoryName "your-repository-name"
```

To create a private repository (not the default for this open-source project):

```powershell
.\scripts\publish_to_github.ps1 -Private
```

The script refuses to overwrite an unrelated existing `origin` remote. It creates the remote repository only when missing and pushes the current `main` branch. It does not upload secrets or any user credentials.

## After publishing

```powershell
gh repo view --web
git remote -v
git status
```

Create the phase milestone only after reviewing and closing the Phase 1 acceptance checklist:

```powershell
git tag -a phase-1-foundation -m "NexaDesk Phase 1 foundation"
git push origin phase-1-foundation
```
