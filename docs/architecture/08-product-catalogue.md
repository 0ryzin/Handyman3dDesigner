# 08 · Product Catalogue, Retailer Connectors, Matching and Price Optimisation

> **Revision 2 (2026-12-09).** This replaces the first version. The catalogue is now a **core, multi-retailer, in-application system** with product matching, seamless substitution and whole-project price optimisation. It must not depend on retailer approval, affiliate programmes, trade integrations or private APIs. Evidence: [research/retailer-data-access.md](../research/retailer-data-access.md). Decisions: [ADR-0013](../adr/0013-retailer-data-without-approval.md), [ADR-0014](../adr/0014-matching-substitution-optimisation.md). ADR-0010 is superseded.

## 1. What the user experiences

1. Choose the room or project type (Kitchen, Bathroom, Bedroom, Utility, Living, Office, Hallway…).
2. Open the **Product Browser** inside Handyman 3D Designer and choose a retailer (B&Q, Howdens, IKEA, Wickes, or *All retailers*).
3. Browse categories relevant to the room (for a kitchen: cabinets, worktops, sinks, taps, handles, appliances, splashbacks…).
4. Select a product: see its name, code, dimensions, finishes, price (with "last checked" date and price status) and specifications.
5. **Place it straight into the 3D room.** It appears with an accurate model and material.
6. Handyman 3D Designer automatically looks for **equivalent or compatible products at other retailers** and shows savings with an explanation and a confidence level.
7. Accept an alternative and the product is **replaced in place**. Pricing, quantities, material lists, worktop and panel requirements, SmartCut, quotations and drawings all update. Size differences are checked, never silently applied.
8. At any time, run **Price Optimisation** over the whole design. It shows the realistic total saving after delivery, collection, minimum orders and availability, as individual recommendations or one complete optimised basket to review and apply.

The rest of this document explains how this works **without** retailer cooperation, and where honest limits apply.

## 2. Six separate but connected systems

