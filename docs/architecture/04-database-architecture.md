# 04 · Database Architecture

## 1. Storage layout on disk

```text
%APPDATA%\<AppName>\
├─ app.db                 # application database (business, customers, settings, job queue, project index)
├─ catalogue.db           # product catalogue, retailer offers, price & stock observations, matches
├─ assets\                # content-addressed asset store (textures, models, HDRIs, logos)
│   └─ ab\cd\abcdef…      # file named by SHA-256 of content
├─ cache\                 # disposable: thumbnails, compressed textures, render previews
├─ renders\               # final render outputs (referenced from projects)
└─ logs\

Documents\<AppName> Projects\          # default, user-changeable
└─ 2026-12 Smith Kitchen.h3dproj       # one SQLite file per project
```

**Why separate databases?**

| Database | Lifecycle | Reason for separation |
|---|---|---|
| `app.db` | Long-lived, backed up | Holds business-critical records (customers, quotes index, business profile) |
| `catalogue.db` | Long-lived, backed up; grows as products are captured and imported | The business's own product knowledge (captures, imports, matches, price history) is valuable and must be backed up; kept separate so large updates don't lock the app database |
| `*.h3dproj` | One per customer project | Portable: copy, email or archive one file. Opens on another PC. Corruption is contained to one project |

All three are **SQLite** (rusqlite, bundled SQLite build, so there is no system dependency), in **WAL** mode with `synchronous=NORMAL` and `foreign_keys=ON`. Migrations are embedded in the binary, versioned and forward-only. See [ADR-0007](../adr/0007-storage-sqlite.md).

## 2. `app.db` – main tables

| Table | Key columns | Notes |
|---|---|---|
| `business_profile` | id, trading_name, legal_name, logo_asset, address, phone, email, website, vat_enabled, vat_default_rate, vat_number, company_number, bank_details_enc, brand_tokens_json, default_terms_md, quote_validity_days, labour_rates_json | One row today; multiple allowed by schema |
| `customer` | id, display_name, contact_name, emails, phones, site_address, billing_address, notes, created_at, updated_at, archived | Personal data; included in GDPR export/delete tools |
| `project_index` | project_id, file_path, customer_id, title, status (enquiry/designing/quoted/won/lost/complete), thumbnail_asset, last_opened, updated_at | Index only. Lets the dashboard list projects without opening each file |
| `quote_index` | quote_id, project_id, number, revision, status, total_inc_vat, issued_at, valid_until | The quote content itself lives in the project file |
| `numbering` | series (quote/invoice), prefix, next_value | Gap-free quote numbers |
| `labour_item` | id, name, unit (each/hour/m/m²), rate, category | Business's own labour price book |
| `job` | id, kind, payload_json, status, progress, created_at, finished_at, error | Persistent job queue (renders, syncs) |
| `setting` | key, value_json | UI, quality tier, paths, units |
| `retailer_account` | retailer_id, account_ref, notes, enabled | Retailer website logins (for example a Howdens trade account) are held by the Retailer Browser's own WebView2 profile, like a normal browser. **Handyman 3D Designer never stores retailer passwords** |
| `audit_log` | at, actor, action, entity, details | Who changed prices, quotes and so on |

## 3. `catalogue.db` – products, offers, observations, matching

The catalogue separates **what a product is** (retailer-neutral) from **who sells it** (offers) and **what was observed, when, and from where** (price and stock observations). Full rationale: [08 · Product catalogue](08-product-catalogue.md).

```mermaid
erDiagram
  CATEGORY ||--o{ PRODUCT : classifies
  ROOM_TYPE }o--o{ CATEGORY : "relevant to"
  PRODUCT ||--o{ VARIANT : has
  PRODUCT }o--o| PRODUCT_FAMILY : "belongs to"
  VARIANT ||--o{ ATTRIBUTE_VALUE : specs
  CATEGORY ||--|| INTERFACE_SPEC : "defines interchangeability"
  VARIANT ||--o| GEOMETRY_DEF : "3D/2D representation"
  VARIANT }o--o{ FINISH : finishes
  VARIANT ||--o{ OFFER : "sold as"
  RETAILER ||--o{ OFFER : lists
  OFFER ||--o{ PRICE_OBSERVATION : "price history"
  OFFER ||--o{ STOCK_OBSERVATION : "availability history"
  OFFER ||--o| CAPTURE_RECORD : "provenance"
  RETAILER ||--o{ FULFILMENT_RULE : "delivery/collection"
  RETAILER ||--o{ ACCOUNT_DISCOUNT : "business's discounts"
  VARIANT ||--o{ EQUIVALENCE : "SmartMatch links"
  EQUIVALENCE ||--o{ MATCH_FEEDBACK : "accept/reject labels"
  ASSET ||--|| ASSET_RIGHTS : "right to use"
  GEOMETRY_DEF }o--o{ ASSET : uses
```

