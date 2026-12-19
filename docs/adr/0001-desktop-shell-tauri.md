# ADR-0001: Desktop shell is Tauri 2 on WebView2

- **Status:** Proposed (awaiting owner approval)
- **Date:** 2026-12-09

## Context

We need a Windows desktop application with:

- a rich, brandable UI;
- a high-quality real-time 3D viewport;
- heavy native computation (geometry, optimisation, PDF);
- native Windows printing;
- an embedded C++ render engine;
- offline operation.

## Options considered

1. **Tauri 2:** Rust host + system WebView2 (Chromium-based Edge engine).
2. **Electron:** Node.js host + bundled Chromium.
3. **Native .NET** (WPF or WinUI 3) with a .NET 3D toolkit.
4. **Qt / C++** (Widgets or Quick 3D).
5. **Game engine** as application platform (Godot, Unreal).

## Decision

**Tauri 2.**

## Reasons

- The heavy, correctness-critical code is best written in Rust. Tauri's back end *is* Rust, so there is no second runtime and no native-module glue.
- WebView2 gives Chromium-class WebGL 2 / WebGPU and modern web UI tooling, which is ideal for three.js and a polished, brandable interface.
- WebView2 ships with Windows 11. Installers are small (Tauri installers are a few MB versus roughly 80–200 MB for Electron), so updates are quick.
- Capability-based permissions limit what the UI can call.
- Native Windows APIs (printing, Credential Manager) are directly reachable through the `windows` crate.

## Consequences and costs

- **WebView2 is evergreen**, so we cannot pin the browser version. Mitigations:
  - minimum-version check at start-up;
  - feature detection;
  - nightly tests against Edge Beta (Microsoft's recommended practice);
  - fixed-version runtime available as an emergency option.
- **Memory use is similar to Electron** once a real page loads (both are Chromium). We do not claim a memory advantage.
- **Large data must use Tauri's binary IPC** (raw responses and channels), not JSON.
- **Electron stays the fallback shell.** Because the core is Rust crates and the UI is plain React, a port would be contained.

## Why not the others

- **.NET:** weaker 3D and rendering ecosystem for the required realism.
- **Qt:** licensing or LGPL obligations, C++ safety risk, slower UI iteration.
- **Game engines:** poor at forms, tables, documents and printing; heavy.
