# 01 · Recommended Technology Stack

> **Status:** approved in principle by the owner (2026-12-09), with Cycles subject to Milestone 1 testing. Each choice remains open to revision if Milestone 1 measurements show a problem.

Each choice below says **why** it was chosen, what it was compared with, its costs, and what it means for long-term maintenance. The full reasoning for the major choices is in the linked ADRs.

## Summary table

| Concern | Recommendation | Main alternatives considered | ADR |
|---|---|---|---|
| Desktop shell | **Tauri 2** (Rust host, Microsoft Edge WebView2 renderer) | Electron; native .NET (WPF/WinUI 3); Qt/C++; game engine (Godot/Unreal) | [0001](../adr/0001-desktop-shell-tauri.md) |
| Core language | **Rust** (Cargo workspace of focused crates) | TypeScript everywhere; C#; C++ | [0002](../adr/0002-rust-core-and-document-authority.md) |
| UI | **React + TypeScript + Vite**, accessible headless primitives (Radix, MIT), own design system driven by brand tokens | Svelte, Vue, Solid | [0003](../adr/0003-ui-react-typescript.md) |
| 2D floor plan / elevations editor | **Custom Canvas 2D renderer** drawing the shared Drawing IR, with a spatial index for hit-testing and snapping | SVG DOM; PixiJS; three.js orthographic | [0008](../adr/0008-documents-typst-and-drawing-ir.md) |
| 3D room geometry | Own **wall-graph model** in Rust, **Clipper2** (2D booleans/offsets), **Manifold** (robust 3D booleans) | OpenCascade (LGPL, heavy); CGAL (GPL/commercial); truck (immature) | [0006](../adr/0006-geometry-kernel.md) |
| Real-time 3D (Design Mode) | **three.js** with WebGL 2 now; WebGPU renderer behind the same interface later; three-mesh-bvh for picking and snapping | Babylon.js; native wgpu/Bevy; Filament | [0004](../adr/0004-realtime-3d-threejs.md) |
| Photorealistic rendering (Render Mode) | **Quick Render:** three-gpu-pathtracer (in-app, progressive). **Final Render:** **Cycles** (Apache 2.0) render worker with Intel **Open Image Denoise** (Apache 2.0) | Blender as subprocess (GPL, heavy); LuxCore; Mitsuba 3; cloud rendering | [0005](../adr/0005-render-pipeline-shared-scene.md) |
| Product models and assets | **glTF 2.0 / GLB** with KTX2 (Basis Universal) textures and meshopt compression; parametric generators for cabinets, panels and worktops; content-addressed local asset store | FBX/OBJ; proprietary formats | [08](08-product-catalogue.md) |
| Local database | **SQLite** via rusqlite (bundled build), WAL mode, versioned migrations | LMDB/sled; IndexedDB in the WebView; JSON files | [0007](../adr/0007-storage-sqlite.md) |
| Background calculations | Rust worker pool (rayon for CPU-bound work, tokio for I/O) inside the core; separate **processes** for crash-prone native work (render worker) | Web Workers in JS; separate microservices | [02](02-technical-architecture.md) |
| PDF generation | **Typst** compiler embedded as a Rust library (Apache 2.0) for paginated documents; drawings inserted as exact-size vector graphics from the Drawing IR | WebView2 PrintToPdf of HTML; wkhtmltopdf (abandoned); LaTeX | [0008](../adr/0008-documents-typst-and-drawing-ir.md) |
| DXF export | **dxf** crate (MIT) | acadrust (MPL 2.0); own writer | [10](10-quotation-export-printing.md) |
| Windows printing | Win32 printing (EnumPrinters, DeviceCapabilities, DEVMODE, printer DC) via the **windows** crate; **PDFium** (BSD-style) renders our PDF pages to the printer and to preview bitmaps | WebView2 PrintAsync; browser `window.print()`; shelling out to a PDF reader | [0009](../adr/0009-native-windows-printing.md) |
| Installer and updates | Tauri bundler, **NSIS** per-user installer; Tauri updater with signed update manifests; Authenticode code signing | MSI (WiX); MSIX/Store | [03](03-repository-and-development.md) |
| Retailer data acquisition | **Retailer Browser** (isolated WebView2 showing live retailer sites) + **assisted manual entry** forms; **own-record import** (receipts, invoices, quotes); CSV/XLSX import (`calamine`); optional per-retailer assisted capture (off by default); retailer **profiles** (TOML) | Crawlers or scrapers; undocumented retailer APIs; affiliate feeds (optional future source only) | [0013](../adr/0013-retailer-data-without-approval.md) |
| Room model and creation | Universal room model + 2D **constraint solver** (own Rust crate, least squares) + five authoring front-ends | Separate generators per method; general 3D parametric CAD constraint engines | [0015](../adr/0015-universal-room-model-and-creation-methods.md) |
| Product matching | Deterministic rule engine over interface specifications and a finish taxonomy (CIELAB colour distance) | Learned similarity model; image similarity on retailer photos | [0014](../adr/0014-matching-substitution-optimisation.md) |
| Price optimisation | Mixed-integer optimisation with **HiGHS** (MIT) via `good_lp` | Greedy per-line cheapest; commercial solvers | [0014](../adr/0014-matching-substitution-optimisation.md) |
| Secrets | Windows Credential Manager via the `keyring` crate for any app secrets. Retailer website logins stay inside the Retailer Browser's WebView2 profile; the app never stores retailer passwords | Encrypted config file | [03](03-repository-and-development.md) |
| Testing | cargo test + proptest (property tests) + insta (snapshots); Vitest; Playwright for UI flows; golden-image tests for drawings, PDFs and renders | – | [03](03-repository-and-development.md) |

