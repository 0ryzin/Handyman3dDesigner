# 02 · Technical Architecture

## 1. Principles

1. **One design document, many views, one room model.** All five room-creation methods produce the same universal room model through the same commands ([05](05-room-geometry.md), [14](14-room-creation-workflows.md)). The 3D workspace is primary; 2D is optional ([06](06-2d-3d-scene-architecture.md)).
2. **Design document as the single source.** The design (rooms, walls, openings, products, materials, lights, cameras) is one document. The 2D plan, elevations, 3D Design Mode, Render Mode, quotations, cutting lists and drawings are all *views or derivations* of it. Nothing is drawn twice and nothing is re-entered.
3. **The native core is the authority.** The Rust core owns the document, validates every change, and keeps the undo history. The UI sends commands and displays results. See [ADR-0002](../adr/0002-rust-core-and-document-authority.md).
4. **Engineering systems are pure libraries.** SmartCut, SmartFit and the other Smart systems are Rust crates with explicit inputs and outputs. They have no UI and no hidden state, and can be tested in isolation.
5. **Everything external sits behind an interface we own.** This applies to retailers, renderers, the PDF engine, the printer and the database, so any one of them can be replaced.
6. **Offline first.** Design, drawings, quotations, printing and project management need no network. Only catalogue refresh, price refresh and stock checks go online.
7. **Never block the UI.** Anything that can take more than about 50 ms runs as a background job with progress and cancellation.

## 2. Process model

```mermaid
flowchart LR
  subgraph App["Desktop application (one Windows process tree)"]
    UI["UI process: WebView2<br/>React UI · three.js 3D workspace · optional 2D canvas"]
    Core["Core host process: Rust (Tauri)<br/>Document · Commands/Undo · Geometry · Smart systems<br/>Storage · Documents/PDF · Printing · Job scheduler"]
    RW["Render worker process: C++/Rust<br/>Cycles + Open Image Denoise"]
    RBW["Retailer Browser webview<br/>live retailer websites · isolated · no IPC"]
  end
  DB[("SQLite<br/>app.db · catalogue.db")]
  PF[("Project files<br/>*.h3dproj (SQLite)")]
  AS[("Asset store<br/>content-addressed")]
  NET{{"Internet (optional)<br/>retailer feeds · price · stock · updates"}}

  UI <-- "commands / change-sets<br/>(Tauri IPC, binary channels)" --> Core
  Core <-- "scene description + job control<br/>(local pipe)" --> RW
  Core --- DB
  Core --- PF
  Core --- AS
  Core -. "page address for smart entry form<br/>(optional capture: off by default)" .-> RBW
  RBW -. "user browsing" .-> NET
```

- **UI process (WebView2).** This is presentation only. It holds a *read model*: a mirror of the parts of the document it displays, updated from change-sets the core sends. The 3D viewport and 2D canvas render from that mirror.
- **Core host (Rust, Tauri back end).** Everything with business meaning runs here. Work uses a thread pool, and nothing heavy runs on the IPC thread.
- **Retailer Browser (separate webview).** It shows live retailer websites to the user. Remote pages have no access to the application's IPC. By default the app does **not** read page content: the user enters product facts in a smart form beside the page. Optional per-retailer assisted capture is off by default (see [08](08-product-catalogue.md#41-retailer-browser--assisted-manual-entry-default-for-all-retailers)).
- **Render worker (separate process).** Cycles is large C++ and drives GPU drivers. Isolating it means a driver crash or out-of-memory during a 4K render cannot take the design session down. The core restarts the worker if it dies.

## 3. Layered module structure

```mermaid
flowchart TB
  subgraph Presentation["Presentation (TypeScript, apps/desktop/ui)"]
    Shell[App shell · navigation · branding]
    Create[Room creation: Basic Shapes · Layouts ·<br/>Guided Builder · Custom Builder · Direct 3D]
    View3D[3D workspace: primary · Design Mode · direct 3D editing]
    Plan2D[2D workspace: optional]
    Browser[Product Browser · Retailer Browser]
    RenderUI[Render Mode UI]
    ExportUI[Export & Print centre]
    CustUI[Customers · Projects · Quotes UI]
  end

  subgraph Application["Application services (Rust)"]
    Cmd[Command bus · undo/redo · validation]
    Jobs[Job scheduler · progress · cancel]
    Sync[Change-set publisher]
  end

  subgraph Domain["Domain (Rust, pure crates)"]
    Model[core-model: document schema]
    Room[room model · room solver · openings & features · room authoring]
    Packs[room-type packs: kitchen, bathroom, bedroom, …]
    Geo[geometry]
    Draw[drawing: Drawing IR]
    Scene[scene: scene description]
    Cat[catalogue]
    Mat[materials]
    Price[pricing · quoting]
    Smart[smart-*: Measure, Cut, Fit, Layout, Match, Save, Quote, Stock, Lighting, Materials, Clearance, Export]
    Cust[customers]
  end

  subgraph Infrastructure["Infrastructure (Rust)"]
    Store[storage: SQLite, project files, migrations]
    AssetSt[asset store]
    DocGen[docgen: Typst, PDF, DXF, SVG]
    Print[print-win: Win32 printing, PDFium]
    RenderBr[render bridge: Cycles worker client]
    Retail[retailer connectors: Retailer Browser capture,<br/>retailer profiles B&Q/Wickes/IKEA/Howdens, CSV/XLSX import]
    Secrets[secrets: Windows Credential Manager]
  end

  Presentation --> Application
  Application --> Domain
  Application --> Infrastructure
  Infrastructure --> Domain
```

