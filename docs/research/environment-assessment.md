# Development Environment Assessment

**Date:** 2026-12-09.

## Repository (verified)

| Item | Finding |
|---|---|
| Repository | `0ryzin/Handyman3dDesigner` (owner `0ryzin`); remote also resolves as lowercase `0ryzin/handyman3ddesigner`, and GitHub reports "repository moved" to the canonical capitalised URL |
| Visibility at time of check | **Public** (re-checked 2026-12-09 18:15). Owner intends to make it **private** (owner action) |
| Default branch | `main` |
| History | 1 commit: `7974600` "Add initial README for Handyman3dDesigner" (0ryzin, 2026-12-09) |
| Files | `README.md` containing only the title |
| Existing work to preserve | The README; no other content |
| Write access | Confirmed by pushing branch `dev/initial-setup` (created at `main`'s commit, then used for these docs) |
| `main` | Untouched |
| Pull request | PR #1 "docs: add architecture proposal, ADRs and research for review" (`dev/initial-setup` → `main`) opened by the owner; **open, not merged** at 2026-12-09 18:15. Revisions are pushed to the same branch, so PR #1 updates; no duplicate PR |
| GitHub CLI in cloud session | `gh` token invalid; repository operations use git directly |

## Cloud workspace (where these documents were written)

Linux container: Node 22, pnpm 10, Rust 1.97, Python 3.13, CMake 3.28, GCC 13, Git LFS 3.8. It is suitable for documentation and platform-neutral Rust or TypeScript development. It is **not** suitable for testing Windows-specific features (WebView2, printing, installers, GPU performance), which must be done on the owner's Windows PC.

## Owner's Windows PC (`toms-pc`, Windows x64) – partially verified

Observed from the user-profile folder listing via the Claude desktop app:

- Rust toolchain present (`.cargo`, `.rustup`).
- VS Code and VS Code Insiders present.
- Blender installed (Blender MCP server connected).
- Android SDK and VirtualBox present.

**Not yet verified:**

- Node.js version;
- Visual Studio C++ Build Tools (needed for Tauri and Cycles builds);
- WebView2 runtime version;
- .NET SDKs;
- Git LFS;
- GPU model and driver;
- installed RAM.

**Hardware confirmed by the owner (2026-12-09):** AMD Ryzen 5 5500, NVIDIA RTX 4060, 16 GB DDR4. This is the development and Recommended-tier reference machine. Software versions (Node, Visual Studio Build Tools, WebView2, Git LFS) will be checked during Milestone 1 setup.

## Required for development on Windows (to install or verify before M1)

- Visual Studio 2022 Build Tools with "Desktop development with C++" (MSVC + Windows SDK).
- Rust stable (MSVC toolchain) and `rustup target add wasm32-unknown-unknown` (for the WASM contingency).
- Node.js LTS + pnpm.
- Git + Git LFS (`git lfs install`).
- WebView2 runtime (included in Windows 11).
- For the Cycles worker (Milestone 1): CMake, Python 3, and Blender's precompiled libraries for Windows. CUDA Toolkit + OptiX SDK are only needed for building GPU kernels on the NVIDIA machine.
