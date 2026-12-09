# Handyman3dDesigner: Architecture and Planning Documentation

**Status:** Proposal for review. **No application code has been written.** Nothing in these documents is implemented until a milestone report says it has been built and tested.

**Working name:** "Handyman3dDesigner". The family business brand (name, logo, colours, business details) is configuration data, not code (see [ADR-0012](adr/0012-configurable-business-branding.md)).

**Prepared:** December 2026, on branch `dev/initial-setup`.

## How to read this

1. Start with the [Executive summary](architecture/00-executive-summary.md). It gives the whole recommendation in a few pages.
2. Each numbered architecture document answers one of the 13 required deliverables.
3. Architecture Decision Records (ADRs) give the reasoning behind each major technology choice: what was chosen, what it was compared against, and why.
4. Research notes hold the evidence and sources, including what is still unknown.

## Required deliverables

| # | Deliverable | Document |
|---|---|---|
| 1 | Recommended technology stack | [01-technology-stack.md](architecture/01-technology-stack.md) |
| 2 | Technical architecture | [02-technical-architecture.md](architecture/02-technical-architecture.md) |
| 3 | Repository structure and development management | [03-repository-and-development.md](architecture/03-repository-and-development.md) |
| 4 | Database architecture | [04-database-architecture.md](architecture/04-database-architecture.md) |
| 5 | Room geometry architecture | [05-room-geometry.md](architecture/05-room-geometry.md) |
| 6 | 2D and 3D scene architecture | [06-2d-3d-scene-architecture.md](architecture/06-2d-3d-scene-architecture.md) |
| 7 | Rendering strategy | [07-rendering-strategy.md](architecture/07-rendering-strategy.md) |
| 8 | Product catalogue architecture | [08-product-catalogue.md](architecture/08-product-catalogue.md) |
| 9 | Smart systems architecture | [09-smart-systems.md](architecture/09-smart-systems.md) |
| 10 | Quotation, export and printing architecture | [10-quotation-export-printing.md](architecture/10-quotation-export-printing.md) |
| 11 | Development roadmap | [11-roadmap.md](architecture/11-roadmap.md) |
| 12 | Major technical risks and solutions | [12-risks.md](architecture/12-risks.md) |
| 13 | Estimated time per milestone | [11-roadmap.md](architecture/11-roadmap.md#milestone-estimates) |
| – | Performance and hardware specifications | [13-performance-and-hardware.md](architecture/13-performance-and-hardware.md) |

## Architecture Decision Records

| ADR | Decision |
|---|---|
| [0001](adr/0001-desktop-shell-tauri.md) | Desktop shell: Tauri 2 on WebView2 |
| [0002](adr/0002-rust-core-and-document-authority.md) | Rust core crates; the native core owns the design document |
| [0003](adr/0003-ui-react-typescript.md) | UI: React + TypeScript |
| [0004](adr/0004-realtime-3d-threejs.md) | Real-time 3D: three.js, WebGL 2 first, WebGPU later |
| [0005](adr/0005-render-pipeline-shared-scene.md) | One scene description feeds Design Mode, Quick Render and Final Render (Cycles) |
| [0006](adr/0006-geometry-kernel.md) | Geometry: own wall graph + Clipper2 + Manifold, integer micrometre units |
| [0007](adr/0007-storage-sqlite.md) | Storage: SQLite; one file per project |
| [0008](adr/0008-documents-typst-and-drawing-ir.md) | Documents: Drawing IR + Typst-based document generation |
| [0009](adr/0009-native-windows-printing.md) | Printing: native Windows print path via PDFium |
| [0010](adr/0010-retailer-adapter-model.md) | Retailer data: independent adapters, no scraping as a foundation |
| [0011](adr/0011-dependency-licensing-policy.md) | Licensing policy: permissive licences only in shipped binaries |
| [0012](adr/0012-configurable-business-branding.md) | Branding and business details are configuration |

## Research notes

- [Development environment assessment](research/environment-assessment.md)
- [Rendering approaches compared](research/rendering-options.md)
- [Retailer data access](research/retailer-data-access.md)
- [Windows printing](research/windows-printing.md)
- [Open questions and items needing further investigation](research/open-questions.md)
