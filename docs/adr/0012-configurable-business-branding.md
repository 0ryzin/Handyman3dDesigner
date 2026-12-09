# ADR-0012: Business branding and details are configuration, not code

- **Status:** Proposed. Updated 2026-12-09 with the product name and placeholder palette.
- **Date:** 2026-12-09

## Context

The application carries the family business's branding:

- application name and interface;
- dashboard and visual identity;
- customer-facing documents.

Branding must still be configurable rather than hard-coded, and other businesses may use the app in future.

## Decision

- A **BusinessProfile** record holds:
  - trading and legal names, logo(s), colours and typography (brand tokens);
  - address and contact details, VAT and company numbers;
  - terms, quote validity, labour rates and document template choices.
- The **UI theme** is generated from brand tokens at runtime: colours, logo in the shell and dashboard, splash screen.
- **Templates:** all documents read the profile; issued documents snapshot it.
- **Build-time identity:** the product name, icon and installer branding are build-time configuration in one file (`branding.toml`). Our family brand is the default; another business's build changes the file, not the code.
- **Schema:** allows several profiles; the UI exposes one until needed.
- **Placeholders:** placeholder branding until real logo and brand assets are supplied. **Nothing waits for them.**

## Update (2026-12-09): product name and placeholder palette

- **Application name:** **Handyman 3D Designer** (`productName` in `branding.toml`).
- **Logo:** a placeholder wordmark until your dad's final logo is supplied. The logo is an asset referenced by the business profile and the build branding, so dropping it in later changes no code.
- **Placeholder palette** (design tokens; contrast checked against WCAG 2.x):

| Token | Value | Use | Contrast notes |
|---|---|---|---|
| `bg.base` | `#090F1C` (near-black navy) | App background | – |
| `bg.panel` | `#18233A` (slate navy) | Secondary panels, sidebars | – |
| `bg.panel-raised` | `#22304A` | Cards, popovers | – |
| `text.primary` | `#E8ECE6` (soft off-white) | Body text | 16.0:1 on base, 13.1:1 on panel |
| `text.muted` | `#9AA6B8` | Secondary text | 7.8:1 on base, 6.4:1 on panel |
| `accent` | `#568F72` (muted green) | Buttons, selection, focus, highlights | 5.1:1 on base. **Only 4.2:1 on panels**, so use `accent.text` for green text on panels |
| `accent.text` | `#7DB898` | Green text/links on panels | 6.9:1 on panel |
| `accent.on` | `#090F1C` | Text on green buttons | 5.1:1. Off-white on green is only 3.2:1, so avoid it for button labels |

- **Customer-facing documents** (quotes, drawings, presentations) use a **light print theme** (dark text on white, green accents, navy headings) for legibility and ink economy. They take the business's details and logo from the business profile, which can be left blank until filled in.
