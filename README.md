# Handyman 3D Designer

**A Windows desktop application for designing, visualising, pricing and documenting kitchens, bathrooms and other interior rooms, built for a working handyman business.**

> ### Current status: architecture and planning complete; implementation not yet started
>
> As of **December 2026**, this repository contains **design documentation only**: architecture, decision records, research and a roadmap. **No application code exists yet, and none of the features below are implemented.** Every feature is described as *planned*, with the milestone in which it is scheduled. The [status table](#development-status) is updated as milestones are completed and tested.

---

## Contents

- [What it is](#what-it-is)
- [Who it is for](#who-it-is-for)
- [Supported room types](#supported-room-types)
- [The design experience](#the-design-experience)
- [Product catalogue, retailers and price optimisation](#product-catalogue-retailers-and-price-optimisation)
- [Smart systems](#smart-systems)
- [Pricing, quotations and customers](#pricing-quotations-and-customers)
- [Drawings, presentations and the Export Centre](#drawings-presentations-and-the-export-centre)
- [Printing and PDF](#printing-and-pdf)
- [Technology](#technology)
- [Roadmap](#roadmap)
- [Development status](#development-status)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [Working principles](#working-principles)

---

## What it is

Handyman 3D Designer is intended to take a job from **measuring the room** to a **printed, branded quotation and installation drawings**, in one application, without re-keying anything.

The planned workflow:

1. **Measure and draw the room** in 2D with exact dimensions, including out-of-square walls, chimney breasts, alcoves, doors, windows and sloped ceilings.
2. **Design in 3D** with real products, real dimensions and realistic materials, lighting and shadows.
3. **Choose products from real retailers** (B&Q first, then Howdens, IKEA and Wickes) without leaving the application, and place them straight into the room.
4. **Find savings:** the application looks for equivalent or compatible products at other retailers and can optimise the whole project's cost.
5. **Produce everything the job needs:**
   - photorealistic renders and a customer presentation;
   - a branded quotation;
   - technical drawings for installation;
   - material lists and cutting plans.
6. **Print directly** from the application, or export PDFs.

It works **offline** for design, drawings, quotations and printing. The internet is only needed to browse retailer websites, capture products and re-check prices.

## Who it is for

- **First and foremost:** a family handyman business, designed around how tradespeople actually measure, price and install.
- **Non-CAD users:** typed measurements, smart snapping, automatic fillers and worktops, and clear warnings instead of CAD jargon.
- **Future:** the architecture keeps business details, branding, pricing and labour rates as configuration, so other tradespeople or businesses could use it later without a rebuild. A multi-user commercial platform is **not** a current goal.

## Supported room types

Planned, all built on **one unified design engine**:

| Room types | |
|---|---|
| Kitchens | Utility rooms |
| Bathrooms | En-suites and shower rooms |
| Bedrooms (incl. fitted wardrobes) | Dressing rooms |
| Living rooms | Dining rooms |
| Home offices | Hallways |
| Other custom interior spaces | |

Kitchens come first (Milestones 1–9); bathrooms and the other rooms follow in Milestone 10.

## The design experience

### 2D technical design *(planned: M1–M2)*

- Interactive floor-plan construction with walls at any angle and thickness, typed exact lengths, and diagonals for out-of-square rooms.
- Doors, windows, arches, chimney breasts, alcoves, boxing-in and pillars.
- Wall elevations, installation and setting-out plans, worktop plans.
- Parametric dimensions that update when the design changes.

### Design Mode: real-time 3D *(planned: M1, extended in later milestones)*

- Smooth orbit and walk-through navigation.
- **Realistic from the start:** real product colours, textures and finishes, physically based materials, image-based lighting, soft shadows and ambient occlusion. Not a viewport of grey boxes.
- Accurate room geometry and real product dimensions; semantic snapping (units to walls, wall units to standard heights, appliances into housings).
- Quality tiers, so it runs on an ordinary office laptop and looks even better on a dedicated GPU.

### Render Mode: photorealistic images *(planned: proven in M1, production in M8)*

- **The same scene as Design Mode.** Nothing is rebuilt or re-exported.
- **Quick Render:** an in-app progressive path tracer for instant previews.
- **Final Render:** Blender's Cycles engine running in the background, GPU-accelerated (OptiX on NVIDIA RTX) with a CPU fallback for laptops. It gives global illumination, realistic reflections, glass and metal, high-resolution output, multiple cameras and design variants.

## Product catalogue, retailers and price optimisation

This is a **core** part of the application.

### An independent catalogue *(planned: M3)*

Handyman 3D Designer owns its product database. Retailers are sources of products and prices, not the foundation. The catalogue will support:

- manual products and spreadsheet/CSV/XLSX imports;
- product codes and retailer references;
- dimensions and specifications;
- prices with "last checked" dates;
- colours, finishes and material options;
- categories and subcategories by room;
- our own parametric or custom 3D models.

**Price updates never break existing designs or change issued quotes**, because prices are stored as dated observations.

### Browsing retailers inside the application *(planned: M4 for B&Q; M6 for Howdens, IKEA, Wickes)*

1. Choose the room type.
2. Choose a retailer (or all retailers).
3. Browse the relevant categories.
4. Select a product.
5. Place it directly into the 3D room.

Products come into the catalogue in four ways:

- the **Retailer Browser**, which shows the retailer's live website inside the application. **Add** captures the product's facts (name, code, dimensions, specifications, price, availability, URL) from the page being viewed, with a confirmation step;
- spreadsheet imports;
- manual entry;
- permitted supplier feeds, if any are ever obtained. These are optional and never relied upon.

**No retailer approval, affiliate programme, trade integration or private API is required.** Retailer photographs, descriptions and 3D models are not copied. Products are represented by our own accurate models, and catalogue images are our own renders or the business's own photos. There is no bulk scraping, and no CAPTCHA or access-control circumvention.

### Cross-retailer matching and substitution *(planned: M6)*

When a product is selected, the application looks for equivalents at the other retailers and classifies them:

- **Exact match:** verified identical product or specification;
- **Compatible alternative:** suitable, with any differences listed;
- **Similar alternative:** meaningful differences that need review.

Each recommendation explains *why* it matched and shows the potential saving. Accepting an alternative **replaces the product in place**. Pricing, quantities, material lists, worktop and panel requirements, cutting plans, quotations and drawings all update. Size differences are checked, and incompatible replacements are never applied silently.

### Whole-project price optimisation *(planned: M7)*

Analyses every product in a design. It finds the lowest realistic total cost across retailers, accounting for:

- delivery charges and minimum orders;
- collection costs;
- availability;
- the business's trade discounts and VAT position.

Because these costs are included, the cheapest product on every line is not automatically treated as the cheapest overall purchase. Recommendations can be accepted individually or reviewed and applied as a complete optimised basket.

Prices show whether they are *verified current*, *ageing*, *manual* or *account* prices, and when they were last checked. **Howdens is trade-only**, so Howdens prices appear only if the business enters, imports or captures its own account prices.

## Smart systems

Real engineering systems with their own logic, data structures and tests, not superficial "AI" features. All are **planned**:

| System | Purpose | Milestone |
|---|---|---|
| **SmartMeasure** | Turns site measurements (lengths, diagonals, angles, heights) into accurate geometry and reports how far out of square or plumb a room is | M2 |
| **SmartFit** | Checks products physically fit and are compatible (voids, cut-outs, fillers, worktop joints, services) | M3 |
| **SmartClearance** | Door, drawer and appliance swings, walkways, hob and extractor clearances, sanitaryware activity spaces | M3 |
| **SmartMaterials** | Material and finish library; tile setting-out; paint, flooring and tile quantities | M1 → M10 |
| **SmartQuote** | Builds the quotation automatically from the design: products, materials, labour, installation, delivery | M5 |
| **SmartStock** | Availability as last seen on retailer pages, with honest "unknown" handling | M4 → M7 |
| **SmartMatch** | Cross-retailer equivalent products with confidence levels and explanations | M6 |
| **SmartSave** | Whole-project price optimisation across retailers | M7 |
| **SmartLighting** | Light fittings, downlight layouts, lighting for renders, lighting plans | M8 → M10 |
| **SmartCut** | Cutting optimisation for boards, worktops and linear stock, with saw kerf, grain direction and offcut reuse | M9 |
| **SmartLayout** | Rule-based layout suggestions for kitchens and bathrooms, with explanations | M10 |
| **SmartExport** | Assembles presentations, quotations, drawings and cutting documents into packages | M5 → M9 |

## Pricing, quotations and customers

*(Planned: M5)*

- Customer and project records, quotation numbering and revisions; issued quotes are locked.
- Quotation sections:
  - products;
  - materials and accessories;
  - labour;
  - installation;
  - delivery;
  - other charges;
  - optional extras.
- Supplier costs, labour and other charges are kept separate. Internal costs and margins never appear on customer documents.
- **VAT is configurable:** on or off, with a configurable rate and per-line overrides. Nothing waits for VAT details to be entered.
- **Business details are configurable:** name, address, contact details, logo, terms, quote validity. Empty fields are simply left off documents until filled in.

## Drawings, presentations and the Export Centre

Every project will have an **Export Centre** with four independent sections. Each section can be viewed, exported or printed on its own, or combined into a complete customer package:

| Section | Contents | Milestone |
|---|---|---|
| **A. Design presentation** | Photorealistic renders from multiple cameras, design variations, product and material information | M8 |
| **B. Customer quotation** | Branded quotation with all line items, VAT where applicable, totals, date and validity | M5 |
| **C. Technical drawings** | Floor plans, wall elevations, dimensions, cabinet and appliance positions, installation information; DXF export | M2 → M5 |
| **D. Materials and cutting** | Product and material lists, SmartCut cutting diagrams, board quantities, reusable offcuts, estimated waste | M9 |

## Printing and PDF

*(Planned: print centre v0 in M1, complete in M5)*

Press **Print** inside the application. There is no need to save a file, find it in Windows Explorer and print it separately. The built-in print centre will offer:

- installed printer selection;
- a true print preview;
- number of copies and page ranges;
- A4, A3 and other paper sizes;
- portrait or landscape;
- colour or black-and-white;
- individual documents or the complete project package.

Technical drawings print at **true scale**: 1:20 means 1:20, never silently shrunk to fit. Every document can also be exported as a PDF.

## Technology

| Area | Planned technology |
|---|---|
| Desktop shell | [Tauri 2](https://v2.tauri.app/) on Microsoft WebView2 |
| Core logic | Rust: geometry, Smart systems, catalogue, matching, pricing, documents, printing |
| User interface | React + TypeScript |
| Real-time 3D | three.js (WebGL 2 first; WebGPU later) |
| Photorealistic rendering | In-app path tracer (Quick Render) + Blender **Cycles** (Apache 2.0) render worker with Intel Open Image Denoise (Final Render), subject to Milestone 1 testing |
| Geometry | Own wall-graph model; Clipper2 (2D) and Manifold (3D) |
| Documents | Shared Drawing IR; Typst for paginated documents; DXF export |
| Printing | Native Windows printing via PDFium and the Win32 print APIs |
| Storage | SQLite (application, catalogue and per-project files) |
| Optimisation | HiGHS solver for price optimisation |

Only permissively licensed components (MIT, Apache 2.0, BSD, Boost and similar) are used in shipped builds. Details and the reasons for each choice are in the [architecture documentation](docs/README.md).

### Hardware

| | Minimum (office laptop) | Recommended (development PC) |
|---|---|---|
| OS | Windows 11 64-bit | Windows 11 64-bit |
| CPU | 4 cores / 8 threads (Intel Core i5 11th gen+, AMD Ryzen 5 5000-series+) | AMD Ryzen 5 5500 |
| RAM | 8 GB (16 GB advised) | 16 GB |
| GPU | Intel Iris Xe / AMD Radeon integrated | NVIDIA RTX 4060 |

Laptops get the full design experience with lighter lighting effects. Final renders run on the CPU there, more slowly, and can be queued. These figures are proposals until measured in Milestone 1.

## Roadmap

Each milestone ends with an installable, tested build and a written report of what was actually built and tested.

| Milestone | Outcome | Estimate |
|---|---|---|
| **M1** Foundations + architecture proof | Draw a room in 2D → see it in 3D with real materials → render the same scene (Quick + Cycles) → print the floor plan to scale | 10–14 weeks |
| **M2** Room geometry and drawings | Openings, room features, elevations, drawing sheets, DXF | 10–13 weeks |
| **M3** Catalogue, parametric products, SmartFit/Clearance | A complete kitchen layout from our own catalogue | 10–14 weeks |
| **M4** Retailer Browser and capture (B&Q first) | Browse B&Q inside the app, capture products, place them | 7–10 weeks |
| **M5** Export Centre v1 | Branded quotation, configurable VAT, drawing sets, full print centre: **first real-job version** | 8–11 weeks |
| **M6** SmartMatch and substitution | Cross-retailer matches; Howdens, IKEA, Wickes; in-place replacement | 8–11 weeks |
| **M7** SmartSave | Whole-project price optimisation | 5–8 weeks |
| **M8** Render Mode production | Presentations, lighting, batch rendering | 7–10 weeks |
| **M9** SmartCut | Cutting plans and documents | 8–11 weeks |
| **M10** Other rooms | Bathrooms, bedrooms and more; tiling; SmartLayout; sloped ceilings, curved walls | 12–16 weeks |
| **M11** Hardening and v1.0 | Signed installer, updates, backups, user guide | 4–6 weeks |

At about 30 focused hours per week, that is roughly **10.5–14.5 months to the first real-job version** and **21–29 months to v1.0**. Estimates are revised after every milestone. Full roadmap: [docs/architecture/11-roadmap.md](docs/architecture/11-roadmap.md).

## Development status

*Last updated: 2026-12-09.*

| Area | Status |
|---|---|
| Architecture, decision records, research, roadmap | ✅ **Written** (pull request #1, under review) |
| Architecture approval | ✅ Approved in principle by the owner; Milestone 1 will test the remaining risks |
| Application code | ⬜ Not started |
| Milestone 1: Foundations + architecture proof | ⬜ Not started (awaiting go-ahead) |
| Milestones 2–11 | ⬜ Not started |

**Implemented features:** none yet.

**Planned features:** everything described above, scheduled by milestone.

Each feature will move to ✅ only when it has been implemented **and** tested, with evidence in `docs/milestones/`.

## Repository layout

Current contents:

```text
Handyman3dDesigner/
├─ README.md            ← this file
└─ docs/
   ├─ README.md         ← documentation index
   ├─ architecture/     ← the 13 architecture deliverables + performance/hardware
   ├─ adr/              ← Architecture Decision Records (why each choice was made)
   └─ research/         ← evidence: rendering, retailers, printing, environment, open questions
```

Planned layout once development starts (see [docs/architecture/03-repository-and-development.md](docs/architecture/03-repository-and-development.md)):

```text
apps/desktop/        Tauri host + React app shell
packages/            TypeScript UI packages (2D editor, 3D viewport, design system)
crates/              Rust crates: geometry, catalogue, smart-*, pricing, docgen, print-win, …
render-worker/       Cycles-based Final Render worker
templates/           Document templates (quotes, drawings, presentations)
assets/              Starter materials, HDRIs and generic models (Git LFS)
tests/               Fixtures, golden images and PDFs, end-to-end tests
docs/                Architecture, ADRs, research, milestone reports, user guide
```

## Documentation

- [Documentation index](docs/README.md)
- [Executive summary](docs/architecture/00-executive-summary.md)
- [Technology stack](docs/architecture/01-technology-stack.md)
- [Product catalogue, retailers, matching and price optimisation](docs/architecture/08-product-catalogue.md)
- [Roadmap and estimates](docs/architecture/11-roadmap.md)
- [Risks](docs/architecture/12-risks.md)
- [Decisions and open questions](docs/research/open-questions.md)

## Working principles

- **Nothing is described as implemented until it has been built and tested.**
- **One design, many views:** 2D, 3D, renders, quotes, drawings and cutting lists all derive from the same design.
- **Offline first:** the internet is optional for everything except retailer browsing and price checks.
- **Retailer-independent:** our catalogue, our models; retailers are sources, never dependencies.
- **Respect for retailers' content:** facts only, user-initiated, no copying of photos, descriptions or models, and no circumvention.
- **No direct pushes to `main`:** all work arrives through reviewed pull requests.
- **This README is maintained:** the status table and roadmap are updated at the end of every milestone.

---

*Handyman 3D Designer is a private project for a family handyman business. All rights reserved.*
