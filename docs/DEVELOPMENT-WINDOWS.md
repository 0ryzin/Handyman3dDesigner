# Windows Development Setup

For building and testing Handyman 3D Designer on Windows 10/11 (64-bit). Run commands in **PowerShell** (no administrator needed unless a step says otherwise). Everything below is installed per machine and takes about 30–45 minutes, mostly downloads.

## 1. Install the tools

```powershell
winget install --id Git.Git -e
winget install --id GitHub.cli -e
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

The Build Tools installer is large (several GB) and may ask for administrator approval. It provides the MSVC compiler and Windows SDK that Rust and Tauri need. **Close and reopen PowerShell afterwards** so the new tools are on your PATH.

Then:

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

WebView2 (the web engine Tauri uses) is already part of Windows 11. On Windows 10, install the "Evergreen Bootstrapper" from Microsoft if the app reports it missing. The NSIS installer tool is downloaded automatically by Tauri when building the installer.

Check:

```powershell
git --version; node --version; npm --version; rustc --version; cargo --version
```

Expect Node 22 or newer and a recent stable Rust.

## 2. Install Claude Code

```powershell
irm https://claude.ai/install.ps1 | iex
```

Open a new PowerShell window and check `claude --version`. (Alternative: `winget install Anthropic.ClaudeCode`.) Claude Code needs a paid Claude plan; run `claude` once and follow the browser sign-in.

## 3. Get the repository (existing repository only)

```powershell
gh auth login
git clone https://github.com/0ryzin/Handyman3dDesigner.git
cd Handyman3dDesigner
git fetch --all
git checkout dev/m1a
git status
```

`gh auth login` opens a browser to authorise GitHub; choose HTTPS. Do not paste tokens into files or chat. Do **not** run `git init` or create a new repository.

## 4. Verify the existing work before changing anything

```powershell
git branch -a
git log --oneline -5
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Expected: you are on `dev/m1a`; `main` and `dev/initial-setup` are still present; formatting and clippy are clean; **75 tests pass** across seven crates (`h3d-units` 12, `h3d-room-model` 4, `h3d-room-solver` 18, `h3d-room-authoring` 10, `h3d-openings` 12, `h3d-geometry` 15, `h3d-scene` 4). If anything differs, stop and report it before editing.

## 5. Start the work

In the repository folder:

```powershell
claude
```

Then give it this instruction:

> Read `CLAUDE.md` and `docs/milestones/v0.1-plan.md`. Verify the repository as described in `docs/DEVELOPMENT-WINDOWS.md` section 4, report the result, give me an ETA for Stage S0, and then begin S0. Send an update about every hour during longer work.

## Troubleshooting

- **`link.exe` not found / MSVC errors:** the C++ workload is not installed. Re-run the Build Tools command in step 1, or open "Visual Studio Installer" → Modify → tick "Desktop development with C++".
- **`claude` not recognised:** open a new PowerShell window; see Anthropic's installation troubleshooting if it persists.
- **Build is slow the first time:** Rust compiles all dependencies once; later builds are incremental.
- **Windows Defender / SmartScreen warns about the installer:** development installers are unsigned. Choose "More info → Run anyway" on your own test machine only.
