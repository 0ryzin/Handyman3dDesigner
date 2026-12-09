# ADR-0009: Native Windows printing through PDFium and the Win32 print APIs

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

Users must print directly from the app with:

- printer selection and preview;
- copies and page ranges;
- A4, A3 and other paper sizes, and orientation;
- colour or black-and-white;
- single documents or a whole package;
- drawings at true scale.

Browser printing is explicitly not sufficient.

## Decision

- **Documents:** we generate our own PDFs (ADR-0008).
- **Capabilities:** `EnumPrinters` and `DeviceCapabilities` (via the `windows` crate) provide printer lists and capabilities.
- **Settings:** we build a DEVMODE with `DocumentProperties` (paper, orientation, colour, copies, collate, duplex).
- **Job:** we create a printer device context and, for each selected page, render the PDF page with **PDFium** (BSD-style licence; Rust bindings `pdfium-render`) onto the printer DC.
- **Preview:** uses the same PDFium raster path, so the preview matches the print.
- **Execution:** printing runs on a background thread.
- **Fallback:** a standard Windows print dialog (`PrintDlgEx`).

## Alternatives

- **WebView2 `PrintAsync` with `CoreWebView2PrintSettings`:** it does expose printer name, copies, page ranges, colour, duplex and media size. However, it prints *web content*, so scale fidelity depends on the HTML/CSS layout engine and runtime version. It remains a possible secondary path for simple HTML views.
- **Browser `window.print()`:** insufficient control.
- **Shell-executing a PDF reader's print verb:** depends on third-party software; no control.

## Consequences

- Windows is moving to IPP class drivers and "protected print mode". Microsoft is ending servicing of legacy third-party drivers through Windows Update by 2027, and existing printers keep working. Our use of standard print APIs covers both driver models. The test matrix must include an IPP-class printer.