| Table | Purpose |
|---|---|
| `room_type`, `category` | Our own taxonomy (Kitchen › Worktops › Laminate), independent of any retailer's; room types map to relevant categories for browsing |
| `product`, `variant` | Retailer-neutral product facts; exact dimensions in mm (fixed-point), handing, finish |
| `attribute_value` | Typed specifications (cut-out size, required void, thickness, core material, tap holes, wattage…) with units and **source** (captured / manual / imported / derived) |
| `interface_spec` | Per category: which attributes are *critical*, *important* or *cosmetic*, with tolerances. Drives SmartMatch and the Compatibility Checker |
| `finish` | Finish taxonomy entry (family, colour value in CIELAB, sheen, texture class) linked to a material in the materials library |
| `product_family` | Products that must stay together (a range's doors, carcass system, matching panels) |
| `geometry_def` | Parametric generator + parameters, *or* GLB asset + LODs + 2D symbols |
| `asset`, `asset_rights` | Content hash, type, source, **rights class** (own, licensed, user-supplied, retailer-permitted, reference-only), licence text or evidence |
| `retailer` | B&Q, Wickes, IKEA, Howdens, Manual…; profile id and version; price basis default |
| `offer` | Retailer product code, GTIN/EAN, URL (private reference), pack size, unit, linked variant, mapping confidence |
| `capture_record` | How the offer was obtained: method (assisted manual entry / own-record import / spreadsheet / manufacturer / assisted capture), entered_by, entered_at, profile version, import batch id |
| `price_observation` | Append-only: amount, currency, **basis** (inc/ex VAT), VAT rate assumed, **status** (verified / paid / manual / account / imported), observed_at, source |
| `stock_observation` | Append-only: status, location if shown, observed_at, source |
| `fulfilment_rule` | Per retailer: delivery charge bands, free-delivery thresholds, minimum order, collection options, typical lead time (user-editable) |
| `account_discount` | The business's own discount schemes per retailer (for example a TradePoint loyalty percentage); never assumed |
| `equivalence` | SmartMatch result: variant A ↔ B, level (Exact / Compatible / Similar), matched, differences, unknowns, rule version |
| `match_feedback` | User accept/reject decisions; this is the ground-truth set for accuracy measurement |

**Key rules:**

- Prices and stock are **observations with timestamps, sources and status**, never silent overwrites.
- Designs and issued quotes reference the exact observation used, so **price updates never break existing designs or change issued quotes**.
- "Verified current" versus "ageing" is computed from `observed_at` and a per-category freshness window.

## 4. Project file (`*.h3dproj`)

A single SQLite database with application id and `user_version` set so Windows tools and our app can recognise it.

| Table | Purpose |
|---|---|
| `meta` | schema_version, app_version_created, app_version_last_saved, units, project_id |
| `entity` | id, kind (level, wall node, wall, room, opening, feature, ceiling zone, floor zone, constraint, product instance…), variant_id (nullable for shared shell), data (MessagePack/CBOR blob), version |
| `journal` | seq, timestamp, command (serialized), inverse; this is the undo/redo history and crash-recovery log |
| `snapshot` | periodic full snapshots so opening a project doesn't replay the whole journal |
| `variant` | design variants (name, description, base_variant) |
| `quote` / `quote_line` | quotations with full snapshot of descriptions, codes, quantities, prices, VAT, labour, delivery |
| `business_snapshot` | the business profile and branding as at quote issue |
| `camera_view` | saved views for renders and presentations |
| `render_output` | render jobs and output asset hashes |
| `embedded_asset` | assets the project needs that may not exist on another PC (for example a custom texture) |
| `cut_plan` | SmartCut results (stored, so documents re-print identically) |

**Why a blob per entity rather than a table per entity type?** The document schema will evolve quickly. Typed Rust structs serialised with versioned serde give type safety, easy migrations in code, and one generic storage path. Fields we need to query (customer, status, totals) are promoted into real columns and indexes in `app.db`.

**Saving:** every committed command is written to the journal in a transaction, so there is no "unsaved changes" loss. "Save" creates a named checkpoint snapshot. "Save As / Export Package" creates a zip containing the project file plus all referenced assets.

## 5. Product cache and offline behaviour

- `catalogue.db` is the offline cache. A project only needs the products it uses. When a project is opened on a PC that lacks some products, they are restored from `embedded_asset` and the project's own product snapshot, which records the dimensions and descriptions used.
- Assets are content-addressed, so the same texture used by 50 products is stored once and deduplicated automatically.
- New products and price observations arrive through user-initiated capture in the Retailer Browser, imports, or manual entry. None of these needs the network once captured.

## 6. Backups

- Automatic rolling backup of `app.db` and `catalogue.db` (daily, keep 14) and of each project on close (keep last 5 versions).
- One-click "Backup everything" to a chosen folder or USB drive, optionally password-protected (AES-256 zip).
- Restore tooling is tested in CI using fixture databases.

## 7. Data protection (UK GDPR)

The business stores customers' personal data, so the business is the data controller. The app supports this with:

- customer data export (JSON/PDF);
- customer deletion or anonymisation that also cleans project files;
- no third-party transmission of customer data. The Retailer Browser never receives customer details.

This is not legal advice. The business should confirm its own obligations, for example registration with the ICO.
