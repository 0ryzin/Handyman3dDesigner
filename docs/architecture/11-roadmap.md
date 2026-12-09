# 11 · Development Roadmap

> **Revision 2 (2026-12-09).** Reflects the owner's clarifications:
>
> - Milestone 1 must **prove** the 2D/3D room workflow, realistic live materials, the shared rendering scene and Windows printing;
> - the multi-retailer catalogue, matching, substitution and price optimisation are **core**;
> - nothing waits for retailer approvals, VAT confirmation or branding assets.

## 1. Principles

- **Every milestone ends in an installable build** that does something real and has been tested. It finishes with a milestone report (`docs/milestones/Mx-report.md`) stating what was built, how it was tested, and known limitations. The README's status table is updated at the same time.
- **No throwaway code.** Milestone 1 is a *thin vertical slice built on the real architecture*: real crates, real storage, real scene description, real print path. It is narrow, not disposable. Anything genuinely experimental is labelled as such in the report.
- **De-risk first.** Milestone 1 measures the riskiest assumptions on real hardware: an RTX 4060 desktop and an office laptop.
- **Printing and export are woven through:** Milestone 1 prints a scaled floor plan.
- **Hard systems are staged:** geometry G1–G4, matching per category, SmartCut v1 then improvements.
- **Nothing is blocked by optional inputs.** Placeholder branding, blank business details and "VAT off" defaults are used until real values are entered in Settings.
- **Merges to `main` require your approval** at each milestone.

## 2. Dependency map

```mermaid
flowchart TB
  M1["M1 Foundations + architecture proof<br/>2D room → 3D with live materials →<br/>shared scene → Cycles render → print"] --> M2[M2 Room geometry & drawings]
  M2 --> M3["M3 Catalogue core, parametric products,<br/>placement, SmartFit/Clearance"]
  M3 --> M4["M4 Retailer Browser & capture (B&Q first),<br/>imports, price status, asset rights"]
  M4 --> M5["M5 Export Centre v1: quotation (VAT config),<br/>customers, drawing sets, print centre<br/>FIRST REAL-JOB VERSION"]
  M4 --> M6["M6 SmartMatch + substitution;<br/>Wickes, IKEA, Howdens profiles"]
  M5 --> M7[M7 SmartSave price optimisation]
  M6 --> M7
  M1 --> M8["M8 Render Mode production:<br/>Quick + Cycles, presentations, lighting"]
  M3 --> M8
  M5 --> M9[M9 SmartCut + cutting documents]
  M7 --> M10["M10 Bathrooms & other rooms, tiling,<br/>SmartLayout, geometry G3/G4"]
  M8 --> M10
  M9 --> M10
  M10 --> M11[M11 Hardening + v1.0]
```

## 3. Milestones

### M1 – Foundations and architecture proof (the first implementation milestone)

**Purpose:** prove, on the real architecture and your hardware, the four things you asked for:

- the 2D/3D room workflow;
- realistic live materials;
- the shared rendering scene;
- the Windows printing approach.

**What you will be able to do with the M1 build:**

1. Install **Handyman 3D Designer**, with placeholder branding in the agreed colour direction, on Windows 11.
2. Create a project, which saves automatically, survives a crash, and reopens.
3. In the **2D plan**, draw a room: rectangular or any-angled walls, wall thickness, typed exact lengths, out-of-square input with a diagonal. Live dimensions and area are shown.
4. Add one door and one window. *(Simple rectangular openings only; full openings and features come in M2.)*
5. Switch to or split with **3D Design Mode**: the same room, with **real PBR materials** applied to walls, floor and ceiling. You can choose from a starter library: paint colours, oak and stone-effect flooring, tiles. It has HDRI lighting, a window "sun", soft shadows and ambient occlusion. You can orbit and walk through. Edits in 2D appear in 3D immediately.
6. Place a few **parametric base units and a worktop**: real dimensions, door finish and worktop material. They are basic, but they prove products, materials and placement on the real pipeline.
7. Press **Quick Render** (in-app path tracer) and **Final Render** (Cycles worker) on the *same* scene. Final Render uses OptiX on the RTX 4060 and the CPU on a laptop. Results open in a render viewer.
8. Open the **Print centre v0**: choose an installed printer, preview, copies, page ranges, A4/A3, portrait/landscape, colour or black-and-white. Print the **floor plan at 1:20 or 1:50 with a title block**, or save it as PDF. A calibration line verifies true scale on paper.

**Measured and reported:**