## Why Tauri rather than Electron

Both embed Chromium-class web technology, so the UI and the three.js viewport would look and perform much the same. The differences that matter for this project:

1. **Native back end in Rust.** Our heavy lifting (geometry, SmartCut, PDF generation, Windows printing, the Cycles render worker) sits naturally in Rust. In Electron the back end is Node.js. We would end up writing the same native modules anyway, plus N-API glue, plus a second language.
2. **Footprint.** Tauri uses the WebView2 runtime that ships with Windows 11 and does not bundle a browser. Installers are much smaller, which matters for updates. Do not over-read the memory numbers: Tauri's own issue tracker reports that, once real content loads, WebView2 memory use is similar to Electron's, because both are Chromium. Footprint is a minor benefit, not the reason for the choice.
3. **Security model.** Tauri 2 exposes back-end commands through explicit capability permissions. This suits an app that reads customer data and stores supplier credentials.

**What we give up:**

- **No control over the browser version.** Electron pins its Chromium version; WebView2 is "evergreen" and updates itself. Microsoft recommends evergreen and advises regular compatibility testing, including against Edge preview channels. We plan for that in CI and add runtime feature detection.
- **Rust learning curve.** Claude Code writes most of it, and the strict compiler catches whole classes of bugs early, which suits AI-assisted development well.

Electron remains the fallback if a WebView2 limitation proves blocking. Because our core is Rust crates and our UI is plain React, switching shells would be a contained job, not a rewrite.

## Why not native .NET, Qt or a game engine?

- **.NET (WPF/WinUI 3):** first-class Windows integration and printing. However, its 3D options are much weaker for the realism needed: Helix Toolkit is far less capable than three.js plus a path tracer. WinUI 3 has had a turbulent history, and a C# geometry and optimisation core is reasonable but loses the shared Rust code with the render worker.
- **Qt/C++:** excellent for CAD (many professional CAD tools use it). The costs: commercial licensing or LGPL obligations; C++ memory-safety risk for a mostly AI-written codebase; slower UI iteration; and Qt Quick 3D, while capable, is a smaller ecosystem.
- **Godot / Unreal:** great real-time lighting, but poor fits for a document-heavy business app. Forms, tables, quotations, printing and accessibility are all weak or awkward. Unreal is also heavy, needs a high-end GPU for its best features, and has royalty terms.

## Long-term maintenance commitments this stack creates

| Dependency | Upkeep we must budget for |
|---|---|
| Tauri 2 | Follow minor releases (roughly monthly). Major versions are infrequent and come with migration guides. |
| WebView2 (evergreen) | Run CI smoke tests against Edge Beta; feature-detect WebGPU and other APIs; set a minimum runtime version at start-up |
| three.js | Monthly releases with occasional breaking changes. Pin versions and upgrade deliberately each quarter. Our viewport code is isolated in one package. |
| Cycles | Update roughly once or twice a year. New GPU generations can need a newer Cycles (Rhino users hit this with new RTX laptop GPUs). Kept in its own render-worker process and build pipeline. |
| Typst | Pre-1.0 with breaking changes between versions. Pin the version; document templates are covered by snapshot tests. |
| PDFium | Use pre-built binaries (bblanchon/pdfium-binaries); update a few times a year. |
| Rust toolchain | Stable channel; pinned with `rust-toolchain.toml` |
