# Research: Retailer Product Data Without Retailer Approval

**Revision 2 (2026-12-09).** The owner does not want the project to depend on affiliate programmes, trade integrations, private APIs or contacting retailers. This note investigates technically and legally appropriate ways to reference publicly viewable product information, B&Q first.

**This is not legal advice.** It is a summary of public sources to inform design. If the application is ever distributed to other businesses, a solicitor should review the approach.

## 1. What each retailer publishes

| Retailer | Public prices | Structured data | Relevant terms and robots findings |
|---|---|---|---|
| **B&Q** (diy.com) | Yes (consumer prices, inc-VAT) | A third-party data vendor reports that diy.com renders product pages server-side, each with a schema.org Product JSON-LD block containing name, GTIN13/EAN, category, images and structured specifications (`additionalProperty`). Our own fetch of one product page saw the product code (a 13-digit EAN), price and a specification table with height, length and width. *To be verified directly in M4.* | **Website terms** (Digital Services section): site material is owned by or licensed to B&Q; use is limited to personal use; copying, distribution and commercial exploitation are prohibited; linking to any page from another site requires prior written consent. No explicit clause on robots or scraping was found in the portion reviewed. **`robots.txt`:** for all crawlers, it disallows basket, checkout and customer pages; search pages and query URLs; facets, filters and menus; and review pages. Product pages are not disallowed |
| **Wickes** | Yes (consumer, inc-VAT) | To verify in M6 | The terms of website use include "Copyright and trademarks" and "Accessing our website" sections, whose text could not be retrieved in this research. Verify in M6 |
| **IKEA** | Yes (consumer, inc-VAT) | To verify in M6 | The UK terms of use are a separate page not reviewed here. Some IKEA country sites' online terms prohibit data mining, robots and similar extraction tools. Treat as prohibited for automation; user-initiated capture only |
| **Howdens** | **No.** Trade-only. Account holders see confidential trade prices online | Product facts on public pages; prices only in the account holder's session | Howdens account terms say prices are quoted exclusive of VAT and are valid for 30 days |

## 2. UK legal background (summary)

- **Database right:** infringed by extracting or re-using all or a substantial part of a database without consent. Repeated and systematic extraction of insubstantial parts can count as a substantial part. This is why bulk or systematic crawling of a retailer catalogue is risky, and why the design captures individual products on the user's initiative.
- **Text-and-data-mining exception (CDPA s.29A):** allows computational analysis only for **non-commercial research**. It does not cover a business tool.
- **Website terms (contract):** terms commonly restrict automated access, reuse of content and commercial exploitation. B&Q's restrict material to personal use and prohibit copying.
- **Facts versus expression:** individual facts (a price, a dimension, a product code) are not themselves copyright works. Photographs, written descriptions and 3D models are. Photos and descriptions are therefore not copied.

## 3. Options evaluated

