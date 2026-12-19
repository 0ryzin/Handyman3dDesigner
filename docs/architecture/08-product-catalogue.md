# 08 · Product Catalogue, Retailer Connectors, Matching and Price Optimisation

> **Revision 3.1 (2026-12-09).** Owner decision: **automatic retailer capture is disabled for now** (the per-retailer policy stays in the architecture, switched off). The catalogue starts from manual entry, permitted spreadsheet imports and own records; retailer integrations and legal review are not blockers. **Revision 3 (2026-12-09).** Revision 2 introduced the multi-retailer system. Revision 3 applies the **retailer-by-retailer terms findings**: assisted *manual* entry is the default, own records come first, and automatic capture is a per-retailer policy that is off by default. The retailer and matching requirements are unchanged. The catalogue is now a **core, multi-retailer, in-application system** with product matching, seamless substitution and whole-project price optimisation. It must not depend on retailer approval, affiliate programmes, trade integrations or private APIs. Evidence: [research/retailer-data-access.md](../research/retailer-data-access.md). Decisions: [ADR-0013](../adr/0013-retailer-data-without-approval.md), [ADR-0014](../adr/0014-matching-substitution-optimisation.md). ADR-0010 is superseded.

## 1. What the user experiences

1. Choose the room or project type (any residential room type, see [16](16-room-types.md)).
2. Open the **Product Browser** inside Handyman 3D Designer and choose a retailer (B&Q, Howdens, IKEA, Wickes, or *All retailers*).
3. Browse categories relevant to the room (for a kitchen: cabinets, worktops, sinks, taps, handles, appliances, splashbacks…).
4. Select a product: from **our catalogue** (products already entered or imported), or from the retailer's **live website in the Retailer Browser**, adding it with the smart product form. See its name, code, dimensions, finishes, price (with source, status and "last checked" date) and specifications.
5. **Place it straight into the 3D room.** It appears with an accurate model and material.
6. Handyman 3D Designer automatically looks for **equivalent or compatible products at other retailers** and shows savings with an explanation and a confidence level.
7. Accept an alternative and the product is **replaced in place**. Pricing, quantities, material lists, worktop and panel requirements, SmartCut, quotations and drawings all update. Size differences are checked, never silently applied.
8. At any time, run **Price Optimisation** over the whole design. It shows the realistic total saving after delivery, collection, minimum orders and availability, as individual recommendations or one complete optimised basket to review and apply.

The rest of this document explains how this works **without** retailer cooperation, and where honest limits apply.

### 1.1 The in-app catalogue experience (required from the beginning)

The user designs from a **proper product catalogue inside the application**. Manual entry, spreadsheet imports, own-record imports and licensed sources only **populate** it, behind the scenes. A product is entered once and reused in every future design, and is never re-entered per room.

