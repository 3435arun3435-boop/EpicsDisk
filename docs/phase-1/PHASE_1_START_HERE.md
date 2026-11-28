# NexaDesk Phase 1 — Start Here (Windows 11)

This is the practical setup guide for beginning Phase 1 with Google Antigravity.

## 1. What Phase 1 does

Phase 1 is the foundation and repository-governance phase. It verifies the existing project scaffold, documentation, architecture decisions, upstream-source inventory, licensing policy, Git history, and GitHub publication.

**Phase 1 does not build the streaming application yet.** Do not install or compile RustDesk, Sunshine, Moonlight, Tauri, Android or macOS components as part of this first task. Those belong to Phase 2 and later.

## 2. Required now

Use the Windows 11 PC as the first development machine.

| Tool | Required now? | Why |
|---|---:|---|
| Google Antigravity IDE | Yes | Run the Phase 1 AI task in the project workspace |
| Git for Windows | Yes | Local version history and pushing commits |
| GitHub CLI (`gh`) | Yes | Sign in and create/publish the GitHub repository |
| GitHub account | Yes | Own the public source repository |
| PowerShell | Yes | Run the included publishing script |
| Internet connection | Yes | Install tools and access GitHub/upstream documentation |
| Rust toolchain | No | Phase 2/3, when native Rust build work begins |
| Node.js / pnpm | No | When the desktop UI implementation starts |
| Android Studio / JDK | No | When Android client implementation starts |
| Xcode | No | Required later on a Mac for macOS-native build and signing |
| Visual Studio C++ Build Tools | No | Install when native Windows compilation requires them |

Official downloads:

- Google Antigravity: https://antigravity.google/download
- Git for Windows: https://git-scm.com/install/win
- GitHub CLI: https://cli.github.com/

## 3. Install Git and GitHub CLI (if missing)

Open PowerShell. Check first:

```powershell
git --version
gh --version
```

If Git is missing and WinGet is available:

```powershell
winget install --id Git.Git -e --source winget
```

If GitHub CLI is missing:

```powershell
winget install --id GitHub.cli -e --source winget
```

Close and reopen PowerShell after installation. Then sign in:

```powershell
gh auth login
```

Choose GitHub.com, HTTPS, and browser authentication when prompted. Complete the browser approval yourself. **Never paste a GitHub token, password, recovery code, or private key into Antigravity or chat.**

Verify authentication without displaying secrets:

```powershell
gh auth status
```

## 4. Extract the project ZIP

1. Download `NexaDesk-Phase1.zip`.
2. Extract it to a stable folder, for example:

   `C:\Users\<YOUR-WINDOWS-USER>\Projects\NexaDesk`

3. Make sure the extracted `NexaDesk` folder directly contains `README.md`, `.git`, `DEVELOPMENT_STATUS.md`, `docs`, `apps`, `crates`, and `scripts`.
4. Do not extract a second copy inside the repository itself.

The ZIP includes the local Git history. Verify it in PowerShell:

```powershell
Set-Location "$env:USERPROFILE\Projects\NexaDesk"
git status --short --branch
git log --oneline -5
```

Expected branch: `main`. A clean working tree is expected before starting. If the output differs, do not reset or delete anything; ask the agent to inspect it safely.

## 5. Create and publish the GitHub repository

The planned public repository slug is:

`nexadesk-personal-control`

The project is intended to be open source, so the publishing script defaults to a **public** repository. Review the project files before publishing. The script refuses to overwrite an unrelated existing `origin` remote.

From the repository root, run:

```powershell
.\scripts\publish_to_github.ps1
```

The script uses the GitHub account currently authenticated in `gh`. It creates the repository if it does not already exist and pushes the local `main` branch.

Verify success:

```powershell
gh repo view --web
git remote -v
git status --short --branch
```

Do not report GitHub publication as complete unless the repository page opens and the pushed commits are visible.

## 6. Open the project in Google Antigravity

1. Launch Google Antigravity.
2. Choose **Open Folder**.
3. Select the extracted `NexaDesk` repository root (not its parent folder).
4. Approve workspace trust only after verifying that this is your NexaDesk project folder.
5. Open `docs/phase-1/PHASE_1_ANTIGRAVITY_TASK.md`.
6. Copy the complete task prompt into the Agent chat and run it.

## 7. What the AI must do in Phase 1

- Inspect every existing project document and directory.
- Compare architecture decisions and identify contradictions.
- Verify upstream repository URLs and record the source/date checked.
- Keep upstream code out of this repository until Phase 2 licensing and build review.
- Validate the controller plan: Xbox/XInput-compatible controller discovery, USB/Bluetooth hot-plug, button/axis mapping, capability reporting and supported rumble/haptics paths.
- Check project naming collision and repository slug.
- Validate README links and internal Markdown links.
- Update `DEVELOPMENT_STATUS.md`, `CHANGELOG.md` and Phase 1 acceptance checklist accurately.
- Check Git status and GitHub publication evidence.
- Produce a Phase 1 report with completed, pending, blocked and unverified items.

## 8. Phase 1 is complete only when

- Architecture and project documentation are internally consistent.
- Upstream projects and licenses have an evidence-based inventory.
- No upstream source was copied prematurely.
- Git history is clean and auditable.
- GitHub repository exists and the expected commits are pushed (or the blocker is explicitly recorded).
- Controller/haptics requirements are documented honestly; physical hardware tests remain pending until actual controllers are tested.
- The acceptance checklist and development status match reality.

**Important:** Phase 1 completion does not mean screen streaming, remote input, controller rumble, or any application feature has been implemented. Those are later-phase deliverables.
