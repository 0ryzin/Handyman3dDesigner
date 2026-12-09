# 04 · Database Architecture

## 1. Storage layout on disk

```text
%APPDATA%\<AppName>\
├─ app.db                 # application database (business, customers, settings, job queue, project index)
├─ catalogue.db           # product catalogue + supplier offers + price history (rebuildable from sources)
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
| `catalogue.db` | Can be fully rebuilt or re-synced | Large; updated by retailer sync without locking the app database; can be replaced wholesale |
| `*.h3dproj` | One per customer project | Portable: copy, email or archive one file. Opens on another PC. Corruption is contained to one project |

All three are **SQLite** (rusqlite, bundled SQLite build, so there is no system dependency), in **WAL** mode with `synchronous=NORMAL` and `foreign_keys=ON`. Migrations are embedded in the binary, versioned and forward-only. See [ADR-0007](../adr/0007-storage-sqlite.md).

## 2. `app.db` – main tables

| Table | Key columns | Notes |
|---|---|---|
| `business_profile` | id, trading_name, legal_name, logo_asset, address, phone, email, website, vat_registered, vat_number, company_number, bank_details_enc, brand_tokens_json, default_terms_md, quote_validity_days, labour_rates_json | One row today; multiple allowed by schema |
| `customer` | id, display_name, contact_name, emails, phones, site_address, billing_address, notes, created_at, updated_at, archived | Personal data; included in GDPR export/delete tools |
| `project_index` | project_id, file_path, customer_id, title, status (enquiry/designing/quoted/won/lost/complete), thumbnail_asset, last_opened, updated_at | Index only. Lets the dashboard list projects without opening each file |
| `quote_index` | quote_id, project_id, number, revision, status, total_inc_vat, issued_at, valid_until | The quote content itself lives in the project file |
| `numbering` | series (quote/invoice), prefix, next_value | Gap-free quote numbers |
| `labour_item` | id, name, unit (each/hour/m/m²), rate, category | Business's own labour price book |
| `job` | id, kind, payload_json, status, progress, created_at, finished_at, error | Persistent job queue (renders, syncs) |
| `setting` | key, value_json | UI, quality tier, paths, units |
| `supplier_account` | supplier_id, account_ref, credential_ref (key name in Credential Manager), enabled | **No secrets stored here** |
| `audit_log` | at, actor, action, entity, details | Who changed prices, quotes and so on |

## 3. `catalogue.db` – products and offers

The catalogue separates **what a product is** from **who sells it, at what price**.

```mermaid
erDiagram
  PRODUCT ||--o{ PRODUCT_VARIANT : has
  PRODUCT_VARIANT ||--o{ SUPPLIER_OFFER : "sold as"
  SUPPLIER ||--o{ SUPPLIER_OFFER : lists
  SUPPLIER_OFFER ||--o{ PRICE_POINT : "price history"
  SUPPLIER_OFFER ||--o{ STOCK_SNAPSHOT : "availability history"
  PRODUCT_VARIANT ||--o| GEOMETRY_DEF : "3D/2D representation"
  PRODUCT_VARIANT }o--o{ FINISH : "available finishes"
  PRODUCT_VARIANT ||--o{ FIT_RULE : "installation rules"
  PRODUCT ||--o{ PRODUCT_ATTRIBUTE : specs
  CATEGORY ||--o{ PRODUCT : classifies
  PRODUCT_VARIANT ||--o{ EQUIVALENCE : "SmartMatch links"
```

| Table | Purpose |
|---|---|
| `category` | Our own taxonomy (Kitchen › Base units › Drawer line), independent of any retailer's |
| `product` | Our canonical product: kind (cabinet, door, worktop, appliance, sink, tap, sanitaryware, tile, panel, flooring, light, handle, accessory…), brand, range, description |
| `product_variant` | One buyable configuration: exact width × height × depth (µm), finish, handing, and so on |
| `product_attribute` | Typed specifications (cut-out size, required void, water/power positions, weight, IP rating, wattage…) |
| `geometry_def` | How to draw it: a parametric generator id + parameters, *or* a GLB asset hash + an LOD set + a 2D plan symbol + elevation symbol |
| `finish` | Link to the materials library (colour, texture set, PBR parameters) |
| `fit_rule` | Data consumed by SmartFit and SmartClearance (minimum clearances, required fillers, compatible worktops) |
| `supplier` | B&Q, Howdens, Wickes, IKEA, "Manual"… plus adapter id and capabilities |
| `supplier_offer` | supplier SKU/code, EAN/GTIN, URL, pack size, unit, link to product_variant, mapping confidence, source (feed/manual/import), last_seen |
| `price_point` | offer_id, price_ex_vat, price_inc_vat, vat_rate, currency, valid_from, source, retrieved_at |
| `stock_snapshot` | offer_id, location (store/online), status (in stock / low / out / unknown), quantity if known, retrieved_at |
| `equivalence` | SmartMatch results: variant A ≈ variant B, score, matched attributes, confirmed_by_user |

**Key rule:** prices and stock are **observations with timestamps and sources**, never silent overwrites. Quotes record which `price_point` they used.

## 4. Project file (`*.h3dproj`)

A single SQLite database with application id and `user_version` set so Windows tools and our app can recognise it.

| Table | Purpose |
|---|---|
| `meta` | schema_version, app_version_created, app_version_last_saved, units, project_id |
| `entity` | id, kind, variant_id (nullable for shared shell), data (MessagePack/CBOR blob), version |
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
- Retailer sync is incremental and resumable, and runs in the background.

## 6. Backups

- Automatic rolling backup of `app.db` (daily, keep 14) and of each project on close (keep last 5 versions).
- One-click "Backup everything" to a chosen folder or USB drive, optionally password-protected (AES-256 zip).
- Restore tooling is tested in CI using fixture databases.

## 7. Data protection (UK GDPR)

The business stores customers' personal data, so the business is the data controller. The app supports this with:

- customer data export (JSON/PDF);
- customer deletion or anonymisation that also cleans project files;
- no third-party transmission of customer data. Retailer adapters receive product queries only, never customer details.

This is not legal advice. The business should confirm its own obligations, for example registration with the ICO.
