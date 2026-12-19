# 11 · Development Roadmap

> **Revision 3 (2026-12-09).** Replaces earlier roadmaps. Milestone 1 now establishes and proves the **universal room-design foundation**:
>
> - five room-creation methods;
> - real doors and windows;
> - 3D-first workspace with direct 3D editing;
> - optional 2D;
> - realistic materials;
> - representative products from several room categories;
> - the shared Design/Render scene;
> - floor-plan printing at a user-selected scale.
>
> The estimate has been revised honestly and the milestone split into five installable checkpoints.

> **Owner decisions (2026-12-09):** architecture direction approved; **M1a approved to start**; one development stream until M1a is accepted; automatic retailer capture disabled. Checkpoint acceptance criteria and tests: [docs/milestones/M1-plan.md](../milestones/M1-plan.md).

## 1. Principles

- **Every checkpoint and milestone ends in an installable build** that does something real and has been tested. Each is documented in `docs/milestones/` (what was built, how it was tested, known limits), and the README status table is updated.
- **No throwaway code.** Milestone 1 builds the real foundations (room model, solver, commands, scene, drawing, print path), deliberately narrow in breadth.
- **Universal from day one.** CI includes non-kitchen and non-rectangular fixture projects, so kitchen-only or rectangle-only shortcuts fail the build.
- **Nothing blocked by optional inputs** (logo, business details, VAT values, retailer decisions).
- **Merges to `main` only with your approval.**

## 2. Milestone 1: Universal room-design foundation

### 2.1 Deliverables (mapped to your list)

| # | Your requirement | M1 deliverable | Checkpoint |
|---|---|---|---|
| 1 | Windows app and installable build | Tauri 2 app "Handyman 3D Designer", placeholder branding, NSIS installer, project files with autosave and crash recovery, settings (units mm/cm/m, VAT on/off + rate, optional business details) | M1a |
| 2 | All five creation methods, foundational and testable | Methods 1–3 complete at foundation level; Method 4 foundation (draw outline, move and add points, angled and diagonal walls, typed lengths and angles, editable dimensions); Method 5 create and edit in 3D | M1a–M1d |
| 3 | Numerical room creation without drawing | **Basic Room Shapes**: rectangle, square, chamfered-corner rectangle, rectangle with recess or projection | M1a |
| 4 | Predefined shapes with editable dimensions | **Predefined Layouts**: L, U, T, rear and side extensions, chimney breast with alcoves; diagram with labelled sections, derived-value validation, live preview | M1b |
| 5 | Guided builder for irregular rooms | **Guided Room Builder**: wall-by-wall wizard with turns and angles, live sketch and 3D preview, closure check, plain-English correction suggestions, diagonal check measurement | M1b |
| 6 | Foundation of the custom builder | **Custom Room Builder** foundation in the 2D workspace | M1c |
| 7 | Create and edit rooms directly in 3D | **Direct 3D**: draw room on floor grid with typed lengths; edit any room: move walls and corners, add corners (chamfer), wall heights, inspector with exact values | M1d |
| 8 | Doors and windows with real openings, accurate positioning | Single, double and sliding doors; casement and fixed windows; square openings. Measured position references, width, height, sill, hinge side, opening direction, frame. Real cuts with reveals and sills; 3D frames, leaves and glass; add, move, resize and remove in forms, 3D and 2D | M1a (basic) → M1c (complete) |
| 9 | Immediate 3D generation | Every method ends in the 3D workspace inside the room | M1a |
| 10 | Accurate measurements and geometry | Universal room model R1, room solver v1 (constraints, closure, conflict explanation), fixed-point mm, measurement tools (distance, angle, area), cross-method round-trip tests | M1a–M1d |
| 11 | Realistic materials, lighting, shadows | PBR materials (paint, plaster, wood and stone floors, tiles, wood, fabric, ceramic, chrome, glass), HDRI lighting, window daylight, soft shadows, AO, quality tiers (Standard-Lite, High) | M1a → M1d |
| 12 | Representative products from different room categories | About 15 representative items:<br/>• kitchen: base unit, wall unit, worktop;<br/>• bathroom: bath, WC (set-out snapping), vanity + basin;<br/>• bedroom: bed, wardrobe;<br/>• living: sofa, coffee table, rug;<br/>• lighting: pendant, downlights.<br/>Placement behaviours: wall-run, set-out, floor-centred, ceiling; collision; **conflicts with door swings and windows flagged** | M1d |
| 13 | Foundation of optional 2D editing | 2D workspace (Canvas renderer of the Drawing IR), Split view, plan with openings and dimensions; **print or PDF of the floor plan at a user-selected scale** (any 1:N) with A4/A3, portrait/landscape, preview and does-not-fit warnings | M1c |
| 14 | Same scene for Design Mode and Render Mode | Quick Render (in-app path tracer) and Final Render (Cycles worker, OptiX on RTX 4060 / CPU) from the **same scene**; material parity check | M1e |