| Option | Convenience | Legal and terms risk | Technical robustness | Verdict |
|---|---|---|---|---|
| Bulk crawler or scraper of retailer catalogues (own or third-party service) | High | **High:** database right (systematic extraction), terms, robots for search and facet pages; some sites actively monitor high-volume requests | Brittle | **Rejected** |
| Third-party scraped datasets (for example scraping marketplaces) | High | **High:** same issues, inherited | Medium | **Rejected** |
| Undocumented retailer endpoints (search APIs used by their websites) | High | High; terms; may be treated as circumvention | Brittle | **Rejected** |
| **Retailer Browser + user-initiated Page Capture** (facts from the page the user is viewing, read from published structured data) | **High:** one click per product plus confirmation | **Low to moderate:** individual items, facts only, user-driven, no photos or descriptions copied, no robots-disallowed automation. Residual: B&Q's "personal use / no copying" clause wording; owner to accept | Good (JSON-LD is SEO-stable); profile-based | **Chosen (primary)** |
| Passive price refresh (when the user views a known page) | High | Same as above | Good | **Chosen** |
| Guided refresh (user-started, visible step-through of the quote's product pages, human pace) | Medium-high | Low to moderate (equivalent to the user clicking each link) | Good | **Chosen, on request** |
| Unattended scheduled background refresh | Highest | **Moderate to high:** automated access; terms | Medium | **Not built** unless the owner approves after reviewing the risk |
| Spreadsheet / CSV / XLSX import (price lists, quotes, order histories) | Medium | Low (the business's own documents) | High | **Chosen** |
| Manual entry with category templates | Low-medium | None | High | **Chosen** |
| Affiliate or permitted feeds | High | Low within terms | High | **Optional future source**; never relied upon |

## 4. What gets stored from a capture

**Stored:**

- product name;
- retailer product code / EAN;
- brand;
- dimensions (parsed to mm);
- relevant specifications (mapped to our attributes);
- price with basis and timestamp;
- availability shown with timestamp;
- category (our taxonomy);
- product URL (private reference);
- capture profile version.

**Not stored by default:**

- retailer photographs (seen live in the Retailer Browser instead);
- marketing descriptions;
- reviews;
- retailer 3D models.

Catalogue thumbnails are rendered from our own model and material. A user may attach **their own** photos (for example of an in-store sample).

## 5. Implications for cross-retailer matching and optimisation

- Matching works over the products in our catalogue. Early on the catalogue is small, so SmartMatch offers "search Howdens / Wickes / IKEA for a 3000×600×38 oak worktop". This opens the user's search in the Retailer Browser for quick capture of candidates.
- **Howdens prices exist only if the business has an account** and enters, imports or captures its own trade prices while logged in. Otherwise Howdens matches show "price unknown".
- **Fair comparison** requires VAT-basis normalisation (Howdens ex-VAT versus consumer inc-VAT) and the business's own discount schemes. Examples: B&Q's TradePoint loyalty discount (5% or 10% depending on monthly spend thresholds, with TradePoint prices shown inc-VAT since 2018) and Wickes TradePro's 15% installer discount. These are configured by the user, never assumed.

## 6. Decisions for the owner

1. Accept the residual terms risk of **user-initiated capture of facts** from B&Q product pages for private business use (recommended), or restrict to manual entry and imports only.
2. Whether to ever enable **unattended background price refresh** (recommended: no; use passive and guided refresh).
3. Whether customer documents may include **clickable retailer links** (recommended: off by default, because of B&Q's linking clause).

## Sources

- B&Q terms (Digital Services sections): https://www.diy.com/customer-support/terms-and-conditions
- B&Q robots.txt: https://www.diy.com/robots.txt
- diy.com product page structure (third-party report): https://apify.com/studio-amba/diy-com-scraper
- Example diy.com product page: https://www.diy.com/departments/dewalt-xr-18v-li-ion-brushed-cordless-combi-drill-1-x-2ah-dcd776d1t-gb/5035048741382_BQ.prd
- Monitoring of high-volume requests on diy.com: https://surveys.webscraper.io/blog/how-to-scrape-diy-product-listings
- UK database right (Regulation 16): https://www.legislation.gov.uk/uksi/1997/3032/regulation/16?view=plain ; Part III: https://www.legislation.gov.uk/uksi/1997/3032/part/III?view=plain
- TDM exception guidance: https://sheffield.ac.uk/library/research/text-and-data-mining-tdm/guidance-tdm-and-law ; data scraping and databases: https://copyrightuser.org/?p=6180
- IKEA terms index (UK): https://www.ikea.com/gb/en/customer-service/terms-conditions ; example country terms prohibiting data mining tools: https://www.ikea.com/in/en/customer-service/terms-conditions/ikea-online-terms-and-conditions-pubdc62f660/
- Wickes terms of website use: https://www.wickes.co.uk/terms-of-use ; TradePro: https://www.wickes.co.uk/our-policies
- Howdens trade accounts and pricing: https://www.howdens.com/trade-customers/trade-account ; account terms: https://www.howdens.com/-/media/campaigns/new_account_terms_and_conditions.pdf
- TradePoint: https://www.diy.com/corporate/tradepoint ; inc-VAT pricing change: https://www.insightdiy.co.uk/news/bq-updates-tradepoint-discount-structure/6430.htm
- Tauri capabilities (remote URLs have no IPC unless granted): https://v2.tauri.app/reference/acl/capability/ ; multi-webview (unstable): https://v2.tauri.app/reference/javascript/api/namespacewebview
