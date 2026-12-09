# 00 · Executive Summary

> **Revision 2 (2026-12-09).** Includes the owner's clarifications:
>
> - name: Handyman 3D Designer; development hardware; placeholder palette;
> - retailer data without retailer approval;
> - in-app multi-retailer browsing, matching, substitution and price optimisation as **core** features;
> - configurable VAT and business details;
> - the Milestone 1 definition.

## What we are building

**Handyman 3D Designer** is a Windows desktop application for designing kitchens, bathrooms and other interior rooms. Its first user is the family handyman business. It must:

- produce accurate technical drawings and realistic 3D visuals;
- produce customer quotations, presentations and cutting lists;
- print directly from the application;
- work offline;
- let the user browse real products from B&Q, Howdens, IKEA and Wickes inside the application, place them in the room, and find equivalent products that are cheaper elsewhere.

One design engine serves every room type. A room is walls, openings, surfaces and placed products; room types are content and rules, not separate programs.

## The architecture in brief

| Layer | Choice |
|---|---|
| Desktop shell | **Tauri 2** on Microsoft WebView2 |
| Core | **Rust** crates: design document, geometry, Smart systems, catalogue, matching, pricing, documents, printing |
| UI | **React + TypeScript** |
| Design Mode | **three.js**: physically based materials, HDRI lighting, soft shadows, ambient occlusion; quality tiers from office laptops to RTX GPUs |
| Render Mode | The **same scene description** feeds an in-app Quick Render path tracer and a **Cycles** (Apache 2.0) Final Render worker (OptiX on RTX, CPU fallback). Cycles is subject to Milestone 1 testing |
| Drawings and documents | One vector **Drawing IR** for screen, PDF, DXF and print; **Typst** for paginated documents |
| Printing | **Native Windows printing** via PDFium and Win32: printer choice, preview, copies, page ranges, paper size, orientation, colour or mono, true scale |
| Storage | **SQLite**: app database, catalogue database, one file per project |
| Catalogue and retailers | **Our own catalogue.** Retailers feed it through the **Retailer Browser** (live retailer websites inside the app) with one-click **Page Capture** of product facts, plus spreadsheet import and manual entry. No affiliate, trade or API dependency |
| Matching and savings | **SmartMatch** (Exact / Compatible / Similar, with explanations) → in-situ **compatibility check** → undoable **substitution** → **SmartSave** whole-basket optimisation (HiGHS) including delivery, collection, minimum orders and availability |

## Retailer data, honestly

- **What is possible without retailer cooperation:**
  - browse retailers' live websites inside the app;
  - capture the facts of a product the user is viewing (name, code/EAN, dimensions, specs, price, availability, URL) with one click and a confirmation form;
  - re-check prices whenever the page is viewed again, or by a guided, visible step-through of a quote's products;
  - import spreadsheets;
  - enter products manually.
- **What we deliberately do not do:**
  - bulk crawling;
  - copying retailer photos, descriptions or 3D models;
  - CAPTCHA or access-control circumvention;
  - unattended background fetching (unless you decide otherwise).

  B&Q's website terms limit use of its material to personal use and prohibit copying, so we store facts only and keep URLs private.
- **Howdens is trade-only:** its prices exist in the app only if the business enters, imports or captures its own account prices. Otherwise Howdens alternatives show "price unknown".
- **Savings are estimates:** labelled with price dates and status, and computed for the whole basket rather than per item.

## What Milestone 1 will actually produce

An installable Handyman 3D Designer build (placeholder branding) in which you can:

1. draw a room in 2D with exact measurements;
2. see it immediately in 3D with real materials, lighting and shadows;
3. place a few parametric base units and a worktop;
4. render the **same scene** with Quick Render and Cycles (OptiX on your RTX 4060);
5. **print the floor plan to scale** from an in-app print centre, or save it as PDF.

Performance, latency, render times, material parity and print scale are measured on your PC and an office laptop, and reported. Estimate: **10–14 weeks**.

## Timescale

At about 30 focused hours a week:

- **Milestone 1 (architecture proven):** about 2.5–3.5 months.
- **First real-job kitchen version (end of M5):** about 10.5–14.5 months. This covers design, B&Q products captured in-app, drawings, a branded quote with configurable VAT, and printing.
- **v1.0:** all listed room types, cross-retailer matching and price optimisation, SmartCut and production rendering; about 21–29 months.

## What is hard

Unrestricted room geometry, render quality and parity, Windows printing accuracy, SmartCut, retailer page changes, and match accuracy. Each has a mitigation and a milestone in [12-risks.md](12-risks.md).

## Decisions still needed

See [open questions](../research/open-questions.md):

- approve this revision, including the Milestone 1 scope;
- by Milestone 4: accept the fact-capture policy for retailer pages; decide on background price refresh (recommended: no);
- by Milestone 5: decide whether customer documents may include clickable retailer links (recommended: off).

VAT values, business details, the logo and any retailer accounts are **settings to fill in later**, not blockers.
