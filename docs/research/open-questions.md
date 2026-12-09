# Decisions, Open Questions and Items Needing Verification

**Revision 2 (2026-12-09).** Optional business information, VAT values, branding assets and retailer applications are **not** blockers. They are settings or assets that can be supplied whenever ready.

## A. Decisions that genuinely need the owner's approval

| # | Decision | Needed before | Recommendation |
|---|---|---|---|
| D1 | **Approve the revised architecture and roadmap, including the Milestone 1 scope** ([11 §M1](../architecture/11-roadmap.md#m1--foundations-and-architecture-proof-the-first-implementation-milestone)) | Starting any implementation | Approve |
| D2 | **Retailer capture policy:** accept user-initiated capture of *facts* (name, code, dimensions, specs, price, availability, URL) from retailer product pages for private business use, given B&Q's "personal use / no copying" terms wording ([research](retailer-data-access.md)) | M4 (not needed for M1) | Accept, with facts only, no photos or descriptions, user-initiated |
| D3 | **Unattended background price refresh:** build it or not | M4 (not needed for M1) | **Do not build.** Use passive and guided refresh |
| D4 | **Clickable retailer links in customer documents** | M5 | Off by default (B&Q requires consent for linking); product codes and "available from B&Q" text instead |
| D5 | **Merge PR #1** (documentation) into `main` | Before M1 work branches off | Merge after reviewing this revision |

## B. Owner actions (recommended, quick)

| # | Action | Why |
|---|---|---|
| A1 | Make the repository **private** (GitHub → Settings → General → Danger Zone) | It was still public at 2026-12-09 18:15 |
| A2 | Enable **branch protection** on `main` (require PR + approval + CI) | Enforces "no direct pushes to main" |
| A3 | Borrow or identify an **office laptop** (Iris Xe / Radeon integrated) for Milestone 1 performance checks | Validates the minimum spec |

## C. Not blockers: supply when ready

| Item | Where it goes | Default until then |
|---|---|---|
| VAT on/off and rate | Settings → Business → VAT | Off; UK standard rate pre-filled when switched on |
| Business name, address, contact details, terms, validity days | Settings → Business profile | Blank fields are omitted from documents |
| Final logo (designed by your dad) | Settings → Branding (and `branding.toml` for the app icon) | Placeholder wordmark "Handyman 3D Designer" |
| Labour rates, markups, delivery rules, retailer discounts (for example TradePoint, TradePro) | Settings → Pricing / Retailers | None assumed |
| Howdens trade account use | Retailer Browser login or price import | Howdens prices shown as "unknown" |
| Room priority after kitchens | Roadmap M10 ordering | Bathrooms first |
| Units | Settings | Millimetres |
| Code signing | Release pipeline | Unsigned internal builds until wider distribution |

## D. Technical items to verify in Milestone 1

| # | Item | Status |
|---|---|---|
| T1 | Design Mode frame times on the RTX 4060 PC and an Iris Xe / Radeon integrated laptop | Unmeasured |
| T2 | WebGPU availability in the stable WebView2 runtime | Documented for Edge; unverified in Tauri |
| T3 | UI ↔ core drag latency with binary IPC | Unmeasured; WASM contingency defined |
| T4 | Cycles C++ API worker built on Windows; CPU and OptiX (RTX 4060) render times | Unbuilt |
| T5 | PDFium rendering to printer DC: fidelity, speed, true scale on a real printer and Microsoft Print to PDF | Untested |
| T6 | Typst generation time for an A3 drawing sheet (and later quotes) | Unmeasured |
| T7 | three.js ↔ Cycles material and tone-mapping parity | Untested |
| T8 | GitHub Actions minutes and LFS allowance for the repository's plan | Owner to check |

## E. Items to verify later

| # | Item | Milestone |
|---|---|---|
| R1 | diy.com product pages expose schema.org Product JSON-LD with GTIN and specs (third-party report) | M4 |
| R2 | Tauri Retailer Browser: separate window versus in-window child webview (unstable API) | M4 |
| R3 | Structured data on Wickes and IKEA product pages; full text of their website terms | M6 |
| R4 | Howdens: what the logged-in account pages expose (prices for which categories) | M6 |
