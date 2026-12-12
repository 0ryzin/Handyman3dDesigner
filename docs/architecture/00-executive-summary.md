# 00 · Executive Summary

> **Revision 3 (2026-12-09).** Includes:
>
> - five room-creation methods on one universal room model;
> - doors, windows and architectural features as first-class geometry;
> - 3D-first workspace with optional 2D;
> - universal residential room support from the start;
> - user-selectable drawing scales;
> - retailer-by-retailer data findings;
> - a revised, larger Milestone 1 with an honest estimate.

## What we are building

**Handyman 3D Designer** is a general-purpose **residential interior design application** for Windows: kitchens, bathrooms, bedrooms, living and dining rooms, utility rooms, conservatories, home offices, hallways, dressing rooms, en-suites, cloakrooms, garages and custom spaces. It is built for a working handyman business and usable by people who have never used design software.

Its main capabilities:

- create rooms in five ways;
- design in realistic 3D;
- use products from multiple retailers, with cross-retailer matching and price optimisation;
- produce photorealistic renders, branded quotations and to-scale technical drawings;
- print from inside the app;
- work offline.

## Architecture in brief

| Area | Decision | Why |
|---|---|---|
| Room model | **One universal room model**: wall graph, rooms, hosted openings, parametric features, ceiling and floor zones, plus **dimension constraints** and a **room solver** | Every system (3D, 2D, drawings, placement, quotes) understands one format; rooms can be edited with any method; measured values are never silently changed |
| Room creation | **Five authoring front-ends:**<br/>• Basic Shapes;<br/>• Predefined Layouts;<br/>• Guided Builder;<br/>• Custom Builder;<br/>• Direct 3D.<br/>All emit the **same commands** | Users choose the method that suits them; no method owns geometry; no 2D drawing is ever forced |
| Openings | Doors, windows and openings **hosted by walls**, positioned by **measured references**, cutting **real holes** with frames, leaves and glass; clearance volumes constrain placement | Accurate drawings, quantities and clearance checks; positions stay as measured when walls change |
| Workspace | **3D-first**; precision through an inspector with exact numbers and typed values during drags; **2D is an optional workspace** on the same model | Matches how customers and non-CAD users think, without losing accuracy |
| Room types | **Room-type packs** (data + small rule sets) over the same engine | General-purpose from day one; specialist tools added per room without engine changes |
| Platform | **Tauri 2** + **Rust** core + **React/TypeScript** UI | Rust for correctness-critical geometry, solver, documents and printing; web UI for a polished, brandable interface |
| Design Mode | **three.js**: realistic materials, lighting and shadows at every quality tier | Realism on office laptops, more on an RTX 4060 |
| Render Mode | The **same scene description** feeds Quick Render (in-app path tracer) and Final Render (**Cycles** worker; OptiX or CPU) | No rebuilding or converting designs to render |
| Drawings and printing | One **Drawing IR** for screen, PDF, DXF and print; **native Windows printing**; **any user-selected scale** with fit warnings | What you see is what prints, at true scale |
| Catalogue | **Our own catalogue**; retailers are sources; SmartMatch → compatibility → substitution → SmartSave | Retailer-independent; core matching and optimisation requirements kept |
| Retailer data | Default **assisted manual entry** beside the live retailer page; **own records first** (receipts, invoices, quotes); automatic capture is a per-retailer policy, **off by default** | All four retailers' terms restrict copying or storing their content; this approach needs no approval and minimises legal risk |

## Retailer findings in one line each

- **B&Q:** personal use only, no copying, linking needs consent. Use manual entry and own TradePoint records. Automatic capture would only be considered after a legal review.
- **Wickes:** copyright covers the selection and arrangement of content; extracts may be kept for administrative purposes, but not used commercially. Use manual entry and own TradePro records.
- **IKEA:** content may not be stored in any retrieval system. Use manual entry only; no capture; no use of its 3D models.
- **Howdens:** trade-only, and storing website material needs consent. Prices come only from the business's own Howdens quotes and invoices.

Details: [research/retailer-data-access.md](../research/retailer-data-access.md).

## Milestone 1: universal room-design foundation

It is delivered in five installable checkpoints:

| Checkpoint | Outcome |
|---|---|
| **M1a** | Installable app; Basic Room Shapes; doors and windows with real openings; immediate realistic 3D |
| **M1b** | Predefined Layouts; Guided Room Builder with closure checks and correction help |
| **M1c** | Optional 2D workspace; Custom Room Builder foundation; floor plan print and PDF at any scale |
| **M1d** | Direct 3D creation and editing; about 15 representative products from kitchen, bathroom, bedroom, living and lighting; door and window conflict flags |
| **M1e** | Same scene rendered by Quick Render and Cycles; measured proof report |

**Estimate: 32–47 weeks (about 7.5–11 months)** at about 30 focused hours per week (revised 2026-12-09 for the visual and usability requirements). The first useful build (M1a) arrives at about 2–3 months.

## Overall timescale

- **First real-job version (end of M5):** about 14.5–21 months.
- **v1.0:** about 24.5–35.5 months.
- Parallel work streams could shorten both by roughly 15–25% ([11](11-roadmap.md)).

## Remaining risks and decisions

- **Top risks:** room solver robustness; first-time-user usability of the Guided Builder and 3D editing; Cycles packaging; print accuracy; match accuracy with a slowly growing catalogue ([12](12-risks.md)).
- **Decisions:** approve revision 3 and M1; choose single or parallel streams; confirm the conservative retailer policy (and a legal review before any capture); retailer links in documents ([open questions](../research/open-questions.md)).
- **Not blocking:** VAT values, business details, the logo and any retailer accounts are settings to fill in later.
