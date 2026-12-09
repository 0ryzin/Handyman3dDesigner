# Open Questions and Items Needing Further Investigation

## Decisions needed from the owner

| # | Question | Why it matters | Default if unanswered |
|---|---|---|---|
| Q1 | Approve the proposed stack and architecture, or request changes? | Gate for implementation | No implementation starts |
| Q2 | Is the business VAT-registered? (UK registration threshold: £90,000 taxable turnover, unchanged for 2026/27) | Quote defaults and layout | Support both; default to "not registered" with a clear setting |
| Q3 | Working product name, logo files, brand colours and fonts | Branding (ADR-0012) | Neutral placeholders |
| Q4 | Apply to the B&Q (impact.com) and Wickes (Awin) affiliate programmes, and ask Howdens about trade price exports? | Retailer adapters depend on it | Manual and CSV pricing only |
| Q5 | Which rooms matter most after kitchens: bathrooms/en-suites, or fitted bedrooms? | M9 ordering | Bathrooms first |
| Q6 | Measurement units preference: mm only, or also feet and inches? | UI defaults | mm, with an imperial option |
| Q7 | Is a low-spec office laptop available for regular testing? | Validates the minimum spec | Borrow one per milestone |
| Q8 | Should the GitHub `main` branch protection be set up now (owner action)? | Enforces "no direct pushes" | Recommended |
| Q9 | Code signing: wait until wider distribution, or sign from the first family build? | Cost and setup time | Unsigned internal builds until v0.5 |

## Technical items to verify in Milestone 1 (spikes)

| # | Item | Current status |
|---|---|---|
| T1 | Design Mode frame times on Intel UHD/Iris Xe and AMD integrated GPUs | Unmeasured |
| T2 | WebGPU availability in the installed stable WebView2 runtime | Documented for Edge; unverified in Tauri's WebView2 |
| T3 | UI ↔ core drag latency with binary IPC | Unmeasured; WASM contingency defined |
| T4 | Cycles C++ API build on Windows with Blender precompiled libraries; CPU and OptiX timings | Unbuilt |
| T5 | PDFium rendering to printer DC: vector fidelity, speed, true scale on real drivers including an IPP class driver | Untested |
| T6 | Typst generation time for multi-page branded quotes and A3 drawing sheets | Unmeasured |
| T7 | three.js ↔ Cycles material and tone-mapping parity | Untested |
| T8 | GitHub Actions minutes and LFS allowance for the private repo plan | Owner to check |

## Retailer items (external)

| # | Item |
|---|---|
| R1 | Does B&Q publish a product catalogue to Impact partners? What fields (dimensions? specs? stock?)? |
| R2 | Do the affiliate terms (B&Q, Wickes) permit use of feed data inside a private quoting tool shown to customers? |
| R3 | Can Howdens trade prices be exported for the account holder's own use? |
| R4 | Is the "Placera" IKEA data API official, and under what terms? |
