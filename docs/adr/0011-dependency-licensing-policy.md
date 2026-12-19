# ADR-0011: Shipped binaries use permissively licensed dependencies only

- **Status:** Proposed
- **Date:** 2026-12-09

## Decision

- **Allowed in shipped code:** MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, Boost (BSL-1.0), Unicode, CC0 (assets), and MPL-2.0 (file-level copyleft, acceptable if unmodified or with changes published).
- **Not allowed** in shipped binaries without a new ADR: GPL, AGPL, LGPL (static linking issues), and any proprietary SDK with redistribution limits.
- **Enforcement:** `cargo deny check licenses` and an npm licence checker in CI.
- **Assets:** every asset is recorded in `ASSETS.md` with its source and licence.

## Key confirmations

| Component | Licence |
|---|---|
| Cycles | Apache 2.0 (not Blender's GPL) |
| Open Image Denoise | Apache 2.0 |
| Manifold | Apache 2.0 |
| Clipper2 | Boost |
| three.js and three-gpu-pathtracer | MIT |
| Typst | Apache 2.0 |
| PDFium | BSD-style |
| rusqlite | MIT |
| `dxf` crate | MIT |
| HiGHS (optimisation solver) and `good_lp` | MIT |
| Poly Haven assets | CC0 |

## Reason

This keeps every option open: private use now, and sale or distribution to other businesses later, without relicensing or rewriting.
