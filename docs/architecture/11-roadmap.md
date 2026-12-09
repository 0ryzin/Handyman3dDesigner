# 11 · Development Roadmap

## 1. Principles

- **Every milestone ends in an installable build** that does something real and has been tested. It finishes with a milestone report (`docs/milestones/Mx-report.md`) stating what was built, how it was tested, and known limitations.
- **De-risk first.** The riskiest technology questions are answered in Milestone 1 by measured spikes, before months of work depend on them.
- **Printing and export are woven through,** not left until the end: the first printed scale drawing arrives in M2.
- **Hard systems are staged** (geometry G1–G4, SmartCut v1 then improvements, rendering in tiers).
- **Merges to `main` require your approval** at each milestone.

## 2. Dependency map

```mermaid
flowchart TB
  M0[M0 Foundations] --> M1[M1 Technical spikes]
  M1 --> M2[M2 Geometry core + 2D plan + first print]
  M2 --> M3[M3 Openings, features + 3D Design Mode]
  M3 --> M4[M4 Catalogue, parametric cabinets,<br/>placement, SmartFit/Clearance]
  M4 --> M5[M5 Export Centre v1:<br/>drawings, quotation, print centre]
  M3 --> M6[M6 Render Mode:<br/>Quick + Cycles Final]
  M4 --> M6
  M4 --> M7[M7 SmartCut + materials docs]
  M5 --> M7
  M5 --> M8[M8 Supplier integration:<br/>B&Q + imports, SmartMatch/Stock]
  M6 --> M9[M9 Bathrooms + other rooms,<br/>tiling, SmartLayout, lighting plans]
  M7 --> M9
  M8 --> M10[M10 Hardening + v1.0]
  M9 --> M10
```

## 3. Milestones

### M0 – Foundations

**Deliverable:** an installable empty application shell with your branding placeholder that creates, saves and reopens an (empty) project.

- Repository skeleton (as in [03](03-repository-and-development.md)), CI on Windows, licence and secret scanning.
- Tauri 2 shell, React app shell, design-system tokens driven by the BusinessProfile.
- SQLite storage (app.db, project file), migrations, journal, autosave, backup.
- Logging and crash reports (local only).
- NSIS installer build in CI (unsigned).

**Tested by:** storage unit and integration tests; installer smoke test on a clean Windows VM.

### M1 – Technical spikes (measured, documented, then kept or discarded)

**Deliverable:** a spike report with measurements and go/no-go per risk.

1. **3D performance on the minimum laptop:** a furnished kitchen scene in three.js (PBR, IBL, shadows, AO) measured on integrated graphics; frame times per quality tier.
2. **Interactive edit latency:** wall drag round trip UI → core → mesh delta → UI at 60 fps on the minimum laptop. Decide native-only versus WASM preview path ([ADR-0002](../adr/0002-rust-core-and-document-authority.md)).
3. **Cycles worker:** build Cycles on Windows in CI, render an exported test scene with CPU and with OptiX on your RTX GPU, OIDN denoise, measured times at 1080p and 4K.
4. **Printing:** PDFium → real printer and Microsoft Print to PDF at A4/A3 with page ranges, copies, colour/mono; scale verified by measuring a printed 100 mm calibration line.
5. **Typst:** generate a branded multi-page quote and an A3 drawing sheet; measure generation time.
6. **Material consistency:** same material in three.js and Cycles; compare.

### M2 – Geometry core, 2D plan editor and first printed drawing

**Deliverable:** draw any-angled rooms with walls of any thickness, type exact measurements, see areas, and print or PDF a **scaled floor plan with title block**.

- Geometry G1 (walls, joins, rooms, flat ceilings, areas); integer µm units; incremental rebuild.
- SmartMeasure basic (lengths + diagonals → out-of-square solution).
- 2D editor: wall and room tools, typed input, snapping, editable dimensions, undo/redo.
- Drawing IR v1 → canvas, PDF via Typst, print via print-win (basic options).

**Tested by:** geometry fixtures and property tests; IR snapshots; printed scale check.

### M3 – Openings, room features and 3D Design Mode v1

**Deliverable:** doors, windows, chimney breasts, alcoves and boxing in 2D and 3D, with a realistic 3D room (textures, lighting, shadows), navigation and wall elevations.

- Geometry G2 (openings, reveals, features, semantic surfaces).
- Scene Description + binary streaming; three.js scene manager; quality tiers; orbit and walk modes.
- SmartMaterials v1: material library, paint, flooring, wall finishes assignment.
- Elevations in Drawing IR; elevation sheets printable.

**Tested by:** geometry fixtures; screenshot golden tests per tier; FPS benchmark on reference laptop.

### M4 – Catalogue, parametric cabinets, placement, SmartFit and SmartClearance

**Deliverable:** design a complete kitchen layout with parametric units, worktops, panels, appliances and sinks, with live fit and clearance warnings.

- Catalogue schema and local product library; asset pipeline (GLB import, LODs, KTX2, symbols).
- Parametric generators: carcasses, doors and drawers, handles, worktops, panels, plinths, fillers.
- Placement and semantic snapping; runs with auto worktop, plinth and end panels.
- SmartFit and SmartClearance (kitchen rule sets); diagnostics with fixes.

**Tested by:** fit and clearance fixture tests; dimension validation of generated products; UI e2e "build a galley kitchen".

### M5 – Export Centre v1: drawings, quotation, print centre

**Deliverable:** produce and print a **complete branded quotation** and **full technical drawing set** for a kitchen from the design, with no re-keying. This is the first version usable for a real customer job.