```text
┌ Product Browser ─────────────────────────────────────────────────────────────────────┐
│ Room: Bathroom ▾   Search: [ basin 600          ]  Sort: [Price ▲ ▾]  View: ▦ ☰       │
│ Retailers: ☑ B&Q ☑ Howdens ☑ IKEA ☑ Wickes ☑ My products     Price: £[  ]–£[  ]       │
├───────────────┬──────────────────────────────────────────────────────────────────────┤
│ Categories    │  [image]        [image]        [image]        [image]                │
│ ▸ Baths       │  Vanity 600     Vanity 600     Basin 550      Vanity 800             │
│ ▾ Basins &    │  B&Q · £189     Wickes · £175  IKEA · £95     B&Q · £249             │
│   vanities    │  W600 D450      W600 D460      W550 D440      W800 D450              │
│   · Wall-hung │  ✓ verified 3d  ● manual 12d   ✓ verified 1d  ✓ verified 3d          │
│   · Floor     │  ⇄ 2 alternatives                                                     │
│ ▸ Taps        │                                                                      │
├───────────────┴──────────────────────────────────────────────────────────────────────┤
│ Detail: dimensions · finishes (swatches) · specifications · price comparison table    │
│ (by retailer, with status and date) · SmartMatch alternatives (Exact / Compatible /   │
│ Similar, with reasons) · [ Place in room ]  or drag into the 3D view                  │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

| Capability | How the architecture supports it |
|---|---|
| Attractive browsing (grid and list) | Thumbnails from the asset system: our own renders of each product's 3D model and finish (generated automatically at entry), the business's own photos, or licensed images. Retailer photos are not copied |
| Categories and subcategories | Our own taxonomy (`category` tree) mapped to room types; the browser opens on the current room's relevant categories |
| Retailer filters | Offers per retailer; filter by retailer, availability status, price status and freshness |
| Search | SQLite **FTS5** full-text index over names, brands, codes and attributes, plus structured filters (dimensions within ranges, finish family, colour) |
| Sorting | Price (normalised effective cost), size, name, recently used, best match to the current slot |
| Dimensions, finishes, specifications | Variant attributes and interface specifications; finish swatches from the materials library |
| Price comparisons | Per-variant table of offers across retailers, with price status, date and the effective cost after the business's discounts and VAT basis |
| SmartMatch alternatives | Equivalence records shown on cards (⇄) and in the detail panel, with level and explanation |
| Direct placement | Drag from the browser into 3D (or 2D), or press "Place in room"; placement behaviour comes from the category |
| Fast population | Smart entry forms with category templates; bulk spreadsheet and own-record imports; "duplicate and edit" for families of sizes; finishes and dimensions shared across variants |

**Delivery:**

- **M1d:** Product Browser v0 over the representative products (categories, search, sort, place).
- **M3:** full catalogue data model and browser (filters, variants, finishes, images).
- **M4:** retailer offers and price status.
- **M6:** SmartMatch alternatives in cards and detail.
- **M7:** basket-level comparison.

## 2. Six separate but connected systems

```mermaid
flowchart TB
  subgraph ACQ["1 · Acquisition (retailer connectors)"]
    RB["Retailer Browser<br/>(embedded live retailer website)"]
    FORM["Assisted manual entry<br/>(smart product form beside the page; default)"]
    CAP["Assisted capture<br/>(per-retailer policy; off by default)"]
    OWN["Own records import<br/>(receipts, invoices, supplier quotes)"]
    MFR["Manufacturer data & licensed models"]
    IMP["Spreadsheet / CSV / XLSX import"]
    MAN["Manual entry"]
    FEED["Permitted feeds (optional, future)"]
  end
  subgraph CAT["2 · Catalogue Core (catalogue.db)"]
    PRD["Products & variants<br/>(retailer-neutral)"]
    OFF["Retailer offers<br/>(code, URL, pack, terms)"]
    OBS["Price & stock observations<br/>(timestamped, sourced, status)"]
    AST["Assets with rights<br/>(models, materials, images)"]
    IFS["Interface specifications<br/>(what makes products interchangeable)"]
  end
  MATCH["3 · Matching Engine (SmartMatch)<br/>Exact · Compatible · Similar + explanations"]
  COMPAT["4 · Compatibility Checker<br/>(SmartFit in the actual design slot)"]
  PRICE["5 · Pricing Service<br/>(VAT basis, trade discounts, freshness, delivery rules)"]
  OPT["6 · Price Optimisation (SmartSave)<br/>whole-basket optimisation"]
  SUB["Substitution command<br/>(replace in design, undoable)"]
  DESIGN[("Design document")]

  RB --> FORM --> CAT
  RB -.-> CAP -.-> CAT
  OWN --> CAT
  MFR --> CAT
  IMP --> CAT
  MAN --> CAT
  FEED -.-> CAT
  CAT --> MATCH
  MATCH --> COMPAT
  COMPAT --> PRICE
  PRICE --> OPT
  MATCH --> SUB
  OPT --> SUB
  SUB --> DESIGN
  DESIGN --> OPT
