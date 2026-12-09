# 09 · Smart Systems Architecture

The Smart systems are **engineering modules**: deterministic algorithms over explicit data, each with its own crate, data structures and tests. None of them is a chatbot or a generic "AI" feature. Where a system offers suggestions (SmartLayout, SmartMatch), it uses explainable rules and scoring that the user can inspect and override.

## Common contract

```rust
// Shape shared by every smart-* crate (sketch, not implemented)
pub struct Input { /* explicit, serialisable, versioned */ }
pub struct Output { /* results */ pub diagnostics: Vec<Diagnostic> }
pub struct Diagnostic { pub severity: Severity, pub code: &'static str, pub message: String, pub entities: Vec<EntityId>, pub fix: Option<SuggestedCommand> }

pub fn evaluate(input: &Input, ctx: &RuleSet) -> Output; // pure, deterministic
```

- **Rule sets** (clearances, standard heights, offcut policies) are data, versioned and editable per business, with sensible UK defaults.
- **Diagnostics** reference entities so the UI can highlight problems in 2D and 3D, and can offer a one-click fix as an ordinary undoable command.
- Systems that run continuously (Fit, Clearance) are **incremental**. Systems that optimise (Cut, Layout) are **anytime and cancellable**: a best-so-far result is always available.

## Dependency order

```mermaid
flowchart LR
  Measure[SmartMeasure] --> Fit[SmartFit]
  Measure --> Clear[SmartClearance]
  Mats[SmartMaterials] --> Cut[SmartCut]
  Fit --> Layout[SmartLayout]
  Clear --> Layout
  Fit --> Quote[SmartQuote]
  Cut --> Quote
  Mats --> Quote
  Match[SmartMatch] --> Fit
  Match --> Save[SmartSave]
  Fit --> Save
  Stock[SmartStock] --> Save
  Save --> Quote
  Stock --> Quote
  Light[SmartLighting] --> Quote
  Quote --> Export[SmartExport]
  Cut --> Export
```

## SmartMeasure – room measurements and geometry

