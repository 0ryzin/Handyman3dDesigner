# Decisions, Open Questions and Items Needing Verification

**Revision 3 (2026-12-09).** Optional business information, VAT values, branding assets and retailer applications are **not** blockers. They are settings or assets that can be supplied whenever ready.

## A. Decisions that genuinely need the owner's approval

| # | Decision | Needed before | Recommendation |
|---|---|---|---|
| D1 | ✅ **Decided 2026-12-09: approved** (M1a only to start). **Approve revision 3:** universal room model, five creation methods, openings, 3D-first workspace, room-type packs, and the **revised Milestone 1** (M1a–M1e, 31–45 weeks) | Starting any implementation | Approve |
| D2 | ✅ **Decided: one main workstream; reconsider after M1a.** **Speed-up option for M1:** single stream (estimate as given), or two parallel streams (rendering and room work in parallel; about 15–25% faster; more review for you) | Start of M1 | Single stream for M1a, then decide with real velocity data |
| D3 | ✅ **Decided: automatic capture disabled for now; manual entry and permitted imports; no legal or retailer blockers.** **Retailer acquisition policy:** confirm the conservative default (assisted *manual* entry, own records first, no automatic capture), and whether to commission a short solicitor's review of B&Q and Wickes terms before any assisted capture is enabled | M4 (not needed for M1) | Confirm the default; decide on a legal review when M4 approaches |
| D4 | **Clickable retailer links in customer documents** | M5 | Off (B&Q needs consent for linking; Howdens allows home-page links only) |
| D5 | **Merge PR #1** (documentation) into `main` | Before M1 work branches off | Merge after reviewing this revision |

## B. Owner actions (recommended, quick)

| # | Action | Why |
|---|---|---|
| A1 | Make the repository **private** (GitHub → Settings → General → Danger Zone) | It was still public at 2026-12-09 18:15 |
| A2 | Enable **branch protection** on `main` (require PR + approval + CI) | Enforces "no direct pushes to main" |
| A3 | Borrow or identify an **office laptop** (Iris Xe / Radeon integrated) for Milestone 1 performance checks | Validates the minimum spec |
| A4 | Ask your dad to act as **first-time-user tester** for short sessions at M1a, M1b and M1d | The Guided Builder and 3D editing must work for someone who has never used design software |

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
| T9 | Room solver: correct results and clear explanations on over- and under-constrained fixtures | New code; M1a–M1b |
| T10 | Guided Builder and direct 3D editing usability with a first-time user | M1b, M1d |
| T11 | Opening cuts (analytic and Manifold) and real-time rebuild speed when dragging doors and windows | M1a–M1c |

## E. Items to verify later

| # | Item | Milestone |
|---|---|---|
| R1 | Only relevant if assisted capture is ever enabled: diy.com JSON-LD structure | M4+ |
| R2 | Tauri Retailer Browser: separate window versus in-window child webview (unstable API) | M4 |
| R3 | Full text of Wickes' "Accessing our website" section and robots.txt (could not be retrieved) | Before any Wickes capture |
| R4 | Howdens: what the logged-in account pages expose (prices for which categories) | M6 |
