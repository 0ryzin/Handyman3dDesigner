# Research: Retailer Product Data: Retailer-by-Retailer Findings and Compliant Acquisition Strategy

**Revision 3 (2026-12-09).** The owner asked for each retailer to be investigated separately before retailer acquisition is implemented, **without assuming that ordinary browsing permits commercial extraction, storage or reuse of product information**. Affiliate approval, private APIs and retailer cooperation are not prerequisites.

> **Not legal advice.** This is a reading of publicly available terms and `robots.txt` files on 2026-12-09, to inform design. Terms change, and some sections could not be retrieved in full. A short review by a solicitor is recommended **before** any assisted capture is enabled (see §5).

## 1. Summary

All four retailers' website terms **restrict copying or storing their website content without permission**. The wording and strictness differ. Individual facts (a price, a dimension, a product code) are not copyright works in themselves, but website terms are a contract, and UK database right can protect systematic extraction. The compliant strategy therefore:

- prefers **the business's own records** and **manufacturer and licensed sources**;
- treats **user-driven manual entry** as the default way to add retailer products;
- makes **assisted (automatic) capture** a per-retailer policy that is **off by default**, to be enabled only when the owner accepts the documented risk.

## 2. Retailer-by-retailer findings

### 2.1 B&Q (diy.com)

| Topic | Finding | Source |
|---|---|---|
| Website content and use | Site material is owned by or licensed to B&Q; use is limited to personal use; copying, distribution and commercial exploitation are prohibited | diy.com Terms (Digital Services, cl. 3) |
| Linking | Linking to any page from another site requires prior written consent | cl. 7 |
| Automated access | No explicit robots or scraping clause found in the reviewed portion; interference with the service is prohibited | cl. 1–2 |
| `robots.txt` | Disallows search pages and query URLs, facets, filters, menus, reviews, basket, checkout and account pages for all crawlers; product pages are not disallowed | diy.com/robots.txt |
| Structured data | Product pages are reported (by a third-party data vendor) to carry schema.org Product JSON-LD with GTIN/EAN and specifications; our own fetch saw a 13-digit product code, price and a dimensions table | Third-party report; own fetch |
| Prices | Public consumer prices (inc-VAT). TradePoint is B&Q's trade scheme, with spend-based loyalty discounts (5% or 10%) | diy.com/corporate/tradepoint |
| Images, descriptions | B&Q material: no reuse | cl. 3 |
| 3D models | None offered for reuse | – |
| Trade account data | TradePoint account and order history are the business's own records | – |
| **Assessment** | **Manual entry of facts:** low risk. **Assisted capture:** moderate risk because of the "personal use / no copying" wording; owner decision. **Images, descriptions, bulk or automated extraction:** not permitted | |

### 2.2 Wickes (wickes.co.uk)

| Topic | Finding | Source |
|---|---|---|
| Website content and use | Copyright in all website design, text, graphics **and their selection and arrangement** belongs to Wickes, its affiliates and suppliers. Extracts may be downloaded and printed to keep a copy or for administrative purposes, provided material isn't modified, the copyright notice is retained, and (text truncated in our retrieval) it is not used commercially | Wickes terms of website use, "Copyright and trademarks" |
| Automated access | Not determined: the "Accessing our website" section text could not be retrieved; robots.txt could not be read during research | – |
| Prices | Public consumer prices (inc-VAT). TradePro installer discount 15% (not on delivery charges) | Wickes TradePro T&Cs |
| Images, descriptions, models | Wickes copyright: no reuse | – |
| **Assessment** | **Manual entry of facts:** low risk. **Assisted capture:** moderate risk; verify the full terms text and robots.txt before enabling. **Images, descriptions, automation:** not permitted | |

### 2.3 IKEA (ikea.com/gb)

| Topic | Finding | Source |
|---|---|---|
| Website content and use | Content (text, descriptions, images) belongs to IKEA. Extracts may be downloaded and printed for personal use. Any use beyond personal use requires IKEA's permission. Content may not be copied into or **stored in any other website or retrieval system** | IKEA UK Terms of Use, "Copyright" |
| Data collection | Prohibits collecting data from the site other than in accordance with the terms; scope unclear | "What you cannot do", item 9 |
| `robots.txt` | Blocks search result URLs and filter, sort and price parameters; product pages not blocked | ikea.com/robots.txt |
| 3D models | IKEA serves GLB models for in-page 3D views; IKEA's terms still apply; community downloaders describe them for personal planning only | Third-party articles |
| Other country sites | Some IKEA country terms explicitly ban data mining, robots and extraction tools | IKEA India terms (example) |
| **Assessment** | **Strictest wording** ("stored in any retrieval system"; data-collection clause). **Manual entry of facts:** low to moderate risk. **Assisted capture:** keep **off**. **Images, descriptions, 3D models, automation:** not permitted | |

