# 00 · Executive Summary

## What we are building

A Windows desktop application for designing kitchens, bathrooms and other interior rooms. It must:

- produce accurate technical drawings and realistic 3D visuals;
- produce customer quotations, presentations and cutting lists;
- print directly from the application;
- work offline;
- carry the family business's branding.

One design engine serves every room type. A room is walls, openings, surfaces and placed products. A "kitchen" is simply a room that contains kitchen products and uses kitchen rules.

The first user is the family's handyman business. The design must not block other businesses later.

## The recommendation in one paragraph

Build a **Tauri 2** desktop application:

- a **Rust** core holds the design document, the geometry and every "Smart" engineering system;
- a **React + TypeScript** user interface runs in Microsoft's WebView2.

Real-time 3D (**Design Mode**) uses **three.js** with physically based materials, image-based lighting, shadows and ambient occlusion. It looks realistic on an ordinary office laptop.

Photorealistic output (**Render Mode**) has two engines, both fed from the same scene description as Design Mode:

- an in-app progressive path tracer for quick, interactive renders;
- Blender's **Cycles** engine (Apache 2.0 licence) running as a background render worker for final-quality, high-resolution images. Cycles is GPU-accelerated on NVIDIA/AMD/Intel and falls back to the CPU on laptops.

Every technical drawing comes from one vector **Drawing IR**. The screen, PDF, DXF and the printer all draw from it, so what you see is what prints. Paginated customer documents are generated with the embedded **Typst** typesetting engine.

Printing is **native Windows printing**. An in-app print centre handles printer selection, preview, copies, page ranges, paper size, orientation and colour. Jobs are sent through PDFium to the Windows printer device context, at true scale for drawings.

Data lives in **SQLite**: one application database plus one self-contained file per project.

Retailers plug in as **independent adapter modules** behind the application's own catalogue. Manual entry and CSV import are first-class, and no adapter depends on scraping.

## Why this combination

- **One language for the hard parts.** Geometry, cutting optimisation, quotations, document generation and printing all live in Rust. That code is fast, memory-safe, testable without a UI, and reused by background workers. The UI stays thin.
- **Realism without a game engine.** three.js gives physically based, textured, lit and shadowed Design Mode on integrated graphics. Cycles gives production-grade renders and is proven inside commercial software: Rhino's own "Rhino Render" is built on Cycles. Both engines read the same scene description, so switching to Render Mode never means rebuilding the design.
- **Printing done properly.** Browser printing is not enough, as you said. We generate our own PDFs and drive the Windows print system ourselves, so drawings print at a guaranteed scale.
- **Low minimum hardware.** Quality tiers scale Design Mode down to integrated GPUs while it still looks realistic. Final renders run on the CPU when there is no capable GPU (slower, can be queued).
- **Long-term maintainability.** Every core dependency is permissively licensed (MIT, Apache 2.0, BSD, Boost) and actively maintained. The architecture also isolates each external dependency behind our own interfaces: WebView2, three.js, Cycles, Typst and PDFium can each be replaced without rewriting the application.

## What is hard, said plainly

| Area | Why it is hard | Mitigation |
|---|---|---|
| Unrestricted room geometry | Non-square rooms, angled walls, chimney breasts, bay windows, sloped ceilings and exact wall joins are a real CAD problem | Dedicated geometry crate built on a wall graph; robust 2D booleans (Clipper2) and 3D booleans (Manifold); property-based tests; delivered in stages |
| Photorealistic rendering | Building and shipping Cycles on Windows, keeping materials consistent across two renderers, GPU driver variety | Technical spike in Milestone 1 before committing; one material model mapped to both renderers; golden-image tests |
| SmartCut | Real panel cutting is an NP-hard optimisation with saw-kerf, grain, trims, guillotine constraints and offcut stock | Its own crate and benchmark suite; proven heuristics first, improved over time; never blocks the UI |
| Retailer data | No retailer offers an open product API. Data access depends on agreements | Manual and CSV catalogue first; adapters added as legitimate access is obtained (see research note) |
| Windows printing | Printer drivers vary; scale accuracy matters; Windows is moving to IPP class drivers | Own PDF pipeline; PDFium to printer device context; scale-verification page; testing on real and virtual printers |

## Realistic timescale

The full scope is a multi-year programme. The [roadmap](11-roadmap.md) estimates:

- **about 9–13 months** to the first version usable for a real kitchen job (design → drawings → branded quote → print), at the end of Milestone 5;
- **about 17–25 months** to v1.0 covering kitchens, bathrooms and the other listed rooms.

Both assume one developer directing Claude Code for about 30 focused hours a week. At half that pace, roughly double them.

Every milestone ends in something you can install, use and test. Printing and PDF export arrive early (Milestone 2 prints a scaled floor plan), not at the end.

## Decisions needed from you

See [open questions](../research/open-questions.md). The most important are:

1. Approve the stack (Tauri 2 + Rust + React + three.js + Cycles) or ask for changes.
2. Confirm whether the business is VAT-registered. This decides the quotation defaults; the app will support both cases.
3. Confirm the working name and supply logo and brand assets when ready. Placeholders are used until then.
4. Choose whether to apply to the B&Q affiliate programme (via impact.com) to test what catalogue data it actually provides. Nobody can confirm the data's contents or usage terms until an account is approved.
