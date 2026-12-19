# ADR-0008: Drawings come from a single Drawing IR; paginated documents are generated with embedded Typst

- **Status:** Proposed
- **Date:** 2026-12-09

## Decision

1. A **Drawing IR** (units-true vector primitives, semantic layers, parametric dimensions, line weights in paper-mm) is produced by Rust from the derived geometry. It feeds the 2D editor canvas, PDF, print and DXF (via the MIT-licensed `dxf` crate).
2. **Paginated documents** (quotes, presentations, drawing sheets, cutting documents) are produced by the **Typst** compiler embedded as a Rust library (Apache 2.0). Templates are versioned text files with brand variables, and drawings are embedded as exact-size vector graphics.

## Reasons

- One source for screen, PDF, print and DXF guarantees consistency.
- Typst gives professional typography and pagination with deterministic, testable output and no external dependencies.

## Alternatives

- **HTML + WebView2 `PrintToPdf`:** less control over pagination; output varies with runtime updates.
- **Hand-drawn PDFs with a low-level library (krilla, printpdf):** full control but much more layout code. krilla remains an option for special cases such as cutting labels.
- **LaTeX:** heavy external install.

## Consequences

Typst is pre-1.0. Pin its version and keep snapshot tests for templates.