- frame times per quality tier (RTX 4060 desktop and an office laptop);
- drag latency (UI ↔ core);
- Cycles render times (OptiX/CPU);
- Design Mode versus Cycles material parity on a calibration scene;
- PDF generation times;
- print scale accuracy on a real printer and Microsoft Print to PDF.

**Internal checkpoints:** each is demonstrable and merged to a `dev/` branch with your review.

| Checkpoint | Content |
|---|---|
| M1.1 Shell & storage | Repository skeleton, CI on Windows, Tauri 2 shell, React app shell with brand tokens, SQLite app DB and project file with journal and autosave, settings incl. **VAT on/off + rate**, **business details (all optional)**, NSIS installer |
| M1.2 2D room | Geometry crate G1 core (walls, joins, room detection, areas, integer µm), SmartMeasure basic, Drawing IR v1, Canvas 2D editor with typed input and snapping, undo/redo |
| M1.3 3D Design Mode | Scene crate, binary scene streaming, three.js scene manager, material model v1 + starter material library (CC0), quality tiers (auto-detect), orbit and walk navigation, basic parametric base unit and worktop |
| M1.4 Shared scene → renders | Quick Render on the live scene; Cycles render worker built in CI (CPU) and locally with OptiX; scene package translator; render queue; OIDN denoise; same tone mapping |
| M1.5 Print & PDF | Typst-based drawing sheet; PDFium preview; native print path with the options above; scale verification |

**Not in M1:** full catalogue, retailers, quotes, SmartCut, multiple rooms, advanced openings.

### M2 – Room geometry and technical drawings

- Geometry G1 complete + G2: openings with frames, reveals and sills; chimney breasts, alcoves, boxing, pillars; semantic surfaces.
- Elevations; installation and setting-out plan; dimension tools (chain, running, angular); drawing sheets A4/A3 with title blocks; DXF export.
- Wall and floor finish assignment per surface.
- **Tested by:** geometry fixtures and property tests; drawing snapshots; printed scale checks.

### M3 – Catalogue core, parametric products, placement, SmartFit and SmartClearance

- `catalogue.db` with products, variants, offers, price observations (append-only), interface specifications, product families, asset rights classes, room and category taxonomy.
- Parametric kitchen system (carcasses, doors and drawers, handles, worktops, panels, plinths, fillers); generic appliance, sink and tap models at exact sizes.
- Placement with semantic snapping; runs with auto worktop and plinth; SmartFit and SmartClearance kitchen rules with fixes.
- Manual product entry; CSV/XLSX import wizard.
- **Product Browser (local catalogue)** by room → category → retailer → product, with our own thumbnails; "place in room".

### M4 – Retailer Browser and capture (B&Q first)

- Retailer Browser (embedded live retailer website, isolated, no IPC for remote pages); category map from our taxonomy to B&Q category pages.
- **Page Capture** of schema.org/JSON-LD + spec tables with the B&Q capture profile; confirmation form; unit parsing; auto-suggested 3D representation and finish; URL saved privately; "Add & place in room".
- Passive price refresh; guided "check prices for this quote" refresh; price status badges (verified, ageing, manual, account, unknown).
- Asset rights enforcement in exports (reference-only never exported).
- Retailer profile format and contract tests with saved fixtures.
- **Tested by:** capture fixtures; unit-parsing tests; end-to-end "find a B&Q worktop → add → place → it appears with correct size and price".

### M5 – Export Centre v1: quotation, customers, drawings, print centre (first real-job version)

- Customers and projects dashboard; business profile editor (logo, details, terms; all optional; placeholders until filled).
- SmartQuote v1: products, materials and accessories, labour and installation, delivery, kept as separate sections. **VAT configurable** (off/on, rate per line); totals; validity; revisions; locked issued quotes.
- Full drawing sets; Export Centre sections B and C; full print centre (all options); PDF export; package export.
- **Tested by:** quote snapshot tests (VAT on/off, rates, rounding); PDF golden tests; printer matrix.

### M6 – SmartMatch and seamless substitution; more retailers

- Interface specifications and finish taxonomy for the main kitchen categories (worktops, sinks, taps, handles, appliances, doors).
- SmartMatch (Exact / Compatible / Similar with explanations); recommendations on select or place; "search other retailers for this" helper that opens the user's search in the Retailer Browser.
- In-situ compatibility via SmartFit; ReplaceProduct command (anchor mapping, dimension delta, adjustments, family handling, substitution report); downstream recalculation.
- Capture profiles: **Wickes, IKEA**; **Howdens** account-price workflow (logged-in view or import, ex-VAT).
- Ground-truth set, precision and recall in CI, shadow mode.

