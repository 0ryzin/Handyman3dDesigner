# 08 · Product Catalogue and Retailer Architecture

> Evidence on what retailers actually make available is in [research/retailer-data-access.md](../research/retailer-data-access.md). Decision: [ADR-0010](../adr/0010-retailer-adapter-model.md).

## 1. Principles

1. **The application owns its catalogue.** Products, dimensions, finishes and 3D representations are our data, in our schema. A retailer is a *source of offers* (code, price, availability, link), never the definition of a product.
2. **No dependency on any retailer's design software or private APIs.** We do not reverse-engineer retailer planners or call undocumented endpoints.
3. **Legitimate data only.** Each adapter uses a route the retailer permits (affiliate catalogue feed, partner or trade agreement, licensed data, or the user's own manual or imported data). Where none exists yet, the adapter is *manual-assisted*.
4. **Every price and stock value has a source and a timestamp.**
5. **Design never waits for retailers.** Missing or unmapped products still design, draw and quote, using manual prices.

## 2. Catalogue model

```mermaid
flowchart TB
  subgraph Ours["Our catalogue (catalogue.db)"]
    P[Product<br/>canonical, retailer-neutral]
    V[Variant<br/>exact size, finish, handing]
    G[Geometry definition<br/>parametric generator OR GLB + LODs<br/>+ 2D plan/elevation symbols]
    F[Finish → Materials library]
    R[Fit rules / specs<br/>SmartFit, SmartClearance]
  end
  subgraph Offers["Supplier offers"]
    O1[B&Q offer<br/>SKU · EAN · URL · price · stock]
    O2[Howdens offer<br/>code · trade price]
    O3[Wickes offer]
    O4[Manual / business price list]
  end
  P --> V --> G
  V --> F
  V --> R
  V --- O1 & O2 & O3 & O4
```

### Product representation strategies

| Product family | Representation | Why |
|---|---|---|
| Cabinets (base, wall, tall, drawer lines, corner, larder), panels, fillers, plinths, cornice, pelmet | **Parametric generators** (carcass + door/drawer fronts + handle placement), driven by width, height, depth, door style, finish, handing | Exact dimensions for any size; no retailer 3D model needed; feeds cut lists directly. This is where most of a kitchen's value is |
| Worktops, upstands, splashbacks, wall panels | Parametric slabs with edge profiles, joints and cut-outs | Size-to-fit; SmartCut needs exact pieces |
| Doors and fronts (styles) | Parametric profile library (slab, shaker, in-frame…) + finish | Many retailer ranges map onto a few profile types |
| Appliances, sinks, taps, sanitaryware, radiators, lights | **GLB models** (generic per class, scaled to exact manufacturer dimensions from spec sheets), with true cut-out, void and service data | Realistic; dimension-accurate even if the model is generic |
| Tiles, flooring, paint, wallpaper | Material + format data (tile size, joint width, pattern, pack coverage, pack price) | Consumed by SmartMaterials for setting-out and quantities |
| Loose furniture (bedrooms, living, dining) | GLB library (CC0 sources, our own models), user-imported GLB | Context and presentation |

**3D models from retailers:** we must not assume retailer 3D models can be downloaded and reused. IKEA, for example, serves GLB models on its website, but its terms still apply, and the community tools that download them describe the models as for personal planning, not redistribution. Retailer models are used only where an agreement allows it. Otherwise products are generated parametrically or represented by our own generic models at the exact dimensions.

### Asset pipeline

1. Import (GLB/OBJ/FBX via converter) → normalise units, orientation and pivot to the product's installation reference point (for example back-bottom-left for cabinets).
2. Validate: real dimensions match the variant's spec within 1 mm.
3. Generate LODs (meshoptimizer simplification), compress (meshopt), bake product AO.
4. Textures → KTX2 (Basis Universal) for Design Mode; originals kept for Final Render.
5. Generate the 2D plan symbol and elevation outline (orthographic silhouette + manual overrides).
6. Thumbnail render.
7. Store by content hash; record source and licence.

## 3. Retailer integration modules

Each retailer is an **independent crate** implementing one trait:

```rust
// crates/retailer-api (sketch, not implemented)
pub trait RetailerAdapter: Send + Sync {
    fn id(&self) -> SupplierId;
    fn capabilities(&self) -> Capabilities; // which of the below are supported, and how fresh
    async fn sync_catalogue(&self, since: Option<Timestamp>, sink: &mut dyn OfferSink) -> Result<SyncReport>;
    async fn refresh_prices(&self, offers: &[OfferRef]) -> Result<Vec<PricePoint>>;
    async fn check_stock(&self, offers: &[OfferRef], location: Option<StoreRef>) -> Result<Vec<StockSnapshot>>;
    fn product_url(&self, offer: &OfferRef) -> Option<Url>;
}
```

- `Capabilities` is honest: an adapter that cannot check stock says so, and the UI shows "Stock: not available from this supplier" rather than guessing.
- Adapters run in the core's async runtime, rate-limit themselves, and record every request for diagnostics (no customer data is ever sent).
- **Mapping:** incoming offers are matched to our products by EAN/GTIN where available, then by supplier code, then by SmartMatch attribute similarity with user confirmation. Unconfirmed matches are never used in quotes.
- Adapters are **feature-flagged**: an adapter with no legitimate data route is simply not built into release binaries.

### Adapter roadmap (subject to the research findings)

| Adapter | Route | Status at research time |
|---|---|---|
| **Manual / price list import** | User enters products and prices, or imports CSV/XLSX (for example from their own trade price lists, invoices or quotes) | Always available; built first |
| **B&Q** | Affiliate programme via impact.com (product catalogues are downloadable by approved partners in-platform, via FTP or via API); or a direct data agreement with B&Q/Kingfisher | Requires applying and checking whether B&Q provides a catalogue to partners and whether its terms permit use inside a quoting tool. The B&Q *Marketplace* (Mirakl) API is for **sellers listing products**, not for reading B&Q's catalogue, so it is not a suitable route |
| **Wickes** | Affiliate programme on Awin, whose programme profile advertises "an up to date product feed" | Requires approval and confirming feed licence terms for this use |
| **Howdens** | Trade account (confidential trade prices visible online; no public API found) | Manual / CSV import from the business's own trade account information; ask Howdens about data access |
| **IKEA** | No public product data API found. A community-run "Placera" proxy exists but its status is unclear | Treat as manual until an official route is confirmed |

## 4. Pricing

- **Price layers:** supplier cost (or retail price) → business markup rules (per category or product) → labour → delivery → VAT.
- **VAT:** handles VAT-registered and non-registered businesses (the UK registration threshold is £90,000 taxable turnover for 2026/27), standard and other rates per line, and price entry either ex-VAT or inc-VAT.
- **Staleness rules:** quote warnings when a price is older than *N* days or came from a manual entry.
- **Price history** kept for SmartQuote comparisons ("this worktop has gone up 8% since your last quote").

## 5. Catalogue content for day one (no retailer needed)

- A parametric kitchen system covering standard UK module widths (150–1,000 mm), heights and depths, with common door styles and finishes (colours as paint-like materials; woodgrains from CC0 textures).
- Generic appliances, sinks, taps and sanitaryware at real common sizes.
- Tile, flooring and paint material libraries (CC0 textures).
- The business adds its own preferred products and prices as it works. This becomes the most valuable data in the system.