```

Each system is its own Rust crate with its own tests:

`catalogue`, `retailer-connectors` (+ one profile per retailer), `smart-match`, `smart-fit`, `pricing`, `smart-save`.

They communicate through the catalogue data model and explicit function calls, never through shared UI state.

## 3. How product information is stored

### 3.1 Products are retailer-neutral; offers are retailer-specific

| Entity | Meaning | Example |
|---|---|---|
| **Product** | A thing that exists, described by facts | "Laminate worktop, 3000 × 600 × 38 mm, Oak effect, square edge" |
| **Variant** | One exact configuration | the 3000 mm length in the Oak finish |
| **Offer** | One retailer selling one variant | B&Q, product code `5059…`, URL, pack of 1 |
| **Price observation** | A price at a moment, from a source, with a status | £149.00 inc VAT, 2026-12-09 14:02, captured from page, *Verified current* |
| **Stock observation** | Availability at a moment, from a source | "In stock online", 2026-12-09 14:02, from page |
| **Interface specification** | The attributes that decide interchangeability for this category | worktop: length, depth, thickness, edge profile, core, finish family |
| **Asset** | A model, material, texture or image, with a recorded **right to use** | our parametric worktop + "Oak natural" material (CC0 texture) |
| **Product family / system** | Products that must stay together | a kitchen range's doors + carcasses + hinges |

A product can have offers from several retailers. When two offers are confirmed to be the *same* variant (same GTIN/EAN or manufacturer part number, for example a branded tap or appliance sold by both B&Q and Wickes), they attach to the **same** variant. That is an *exact* match. Otherwise each retailer's item is its own variant, and the Matching Engine links variants by **equivalence records**.

### 3.2 Price status: verified vs manual vs outdated

Every price shown anywhere in the app carries a status badge and a "last checked" date:

| Status | Meaning |
|---|---|
| **Verified current** | Entered or confirmed by the user against the retailer's live page in the Retailer Browser (or assisted capture, where enabled) within the freshness window (default 7 days, configurable per category) |
| **Verified, ageing** | As above, but older than the freshness window |
| **Paid** | From the business's own receipt, order confirmation or invoice (an actual purchase price, dated) |
| **Manual** | Typed in or imported from a spreadsheet without page confirmation; date recorded |
| **Account price** | The business's own trade price from its own quotes or invoices (for example Howdens), entered or imported by the user |
| **Unknown** | No price; the product can still be designed with, and quotes flag it |

Price observations are **append-only**. A price update never edits history. Designs and issued quotes reference the specific observation they used, so **updating prices never breaks existing designs or changes issued quotes** (requirement from the clarification). A draft quote can be refreshed to current prices with a visible "what changed" summary.

### 3.3 VAT basis and trade discounts (so comparisons are fair)

Retailers present prices differently. Consumer retailers usually show prices including VAT. Howdens' account terms state its quoted prices exclude VAT. B&Q's TradePoint moved its pricing to inc-VAT in 2018. The Pricing Service therefore stores, for every observation:

- the **price basis** (inc-VAT / ex-VAT) and the VAT rate assumed;
- any **account discount rule** the business has: for example a TradePoint loyalty discount (5% or 10% depending on monthly spend), or a Wickes TradePro installer discount (15%). Discounts are user-configured per retailer and never assumed.

Comparisons always use a **normalised effective cost** to the business:

- if VAT-registered, ex-VAT, because VAT is reclaimable;
- if not registered, inc-VAT.

This uses the business's VAT setting ([10 §3](10-quotation-export-printing.md#3-quotation-model)).

### 3.4 Assets and the right to use them

Every asset has a **rights record**, and export rules enforce it:

| Rights class | Examples | May appear in customer documents? |
|---|---|---|
| **Own** | Our parametric cabinets, worktops and panels; models we build to exact dimensions | Yes |
| **Licensed** | CC0 materials/HDRIs (Poly Haven, ambientCG), purchased model packs (licence stored) | Yes, within licence |
| **User-supplied** | Your dad's own photos (for example a worktop sample photographed in store), models he imports and owns | Yes |
| **Retailer-permitted** | Assets a retailer explicitly allows (permission or licence stored as evidence) | Within the permission |
| **Reference-only** | Anything without a confirmed right | **No.** Never exported, printed or embedded in packages |

**Default behaviour:**

- Retailer product photos are seen in the live Retailer Browser, where the retailer itself serves them. They are **not copied** into our catalogue.
- Our catalogue shows **our own thumbnail**, rendered from our 3D model and material. Quotes use these thumbnails.
- Retailer 3D models are never downloaded or reused unless permitted.

## 4. How product information is acquired (no retailer approval needed)

The full retailer-by-retailer terms findings are in [research/retailer-data-access.md](../research/retailer-data-access.md). The acquisition design follows them.

### 4.1 Retailer Browser + assisted manual entry (default for all retailers)

- **Browsing:** the Product Browser includes a **live, embedded view of the retailer's own website** (isolated: remote pages get no access to the app's IPC). Handyman 3D Designer opens the retailer category page matching the room type and category; the user browses normally.
- **Adding a product:** beside the page, a **smart product form**:
  - category templates ask only for the facts that matter;
  - unit parsing understands strings like "W 600 × D 560 × H 720 mm";
  - **retailer and URL are filled in from the page address** (not its content);
  - a 3D representation and finish are suggested, and the user confirms.

  The user reads the page and types or pastes the facts they choose. **The app does not read the page content in this mode.**
- **What is stored:** facts only (name, code, dimensions, specs, price with basis, availability noted, URL), the source, the date, and who entered it. No photos, no marketing text, no models.

### 4.2 Assisted capture (optional, per-retailer policy; off by default)

When the owner enables it for a retailer, pressing **Add** lets the native host read the structured data published on the product page being viewed (schema.org JSON-LD and the specification table, via the WebView2 script API). The confirmation form is pre-filled, and the stored data is the same facts as §4.1.

| Retailer | Default policy | Reason (from the terms findings) |
|---|---|---|
| B&Q | Off; owner may enable after legal review | Terms limit material to personal use and prohibit copying |
| Wickes | Off; owner may enable after full terms check and legal review | Copyright includes "selection and arrangement"; extracts for keeping a copy or administrative purposes; full text to verify |
| IKEA | **Off (recommended to stay off)** | Content may not be stored in any retrieval system; data-collection clause |
| Howdens | **Off (recommended to stay off)** | Storing website material prohibited without consent; prices are account-only |

Assisted capture is always user-initiated, one page at a time, never automated in the background, and never touches robots-disallowed URLs.

### 4.3 The business's own records (preferred source of prices)

- **Import** receipts, order confirmations, trade invoices and supplier quotes (CSV/XLSX, or PDF text the user pastes) through a mapping wizard with saved mappings per source.
- These give **actual prices paid** ("Paid" status) and are the **only** route for Howdens trade prices.

### 4.4 Manufacturer and licensed sources

- Manufacturer data sheets and installation guides: the user enters the facts (cut-outs, voids, service positions).
- Manufacturer BIM/CAD libraries and other licensed model sources: the user imports the model, and its licence is recorded in the asset's rights record. Models are used in the business's own designs, never redistributed.

### 4.5 Manual entry and spreadsheet import

- A full product form with category templates.
- CSV/XLSX import with a mapping wizard, validation, duplicate detection by code or EAN, dry-run preview and an import report.

### 4.6 Permitted feeds (optional, future)

If a permitted feed is ever obtained, it becomes **one more import source**. Nothing relies on it.

### 4.7 Retailer reality that affects the user experience

| Retailer | Public prices | Default acquisition | Notes |
|---|---|---|---|
| B&Q | Yes (inc-VAT) | Assisted manual entry; own TradePoint records | Linking in customer documents needs B&Q's consent, so it is off |
| Wickes | Yes (inc-VAT) | Assisted manual entry; own TradePro records | TradePro discount configurable |
| IKEA | Yes (inc-VAT) | Assisted manual entry | Strictest storage wording; no capture |
| Howdens | **No** (trade-only) | Own quotes and invoices; manual entry of public product facts | Prices ex-VAT; Howdens alternatives show "price unknown" without the business's own prices; deep links not permitted |

**Consequence for the example in the brief** (B&Q £149 → Howdens £119): the app recommends that switch when it has a Howdens price, from the business's own Howdens quote or invoice, or entered from its account. Otherwise the match is shown as "equivalent product found; price unknown".

## 5. How products from different retailers are matched (SmartMatch)

### 5.1 Pipeline

```mermaid
flowchart LR
  A[Selected product] --> B["1 · Candidate generation<br/>same category + interface-spec<br/>blocking keys (e.g. worktop 3000×600×38)"]
  B --> C["2 · Identity check<br/>GTIN/EAN · manufacturer part no. · brand+model"]
  C --> D["3 · Attribute comparison<br/>per-category rules: critical / important / cosmetic"]
  D --> E["4 · Appearance comparison<br/>finish family · colour (CIELAB ΔE from swatch) · texture class · sheen"]
  E --> F["5 · Classification<br/>Exact · Compatible · Similar · Not a match"]
  F --> G["6 · Explanation<br/>matched attributes, differences, unknowns"]
