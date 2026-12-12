# Handyman 3D Designer

**A general-purpose residential interior design application for Windows, for creating, visualising, pricing and documenting any room in a home. Built for a working handyman business and designed to be usable by people who have never used design software.**

> ### Current status: M1a in progress (core engine built and tested; no installable app yet)
>
> As of **9 December 2026**, the repository contains the architecture documentation and, on branch `dev/m1a`, the first **tested core engine crates** (Rust): units and measurement tolerances, the universal room model with undo/redo, the room measurement solver, Basic Shapes room creation, doors and windows, 3D room geometry with real opening cuts, and the shared scene description. **A first internal development build exists** (`v0.1.0-dev.1`, built and install-tested on Windows in CI): customers, projects and a sample catalogue only, no room design yet. The first usable release is now defined as [v0.1](docs/milestones/v0.1-plan.md) (includes basic 2D plan editing, a four-retailer catalogue, product placement and a live-costed basket); estimate 22–28 weeks to the first release candidate. All other features below are *planned* and labelled with their milestone. The [status table](#development-status) lists exactly what is implemented.

---

## Contents

- [What it is](#what-it-is)
- [Who it is for](#who-it-is-for)
- [Supported room types](#supported-room-types)
- [Five ways to create a room](#five-ways-to-create-a-room)
- [Doors, windows and architectural features](#doors-windows-and-architectural-features)
- [A 3D-first design experience](#a-3d-first-design-experience)
- [Design Mode and Render Mode](#design-mode-and-render-mode)
- [Products, retailers and price optimisation](#products-retailers-and-price-optimisation)
- [Smart systems](#smart-systems)
- [Pricing, quotations and customers](#pricing-quotations-and-customers)
- [Technical drawings and the Export Centre](#technical-drawings-and-the-export-centre)
- [Printing and PDF](#printing-and-pdf)
- [Technology](#technology)
- [Roadmap](#roadmap)
- [Development status](#development-status)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [Working principles](#working-principles)

---

## What it is

Handyman 3D Designer is intended to take a job from **measuring a room** to a **printed, branded quotation and installation drawings** in one application, without re-keying anything.

The planned workflow:

1. **Create or open a project.**
2. **Create the room** using whichever of five methods suits the room and the user. There is no need to draw a floor plan.
3. **Add doors, windows and architectural features** at their exact measured positions.
4. **Step straight into the room in 3D:** look around, select walls, check measurements.
5. **Design the interior** with realistic products, finishes, lighting and shadows.
6. **Choose products from real retailers** (B&Q, Howdens, IKEA, Wickes and others), compare equivalents across retailers, and optimise the whole project's cost.
7. **Produce the job documents:**
   - photorealistic renders and a customer presentation;
   - a branded quotation;
   - to-scale technical drawings;
   - material and cutting lists.
8. **Print directly** from the application, or export PDFs.

It works **offline** for design, drawings, quotations and printing.

## Who it is for

- **First and foremost:** a family handyman business, designed around how tradespeople actually measure, price and install.
- **Beginners and non-CAD users:** numeric room creation, a guided room-measurement wizard, typed measurements everywhere, and clear plain-English warnings.
- **Experienced users:** a precise drawing-based room builder and direct 3D editing.
- **Future:** business details, branding, pricing and labour rates are configuration, so other tradespeople could use it later without a rebuild. A multi-user commercial platform is not a current goal.

## Supported room types

A **general-purpose residential application from the beginning**, not a kitchen planner extended later. Every room type uses the same room, geometry, measurement, 3D, rendering, catalogue, quoting and drawing systems. Room types add their own product categories, placement rules and specialist tools as **room-type packs**.

| | | |
|---|---|---|
| Kitchens | Bathrooms | En-suites |
| Shower rooms | Cloakrooms | Bedrooms |
| Dressing rooms | Walk-in wardrobes | Living rooms |
| Dining rooms | Utility rooms | Conservatories |
| Home offices | Hallways | Garages |
| Other custom residential spaces | | |

Representative products from kitchens, bathrooms, bedrooms, living rooms and lighting are part of the very first milestone, to prove the engine is universal. Full specialist packs follow in later milestones.

## Five ways to create a room

*(Planned: Milestone 1.)* All five methods produce **the same universal room model**, so a room created one way can be refined another way. For example, a rectangle can gain a diagonal corner without starting again.

| # | Method | For | How it works |
|---|---|---|---|
| 1 | **Basic Room Shapes** | Beginners; simple rooms | Pick a rectangle, square or other basic shape, type length, width and ceiling height, then create. No drawing |
| 2 | **Predefined Room Layouts** | Common irregular rooms | Pick L-shape, U-shape, extension, chimney breast with alcoves, conservatory…; type each labelled section's dimension on a diagram; the app checks the sections form a valid room |
| 3 | **Guided Room Builder** | Irregular rooms, no design experience needed | A wall-by-wall measuring wizard: enter a length, choose *turn left*, *turn right* or *angled corner*, repeat, then *close the room*. A live sketch and 3D preview update as you go; the app checks the room closes and explains which measurement is probably wrong |
| 4 | **Custom Room Builder** | Experienced users; unusual geometry | Draw and edit the outline in 2D: add and move points, diagonal walls, angled corners, alcoves, recesses, extensions, conservatory facets, with exact typed dimensions |
| 5 | **Direct 3D Creation** | Users who think in 3D; editing any room | Draw walls on the 3D floor with typed lengths; move walls and corners, add corners, change heights directly in 3D, with exact values in an inspector |

Measurements are stored in **millimetres** and can be entered and displayed in **mm, cm or m**. All geometry comes from the measurements entered, never from screen positions. Each dimension is either **driving** (defines the room), **derived** (calculated from it) or a **reference** (a check measurement such as a diagonal). Contradictions are identified and explained in plain English. Dimensions are shown at practical precision (whole millimetres), with no false claims of accuracy.

## Doors, windows and architectural features

*(Planned: Milestone 1 for doors, windows and openings; Milestone 2 for further features.)*

A room is never an empty box. For each door, window or opening the user can set:

- **type**: single, double and sliding doors; casement and fixed windows; openings without doors; more types later;
- **wall**, width and height;
- **exact position** as a distance from a corner or another reference;
- **sill height** for windows;
- **opening direction and hinge side**;
- **frame** dimensions.

Doors and windows **cut real openings in the walls**, with reveals and sills. They appear in 3D with frames, leaves and glass, and in floor plans, elevations, measurements and drawings. They can be added, moved, resized and removed at any time. Products placed through an opening, or in the way of a door swing or window, are **blocked or flagged**.

Further architectural elements are planned: chimney breasts, fireplaces, alcoves, recesses, columns, bulkheads, steps, sloped ceilings, roof windows and ceiling variations.

## A 3D-first design experience

*(Planned: Milestone 1.)*

- After creating a room you are **inside it in 3D**. You can orbit, walk through, look at any wall, select walls, check measurements and start placing products.
- **Precision without CAD skills:** an inspector shows exact values for whatever is selected, and you can type numbers while dragging.
- **The 2D floor plan is an optional workspace** for precise geometry editing and technical drawings. It is never compulsory, and works side by side with 3D in Split view.

## Design Mode and Render Mode

| Mode | Purpose | Milestone |
|---|---|---|
| **Design Mode** | The everyday interactive workspace: realistic products, textures, colours, finishes, worktops, flooring, lighting and shadows at **every** quality level. Never plain white or grey placeholders | M1 |
| **Render Mode** | Photorealistic images: advanced lighting, reflections, glass and metal, high resolution, multiple cameras and design variations | Proven in M1, production in M8 |

Both modes use **the same room, products, materials and scene**. Nothing is rebuilt or converted to render. Final renders use Blender's Cycles engine (GPU-accelerated on NVIDIA RTX, CPU fallback on laptops).

## Products, retailers and price optimisation

This is a **core** part of the application.

- **A proper in-app product catalogue** *(planned: v0 in M1d, full in M3)*: attractive browsing, categories and subcategories, retailer filters, search and sorting, images where legitimately available, dimensions, finishes and specifications, price comparisons, SmartMatch alternatives and direct placement into 3D. Manual entry and spreadsheet imports populate it behind the scenes, so products are entered once and reused in every design.
- **Our own product data model** *(planned: M3)*. Products, dimensions, specifications, finishes and categories, with prices stored as dated records, so **price updates never break existing designs or issued quotes**.
- **In-app retailer browsing** *(planned: M4)*. Browse B&Q, Howdens, IKEA, Wickes and other suppliers' live websites inside the application. Add products with a smart product form beside the page, then place them directly into the room.
- **Cross-retailer matching** *(planned: M6)*. **SmartMatch** finds *exact*, *compatible* and *similar* alternatives at other retailers, explains why they match, and shows potential savings. Accepted alternatives **replace the product in place**, and quantities, cutting plans, quotations and drawings update. Incompatible sizes are never replaced silently.
- **Whole-project price optimisation** *(planned: M7)*. **SmartSave** finds the lowest realistic total cost, accounting for delivery, collection, minimum orders, availability, trade discounts and VAT. It does not assume the cheapest product on every line is the cheapest overall purchase.

**How retailer data is handled.** No affiliate programme, trade integration, private API or retailer cooperation is required. We reviewed each retailer's website terms individually. All four restrict copying or storing their website content without permission, so:

- the default is **assisted manual entry**: the user enters the facts they need while viewing the retailer's page;
- the business's **own receipts, invoices and supplier quotes** are the preferred price source, and the only one for trade-only Howdens;
- **automatic capture is disabled** (owner decision); it remains a per-retailer option in the architecture for the future;
- retailer photographs, descriptions and 3D models are **not copied**. Products are shown with our own accurate models.

Details: [retailer-by-retailer findings](docs/research/retailer-data-access.md).

## Smart systems

Real engineering systems with their own logic and data, not superficial "AI" features. All are **planned**:

| System | Purpose | Milestone |
|---|---|---|
| **SmartMeasure** | Turns measurements into accurate geometry; checks rooms close; explains inconsistent measurements | M1 → M2 |
| **SmartClearance** | Door swings, window zones, walkways, appliance and sanitaryware clearances | M1 → M3 |
| **SmartMaterials** | Materials and finishes; later tile setting-out and quantities | M1 → M10 |
| **SmartFit** | Physical fit and compatibility of products and installations | M3 |
| **SmartQuote** | Automatic quotations from the design | M5 |
| **SmartStock** | Availability as last seen, with honest "unknown" handling | M4 → M7 |
| **SmartMatch** | Cross-retailer equivalents with confidence levels and explanations | M6 |
| **SmartSave** | Whole-project price optimisation | M7 |
| **SmartLighting** | Lighting layouts and render lighting | M8 → M10 |
| **SmartCut** | Cutting optimisation with saw kerf, grain direction and offcut reuse | M9 |
| **SmartLayout** | Explainable layout suggestions per room type | M10 |
| **SmartExport** | Presentations, quotations, drawings and cutting documents | M5 → M9 |

## Pricing, quotations and customers

*(Planned: M5.)*

- Customers, projects and quotation revisions.
- Quotation sections: products, materials and accessories, labour, installation, delivery and other charges, kept separate. Internal costs and margins never appear on customer documents.
- **VAT is configurable** (on or off, rate, per-line overrides), never assumed.
- **Business details and logo are optional settings.** Nothing waits for them.

## Technical drawings and the Export Centre

Drawings are generated from **the same room geometry** as 3D:

- floor plans;
- wall elevations;
- door and window positions;
- room dimensions;
- product, cabinet and appliance positions;
- installation measurements.

The planned Export Centre has four sections that can be viewed, exported and printed individually or as one package:

- **A** Design presentation (M8);
- **B** Customer quotation (M5);
- **C** Technical drawings (M1 floor plan → M2 full set);
- **D** Materials and cutting documents (M9).

## Printing and PDF

*(Planned: print centre v0 in M1, complete in M5.)*

Press **Print** inside the application. The planned print centre offers:

- installed printer selection and a true preview;
- copies and page ranges;
- A4, A3 and custom paper sizes;
- portrait or landscape;
- colour or black-and-white;
- individual documents or the whole package.

Drawing **scales are user-selectable**: any 1:N, with presets such as 1:20 and 1:50. The app **warns when a drawing does not fit** the chosen page and offers alternatives. Every document can also be exported as PDF.

## Technology

| Area | Planned technology | Why |
|---|---|---|
| Desktop shell | Tauri 2 on Microsoft WebView2 | Small, secure, native Windows integration with a modern UI |
| Core logic | Rust | Correctness and speed for geometry, the room solver, documents and printing |
| User interface | React + TypeScript | Mature ecosystem for a polished, accessible interface |
| 3D | three.js | Realistic real-time rendering that scales to laptops |
| Photorealistic rendering | In-app path tracer + Blender **Cycles** (Apache 2.0) | Production quality; same scene; GPU or CPU |
| Geometry | Universal room model, constraint solver, Clipper2, Manifold | Robust walls, joins and real openings |
| Documents and printing | Drawing IR, Typst, PDFium, Win32 printing | True-scale output; what you see is what prints |
| Storage | SQLite | Offline, reliable, one file per project |
| Optimisation | HiGHS | Exact whole-basket price optimisation |

### Hardware

| | Minimum (office laptop) | Recommended (development PC) |
|---|---|---|
| OS | Windows 11 64-bit | Windows 11 64-bit |
| CPU | 4 cores / 8 threads (Intel Core i5 11th gen+, AMD Ryzen 5 5000-series+) | AMD Ryzen 5 5500 |
| RAM | 8 GB (16 GB advised) | 16 GB DDR4 |
| GPU | Intel Iris Xe / AMD Radeon integrated | NVIDIA RTX 4060 |

These figures are proposals until they are measured in Milestone 1.

## Roadmap

The first usable release is **v0.1**, defined in [docs/milestones/v0.1-plan.md](docs/milestones/v0.1-plan.md) (22–28 weeks, with internal development builds along the way). It absorbs M1a, parts of M1b (templates), M1c (basic 2D editing, no printing) and M1d (representative products), and adds the basket. The M1 checkpoints below remain the long-term structure and will be re-planned after v0.1:

| Checkpoint | Outcome | Estimate |
|---|---|---|
| **M1a** | Installable app; Basic Room Shapes; doors and windows with real openings; clean, realistic 3D with simple controls (Advanced mode for technical overlays) | 9–13 weeks |
| **M1b** | Predefined Layouts; Guided Room Builder | 6–9 weeks |
| **M1c** | Optional 2D workspace; Custom Room Builder foundation; floor plan print/PDF at any scale | 6–9 weeks |
| **M1d** | Direct 3D creation and editing; representative products from five room categories; conflict flags | 7–10 weeks |
| **M1e** | Same scene in Design Mode, Quick Render and Cycles; measured proof report | 4–6 weeks |

Later milestones:

| Milestone | Outcome | Estimate |
|---|---|---|
| M2 | Architectural features, sloped ceilings, elevations, drawing sets | 8–11 weeks |
| M3 | Product catalogue, placement framework, SmartFit/Clearance | 9–13 weeks |
| M4 | Retailer Browser and product acquisition | 6–9 weeks |
| M5 | Quotations, customers, full print centre: **first real-job version** | 8–11 weeks |
| M6 | SmartMatch and in-place substitution | 8–11 weeks |
| M7 | SmartSave | 5–8 weeks |
| M8 | Render Mode production and presentations | 6–9 weeks |
| M9 | SmartCut | 8–11 weeks |
| M10 | Complete room-type packs, SmartLayout, curved walls | 12–16 weeks |
| M11 | Hardening and v1.0 | 4–6 weeks |

At about 30 focused hours per week:

- **Milestone 1:** about 7–10.5 months, with a first useful build at about 2–2.5 months.
- **First real-job version:** about 14.5–21 months.
- **v1.0:** about 24.5–35.5 months.

Running work streams in parallel could shorten this by roughly 15–25%. Full roadmap: [docs/architecture/11-roadmap.md](docs/architecture/11-roadmap.md).

## Development status

*Last updated: 2026-12-09.*

| Area | Status |
|---|---|
| Architecture, decision records, research, roadmap (revision 3) | ✅ **Written and approved in direction** (pull request #1) |
| Approval to start implementation | ✅ M1a approved (2026-12-09); M1b–M1e need separate approval |
| M1a / v0.1: first usable release | 🔨 **In progress** on branch `dev/m1a` (the single active development branch): core engine done and tested (75 tests). **Development build 1** (`v0.1.0-dev.1`) builds and installs on Windows with the splash screen, customers, projects and a sample four-retailer catalogue; room design, 2D/3D, placement and basket are next. Results: [v0.1 report](docs/milestones/v0.1-report.md). See [v0.1 plan](docs/milestones/v0.1-plan.md), [M1 acceptance criteria](docs/milestones/M1-plan.md) and [Windows setup](docs/DEVELOPMENT-WINDOWS.md) |
| M1b–M1e | ⬜ Not started |
| Milestones 2–11 | ⬜ Not started |

**Implemented and tested (core engine, branch `dev/m1a`; not yet usable without the app):**

| Crate | What it does | Tests |
|---|---|---|
| `h3d-units` | Exact millimetre storage; mm/cm/m input and practical-precision display (whole mm, "≈" when rounded); angles; measuring tolerances by method (tape ±3 mm ≤ 5 m / ±5 mm above; laser tighter; ±0.5°) | 12 |
| `h3d-room-model` | Rooms, walls, corners, openings, driving and reference dimensions, finishes; every change undoable; failed batches roll back | 4 |
| `h3d-room-solver` | Solves the room from wall lengths, angles and diagonals; reports fully defined, needs more measurements (and which ones) or conflicting; checks reference measurements without moving the room; explains conflicts in plain English | 18 |
| `h3d-room-authoring` | Basic Shapes: rectangle, square, angled corner, L-shape, recess, chimney breast/projection | 10 |
| `h3d-openings` | Single and double doors (closed by default; open angle 0–120°, hinge side, inward/outward), casement and fixed windows, plain openings; UK default sizes; positioned from a measured corner; validation; linings, architraves trimmed like real joinery, hinged leaves, handles, frames, glass, window boards | 12 |
| `h3d-geometry` | Watertight mitred wall solids with openings cut through (reveals, heads, sills, no wall under doors); floor, ceiling, parts; real-world UVs; quantities (areas, perimeter, volume, skirting); **z-fighting detector** (no flicker-prone faces); door-swing clash reports. Includes a randomised test over random rooms and openings | 15 |
| `h3d-scene` | Shared scene for all renderers (metres, Y up), PBR materials, lights, camera presets, versioned binary encoding with strict decoding | 4 |

Continuous integration runs formatting, lint and all tests on **Windows and Linux** for every push.

**Planned:** everything else described above, including everything a user would see in M1a (the app, wizard, 3D view, saving). M1a is accepted only when its [acceptance criteria](docs/milestones/M1-plan.md) pass in an installable build.

A feature moves to ✅ only when it has been implemented **and** tested, with evidence recorded in `docs/milestones/`.

## Repository layout

Current contents (branch `dev/m1a`):

```text
Handyman3dDesigner/
├─ README.md               ← this file
├─ Cargo.toml              ← Rust workspace
├─ .github/workflows/      ← CI: format, lint, tests on Windows and Linux
├─ crates/
│  ├─ h3d-units/           ← lengths, units, tolerances
│  ├─ h3d-room-model/      ← universal room model, commands, undo/redo
│  ├─ h3d-room-solver/     ← measurement solver and conflict explanations
│  ├─ h3d-room-authoring/  ← Basic Shapes
│  ├─ h3d-openings/        ← doors, windows, openings
│  ├─ h3d-geometry/        ← 3D walls with opening cuts, floor, ceiling, quantities
│  └─ h3d-scene/           ← shared scene description and encoding
└─ docs/                   ← architecture, ADRs, research, milestone plans
```

Still to come (from the plan):

```text
apps/desktop/        Tauri host + React app shell
packages/            UI packages: room wizards, 3D workspace, optional 2D workspace, design system
render-worker/       Cycles-based Final Render worker
templates/           Document templates
assets/              Starter materials, HDRIs and generic models (Git LFS)
tests/               Fixture rooms and projects, golden images and PDFs, end-to-end tests
```

### Building and testing the core

Requires the Rust stable toolchain ([rustup](https://rustup.rs)).

```sh
cargo test --workspace                                   # all tests
cargo run -p h3d-room-solver --example explain           # see the solver's messages for typical mistakes
cargo run -p h3d-scene --example export_obj -- room      # write a sample room as room.obj/.mtl for any 3D viewer
```

## Documentation

- [Documentation index](docs/README.md)
- [Executive summary](docs/architecture/00-executive-summary.md)
- [Universal room model](docs/architecture/05-room-geometry.md) · [Five creation methods](docs/architecture/14-room-creation-workflows.md) · [Doors, windows and features](docs/architecture/15-openings-and-architectural-features.md) · [3D-first workspace](docs/architecture/06-2d-3d-scene-architecture.md) · [Room types](docs/architecture/16-room-types.md)
- [Catalogue, retailers, matching and optimisation](docs/architecture/08-product-catalogue.md) · [Retailer findings](docs/research/retailer-data-access.md)
- [Roadmap and estimates](docs/architecture/11-roadmap.md) · [Risks](docs/architecture/12-risks.md) · [Decisions and open questions](docs/research/open-questions.md)

## Working principles

- **Nothing is described as implemented until it has been built and tested.**
- **One universal room model:** five ways to create a room, every room type, one engine.
- **3D-first, 2D optional; precision always** (exact millimetre measurements).
- **One design, many views:** 3D, 2D, renders, quotes, drawings and cutting lists derive from the same design.
- **Offline first.**
- **Retailer-independent and respectful of retailers' terms:** no copying of retailer content, no automation without review, no circumvention.
- **No direct pushes to `main`:** all work arrives through reviewed pull requests.
- **This README is maintained:** the status table and roadmap are updated at the end of every milestone checkpoint.

---

*Handyman 3D Designer is a private project for a family handyman business. All rights reserved.*
