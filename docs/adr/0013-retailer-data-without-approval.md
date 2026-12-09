# ADR-0013: Retailer product data is acquired without retailer approval, through user-driven capture, imports and manual entry

- **Status:** Proposed (owner has approved the direction; details subject to Milestone 4 verification)
- **Date:** 2026-12-09
- **Supersedes:** ADR-0010 (together with ADR-0014)

## Context

The owner wants a private application that works independently. It must not depend on:

- affiliate programmes or trade integrations;
- private APIs;
- contacting B&Q, Howdens, Wickes or IKEA.

Users must still be able to browse retailer products inside the app, add real products (name, code, dimensions, price, specs, URL) with minimal manual work, assign a 3D model, design with them, and quote them. Retailer photographs, models and databases must not be assumed copyable. CAPTCHA bypasses, access-control circumvention and aggressive scraping are excluded.

Research findings ([retailer-data-access.md](../research/retailer-data-access.md)):

- **B&Q website terms:** use of site material is limited to personal use, and copying, distribution and commercial exploitation are prohibited. Linking requires prior written consent.
- **B&Q `robots.txt`:** search, filter and facet pages are disallowed for crawlers; product pages are not.
- **B&Q structured data:** product pages are reported to include schema.org Product JSON-LD with GTIN and specifications.
- **Howdens:** trade-only; prices are confidential to account holders.
- **UK database right:** repeated and systematic extraction of insubstantial parts can amount to extracting a substantial part.
- **UK text-and-data-mining exception:** covers non-commercial research only, so it does not cover this use.

## Decision

1. **The catalogue is ours.** Retailers are data sources ([08](../architecture/08-product-catalogue.md)).
2. **Retailer Browser:** an embedded, isolated webview showing the retailer's live website, opened at the right category for the room and category. The user browses as in any browser. Remote pages get no IPC access.
3. **Page Capture:** on the user's command, the native host reads the structured data and specification table from the page being viewed, through WebView2's script API. It records **facts only**: name, code/EAN, brand, dimensions, specs, price, availability, URL. A confirmation form follows.
4. **No copying of retailer photos, descriptions or models** by default. Catalogue thumbnails are rendered from our own 3D models. An asset-rights model makes reference-only material non-exportable.
5. **Refresh:** passive (when the user views a known page) and guided (the user starts a visible step-through of a quote's product pages). **Unattended background fetching is not built** unless the owner explicitly approves it after reading the risks. Even then, it would never touch robots-disallowed URLs.
6. **Retailer URLs are private references.** Clickable retailer links are off by default in customer documents, because of B&Q's linking clause.
7. **Spreadsheet and CSV import, and manual entry,** are first-class. Permitted feeds, if ever obtained, become additional import sources.
8. **Howdens prices** come only from the business's own account (logged-in Retailer Browser session or import) and are marked *Account price*.

## Consequences

- The app works on day one with no retailer relationship.
- Catalogue size grows with use. Matching quality improves as the catalogue grows. The Retailer Browser keeps discovery fast.
- Capture depends on page structure. Mitigations: JSON-LD-first parsing, per-retailer profiles, fixtures, and visible confirmation.
- **Legal position:** not legal advice. The design minimises copying (facts, individual items, user-initiated) and avoids automated extraction. If the application is ever distributed to other businesses, take advice from a solicitor, and consider seeking permission from retailers.