```mermaid
flowchart TB
  subgraph ACQ["1 · Acquisition (retailer connectors)"]
    RB["Retailer Browser<br/>(embedded live retailer website)"]
    CAP["Page Capture<br/>(structured data on the page the user is viewing)"]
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

  RB --> CAP --> CAT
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
| **Verified current** | Captured from the retailer's own product page or a permitted feed within the freshness window (default 7 days, configurable per category) |
| **Verified, ageing** | Captured from the retailer but older than the freshness window |
| **Manual** | Typed in or imported from a spreadsheet; date of entry recorded |
| **Account price** | The business's own trade or account price (for example Howdens trade price seen by the account holder), entered or imported by the user |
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

### 4.1 Retailer Browser + Page Capture (primary B&Q workflow)

The Product Browser includes a **live, embedded view of the retailer's own website**. Tauri can host an external website in its own webview, isolated from the application: remote pages get **no access** to the app's IPC unless a capability explicitly grants it, and we grant none.

- Handyman 3D Designer opens the right retailer category page for the room and category chosen. For example, Kitchen › Worktops › B&Q opens B&Q's worktop category, using a maintained category map in that retailer's profile.
- The user browses normally. Images, prices and stock are exactly what the retailer serves to any browser.
- On a product page, an **"Add to Handyman 3D Designer"** panel appears beside the page. When the user presses **Add** (or **Add & place in room**), the app reads the structured data the retailer has published on that page:
  - schema.org `Product` JSON-LD: name, product code / GTIN, price, currency, availability, brand, `additionalProperty` specifications;
  - plus the visible specification table, mapped through the retailer's capture profile.
- A **confirmation form** shows what was understood: name, code, dimensions parsed to mm, finish and colour, price and basis, category. The user fixes anything uncertain and assigns:
  - a 3D representation: auto-suggested parametric generator or generic model sized to the captured dimensions;
  - a material: an auto-suggested finish family.
- The product URL is saved for reference.
- **Passive price refresh:** whenever the user later views a product page that is already in the catalogue, the panel shows "price changed £149 → £139" and records the new observation with one click (or automatically if enabled). No extra requests are made to the retailer.

**What capture does and does not copy:**

| Captured (facts the user is looking at) | Not captured |
|---|---|
| Name, retailer product code / EAN, brand, dimensions, key specs, price, availability, URL, category | Product photos, marketing copy, reviews, retailer 3D models, retailer's category structure in bulk |

How the page is read:

- The page is read by the **native host** through WebView2's script-execution API (via Tauri's `with_webview` access to the platform webview).
- The retailer page never receives a channel into the app.
- Capture is user-initiated and one page at a time. There is no background crawling, no harvesting of search results, and no CAPTCHA or access-control circumvention.
- Any unattended, automated request (if ever approved) must never touch URLs that the retailer's `robots.txt` disallows. For B&Q these include search, filter and facet pages.
- A search the user runs, or a search link the user clicks in the Retailer Browser, is ordinary browsing by a person, not automated access.

### 4.2 Spreadsheet / CSV / XLSX import

- A mapping wizard (column → field, units, price basis) with saved mappings per source. Examples: a Howdens trade quote exported or retyped into Excel, a supplier price list, a TradePoint order history.
- Validation and duplicate detection by code/EAN; dry-run preview; import report.

### 4.3 Manual entry

A full product form with category templates that ask for the right interface attributes (for example the sink form asks for bowl size, cut-out, minimum base unit width and tap holes).

### 4.4 Permitted feeds (optional, future)

If a permitted feed is ever obtained (affiliate catalogue, supplier price list subscription), it is **one more import source**. The application never relies on it.

### 4.5 Retailer reality (from research; affects UX, not architecture)

| Retailer | Public prices on website? | Structured data on product pages | Notes |
|---|---|---|---|
| **B&Q** (diy.com) | Yes (consumer, inc-VAT) | Product pages are reported to carry schema.org Product JSON-LD with GTIN and specs (third-party report; to be verified in M4) | Website terms limit use of site content to personal use and prohibit copying, distribution and commercial exploitation; they also require written consent for linking. We capture facts only, keep URLs private, and default to *not* putting clickable retailer links in customer documents |
| **Wickes** | Yes (consumer, inc-VAT) | To verify | TradePro discounts configurable |
| **IKEA** | Yes (consumer, inc-VAT) | To verify | Some IKEA country sites' terms prohibit data mining, robots and similar extraction tools. User-initiated capture only |
| **Howdens** | **No.** Trade-only; confidential trade prices visible only to account holders | Product facts public; prices only in the account holder's own session | Prices come from the business's own trade account (viewed in the Retailer Browser while logged in, or imported). They are marked *Account price*, ex-VAT |

**Consequence for the example in the brief** (B&Q £149 → Howdens £119): Handyman 3D Designer can recommend that switch **only if** the business has a Howdens price, from its own trade account or a manual or imported entry. Otherwise the match is shown as "equivalent product found; price unknown – check your Howdens account". This is a data-availability limit, not an architectural one.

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
| **Passive refresh:** any time the user views a known product page in the Retailer Browser | None extra | None | On |
| **Guided refresh:** "Check prices for this quote" steps through the quote's product pages in the Retailer Browser, one page at a time, at a human-like pace, showing each page; the user can stop at any time | One normal page view per product | One click, then watch | On request |
| **Background automated refresh** (unattended page fetches on a schedule) | Automated requests | None | **Off and not built until approved** ([open questions](../research/open-questions.md)); legal and terms risk |
| Spreadsheet re-import | None | Some | Available |
| Permitted feed (if ever obtained) | Per feed terms | None | Not available |

Availability comes from the same page captures, as "In stock online" or "Click & Collect available", stamped with time and store where the page shows it. SmartStock shows **Unknown** when it has nothing recent.

## 10. Adding retailers without rewriting the core

A retailer is a **profile + optional small adapter crate**, never a core change.

```text
crates/retailer-connectors/profiles/
├─ bq.toml          # domain(s), category map (our taxonomy → retailer category URLs),
│                   # capture mapping (JSON-LD fields, spec-table labels → our attributes, units),
│                   # price basis, VAT default, delivery & collection rules, discount schemes,
│                   # robots-disallowed path patterns (never automated), rate limits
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
| Retailer pages change structure | Prefer schema.org JSON-LD (stable, SEO-driven) over HTML scraping; per-retailer fixtures; capture shows a confirmation form, so failures are visible, not silent |
| Terms of use and legal exposure | Facts only; user-initiated; no photos or descriptions copied; URLs private; no automated background fetching unless you approve it; reference-only asset class; revisit with a solicitor before any commercial distribution of the app |
| Howdens prices unavailable without an account | Account-price entry and import; matches shown with "price unknown" rather than hidden |
| Wrong matches leading to wrong orders | Deterministic rules; critical-attribute gating; confidence levels; explanations; user confirmation; precision tracked in CI |
| Catalogue too small for useful matching early on | Retailer Browser lets the user discover and capture candidates quickly; matching suggests "search Howdens for 3000×600×38 oak worktop" and opens that search in the browser for the user |
| Embedded browsing blocked or disrupted by retailer bot protection | The embedded view is a normal WebView2 (Edge) browser session driven by the user. If a site still presents a challenge, the user completes it normally; we never bypass it |
| Multi-webview in one window is an unstable Tauri API | Use a separate stable Retailer Browser window docked beside the main window initially; adopt in-window child webviews when stable |