| | |
|---|---|
| **Purpose** | Turn site measurements into accurate room geometry, and report the room's real-world deviations |
| **Inputs** | Wall lengths, diagonals, angles, heights at points, running measurements to openings and features, optional laser-measure CSV. SmartMeasure is the measurement side of the **room solver** shared by all five room-creation methods ([05 §3.4](05-room-geometry.md#34-dimension-constraints-remembering-what-the-user-measured)) |
| **Data structures** | `Survey { stations, measurements: Vec<Measurement{kind, from, to, value, tolerance}> }`; result `RoomSolution { node_positions, residuals, out_of_square_mm, plumb/level deviations }` |
| **Algorithm** | Non-linear least squares (Gauss–Newton / Levenberg–Marquardt) over node positions; outlier detection on residuals; redundancy check ("add a diagonal to fix this room") |
| **Outputs** | Wall graph for the geometry crate; deviation report ("wall B is 9 mm out of plumb over 2.4 m"), which feeds SmartFit (scribing allowances) and documents |
| **Milestone** | M1 (room solver: lengths, angles, diagonals, closure checks; used by all five creation methods), M2 (heights, slopes, survey imports) |

## SmartFit – product and installation compatibility

| | |
|---|---|
| **Purpose** | Check that products physically fit and are compatible with each other and with the room |
| **Checks** | Units fit wall lengths (with scribe and filler allowances); appliance fits housing (void sizes, ventilation gaps); sink and hob cut-outs fit the worktop and clear the cabinet below; integrated appliance door-on-door compatibility; worktop length versus maximum stock length (joints required); worktop overhangs; services reachable (water, waste, gas, electrical positions); corner unit clearances against adjacent doors and handles; tall unit fits under the ceiling slope |
| **Data structures** | `FitRule` records from the catalogue (`requires_void`, `cutout`, `min_gap`, `compatible_with`), spatial queries from the geometry crate |
| **Algorithm** | Constraint checks over a spatial index (R-tree) of placed items and room features; incremental re-evaluation of the affected neighbourhood |
| **Outputs** | Diagnostics with fixes ("add a 50 mm filler", "use a 1,000 mm corner base instead"); auto-generated fillers, end panels and plinths for runs |
| **Milestone** | M3 (core kitchen rules), M6 (in-situ substitution checks), M10 (bathroom: pan set-outs, waste falls, shower tray sizes) |

## SmartClearance – doors, appliances and installation clearances

| | |
|---|---|
| **Purpose** | Ensure things can open, be used, be installed and be serviced |
| **Checks** | Door and drawer swing envelopes versus other doors, appliances, walls and radiators; dishwasher and oven door-open zones; walkway widths; hob to wall-unit/extractor vertical clearance (per manufacturer data); sanitaryware activity spaces; window opening versus taps and wall units; access panels |
| **Data structures** | `ClearanceVolume { kind: Swing \| Activity \| Installation \| Service, shape, owner }`, generated from product data and openings |
| **Algorithm** | 2D/3D swept-volume generation (door arcs as sectors, drawers as boxes) + intersection tests (BVH); rule tables for minimum distances (business-editable, UK defaults; manufacturer data overrides generic rules) |
| **Outputs** | Highlighted conflicts in 2D and 3D, clearance lines in installation drawings |
| **Note** | Rules are guidance defaults, not regulatory certification. Gas, electrical and building-regulation compliance remains the installer's professional responsibility, and the app says so in documents |
| **Milestone** | M1 (door swings and window zones versus placed products), M3 (full kitchen and bathroom rule sets), M10 (all room-type packs) |

## SmartCut – cutting optimisation and offcut reuse

This is one of the hardest systems and gets its own crate, benchmark suite and staged delivery.

| | |
|---|---|
| **Purpose** | Produce cutting plans from sheet goods (MDF, MFC, ply, wall panels), worktops and linear stock (plinth, cornice, trims, skirting, battens) with minimum waste, and reuse stored offcuts |
| **Inputs** | Part list (from parametric products, worktop pieces, panels): size, quantity, material, **grain direction constraint**, edge-banding; stock sheets and lengths with costs; offcut inventory; machine and process settings: **saw kerf**, edge trim, minimum usable offcut size, guillotine-only flag (panel saw / track saw), max cutting stages, rotation allowed |
| **Problem classes** | 1D cutting stock (linear items); 2D guillotine cutting stock with multiple stock sizes, orientation (grain) constraints and kerf; worktop nesting with joints and cut-outs |
| **Data structures** | `Part`, `StockItem`, `Offcut { material, size, location, project_origin }`, `CutPlan { sheets: Vec<SheetLayout{ placements, cuts: CutTree }>, waste_area, offcuts_created }`. A `CutTree` records the guillotine cut sequence (which also drives the printed step-by-step diagram) |
| **Algorithms** | **1D:** first-fit decreasing + exact/branch-and-bound for small instances, column-generation-style improvement for larger ones. **2D:** constructive guillotine heuristics (shelf/level and maximal-rectangles variants respecting guillotine structure) → local search / beam search over part orderings and rotations, with an exact solver for small sheets. Objectives: sheets used → waste → reusable offcut value → number of cuts. Anytime: best plan so far always shown |
| **Offcut reuse** | Offcut inventory persisted in `app.db`; plans first try existing offcuts above the minimum size; new offcuts above the threshold are recorded with labels for the workshop |
| **Outputs** | Cutting diagrams (sheet layouts with numbered parts and cut order), part labels, board quantities, estimated waste %, offcuts created/used, cost |
| **Validation** | Property tests: no overlaps, kerf between every adjacent cut, grain respected, every part placed or explicitly reported, guillotine-feasible. Benchmarks against published 2D cutting instances and real kitchen part lists; results tracked over time |
| **Milestone** | M9 (1D + 2D guillotine with kerf, grain, offcuts); later improvements continue |

## SmartLayout – intelligent room layout assistance

| | |
|---|---|
| **Purpose** | Help non-CAD users get a sensible layout quickly, and propose alternatives |
| **Approach** | Rule-based generator plus search, not a black box. Kitchen: identify usable wall runs (avoiding doors, windows and radiators via SmartClearance); place sink (near window or waste), hob, fridge; generate unit runs to standard module widths; score by work-zone distances, counter space either side of hob and sink, storage volume, cost. Bathroom: pan, basin, bath/shower placed by drainage position and activity spaces |
| **Data structures** | `LayoutGoal { room, required_items, preferences, budget }`, `LayoutCandidate { commands, score_breakdown }` |
| **Algorithm** | Candidate enumeration over wall runs × anchor placements, constraint pruning via SmartFit/Clearance, beam search for unit filling, multi-criteria scoring with visible weights |
| **Outputs** | 3–5 ranked candidates, each previewable and applied as one undoable command; explanations ("Sink under window; 1,200 mm worktop left of hob") |
| **Milestone** | M10 (after Fit/Clearance are mature) |

## SmartMatch – comparable products across retailers (core feature)

Full design in [08 §5](08-product-catalogue.md#5-how-products-from-different-retailers-are-matched-smartmatch).

| | |
|---|---|
| **Purpose** | When a product is selected or placed, find equivalent or compatible products from other retailers, classify them, and explain why |
| **Data structures** | `InterfaceSpec { category, critical, important, cosmetic, tolerances }`, `FinishTaxonomy`, `Equivalence { a, b, level: Exact\|Compatible\|Similar, matched, differences, unknowns, rule_version, confirmed_by_user }` |
| **Algorithm** | Category blocking on critical dimensions → identity check (GTIN/EAN, manufacturer part number) → rule-based attribute comparison (critical, important, cosmetic) → appearance comparison (finish family, CIELAB ΔE, sheen) → deterministic classification → generated explanation. Unknowns lower confidence |
| **Evaluation** | Labelled ground-truth pairs (user accept/reject decisions + curated pairs); precision and recall per category and level in CI; shadow mode for new rules |
| **Outputs** | Ranked alternatives with level, saving (via Pricing Service) and explanation; then the in-situ check by SmartFit |
| **Milestone** | M6 |

## SmartSave – whole-project price optimisation (core feature)

Full design in [08 §8](08-product-catalogue.md#8-how-actual-project-savings-are-calculated-smartsave).

| | |
|---|---|
| **Purpose** | Reduce the real total cost of a room or project by choosing among the original products and acceptable alternatives across retailers |
| **Inputs** | Design BOM; SmartMatch alternatives with SmartFit verdicts; normalised effective prices (VAT basis, account discounts, freshness); per-retailer delivery charges, free-delivery thresholds, minimum orders; collection costs; availability and lead times; product-family constraints; user locks |
| **Algorithm** | Mixed-integer optimisation solved exactly with HiGHS (problems are small); greedy fallback; sensitivity output ("saving relies on 3 ageing prices") |
| **Outputs** | Optimised basket versus current basket; itemised savings (items, delivery, collection); per-line recommendations; one-click batch substitution (undoable) |
| **Honesty rules** | "Estimated saving" with price dates; never claims the cheapest per-line combination is the cheapest purchase |
| **Milestone** | M7 |

## SmartQuote – automatic quotation generation

| | |
|---|---|
| **Purpose** | Build a complete, accurate quotation from the design with no re-keying |
| **Inputs** | Design variant BOM (products, parametric parts, fixings), SmartCut board quantities, SmartMaterials quantities (tiles, adhesive, grout, paint), labour price book (per unit, per metre, per m², per hour), delivery rules, markup rules, VAT settings, selected supplier offers |
| **Algorithm** | BOM expansion (product → components → consumables), rules for labour (for example "fit base unit = 0.75 h" or "per metre of worktop"), rounding to pack sizes, VAT per line, totals; *deterministic* given the same inputs |
| **Outputs** | Quote model with sections (products, materials and accessories, labour and installation, delivery), line items with codes and images, subtotals, VAT, total, validity date; diff against previous revision |
| **Milestone** | M5 (catalogue offers with price status, VAT configuration) |

## SmartStock – stock and delivery availability

| | |
|---|---|
| **Purpose** | Show the availability of quoted products where suppliers make it available |
| **Reality check** | Without retailer cooperation, availability comes only from what the retailer's own product page shows when the user views it (passive or guided refresh, see [08 §9](08-product-catalogue.md#9-how-prices-and-availability-are-refreshed)). The system shows "Unknown" honestly and records when and where each status was observed |
| **Data structures** | `StockObservation { offer, location?, status, qty?, observed_at, source }` |
| **Outputs** | Availability badges on quote lines; availability constraints for SmartSave; guided "check availability before ordering" run; substitution suggestions via SmartMatch when out of stock |
| **Milestone** | M4 (observations), M7 (used by SmartSave) |

## SmartLighting – room lighting configuration

| | |
|---|---|
| **Purpose** | Plan practical lighting and make renders look right |
| **Features** | Light fittings as catalogue products with lumen output, beam angle, colour temperature, optional IES profile; downlight grid layout tool (spacing from ceiling height and beam angle); task lighting under wall units; average illuminance estimate per room (lumen method, flagged as an estimate); circuits and switching annotations for the electrical plan |
| **Outputs** | Light placements (shared by Design Mode and Final Render), lighting plan drawing, fittings on the quote |
| **Milestone** | M8 (with Render Mode), M10 (plans and circuits) |

## SmartMaterials – material and finish management

| | |
|---|---|
| **Purpose** | Manage finishes and calculate material quantities properly |
| **Features** | Material library (PBR definitions, swatches, real-world texture scale, grain direction); finish schemes per variant ("doors: Sage matt; worktop: oak block"); **tile setting-out** per surface (start point, joint width, pattern such as stack, brick, herringbone, cut sizes at edges, avoidance of slivers) → tile count with wastage, cut list, adhesive, grout; paint areas and coats; flooring packs with pattern waste |
| **Outputs** | Material assignments for renderers; quantities for SmartQuote; setting-out drawings; panel grain data for SmartCut |
| **Milestone** | M1 (live PBR materials on room surfaces), M3 (finish schemes, product finishes), M10 (tile setting-out) |

## SmartExport – presentations and technical documents

| | |
|---|---|
| **Purpose** | Assemble the per-project Export Centre documents (see [10](10-quotation-export-printing.md)) |
| **Features** | Document set definitions (presentation, quotation, technical drawings, materials and cutting); dependency checking (for example "renders are out of date because the design changed after rendering"); package build (single PDF or zip of individual documents); print job assembly |
| **Milestone** | M5 (drawings + quote), M8 (presentations), M9 (cutting documents) |
