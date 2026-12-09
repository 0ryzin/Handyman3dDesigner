# ADR-0012: Business branding and details are configuration, not code

- **Status:** Proposed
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
- **Placeholders:** neutral placeholder branding until real logo and brand assets are supplied.
