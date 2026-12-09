# ADR-0010: Retailers are independent adapter modules behind our own catalogue; no scraping as a foundation

- **Status:** Superseded by [ADR-0013](0013-retailer-data-without-approval.md) and [ADR-0014](0014-matching-substitution-optimisation.md) on 2026-12-09. The owner does not want development to depend on affiliate programmes or retailer contact, and requires in-app multi-retailer browsing, matching and optimisation as core features. Kept for history.
- **Date:** 2026-12-09

## Decision

- The application owns its product catalogue. Retailers supply **offers** (code, price, stock, URL) through adapters implementing a common trait, one crate per retailer.
- Adapters use only legitimate routes: affiliate or partner catalogue feeds whose terms permit the use; supplier agreements; licensed data; or the business's own manual and imported data.
- **Manual entry and CSV/XLSX import are first-class** and are built before any retailer adapter.
- No dependency on retailer design software, private APIs or website scraping.
- Every price and stock value is stored with its source and timestamp.

## Reasons

Research found no open public product APIs for B&Q, Howdens, Wickes or IKEA. Affiliate networks (impact.com for B&Q; Awin for Wickes) distribute product catalogues to approved partners, but their terms are aimed at promotion. Scraping is legally risky (website terms, database rights) and technically brittle, and some sites actively limit automated access. Building on it would compromise the "do not invent retailer API access" requirement.

## Consequences

- The app is fully useful without any retailer integration.
- Retailer adapters depend on applications and permissions, which are external lead times. Start early.