### M7 – SmartSave: whole-project price optimisation

- Retailer fulfilment rules (delivery charges, thresholds, minimum orders, collection costs per store), account discounts, VAT-basis normalisation.
- Mixed-integer optimiser (HiGHS) with family, compatibility, availability and lock constraints.
- Comparison view; per-recommendation accept or reject; whole-basket review and apply (one undoable batch); freshness labelling; guided re-check before applying.

### M8 – Render Mode production

- Cycles worker productionised (GPU pack, device fallback, batch queue, cameras × variants); SmartLighting v1 (fittings, downlight layout, IES); presentation documents (Export Centre section A); "renders out of date" tracking.

### M9 – SmartCut and cutting documents

- 1D and 2D guillotine optimisation with kerf, grain, trims and offcuts; offcut inventory; Export Centre section D; SmartQuote uses board quantities; substitution triggers re-optimisation.

### M10 – Bathrooms, en-suites, shower rooms and other rooms; SmartLayout; geometry G3/G4

- Bathroom catalogue and rules; tiling setting-out (SmartMaterials); wall panelling; fitted bedrooms and wardrobes (reuses the cabinet engine); utility, living, dining, office, hallway, dressing room content; SmartLayout; sloped ceilings and varying heights (G3); curved walls and bays (G4).

### M11 – Hardening and v1.0

- Performance and memory pass on the minimum laptop; signed installer and updater; backup and restore; data export and deletion; user guide; accessibility pass.

## Milestone estimates

**Assumptions:**

- One developer (you) directing Claude Code, about **30 focused hours per week**, with your dad as domain expert and tester.
- Development and testing hardware: **Ryzen 5 5500, RTX 4060, 16 GB RAM**, plus an office laptop for minimum-spec checks.
- Ranges are revised with actual figures at every milestone. At half the pace, roughly double the calendar time.

| Milestone | Estimate (weeks) | Cumulative (weeks) | Main uncertainty |
|---|---|---|---|
| M1 Foundations + architecture proof | 10 – 14 | 10 – 14 | Cycles Windows build; WebView2/IPC performance; printer behaviour |
| M2 Room geometry & drawings | 10 – 13 | 20 – 27 | Wall-join robustness; drawing conventions |
| M3 Catalogue core, parametric products, Fit/Clearance | 10 – 14 | 30 – 41 | Breadth of product rules |
| M4 Retailer Browser & capture (B&Q) | 7 – 10 | 37 – 51 | Page structure; embedded browsing behaviour |
| M5 Export Centre v1 (quote, drawings, print) | 8 – 11 | 45 – 62 | Printer matrix; document polish |
| M6 SmartMatch + substitution + retailer profiles | 8 – 11 | 53 – 73 | Interface specs per category; matching precision |
| M7 SmartSave optimisation | 5 – 8 | 58 – 81 | Fulfilment rules data; UX of basket review |
| M8 Render Mode production | 7 – 10 | 65 – 91 | GPU variety; material parity |
| M9 SmartCut + cutting docs | 8 – 11 | 73 – 102 | Optimisation quality versus time |
| M10 Other rooms, tiling, SmartLayout, G3/G4 | 12 – 16 | 85 – 118 | Breadth; tiling edge cases |
| M11 Hardening, v1.0 | 4 – 6 | 89 – 124 | Unknown unknowns |

**Headlines:**

- **M1 (architecture proven on your hardware): about 2.5–3.5 months.**
- **First real-job-ready kitchen version (end of M5): about 10.5–14.5 months.** This covers design, B&Q products from the Retailer Browser, drawings, a branded quote with VAT as configured, and printing.
- **v1.0 with all listed room types, matching and price optimisation: about 21–29 months** at the stated pace.

The estimate grew from revision 1 because the multi-retailer matching, substitution and optimisation systems are now core features. Parallel streams shorten it: M8 can run alongside M4–M7, and M9 alongside M6–M7.

## 4. Why this order

1. **M1 proves the architecture end to end** before breadth is built on it. If something fails, for example Cycles packaging or IPC latency, we change course early and cheaply.
2. **Geometry and drawings next,** because everything derives from them.
3. **Catalogue before retailers:** the catalogue is ours, and retailers are sources feeding it.
4. **B&Q capture before quotes,** so the first real-job version uses real B&Q products with dated prices.
5. **Matching and optimisation after quotes:** they need real offers and a trustworthy quote model to be meaningful.
6. **Render production, SmartCut and other rooms** build on a proven core.