Dependency rule: **Domain crates depend on nothing in Infrastructure or Presentation.** This is enforced by the Cargo workspace structure (domain crates simply don't list those crates as dependencies) and checked in CI with `cargo deny` / a dependency-graph test.

## 4. The design document

The document is a set of typed entities with stable IDs (UUIDv7, so IDs sort by creation time).

| Entity group | Examples |
|---|---|
| Project | metadata, customer link, units, business profile snapshot, design variants |
| Spatial | Level, Room, WallNode, Wall, Opening (door/window/arch/hatch), Ceiling, Floor, Boundary features (chimney breast, boxing, bulkhead, alcove), Slope (pitched ceiling planes) |
| Placed items | ProductInstance (catalogue reference + configuration + transform), ParametricRun (e.g. run of base units with worktop), Fixture (sanitaryware), Light |
| Surfaces | SurfaceFinish (paint, tile layout, splashback, cladding) bound to wall/floor/ceiling regions |
| Annotation | Dimension, Note, ElevationMarker, SectionMarker, DrawingSheet, Camera (saved views for renders) |
| Commercial | QuoteLine overrides, labour items, delivery, discounts (quotes are separate documents that *reference* a design variant) |

Variants: a project can hold several **design variants** (for example "Shaker Sage" and "Handleless Gloss"). Variants share the room shell and differ in products and finishes. Presentations can compare variants side by side.

### Commands, undo and change-sets

```mermaid
sequenceDiagram
  participant UI
  participant Core as Core (command bus)
  participant Geo as Geometry / Smart checks
  participant St as Storage
  UI->>Core: MoveWall{wall_id, delta}
  Core->>Core: validate (permissions, constraints)
  Core->>Geo: recompute affected rooms (incremental)
  Geo-->>Core: derived geometry + rule results (clearances, fits)
  Core->>St: append to project journal (transaction)
  Core-->>UI: ChangeSet{updated entities, mesh buffers, warnings}
  Note over UI: plan, 3D view, quote totals<br/>all update from the same ChangeSet
```

- Every user action is a **command** with an inverse, which gives undo and redo.
- Commands are appended to a **journal** inside the project file. That gives crash recovery and an edit history, and makes autosave essentially free.
- **Interactive drags** (moving a wall, sliding a cabinet) use *provisional* commands. The UI previews the move cheaply, the core computes a lightweight preview every animation frame, and one real command is committed on release. Milestone 1 measures this latency to prove this meets 60 fps on the minimum laptop. If it does not, the same Rust crates can be compiled to WebAssembly and run inside the UI for previews (see [risks](12-risks.md)).

## 5. Background jobs

| Job | Where | Typical time |
|---|---|---|
| Room geometry rebuild after edit | core thread pool, incremental | < 16 ms target |
| SmartFit / SmartClearance re-check | core, incremental | < 50 ms |
| SmartCut optimisation | core thread pool, cancellable, anytime algorithm (best result so far always available) | 0.5 s – minutes |
| PDF generation (quote, drawings) | core | 0.2 – 3 s |
| Final render | render worker process | 1 – 30 min depending on hardware |
| Catalogue sync, price refresh | core, async I/O | network-bound |
| Thumbnail and texture processing | core thread pool | seconds |

All jobs report progress over a Tauri channel and can be cancelled. Jobs that must survive an app restart (queued renders, catalogue syncs) are stored in `app.db`.

## 6. Smart systems as engineering modules

Each Smart system is a Rust crate with:

- its own data structures (no reaching into UI state);
- a pure **evaluate** function, `(inputs) -> outputs + diagnostics`;
- deterministic results, so the same input always produces the same output; this makes them testable and reproducible on quotes;
- a fixture-based test suite and, where relevant, a benchmark suite.

Details in [09-smart-systems.md](09-smart-systems.md).

## 7. Multi-business readiness without building multi-tenancy now

We are not building accounts, servers or a commercial platform. The following low-cost decisions keep that door open:

- A **BusinessProfile** entity (name, logo, contact details, VAT number, terms, brand colours, document templates) is data, not code. There is one profile today; the schema allows several.
- Every quote and document **snapshots** the business profile and prices used, so a later rebrand never changes old quotes.
- The catalogue separates **products** (shared, factual) from **supplier offers** (business-specific prices and accounts).
- Labour rates, markups and VAT settings live in the business profile, not in code.
- No hard-coded paths or names; per-user data lives in `%APPDATA%`.

## 8. Offline behaviour

| Feature | Offline? |
|---|---|
| Create and edit projects, 2D and 3D design, product placement from the local catalogue | Yes |
| Renders (both engines), drawings, PDFs, printing | Yes |
| Browsing the local catalogue, matching and price optimisation over known products | Yes |
| Quotations using stored prices | Yes. Each price shows its status (verified, ageing, manual, account, unknown) and "last checked" date |
| Retailer Browser (live retailer sites), capturing new products, re-checking prices and stock | Need a network connection |
| App updates | Need a network connection |

## 9. Security and privacy

- Customer personal data (names, addresses, phone numbers) stays on the machine, in SQLite under the user profile. Backups are user-initiated and can be password-protected.
- Supplier credentials live in Windows Credential Manager.
- Tauri capabilities restrict which back-end commands the UI can call. The UI cannot read arbitrary files.
- No telemetry by default.