### 2.2 Checkpoints (each an installable, tested build)

| Checkpoint | You can… | Estimate |
|---|---|---|
| **M1a: Foundation & Basic Rooms** | Install the app; create a project; make a rectangular or other basic room by entering numbers; add a door and a window with exact positions; see it in 3D with real materials and shadows; walk around; change finishes; **clean Design Mode with an optional Advanced mode, doors closed by default with open/angle/hinge/direction controls, cutaway walls, swing arcs** (owner requirements 2026-12-09) | 9–13 weeks |
| **M1b: Predefined Layouts & Guided Builder** | Build L/U/T rooms and extensions from diagrams; build an irregular room wall-by-wall with closure checking and correction help | 6–9 weeks |
| **M1c: 2D workspace, Custom Builder, plan printing** | Draw and edit unusual rooms in 2D with exact values; full door and window editing in all views; print or PDF the floor plan at any scale with preview and fit warnings | 6–9 weeks |
| **M1d: Direct 3D editing & multi-category products** | Create and edit rooms entirely in 3D; place kitchen, bathroom, bedroom, living and lighting items with sensible snapping; see conflicts with doors and windows | 7–10 weeks |
| **M1e: Shared-scene rendering & proof report** | Quick Render and Cycles Final Render of the same design; measured report (frame rates on RTX 4060 and a laptop, edit latency, render times, material parity, print scale accuracy) | 4–6 weeks |
| **Total M1** | | **32–47 weeks (about 7.5–11 months)** |

**Why the estimate grew** from the previous 10–14 weeks:

- Five creation methods instead of one, including a guided wizard with closure analysis and a direct-3D editing layer, each needing careful UX.
- A constraint-based room solver, needed so measurements stay faithful across methods.
- Real door and window openings with frames, leaves and glass, plus their 2D symbols.
- Representative products across five room categories with different placement behaviours.

These are the foundations everything else depends on, so they are being built properly rather than squeezed in.

**Earliest useful build:** after **M1a** (about 2–2.5 months) you can already create real rooms with doors and windows and inspect them in realistic 3D.

### 2.3 Explicitly not in M1

Full product catalogue and retailer acquisition, quotations, SmartCut, SmartMatch and SmartSave, parametric features (chimney breast objects, columns, bulkheads; alcoves are drawn as plain walls in M1), sloped ceilings, elevations and full drawing sets, and full room-type packs.

## 3. Later milestones

```mermaid
flowchart TB
  M1["M1 Universal room-design foundation<br/>(M1a–M1e)"] --> M2["M2 Architectural features,<br/>ceilings & technical drawings"]
  M2 --> M3["M3 Catalogue core, placement framework,<br/>SmartFit/Clearance, kitchen & bathroom basics"]
  M3 --> M4["M4 Retailer Browser & acquisition<br/>(assisted entry, own records, policies)"]
  M4 --> M5["M5 Export Centre v1: quotes, VAT,<br/>customers, drawing sets, print centre<br/>FIRST REAL-JOB VERSION"]
  M4 --> M6["M6 SmartMatch + substitution"]
  M5 --> M7["M7 SmartSave price optimisation"]
  M6 --> M7
  M1 --> M8["M8 Render Mode production"]
  M5 --> M9["M9 SmartCut + cutting documents"]
  M7 --> M10["M10 Room-type packs complete,<br/>SmartLayout, curved walls"]
  M8 --> M10
  M9 --> M10
  M10 --> M11[M11 Hardening + v1.0]
```

