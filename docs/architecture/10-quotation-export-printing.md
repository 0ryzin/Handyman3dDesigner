# 10 · Quotation, Export and Printing Architecture

> Printing evidence: [research/windows-printing.md](../research/windows-printing.md). Decisions: [ADR-0008](../adr/0008-documents-typst-and-drawing-ir.md), [ADR-0009](../adr/0009-native-windows-printing.md).

## 1. The Export Centre

Every project has an **Export Centre**: one screen where all customer-facing and workshop documents are previewed, generated, exported and printed. It has four independent sections. Each can be viewed, exported or printed on its own, or combined into a complete package.

| Section | Documents | Main sources |
|---|---|---|
| **A. Design presentation** | Cover page; render gallery (multiple cameras); variant comparison; product and material schedule with images; mood/finish board | Render outputs, Scene Description, catalogue, SmartMaterials |
| **B. Customer quotation** | Branded quotation: business and customer details, project details, line items (names, codes, images where appropriate, quantities, unit prices), materials and accessories, labour and installation, delivery, subtotals, VAT where applicable, total, date, validity, terms, acceptance block | SmartQuote, business profile, customer record |
| **C. Technical drawings** | Floor plan, wall elevations, installation/setting-out plan, worktop plan, services plan, lighting plan; dimensioned, scaled, titled | Drawing IR |
| **D. Materials and cutting** | Product list / order list per supplier; material requirements; SmartCut cutting diagrams; board quantities; offcut list (reused and created); estimated waste; part labels | SmartCut, SmartMaterials, BOM |

## 2. Document generation pipeline

```mermaid
flowchart LR
  subgraph Data
    Q[Quote model]
    IR[Drawing IR]
    R[Render images]
    C[Cut plans]
    B[Business profile<br/>+ brand tokens]
  end
  Data --> T["Typst templates<br/>(versioned, brandable)"]
  IR --> SVG["Exact-scale vector<br/>(SVG/PDF fragments in mm)"]
  SVG --> T
  T --> TY["Typst compiler<br/>(embedded Rust library)"]
  TY --> PDF[(PDF document)]
  PDF --> Prev["Preview<br/>(PDFium raster)"]
  PDF --> Print["Print<br/>(PDFium → Windows printer DC)"]
  PDF --> Save["Save / email-ready file"]
  IR --> DXF["DXF export<br/>(for CAD users / worktop templaters)"]
```

### Why Typst

- A modern typesetting engine, usable as an embedded Rust library (no external process or install), Apache 2.0 licensed.
- Produces high-quality typography, tables that break across pages, headers and footers, and page numbering: everything quotations and presentations need.
- Templates are text files: easy to version, diff, test and rebrand. A business-brand "theme" (fonts, colours, logo position) is a set of variables.
- Fast enough for live preview of most documents (to be measured in Milestone 1).

**Alternatives considered:**

- generating HTML and using WebView2 `PrintToPdf`: less control over pagination and less deterministic;
- low-level PDF drawing for everything: too much layout work.

Drawings are embedded as **vector graphics at exact physical size**, so 1:20 means 1:20.

### Document determinism

A generated document records:

- template version;
- data snapshot (quote revision, design hash, price points used);
- app version.

Re-printing an issued quote produces the identical document, even after prices or the business branding have changed. Issued quotes are stored as PDFs inside the project, as well as being re-creatable.

## 3. Quotation model

