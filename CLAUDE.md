# Instructions for Claude Code in this repository

Handyman 3D Designer: a Windows desktop app for interior room design (kitchens, bathrooms, bedrooms and other residential rooms) for a family handyman business. The user is not a CAD user. Read `docs/milestones/v0.1-plan.md` first; it is the current plan. Setup and verification steps are in `docs/DEVELOPMENT-WINDOWS.md`.

## Repository and Git rules (owner's instructions, non-negotiable)

- Work only in this existing repository, on branch **`dev/m1a`**. Never run `git init`, never create another repository.
- `main` is the stable branch. **Never push to or merge into `main`** without the owner's explicit approval.
- Do not delete or rename branches. Do not overwrite history (no force-push). Leave **pull request #1 alone** until the owner decides; do not open duplicate pull requests.
- Do not commit credentials, tokens or API keys. Do not commit `target/`, `node_modules/` or build output.
- Update existing documents rather than creating duplicates.
- Commit messages end with the attribution lines the session specifies.

## Honesty rules

- Do not claim anything is implemented unless it is implemented and tested. Do not leave visual placeholders presented as working features.
- A stage is not done because the code compiles; it is done when its acceptance criteria in `v0.1-plan.md` pass in an installable build. Record results in `docs/milestones/v0.1-report.md`, including known limitations.
- If access or permissions are insufficient, stop and say exactly what is missing.

## Product rules

- **Do not implement** CAPTCHA bypasses, access-control circumvention or aggressive scraping. Automatic retailer capture stays disabled. Do not assume retailer images, models or databases may be copied. Catalogue data comes from manual entry and permitted CSV/XLSX import.
- Units: millimetres stored, mm/cm/m displayed. Driving/derived/reference dimensions; conflicts explained in plain words.
- 2D and 3D edit the **same room model** through the same commands, with one undo history.
- Design Mode must never show vertices, wireframes, mesh edges, handles on unselected items, wall cross-sections or technical overlays; those belong to Advanced Mode or temporary selection. Doors are closed by default.
- VAT is configurable, never assumed. Labour is separate from materials.
- Branding: navy `#070C17` (darkened from `#090F1C` at the owner's request in v0.2), logo mark: house drawn as a floor plan, muted green `#568F72`, soft off-white, slate navy panels. Product name: Handyman 3D Designer.
- Must run acceptably on an ordinary office laptop (integrated graphics); quality settings adapt.
- B&Q planner screenshots are functional references only. Do not copy its interface, assets or wording.

## Existing code (reuse, do not rewrite)

Rust workspace in `crates/`: `h3d-units`, `h3d-room-model` (commands, undo/redo), `h3d-room-solver`, `h3d-room-authoring` (Basic Shapes), `h3d-openings`, `h3d-geometry`, `h3d-scene` (shared scene description, H3DS binary encoding). 75 tests. Run before and after changes:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI (`.github/workflows/ci.yml`) runs these on Windows and Linux. CI's rustfmt may be newer than local; if formatting differs, match CI.

## Working style

Give an ETA before substantial work and a short progress update roughly hourly during longer tasks. Check the work (tests run, installer launched, UI looked at) before saying it is finished.
