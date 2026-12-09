# Handyman 3D Designer: Architecture and Planning Documentation

**Status:** Revision 3 (2026-12-09): universal room model, five room-creation methods, openings, 3D-first workspace, room-type packs, retailer-by-retailer findings, revised Milestone 1. Architecture direction **approved** by the owner; **M1a implementation started** (2026-12-09). **No application code has been written yet.** Nothing in these documents is implemented until a milestone report in `docs/milestones/` says it has been built and tested.

**Product name:** Handyman 3D Designer. Logo, colours and business details are configuration data, not code (see [ADR-0012](adr/0012-configurable-business-branding.md)).

**Prepared:** December 2026, on branch `dev/initial-setup`.

**Current plan:** [v0.1 first usable release](milestones/v0.1-plan.md). **Developer setup on Windows:** [DEVELOPMENT-WINDOWS.md](DEVELOPMENT-WINDOWS.md).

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
| 5 | Universal room model and geometry engine | [05-room-geometry.md](architecture/05-room-geometry.md) |
| 5a | Room creation workflows (five methods) | [14-room-creation-workflows.md](architecture/14-room-creation-workflows.md) |
| 5b | Doors, windows, openings and architectural features | [15-openings-and-architectural-features.md](architecture/15-openings-and-architectural-features.md) |
| 5c | Universal residential room support | [16-room-types.md](architecture/16-room-types.md) |
| 6 | 3D-first workspace, 2D integration and scene architecture | [06-2d-3d-scene-architecture.md](architecture/06-2d-3d-scene-architecture.md) |
| 7 | Rendering strategy | [07-rendering-strategy.md](architecture/07-rendering-strategy.md) |
| 8 | Product catalogue, retailer connectors, matching and price optimisation | [08-product-catalogue.md](architecture/08-product-catalogue.md) |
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
| [0006](adr/0006-geometry-kernel.md) | Geometry: own wall graph + Clipper2 + Manifold; millimetre units (fixed-point) |
| [0007](adr/0007-storage-sqlite.md) | Storage: SQLite; one file per project |
| [0008](adr/0008-documents-typst-and-drawing-ir.md) | Documents: Drawing IR + Typst-based document generation |
| [0009](adr/0009-native-windows-printing.md) | Printing: native Windows print path via PDFium |
| [0010](adr/0010-retailer-adapter-model.md) | *(Superseded by 0013/0014)* Retailer adapters via permitted feeds |
| [0011](adr/0011-dependency-licensing-policy.md) | Licensing policy: permissive licences only in shipped binaries |
| [0012](adr/0012-configurable-business-branding.md) | Branding and business details are configuration; product name and placeholder palette |
| [0013](adr/0013-retailer-data-without-approval.md) | Retailer data without approval: own records, assisted manual entry, imports; capture per-retailer and off by default |
| [0014](adr/0014-matching-substitution-optimisation.md) | Matching, compatibility, substitution and price optimisation as separate deterministic systems |
| [0015](adr/0015-universal-room-model-and-creation-methods.md) | One universal room model; five creation methods as front-ends over shared commands and a constraint solver |
| [0016](adr/0016-3d-first-workspace.md) | 3D-first workspace; 2D plan optional |

## Milestones

- [Milestone 1 plan: checkpoints, acceptance criteria and tests](milestones/M1-plan.md)

## Research notes

- [Development environment assessment](research/environment-assessment.md)
- [Rendering approaches compared](research/rendering-options.md)
- [Retailer-by-retailer product data findings and compliant acquisition strategy](research/retailer-data-access.md)
- [Windows printing](research/windows-printing.md)
- [Decisions, open questions and verification items](research/open-questions.md)
