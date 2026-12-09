# Research: Legitimate Retailer Product Data Access

**Status:** desk research only. **No retailer has been contacted and no data access has been obtained.** Nothing here implies that access exists.

## Summary

| Retailer | Public product API? | Legitimate routes found | Product data contents | 3D models | Prices | Stock |
|---|---|---|---|---|---|---|
| **B&Q** (Kingfisher) | None found | **Affiliate programme via impact.com.** Impact lets approved partners download brand product catalogues in-platform, by FTP or via its Partner API, *if the brand has uploaded one*. Direct data agreement with B&Q/Kingfisher (to be requested) | Unknown until approved (whether B&Q publishes a catalogue to partners on Impact is unconfirmed) | Not offered | In catalogue feeds if provided; brands are advised to update feeds daily | Possibly an in-stock flag; store-level stock unlikely |
| B&Q Marketplace (Mirakl) | Seller API | **Not suitable.** It is for third-party *sellers* to list and manage their own products and orders, with credentials from a seller account | – | – | – | – |
| **Wickes** | None found | **Affiliate programme on Awin**, whose profile advertises "an up to date product feed" | Feed fields to be confirmed after approval | Not offered | Likely in feed | Possibly |
| **Howdens** | None found | Trade account: confidential trade prices viewable online, project lists, Trade App. No data export or API found. Ask Howdens directly | – | – | Trade prices visible to the account holder | Depot-based |
| **IKEA** | No official public API found | A "Placera Proxy API" on an ingka.com subdomain claims access to IKEA product data and 3D models; its official status and terms are **unverified**. Community tools download IKEA's web GLB models but note IKEA's terms still apply and position them for personal planning | – | Served on product pages, but terms restrict reuse | – | – |

## B&Q detail

- B&Q's affiliate programme runs through Impact. diy.com's corporate page invites affiliates to "join today through Impact", and B&Q Ireland's page is similar.
- Impact's partner documentation describes downloading product catalogues three ways: in-platform, by FTP, or through the Partner API catalogue endpoints.
- **Open question:** affiliate programmes exist to drive traffic and sales to diy.com. Using a feed inside a private quoting tool, with prices shown to customers, may or may not fit the programme terms. **We must get written confirmation before building on it.** A natural compliant use is linking quoted products to diy.com product pages.
- diy.com's terms and conditions of sale (visible portion read) contain no clause on automated access. They do state that specifically designed plans remain B&Q's property. We did not review every policy on the site, and other policies may restrict automated access. Third-party scraping services exist for diy.com, and one guide notes that diy.com monitors high-volume requests. **We do not build on scraping** (see [ADR-0010](../adr/0010-retailer-adapter-model.md)).

## General legal context (not legal advice)

UK and EU commentary notes that, although no single law bans scraping, unauthorised extraction can breach website terms (contract), infringe intellectual property or database rights, and in some circumstances be a criminal matter. The safe design is permission-based data access plus the business's own data.

## Recommended actions (owner)

1. Apply to the **B&Q affiliate programme on Impact** as the business (or confirm the business's eligibility), then check whether a product catalogue is available and read its licence terms. Ask Impact or B&Q in writing whether use inside an internal quoting tool is permitted.
2. Apply to the **Wickes affiliate programme on Awin**, with the same checks.
3. Ask the local **Howdens** depot or trade account manager whether trade price lists can be exported (CSV/Excel) for the business's own use.
4. Ask **Kingfisher/B&Q TradePoint** whether a trade data service exists for tradespeople.
5. Until then, use **manual entry and CSV/XLSX import**, which the app supports first.

## Sources

- B&Q affiliates (Impact): https://www.diy.com/corporate/business-services/affiliates-program ; https://www.diy.ie/business-services/affiliate-program
- Impact partner catalogue download: https://help.impact.com/partner/what-would-you-like-to-learn-about/platform-features/marketing-content/product-marketplace-and-catalogs/download-product-catalogs-as-a-partner ; API: https://integrations.impact.com/partner-api-reference/reference/catalogs/catalogs
- B&Q Marketplace on Mirakl (seller side): https://www.mirakl.com/news/bq-launches-marketplace/ ; https://www.saleslayer.com/features/connectors/pim-connector-for-b-q
- diy.com terms: https://www.diy.com/customer-support/terms-and-conditions
- Wickes on Awin: https://ui.awin.com/merchant-profile/1563 ; terms: https://ui.awin.com/merchant-profile-terms/1563
- Howdens trade services: https://www.howdens.com/business-builder/trade-services
- IKEA model downloading context: https://digitalproduction.com/2026/02/09/download-ikea-furniture-as-3d-models-minus-the-trolley/ ; Placera (unverified): https://placera.ingka.com/
- Scraping legal context: https://www.twobirds.com/en/insights/2021/global/legal-weapons-in-the-fight-against-data-scraping