### 2.4 Howdens (howdens.com)

| Topic | Finding | Source |
|---|---|---|
| Selling model | **Trade-only.** A trade account is required to buy; confidential trade prices are visible online to account holders | Howdens trade account pages |
| Website content and use | Content belongs to Howden Joinery Ltd, its licensors or suppliers; **copying, modifying, storing or distributing Website material is prohibited without consent**. App content may be displayed for personal use or **internal business purposes**; no downloading, printing or electronic copies of app content | Howdens Website & App Terms |
| Linking | Links only to the home page; deep links not permitted; no framing | "Linking to our website" |
| Account | User ID, password and security information must be kept confidential | "Your account and password" |
| Prices | Quoted prices exclude VAT and are valid for 30 days (account terms) | Howdens trading terms |
| `robots.txt` | Blocks search, account and trade-application areas, many filters, the kitchen visualiser and `/new-products`; product pages are not generally blocked | howdens.com/robots.txt |
| **Assessment** | **Prices are not public.** The legitimate source is the business's **own Howdens quotes and invoices** (its own trading records), imported or entered. **Assisted capture from account pages:** keep **off** (storing prohibited without consent). **Deep links in documents:** off | |

## 3. Topic-by-topic summary

| Data | B&Q | Wickes | IKEA | Howdens | Recommended handling |
|---|---|---|---|---|---|
| Individual product capture (automatic) | Owner decision (moderate) | Owner decision after full terms check | **Off** | **Off** | Per-retailer policy switch; default off |
| Product facts, specs, codes, dimensions (entered by the user) | Low risk | Low risk | Low–moderate | Low (public product facts) | **Default:** assisted *manual* entry in the Retailer Browser |
| Prices and price history | Public prices, entered by the user; own purchase prices from receipts | Same | Same | **Own quotes and invoices only** | Prefer the business's own purchase records for history |
| Images and descriptions | No | No | No | No | Our renders; the business's own photos; licensed images only |
| 3D models | No | No | No (despite being served) | No | Our parametric models; manufacturer BIM/CAD libraries under their licences; CC0 or licensed generic models |
| Trade account data | TradePoint orders (own records) | TradePro (own records) | Business Network (own records) | Own quotes and invoices; credentials never stored by the app | Import own documents; account logins stay in the browser profile |
| Linking in customer documents | Consent required | Not determined | Not determined | Home page only | Off by default |
| Automated or background access | No | No | No | No | Not built |

## 4. Alternative legitimate data sources

| Source | What it provides | Terms (examples) |
|---|---|---|
| **The business's own purchase records** (receipts, order confirmations, trade invoices, supplier quotes) | Exact codes, descriptions as invoiced, **prices actually paid**, dates | The business's own records |
| **Manufacturer product data sheets and installation guides** (appliances, sinks, taps, sanitaryware, boards) | Dimensions, cut-outs, voids, service positions: the facts SmartFit needs | Facts entered by the user; documents themselves not redistributed |
| **Manufacturer BIM/CAD libraries** (for example BIMobject, CADENAS PARTcommunity, manufacturer BIM portals) | Manufacturer-authored 3D models of branded products | BIMobject provides BIM objects free of charge to users for their design software; CADENAS limits downloaded data to use in CAD and BIM designs; Saint-Gobain's BIM licence permits professional use. Imported by the user, licence recorded, never redistributed |
| **General model libraries** (for example SketchUp 3D Warehouse) | Generic and branded furniture models | 3D Warehouse's terms FAQ allows models inside work-for-hire deliverables, but not transferred as stand-alone items |
| **CC0 libraries** (Poly Haven, ambientCG) | Materials, HDRIs, generic models | CC0, unrestricted |
| **Our own parametric generators** | Cabinets, worktops, panels, wardrobes, doors and windows at exact sizes | Own |
| **Optional permitted feeds** (affiliate catalogues, supplier price lists) | Bulk product data under licence | Only if ever obtained; never required |

## 5. Practical compliant acquisition strategy

```mermaid
flowchart TB
  subgraph Always["Always available: no retailer content copied by the app"]
    A1["Import own records<br/>receipts · trade invoices · supplier quotes (CSV/XLSX/PDF-assisted)"]
    A2["Manufacturer data sheets & licensed BIM/CAD models<br/>(user-imported, licence recorded)"]
    A3["Assisted manual entry in Retailer Browser:<br/>live retailer page on the left,<br/>smart product form on the right;<br/>the user types or pastes facts they choose"]
  end
  subgraph Policy["Per-retailer policy: OFF by default"]
    P1["Assisted capture:<br/>app reads published structured data<br/>from the page on the user's click"]
  end
  subgraph Never["Not built"]
    N1["Bulk crawling · search harvesting · background automation ·<br/>image/description/model copying · CAPTCHA or access-control circumvention"]
  end
  Always --> CAT[("Our catalogue<br/>facts + source + rights + timestamps")]
  Policy -.->|"only if the owner enables per retailer<br/>after reading the risk note / legal review"| CAT
```