- Customers and projects dashboard; BusinessProfile editor (logo, details, VAT, terms, labour rates).
- SmartQuote v1 (manual and price-list prices, labour, delivery, VAT, validity, revisions).
- Drawing sheets: plan, elevations, installation and services plan, worktop plan; DXF export.
- Print centre with all features in [10 §5](10-quotation-export-printing.md#5-built-in-printing-system); PDF export; package export.
- Geometry G3 (sloped ceilings, varying heights, level changes).

**Tested by:** quote total snapshot tests (VAT on/off, rounding); PDF golden tests; printer matrix run.

### M6 – Render Mode: Quick Render and Final Render (Cycles)

**Deliverable:** photorealistic, high-resolution renders of the same design from saved cameras, in the background, on GPU or CPU; presentations with render galleries and variant comparison.

- Quick Render (in-app path tracer) on the current view.
- Cycles render worker in the installer (+ optional GPU pack); scene package translator; render queue; OIDN.
- Camera views, variants, batch rendering; SmartLighting v1 (fittings, downlight layout, IES).
- Presentation documents (section A).

**Tested by:** golden render crops (tolerance-based) on CPU in CI; manual GPU matrix; material consistency test.

### M7 – SmartCut and materials/cutting documents

**Deliverable:** cutting plans for panels, worktops and linear stock with kerf, grain, trims and offcut reuse; printed cutting diagrams, part labels and board quantities.

- 1D and 2D guillotine optimisation, anytime and cancellable; offcut inventory.
- Section D documents; SmartQuote uses board quantities.

**Tested by:** property tests (no overlaps, kerf, grain); benchmark suite with tracked waste %.

### M8 – Supplier integration (B&Q first), SmartMatch, SmartStock

**Deliverable:** supplier offers linked to products with dated prices; price refresh; stock where available; cross-retailer comparisons.

- Retailer adapter framework; CSV/XLSX import adapter (any supplier, including Howdens trade lists).
- **B&Q adapter, only if a legitimate data route has been obtained** (see research). Otherwise this milestone ships the import route and the adapter is deferred.
- SmartMatch, SmartStock (honest "unknown" handling), price-staleness warnings.

**Tested by:** adapter contract tests against recorded fixtures; mapping accuracy tests.

> **External dependency:** retailer approval and terms. Start the affiliate or partner applications during M2–M4 so answers are known by M8.

### M9 – Bathrooms, en-suites, shower rooms and other rooms; SmartLayout

**Deliverable:** full bathroom and en-suite design (sanitaryware, showers, baths, tiling setting-out, wet-room floors), bedrooms, utility rooms, living and dining, home office, hallways, dressing rooms; layout assistance.

- Bathroom catalogue and rules (Fit and Clearance); tile setting-out with cut planning; wall panelling.
- Fitted bedroom and wardrobe parametric system (reuses the cabinet engine).
- SmartLayout for kitchens and bathrooms; lighting plans and circuits.
- Geometry G4 (curved walls, bay windows).

### M10 – Hardening and v1.0

**Deliverable:** a release-quality, signed v1.0.

- Performance pass on the minimum laptop; memory profiling of large projects.
- Signed installer and updater; backup and restore; data export and deletion tools.
- Complete user guide; accessibility and keyboard pass.

## Milestone estimates

**Assumptions:**

- One developer (you) directing Claude Code, about **30 focused hours per week**, plus your father's feedback as the domain expert.
- Estimates are ranges because unknowns are real. They are revised at the end of every milestone with actual figures.
- At half that pace, roughly double the calendar time.

| Milestone | Estimate (weeks) | Cumulative (weeks) | Main uncertainty |
|---|---|---|---|
| M0 Foundations | 3 – 4 | 3 – 4 | Low |
| M1 Technical spikes | 4 – 6 | 7 – 10 | Cycles Windows build; printer behaviour |
| M2 Geometry core + 2D + first print | 8 – 11 | 15 – 21 | Wall-join robustness; editor UX |
| M3 Openings, features, 3D Design Mode | 6 – 9 | 21 – 30 | Realism on integrated GPUs |
| M4 Catalogue, parametric cabinets, Fit/Clearance | 10 – 14 | 31 – 44 | Breadth of product rules |
| M5 Export Centre v1 (drawings, quote, print) | 8 – 11 | 39 – 55 | Drawing conventions; printer matrix |
| M6 Render Mode (Quick + Cycles) | 8 – 12 | 47 – 67 | Material parity; GPU variety |
| M7 SmartCut + cutting docs | 8 – 11 | 55 – 78 | Optimisation quality versus time |
| M8 Suppliers, SmartMatch/Stock | 5 – 8 (+ external) | 60 – 86 | Retailer approvals and terms |
| M9 Other rooms, tiling, SmartLayout | 10 – 14 | 70 – 100 | Breadth; tiling edge cases |
| M10 Hardening, v1.0 | 4 – 6 | 74 – 106 | Unknown unknowns |

**Headline:**

- **first real-job-ready kitchen version (end of M5): about 9–13 months**;
- **v1.0 with all listed room types: about 17–25 months** at the stated pace.

Some milestones can overlap: M6 can run alongside M5, and M7 can start alongside M6. That could shorten the total by a few months if two streams of work are run in parallel.

## 4. Order of development: why this order

1. **Geometry and 2D before 3D:** everything derives from geometry, and the 2D plan with printed drawings is immediately useful to a tradesperson.
2. **3D Design Mode before the catalogue:** materials and lighting are proven on room shells before thousands of products depend on them.
3. **Catalogue + Fit/Clearance before quotes:** quotes are only trustworthy when the design is physically valid.
4. **Export Centre and printing at M5:** the first point where a complete customer job is possible.
5. **Render Mode after the design is meaningful:** but its technology is de-risked in M1 so it cannot surprise us late.
6. **Suppliers after manual pricing works:** the app is fully useful without any retailer integration, so external delays cannot block it.