```

1. **Candidate generation:** only products in the same category whose critical dimensions are within tolerance of the selected product. This keeps matching fast and avoids absurd matches.
2. **Identity:** identical GTIN/EAN or manufacturer part number means the same product.
3. **Attribute comparison:** each category's **interface specification** lists attributes as:
   - *critical* (must match within tolerance or the product cannot substitute; for example worktop thickness, sink cut-out, integrated appliance housing size);
   - *important* (affect suitability; for example core material, edge profile, tap hole count);
   - *cosmetic* (affect appearance only).
4. **Appearance:** finishes map to a **finish taxonomy** (wood species/effect, stone effect, solid colour; matt/satin/gloss). Colours are compared as measured or swatch-picked colour values, using CIELAB ΔE distance. Image-based visual similarity is **not** used on retailer photos (we do not copy them). It could be added later for images we have rights to.
5. **Classification rules (deterministic, auditable):**

| Level | Rule |
|---|---|
| **Exact match** | Same GTIN/EAN or manufacturer part number, **or** every critical and important attribute verified equal and finish identical (same finish name/code from the same manufacturer) |
| **Compatible alternative** | All critical attributes within tolerance, important attributes equal or explicitly "acceptable" under category rules, appearance within the "compatible" threshold (same finish family, ΔE ≤ threshold, same sheen); **every difference listed** |
| **Similar alternative** | Same category and function, appearance in the same family, but at least one important difference or an unknown attribute; requires user review |
| **Not a match** | Any critical attribute fails |

6. **Explanations** are generated from the rule evaluation, for example:

   > "Compatible: same size 3000×600×38 mm, laminate on chipboard, square edge, oak-effect finish (ΔE 3.1, both matt). Difference: Howdens edge is ABS-banded on one long edge; B&Q is post-formed. Unknown: Howdens warranty length."

Unknown attributes **lower** the confidence level. They never default to "matches".

### 5.2 How matching accuracy is evaluated

- **Ground-truth set:** every accept or reject decision the user makes on a recommendation is stored as a labelled pair, along with curated pairs built while setting up the catalogue (target: at least 200 pairs across the main kitchen categories before recommendations are switched on by default).
- **Metrics per category and per level:**
  - *precision*: of the recommended "Exact" or "Compatible" matches, how many were right. Targets: Exact 100%; Compatible ≥ 95%; Similar is advisory;
  - *recall*: how many true equivalents in the catalogue were found;
  - *substitution success rate*: accepted alternatives that needed no design adjustment.
- **Regression tests:** the ground-truth set runs in CI. A rule change that lowers precision fails the build.
- **Shadow mode:** when a new category's rules are introduced, they run silently, and results are reviewed before recommendations are shown.
- **Transparency:** each recommendation can show "why" and "rule version".

## 6. How dimensions and compatibility are checked

Matching answers "are these products equivalent in general?". The **Compatibility Checker** answers "will the alternative work **in this design, in this position**?". It runs the candidate through **SmartFit and SmartClearance in the actual slot**:

| Category | In-situ checks (examples) |
|---|---|
| Worktop | Lengths and joints still fit runs; thickness change affects overall height, upstand and splashback heights, appliance under-counter clearances; sink and hob cut-outs still possible; edge and joint method compatible |
| Base / wall unit | Width change → filler or neighbour adjustment; carcass system compatibility (hinges, legs, plinth height); doors and handles from the same family |
| Sink | Cut-out fits worktop and base unit width; bowl depth versus waste position; tap holes versus chosen tap |
| Tap | Hole diameter, deck thickness, water pressure class |
| Appliance (integrated) | Housing aperture, ventilation, door-on-door versus sliding hinge |
| Handles | Hole centres versus door drilling; quantity per door or drawer |

**Results:**

- **Drop-in:** no design changes needed.
- **Drop-in with adjustment:** the system proposes the exact changes, for example "filler 50 → 34 mm" or "upstand height recalculated".
- **Requires redesign:** shown, never auto-applied.

## 7. How substitutions update existing designs

Substitution is one undoable **ReplaceProduct** command (or a batch of them for an optimised basket):

1. **Anchor mapping:** the new product is placed at the old one's installation reference point (for example back-bottom-left for cabinets, sink centreline for sinks) with the same orientation and handing where compatible.
2. **Dimension delta analysis** from the Compatibility Checker, applying any user-approved adjustments in the same command.
3. **Material and appearance update:** the new variant's finish and material replace the old in Design Mode.
4. **Derived systems recompute automatically**, because they are derived from the design, not copied:
   - BOM, material lists, worktop and panel pieces;
   - SmartCut plans (marked "needs re-optimisation" and re-run in the background);
   - quotation lines (draft quotes update; issued quotes are locked and get a new revision);
   - Drawing IR (plans and elevations regenerate);
   - renders (marked "out of date").
5. **Substitution report:** what changed, price difference, any adjustments, and a one-click undo.

**Product families are respected.** Replacing one door in a range offers to replace the family (all doors and matching end panels), or warns about mixing.

## 8. How actual project savings are calculated (SmartSave)

### 8.1 Why "cheapest per line" is wrong

The cheapest combination of individual items is not necessarily the cheapest purchase:

- each retailer adds delivery charges, minimum orders, free-delivery thresholds and collection costs (travel time and mileage);
- availability and lead times differ;
- trade discounts apply per retailer and sometimes depend on spend;
- splitting across many retailers adds cost and hassle.

### 8.2 Formulation

A small **mixed-integer optimisation** per project or room:

- **Decision variables:** for every quote line, which acceptable product and retailer to choose (original, exact or compatible alternatives the user allows; similar alternatives only if the user explicitly opts in); for every retailer, whether it is used and how goods arrive (delivery or collection).
- **Cost:**

  ```text
  Σ item costs (normalised effective cost)
  + Σ per-retailer delivery charges (with free-delivery thresholds and minimum-order rules)
  + Σ collection costs (user-set travel cost per store: distance × £/mile + time × £/hour)
  + optional penalty per additional retailer ("hassle cost", user-tunable, default £0)
  ```

- **Constraints:**
  - availability: exclude out-of-stock or stale-unknown items where the user requires availability;
  - lead time ≤ project date;
  - product-family constraints: all doors of a range from one source; carcasses and doors from compatible systems;
  - compatibility verdicts: only drop-in, or adjustment-approved, alternatives;
  - user locks ("keep this sink").
- **Solver:** problems are small (tens to a few hundred lines, at most a handful of retailers), so they are solved **exactly** with the HiGHS solver (MIT-licensed) through a Rust interface. A simple greedy fallback is always available.

### 8.3 Output

- **Comparison view:** current basket versus optimised basket. It shows totals, savings broken down (items, delivery, collection), and which retailers and fulfilment are used.
- **Recommendations** are individually acceptable or rejectable, or the whole optimised basket is reviewed and applied in one undoable batch.
- **Confidence and freshness:** savings that rely on *ageing*, *manual* or *account* prices are labelled. The headline saving is shown as "£X based on prices checked between [dates]". Prices can be re-checked in the Retailer Browser before applying.
- **Honest wording:** "Estimated saving", never "guaranteed".

## 9. How prices and availability are refreshed

| Mechanism | Retailer load | User effort | Default |
|---|---|---|---|
| **Passive refresh:** when the user views a known product page in the Retailer Browser, the form shows the stored price for confirmation or update (automatic comparison only where assisted capture is enabled) | None extra | One click to confirm | On |
| **Guided refresh:** "Check prices for this quote" opens each of the quote's product pages in turn for the user to confirm or update the price | One normal page view per product | A few clicks | On request |
| **Own records:** importing new receipts and invoices adds "Paid" prices | None | Some | Available |
| **Background automated refresh** (unattended page fetches) | Automated requests | None | **Not built**: all four retailers' terms restrict storing or copying content |
| Spreadsheet re-import | None | Some | Available |
| Permitted feed (if ever obtained) | Per feed terms | None | Not available |

Availability is recorded when the user notes it during entry or confirmation ("In stock online", "Click & Collect"), with time and store. SmartStock shows **Unknown** when it has nothing recent.

## 10. Adding retailers without rewriting the core

A retailer is a **profile + optional small adapter crate**, never a core change.

```text
crates/retailer-connectors/profiles/
├─ bq.toml          # domain(s), category map (our taxonomy → retailer category URLs),
│                   # acquisition policy (assisted capture allowed? default off), form templates,
│                   # capture mapping (used only if capture is enabled), unit parsing,
│                   # price basis, VAT default, delivery & collection rules, discount schemes,
│                   # linking policy, robots-disallowed path patterns
├─ wickes.toml
├─ ikea.toml
└─ howdens.toml     # prices: account-only; ex-VAT basis
```

- Most retailers need **only a profile**: data-driven capture mappings, unit parsers and category maps.
- Unusual sites get a small adapter crate implementing the `RetailerConnector` trait (capture post-processing, import mapping), with **contract tests** against saved sample pages (fixtures captured during development).
- When a retailer changes its website, only its profile and fixtures change. The core catalogue, matching, pricing and optimisation do not.

## 11. Technical risks specific to this subsystem

| Risk | Mitigation |
|---|---|
| Retailer pages change structure | Only affects optional assisted capture; manual entry is unaffected; JSON-LD-first parsing and fixtures where capture is enabled |
| Terms of use and legal exposure | Default is user-driven manual entry of facts; assisted capture per retailer, off by default, legal review before enabling; own records preferred; no photos, descriptions or models; no automation; reference-only asset class; links off by default |
| Howdens prices unavailable without an account | Account-price entry and import; matches shown with "price unknown" rather than hidden |
| Wrong matches leading to wrong orders | Deterministic rules; critical-attribute gating; confidence levels; explanations; user confirmation; precision tracked in CI |
| Catalogue too small for useful matching early on | Smart forms make entry fast; own-record imports add many products at once; matching suggests "search Howdens for 3000×600×38 oak worktop" and opens that search in the browser for the user |
| Embedded browsing blocked or disrupted by retailer bot protection | The embedded view is a normal WebView2 (Edge) browser session driven by the user. If a site still presents a challenge, the user completes it normally; we never bypass it |
| Multi-webview in one window is an unstable Tauri API | Use a separate stable Retailer Browser window docked beside the main window initially; adopt in-window child webviews when stable |