| Element | Detail |
|---|---|
| Numbering | Gap-free series with prefix (for example `Q-2026-0042`), revisions (`Rev B`) |
| Header | Business branding (logo, colours, details, VAT number if VAT is on); customer and site address; project title; date; validity (default from business profile, for example 30 days). All business fields are optional; empty fields are simply omitted, so quotes work before the profile is complete |
| Sections | Products; Materials & accessories; Labour; Installation; Delivery; Other charges; Optional extras (not in total); Exclusions |
| Lines | Description, retailer and code, image (optional per line or section; only assets with export rights, such as our rendered thumbnails or the business's own photos, never retailer photos), quantity, unit, unit price, line total, VAT rate |
| Totals | Subtotal per section, discount, net total, VAT breakdown by rate, grand total |
| VAT | **Configurable in Settings, never hard-coded and never blocking.** VAT on/off; default rate (configurable, UK standard rate pre-filled when switched on); per-line rate override (for example zero-rated or reduced-rate items); prices entered ex- or inc-VAT; quote shows a VAT breakdown by rate when on and no VAT lines when off. The business confirms its own VAT treatment |
| Cost separation | Kept separate in the data model and on the quote: **product and supplier costs** (what the business pays, with retailer and price status, internal only), **customer prices** (after markup rules), **materials and accessories**, **labour**, **installation**, **delivery**, and **other charges** (waste removal, parking, and so on). Internal costs and margins are never printed on customer documents |
| Terms | Business's terms (Markdown in profile), deposit and payment schedule, acceptance signature block |
| Status | Draft → Issued → Accepted / Declined / Expired; issued quotes are locked (new revision to change) |
| Output | PDF (primary); CSV/XLSX of lines (for accounts) |

## 4. Technical drawing output

- **Paper sizes:** A4, A3 (default for drawings), A2, A1, Letter; portrait and landscape.
- **Scales:** **user-selectable, any 1:N**. Common presets (1:10, 1:20, 1:25, 1:50, 1:100) are offered, and a custom value can be typed (for example 1:30). "Fit to sheet" is also available, labelled "NOT TO SCALE" on the sheet.
- **Fit check:** before printing or exporting, the drawing extent at the chosen scale is compared with the printable area of the chosen paper and orientation. If it does not fit, the preview shows the overflow and offers to:
  - choose the largest preset scale that fits;
  - change paper size or orientation;
  - split across pages (tiled with alignment marks; later milestone);
  - print "not to scale".
- **Custom settings where practical:** custom paper sizes (width × height), margins, line-weight scaling, colour or black-and-white drawings, which layers to show (for example hide products), and title-block fields.
- **Sheets:** title block from the business profile (logo, project, drawing title, number, revision, scale, date, drawn by), scale bar, north point, notes.
- **Line weights** in physical mm; hatching for cut walls; layer visibility per sheet.
- **DXF export** of plans and elevations for worktop templaters and other trades.

## 5. Built-in printing system

### 5.1 User experience

The user presses **Print** anywhere: a document, a section, or the whole project package. An in-app print centre opens with:

| Feature | Implementation |
|---|---|
| Installed printer selection | Enumerated from Windows (EnumPrinters), with default printer preselected and status shown |
| Print preview | The actual PDF pages rasterised by PDFium at screen resolution, showing exactly what will print, with the printer's printable-area margins overlaid |
| Copies, collate | Passed through the printer's DEVMODE (`dmCopies`, `dmCollate`) where the driver supports it; otherwise we send repeated pages ourselves |
| Page ranges | Parsed in-app ("1-3, 5"); applied by sending only those pages |
| Paper size: A4, A3, others | Populated from DeviceCapabilities for the selected printer (only sizes it supports); drawing sheets default to their designed size |
| Portrait / landscape | Per document, auto from content; overridable |
| Colour / black-and-white | DEVMODE `dmColor`; additionally a **"drawings in pure black"** option that renders drawings without greys or colours for crisp trade prints |
| Duplex | Where supported by the printer |
| Scale guarantee | Drawings print at **100% / actual size**, never silently "shrink to fit". If the drawing does not fit the selected paper or printable area, the user is told and offered: choose larger paper, choose another scale, or print "not to scale" |
| Individual documents or the complete project package | The package is assembled as one job with per-section paper settings (for example A4 portrait quote + A3 landscape drawings) where the printer supports per-page settings; otherwise as consecutive jobs |
| "More printer settings…" | Opens the driver's own properties dialog (DocumentProperties) for printer-specific features (trays, finishing), storing the result per printer |

### 5.2 Technical path

```mermaid
sequenceDiagram
  participant UI as Print centre UI
  participant Core as print-win (Rust)
  participant P as PDFium
  participant W as Windows print system
  UI->>Core: list printers + capabilities
  Core->>W: EnumPrinters, DeviceCapabilities (paper sizes, colour, duplex, resolution)
  W-->>Core: capabilities
  UI->>Core: Print{document, printer, settings}
  Core->>W: OpenPrinter, DocumentProperties → DEVMODE (paper, orientation, colour, copies)
  Core->>W: CreateDC(printer, DEVMODE), StartDoc
  loop each selected page
    Core->>W: StartPage
    Core->>P: render PDF page to printer DC at device resolution (vector where possible)
    Core->>W: EndPage
  end
  Core->>W: EndDoc
  W-->>Core: job id / status
  Core-->>UI: progress + result
```

- Runs on a background thread, because Windows warns that spooler calls can block. The UI never freezes during printing.
- Printable-area offsets (physical margins) are read from the device context so that drawings stay at true scale on the paper.
- Very large raster content (4K renders on A3) is downsampled to printer resolution before sending, to stay well under spooler page-size limits.
- **Windows printing changes:** Microsoft is moving Windows to its built-in IPP class driver and "protected print mode", and ending servicing of legacy third-party printer drivers through Windows Update by 2027. Our path uses the standard Windows print APIs, which work with both legacy and IPP class drivers. The test matrix includes an IPP-driver printer and Microsoft Print to PDF.
- **Fallback:** "Print with Windows dialog" shows the standard PrintDlgEx property sheet for unusual cases.

### 5.3 PDF export

Every section and the full package can be saved as PDF (standard and PDF/A for archiving), with sensible file names (`Q-2026-0042 Rev B - Smith Kitchen.pdf`). Opening the folder or an email-ready copy is one click away.

## 6. Delivered early, not at the end

| Milestone | Printing and export capability |
|---|---|
| M1 (checkpoint M1c) | Print centre v0: printer selection, preview, copies, page ranges, A4/A3 and custom sizes, portrait/landscape, colour/mono; **floor plan with doors and windows at any user-selected scale**, with fit warnings; PDF export; true scale verified on a real printer |
| M2 | Wall elevations, installation and setting-out plans, door and window schedule, drawing sheets with title blocks, DXF |
| M5 | Full Export Centre v1: drawings + quotation, print centre with all listed options |
| M8 | Presentations with renders |
| M9 | Cutting and materials documents |