| Milestone | Scope | Estimate (weeks) |
|---|---|---|
| **M2** Architectural features, ceilings, drawings | Parametric chimney breasts, fireplaces, alcoves/niches, columns, bulkheads, boxing, steps; sloped and multi-zone ceilings; roof windows; more door and window types; wall elevations; installation and setting-out plans; door/window schedule; DXF; drawing sheets with title blocks | 8–11 |
| **M3** Catalogue core & placement framework | Catalogue database (products, offers, observations, rights, interface specs); parametric cabinet and wardrobe engine; kitchen pack; bathroom basics; SmartFit and SmartClearance rule sets; Product Browser over our catalogue | 9–13 |
| **M4** Retailer Browser & acquisition | Retailer Browser; assisted manual entry with smart forms; own-record imports (receipts, invoices, quotes); manufacturer and licensed model import with rights; per-retailer policy (assisted capture off by default); price status and freshness | 6–9 |
| **M5** Export Centre v1 | Customers; business profile (optional fields); SmartQuote with configurable VAT and separated cost categories; drawing sets; full print centre; PDF packages: **first real-job version** | 8–11 |
| **M6** SmartMatch & substitution | Interface specs and finish taxonomy; Exact / Compatible / Similar with explanations; in-situ compatibility; ReplaceProduct; accuracy harness | 8–11 |
| **M7** SmartSave | Whole-basket optimisation with delivery, collection, minimum orders, availability, discounts, VAT basis | 5–8 |
| **M8** Render Mode production | GPU pack, batch cameras × variants, SmartLighting, presentations | 6–9 |
| **M9** SmartCut | 1D and 2D guillotine optimisation, offcuts, cutting documents | 8–11 |
| **M10** Room-type packs & SmartLayout | Full bathroom (tiling setting-out, panelling), bedrooms and dressing rooms (wardrobe interiors), living, dining, office, hallway, conservatory and garage packs; SmartLayout; curved walls and bays; multiple storeys | 12–16 |
| **M11** Hardening & v1.0 | Performance and memory, signed installer and updater, backups, user guide, accessibility | 4–6 |

## Milestone estimates

**Assumptions:**

- One developer (you) directing Claude Code, about **30 focused hours per week**, with your dad as domain expert and first-time-user tester.
- Development hardware: Ryzen 5 5500, RTX 4060, 16 GB; plus an office laptop for minimum-spec checks.

| Point | Cumulative weeks | Approx. calendar time |
|---|---|---|
| M1a: first useful build (rooms + doors/windows in clean, realistic 3D) | 9–13 | 2–3 months |
| **M1 complete**: universal foundation proven | 32–47 | **7.5–11 months** |
| **M5**: first real-job version (design, products, drawings, branded quote, printing) | 63–91 | **14.5–21 months** |
| **v1.0 (M11)**: all room types, matching, optimisation, SmartCut, production rendering | 106–152 | **24.5–35.5 months** |

**Options to shorten** (your call; none changes the architecture):

1. **Run streams in parallel** (two Claude Code sessions on separate branches): rendering (M1e, M8) alongside room work; catalogue (M3–M4) alongside drawings (M2). This could save roughly 15–25%, at the cost of more review effort for you.
2. **Order room-type packs by business need**, for example bathrooms and kitchens first, then bedrooms, with the remaining packs after v1.0.
3. **Reduce M1e** to a smaller rendering proof, keeping the full Cycles work for M8. This saves about 2 weeks, but leaves more render risk open longer.

Estimates are revised with actual figures at the end of every checkpoint.
