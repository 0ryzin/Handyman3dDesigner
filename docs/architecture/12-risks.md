# 12 · Major Technical Risks and Proposed Solutions

Likelihood and impact are rated High, Medium or Low. Each risk has an owner milestone, where it is first tackled.

| # | Risk | L | I | Mitigation | Fallback | Milestone |
|---|---|---|---|---|---|---|
| R1 | **Unrestricted room geometry is fragile.** Angled joins, slopes and features produce gaps, overlaps or crashes | H | H | Wall-graph model; Clipper2 and Manifold (built for robustness); integer µm storage; property-based tests; staged delivery G1–G4 | Restrict an unsupported case with a clear message rather than produce wrong geometry | M2–M9 |
| R2 | **Finishes and dimensions detach when geometry changes** (topological naming) | M | H | Semantic surface IDs from day one ([05 §4](05-room-geometry.md#stable-surface-identity-the-topological-naming-problem)) | Re-binding heuristic + user prompt | M3 |
| R3 | **Design Mode looks poor or runs slowly on office laptops** | M | H | Quality tiers; KTX2 textures; LODs; instancing; dynamic resolution; baked product AO; measured in M1 on real integrated GPUs | Lower default tier; static "beauty" view refinement when the camera stops | M1, M3 |
| R4 | **UI ↔ core latency during drags** (IPC round trips) | M | M | Binary IPC channels; provisional commands; incremental rebuild; measured in M1 | Compile the same Rust crates to WebAssembly for in-UI previews | M1, M2 |
| R5 | **Cycles is hard to build and ship on Windows** (dependencies, CUDA/OptiX/HIP kernels, size) | M | H | Use Blender's precompiled libraries for Cycles builds; CI build in M1; split GPU kernels into an optional pack; isolate in a worker process | Ship CPU-only Cycles first; Quick Render remains available; evaluate alternative renderers (see research) | M1, M6 |
| R6 | **New GPUs unsupported until Cycles is updated** (seen in Rhino with new RTX laptop GPUs) | M | M | Track Cycles releases; automatic CPU fallback; update cadence budgeted | CPU rendering always works | M6+ |
| R7 | **"Render doesn't look like the design"**: material mismatch between three.js and Cycles | M | M | One material model; same tone mapping; golden calibration scene tested in CI | Per-material correction factors | M6 |
| R8 | **WebView2 evergreen update breaks something** | L | M | Minimum-runtime check; feature detection; nightly test against Edge Beta; avoid experimental APIs | WebView2 fixed-version runtime for a release (larger installer); Electron as shell (contained port) | Ongoing |
| R9 | **Printing differences between drivers / scale errors** | M | H | Own PDF; PDFium → printer DC; printable-area offsets; calibration page; printer test matrix incl. IPP class driver | "Print via Windows dialog" fallback; PDF export for printing elsewhere | M1, M5 |
| R10 | **No legitimate retailer data access** (B&Q or others decline or restrict) | H | M | App is complete with manual and CSV pricing; apply early; adapters isolated | Business-maintained price lists; supplier PDFs/price lists imported | M8 |
| R11 | **Retailer terms forbid the intended use of feed data** (affiliate feeds are for promotion) | M | M | Read and confirm terms in writing before building an adapter; record permission in `docs/research` | Use the feed only for product discovery with links; manual prices | M8 |
| R12 | **SmartCut produces poor plans or takes too long** | M | M | Anytime algorithm; benchmark suite; staged improvements; user can lock or edit plans | Simple first-fit plan always available instantly | M7 |
| R13 | **Scope creep across many room types** | H | H | One engine; room types are content + rule sets; milestone gates with your approval | Defer lower-priority rooms to post-1.0 | All |
| R14 | **Typst is pre-1.0; template breakage on upgrade** | M | L | Pin version; template snapshot tests; upgrade deliberately | Keep the older version until templates are migrated | M5+ |
| R15 | **Large projects exhaust memory on 8 GB laptops** | M | M | Asset reference counting; texture caps per tier; streaming; memory budget tests | Lower tier; unload non-visible rooms | M3, M10 |
| R16 | **Licence contamination** (GPL code accidentally linked) | L | H | `cargo deny` and npm licence checks in CI; ADR-0011 policy; asset licence manifest | Replace dependency | M0+ |
| R17 | **Data loss** (crash, power cut, corrupted file) | L | H | Journaled SQLite project files; WAL; autosave per command; rolling backups; restore tests | Recover from last snapshot + journal | M0 |
| R18 | **Professional liability**: users treat clearance and fit warnings as regulatory approval | M | M | Clear wording in UI and documents that checks are guidance; editable rule sets; manufacturer data precedence | – | M4 |
| R19 | **Single-developer bus factor** | M | H | Everything in the repo: ADRs, milestone reports, tests, reproducible builds | – | All |