1. **Default for all retailers: assisted manual entry.** The Retailer Browser shows the live retailer page beside a **smart product form**:
   - category templates ask only for the facts that matter (for example the sink form asks for bowl size, cut-out, minimum unit width and tap holes);
   - unit parsing understands "W 600 × D 560 × H 720 mm";
   - the URL and retailer are filled in automatically from the page being viewed (the address, not the content);
   - the 3D model and finish are suggested.

   The user reads the page and enters or pastes the facts. The app does **not** read the page content. This is equivalent to a tradesperson noting product details for a quote, and is the lowest-risk way to use retailer pages.
2. **Own records first for prices.** Importing receipts, order histories and trade invoices gives the most reliable price history (actual prices paid). It is the **only** route for Howdens prices.
3. **Assisted capture (optional, per retailer, default off).** When the owner enables it for a retailer, the app reads the structured data the retailer publishes on the product page the user is viewing, on the user's click only, facts only. **Recommended:** obtain a short solicitor's review of B&Q's and Wickes' terms before enabling; keep IKEA and Howdens off.
4. **Never:** bulk crawling, search harvesting, background or scheduled fetching, copying images, descriptions or 3D models, or any circumvention.
5. **Price freshness:** passive (prices re-entered or confirmed when the user revisits a page) and guided ("check these 12 products": opens each page in turn for the user to confirm). Every price shows its source and date.
6. **Documents:** no retailer images; clickable retailer links off by default; products identified by retailer name and product code.

### Impact on SmartMatch and SmartSave

Matching and optimisation work on whatever is in the catalogue. With the conservative default, **cross-retailer coverage grows as the business enters products and imports its own records**. Early savings recommendations will therefore cover fewer products than with assisted capture. This is the honest trade-off behind decision D2 in [open questions](open-questions.md). The SmartMatch "find alternatives" helper opens the user's own searches in the Retailer Browser, so candidates can be found and entered quickly.

## Sources

- B&Q Terms (Digital Services): https://www.diy.com/customer-support/terms-and-conditions ; robots.txt: https://www.diy.com/robots.txt ; TradePoint: https://www.diy.com/corporate/tradepoint
- diy.com page structure (third-party): https://apify.com/studio-amba/diy-com-scraper ; example page: https://www.diy.com/departments/dewalt-xr-18v-li-ion-brushed-cordless-combi-drill-1-x-2ah-dcd776d1t-gb/5035048741382_BQ.prd
- Wickes terms of website use: https://www.wickes.co.uk/terms-of-use ; TradePro: https://www.wickes.co.uk/trade/terms-conditions
- IKEA UK Terms of Use: https://www.ikea.com/gb/en/customer-service/terms-conditions/terms-of-use-pub8262e11a/ ; robots.txt: https://www.ikea.com/robots.txt ; example country terms: https://www.ikea.com/in/en/customer-service/terms-conditions/ikea-online-terms-and-conditions-pubdc62f660/ ; IKEA model downloading context: https://digitalproduction.com/2026/02/09/download-ikea-furniture-as-3d-models-minus-the-trolley/
- Howdens Website & App Terms: https://www.howdens.com/terms-and-conditions ; trade account: https://www.howdens.com/trade-customers/trade-account ; trading terms: https://www.howdens.com/-/media/campaigns/new_account_terms_and_conditions.pdf ; robots.txt: https://www.howdens.com/robots.txt
- UK database right: https://www.legislation.gov.uk/uksi/1997/3032/regulation/16?view=plain ; https://www.legislation.gov.uk/uksi/1997/3032/part/III?view=plain ; TDM exception: https://sheffield.ac.uk/library/research/text-and-data-mining-tdm/guidance-tdm-and-law
- BIMobject developer and user terms: https://business.bimobject.com/developer-agreement ; CADENAS terms: https://cadenas.de/en/legal/partcommunity-b2b/terms-of-use ; Saint-Gobain BIM licence: https://bimlibrary.saint-gobain.com/en/south%20africa/licence ; 3D Warehouse FAQ: https://help.sketchup.com/en/3d-warehouse/3d-warehouse-terms-use-faq
- Poly Haven licence: https://polyhaven.com/license
