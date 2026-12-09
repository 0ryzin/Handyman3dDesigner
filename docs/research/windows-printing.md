# Research: Windows-Native Printing

## Requirements recap

- Print from inside the app, with no save-and-find-the-file step.
- Printer selection, preview, copies, page ranges, A4/A3 and other sizes, portrait/landscape, colour/mono.
- Individual documents and complete project packages.
- PDF export.
- Drawings must print to scale.

## Options evaluated

| Option | Printer choice | Copies | Page ranges | Paper size | Orientation | Colour | Duplex | True-scale drawings | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Browser `window.print()` | Dialog only | Dialog | Dialog | Dialog | Dialog | Dialog | Dialog | Unreliable | No programmatic control. Rejected |
| **WebView2 `PrintAsync` + `CoreWebView2PrintSettings`** | Yes (`PrinterName`) | Yes (1–999) | Yes (`PageRanges`) | Yes (`MediaSize`, page width and height) | Yes | Yes (`ColorMode`) | Yes | Depends on HTML layout and engine | Viable secondary path for HTML views. Also `PrintToPdf` and `ShowPrintUI` |
| **Our PDF + PDFium → printer DC (Win32)** | Yes (`EnumPrinters`) | Yes (DEVMODE or app-side) | Yes (we choose pages) | Yes (`DeviceCapabilities`, DEVMODE) | Yes | Yes (DEVMODE `dmColor`) | Yes where supported | **Yes**: we control page geometry and read printable-area offsets | **Chosen** |
| Shell "print" verb on the PDF | Default reader's dialog | – | – | – | – | – | – | Reader-dependent | Requires third-party software. Rejected |

## Implementation notes

- **Common dialogs:** `PrintDlgEx` shows the standard Print property sheet and returns a DEVMODE and DC. To get correct copies and collate values, set `PD_RETURNDC` and `PD_USEDEVMODECOPIESANDCOLLATE`. We use our own dialog and keep `PrintDlgEx` as a fallback.
- **Settings:** `DocumentProperties` must be used to size and fill a DEVMODE correctly, because of the driver-private section, before changing orientation, duplex and so on.
- **Spooler calls:** `StartDocPrinter` and related calls can be slow, so they must not run on the UI thread. Windows notes that a spooled page above roughly 350 MB can fail silently. We downsample large raster content to device resolution.
- **Rendering:** PDFium is Chromium's PDF engine, BSD-style licensed. The Rust bindings (`pdfium-render`) bind to a bundled PDFium library at runtime. Pre-built binaries are available (bblanchon/pdfium-binaries). Rendering to a Windows device context uses PDFium's Win32 rendering path, which must be confirmed in the M1 spike, along with the vector-versus-raster output quality on real drivers.

## Windows print platform changes (important for longevity)

- Microsoft's modern print platform prefers its IPP class driver, which works with Mopria-certified printers.
- Windows protected print mode (Windows 11 24H2) restricts printing to Microsoft's class drivers.
- Microsoft's published plan ends servicing of legacy v3/v4 third-party drivers through Windows Update:
  - Windows prefers the inbox IPP class driver from 2026;
  - from 2027 only security fixes are allowed for third-party drivers.
- Existing drivers continue to install and work.
- Our use of the standard GDI/print-spooler APIs works with both. Test on at least one printer using the IPP class driver.

## Sources

- WebView2 printing: https://learn.microsoft.com/zh-cn/microsoft-edge/webview2/how-to/print ; settings: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2printsettings ; `PrintAsync`: https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.printasync
- `PrintDlgEx` / PRINTDLG: https://learn.microsoft.com/en-gb/windows/win32/dlgbox/print-dialog-box ; https://learn.microsoft.com/en-us/windows/win32/api/commdlg/ns-commdlg-printdlga
- DocumentProperties: https://learn.microsoft.com/en-us/troubleshoot/windows/win32/modify-printer-settings-documentproperties
- StartDocPrinter: https://learn.microsoft.com/windows/win32/printdocs/startdocprinter
- pdfium-render: https://docs.rs/pdfium-render
- Modern print platform: https://learn.microsoft.com/windows/modern-print/modern-print-platform ; end of servicing plan: https://learn.microsoft.com/en-us/windows-hardware/drivers/print/end-of-servicing-plan-for-third-party-printer-drivers-on-windows
