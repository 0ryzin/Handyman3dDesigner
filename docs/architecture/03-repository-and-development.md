# 03 · Repository Structure and Development Management

The existing repository `0ryzin/Handyman3dDesigner` is the single source of truth: code, documentation, tests, build scripts and release automation. No other repository is created.

## 1. Proposed repository layout

```text
Handyman3dDesigner/
├─ README.md
├─ Cargo.toml                 # Rust workspace root
├─ rust-toolchain.toml        # pinned stable toolchain
├─ package.json               # pnpm workspace root (UI packages)
├─ pnpm-workspace.yaml
├─ .gitattributes             # Git LFS rules
├─ .github/
│  ├─ workflows/              # CI: lint, test, build, golden tests, release
│  └─ PULL_REQUEST_TEMPLATE.md
├─ apps/
│  └─ desktop/
│     ├─ src-tauri/           # Tauri host: wiring, IPC commands, capabilities, bundling
│     └─ ui/                  # React app shell (routes, layout, branding)
├─ packages/                  # TypeScript packages (UI side)
│  ├─ ui-kit/                 # design system components, theming from brand tokens
│  ├─ room-wizards/           # Basic Shapes, Predefined Layouts and Guided Builder UIs (forms, diagrams, previews)
│  ├─ viewport3d/             # three.js 3D workspace: Design Mode, direct 3D editing, quick path tracer
│  ├─ plan2d/                 # optional 2D workspace: Custom Room Builder, plans, elevations
│  ├─ core-client/            # typed IPC client, read-model store, generated types
│  └─ i18n/                   # strings (UK English first)
├─ crates/                    # Rust crates
│  ├─ core-model/             # document schema, IDs, units, validation
│  ├─ commands/               # command bus, undo/redo, journal
│  ├─ room-model/             # universal room model: wall graph, rooms, openings, features, ceilings, constraints
│  ├─ room-solver/            # 2D constraint solver (least squares, conflict explanations), shared with SmartMeasure
│  ├─ room-authoring/         # front-end translators: basic-shapes, layouts (templates as data), guided builder
│  ├─ geometry/               # meshes and solids: joins, extrusion, real opening cuts, semantic surfaces
│  ├─ openings/               # parametric doors, windows, frames, leaves, glass; 2D symbols; clearance volumes
│  ├─ room-types/             # room-type packs (data) + RoomTypeRules trait
│  ├─ drawing/                # Drawing IR: plans, elevations, dimensions, hatches
│  ├─ scene/                  # renderer-neutral scene description (+ glTF export)
│  ├─ materials/              # material model, mapping to three.js and Cycles
│  ├─ catalogue/              # products, variants, parametric product definitions
│  ├─ pricing/                # price lists, supplier offers, markups, VAT
│  ├─ quoting/                # quotation model, totals, validity, revisions
│  ├─ customers/              # customer records
│  ├─ smart-measure/          # …one crate per Smart system…
│  ├─ smart-cut/
│  ├─ smart-fit/
│  ├─ smart-layout/
│  ├─ smart-match/            # cross-retailer matching + accuracy harness
│  ├─ smart-quote/
│  ├─ smart-stock/
│  ├─ smart-lighting/
│  ├─ smart-materials/
│  ├─ smart-clearance/
│  ├─ smart-export/
│  ├─ storage/                # SQLite, migrations, project file format, backups
│  ├─ assets/                 # content-addressed asset store, texture pipeline
│  ├─ docgen/                 # Typst integration, PDF/DXF/SVG writers, templates
│  ├─ print-win/              # Windows printing, PDFium bridge
│  ├─ render-bridge/          # client for the render worker
│  ├─ retailer-connectors/    # connector trait, smart entry forms, own-record and CSV/XLSX import, optional assisted capture, profile engine
│  │  └─ profiles/            # bq.toml, wickes.toml, ikea.toml, howdens.toml (+ capture fixtures)
│  ├─ smart-save/             # whole-project price optimisation (HiGHS)
│  └─ secrets/                # Windows Credential Manager wrapper
├─ render-worker/             # Cycles-based worker (C++ shim + Rust host), own CMake build
├─ assets/                    # LFS: starter material library, HDRIs, generic models
├─ templates/                 # Typst document templates (quote, presentation, drawings)
├─ tests/
│  ├─ golden/                 # reference PDFs, drawing rasters, render crops (LFS)
│  ├─ fixtures/               # sample projects (rooms of increasing difficulty)
│  └─ e2e/                    # Playwright UI flows
├─ tools/                     # dev scripts, asset converters, benchmark runners
└─ docs/
   ├─ architecture/  adr/  research/
   ├─ user-guide/             # written as features ship
   └─ milestones/             # milestone reports: what was built AND tested
```

Each Smart system and infrastructure concern is its own crate, and each retailer is a profile (plus optional small adapter crate), so it can be developed, tested and versioned without touching the others. That meets the requirement for independent systems.

## 2. Branching strategy

Lightweight GitHub Flow, adapted to "nothing reaches `main` without your approval":

| Branch | Purpose | Rules |
|---|---|---|
| `main` | Always releasable. Releases are tagged here. | Protected: no direct pushes; merges only by pull request **approved by the repository owner**; CI must pass |
| `dev/<topic>` | Short-lived work branches, for example `dev/initial-setup`, `dev/m2-wall-graph` | One topic per branch; open a PR early as a draft |
| `release/x.y` | Optional stabilisation branch before a release | Bug fixes only |
| `hotfix/<issue>` | Urgent fixes to a released version | Merged to `main` and the release branch |

Further rules:

- Pull requests are squash-merged, with Conventional Commit titles (`feat(geometry): …`, `fix(print): …`), so changelogs can be generated.
- Branch protection on `main` needs to be enabled by the repository owner (GitHub Settings → Branches).
- Existing history and branches are never rewritten or deleted.

## 3. Versioning

- **Application:** Semantic Versioning. `0.x` until the v1.0 milestone; each roadmap milestone produces a tagged pre-release (for example `v0.2.0-m2`).
- **Project file format:** its own integer `schema_version` with forward-only migrations. Old projects always open in newer app versions, and a backup copy is taken before migration.
- **Document templates and catalogue data:** versioned separately, so a quote records exactly which template and price data produced it.

## 4. Asset storage and Git LFS

| Asset type | Where | Why |
|---|---|---|
| Source code, docs, Typst templates, small SVG icons | Normal Git | Text, diffable |
| Textures (PNG/JPG/EXR/KTX2), HDRIs, GLB models, golden test images and PDFs | **Git LFS** | Binary and large; keeps clones fast |
| Large content libraries (full material packs, retailer model packs) | **Not in Git.** Published as versioned asset packs attached to GitHub Releases, or downloaded on demand by the app | Keeps LFS quotas under control |
| Customer projects and personal data | **Never in Git** | Privacy |

Starting `.gitattributes` (added with the first code milestone, not now):

```gitattributes
*.png  filter=lfs diff=lfs merge=lfs -text
*.jpg  filter=lfs diff=lfs merge=lfs -text
*.exr  filter=lfs diff=lfs merge=lfs -text
*.hdr  filter=lfs diff=lfs merge=lfs -text
*.ktx2 filter=lfs diff=lfs merge=lfs -text
*.glb  filter=lfs diff=lfs merge=lfs -text
*.pdf  filter=lfs diff=lfs merge=lfs -text
*.blend filter=lfs diff=lfs merge=lfs -text
```

**Check before adopting:** GitHub's current Git LFS storage and bandwidth allowance for the account that owns the repository. LFS usage beyond the free allowance is billed. Where the starter library is large, prefer release-attached asset packs.

Asset licensing: we only use assets we are allowed to redistribute. Poly Haven and ambientCG publish textures, HDRIs and models under CC0, which permits commercial use and redistribution. Every asset's source and licence is recorded in an `ASSETS.md` manifest. Retailer product images and models are **not** redistributed unless an agreement allows it (see [retailer research](../research/retailer-data-access.md)).

## 5. Credentials and secrets

- Never commit credentials or API keys. Add a `gitleaks` scan to CI and a pre-commit hook.
- Use GitHub Actions encrypted secrets for code-signing and updater-signing keys.
- Never store retailer website passwords. Logins happen inside the Retailer Browser's own WebView2 profile, as in any browser. Any other end-user secrets go in Windows Credential Manager (crate `keyring`).
- Keep `.env*`, `*.pfx`, `*.key` and `tauri-updater*.key` in `.gitignore` from the first commit.

## 6. Testing strategy

| Level | Tooling | What it covers |
|---|---|---|
| Unit | `cargo test`, Vitest | Every crate and TS package |
| Property-based | `proptest` | Geometry invariants (closed rooms, non-negative areas, openings inside walls, wall joins stay watertight) and SmartCut invariants (no overlapping parts, kerf respected, grain respected, every part placed or reported) |
| Snapshot | `insta` | Drawing IR output, quote totals, Typst document sources |
| Golden image | Custom harness (PDFium raster + perceptual diff) | PDFs, technical drawings, Design Mode screenshots, render crops (render crops with tolerance) |
| Scale accuracy | Automated: measure known-length lines in generated PDFs; manual: print a calibration sheet and measure with a rule | Drawings print at true scale |
| Integration | Rust integration tests | Storage migrations, project open/save/recover, retailer capture profiles against saved page fixtures (no live retailer requests in CI) |
| Matching accuracy | Ground-truth pairs harness | Precision and recall per category and confidence level; a drop fails CI |
| UI end-to-end | Playwright (Chromium/Edge engine) | Core user journeys: create room → place units → quote → export PDF |
| Performance | Criterion benchmarks; scripted viewport FPS capture on reference scenes | Regressions on geometry rebuild, SmartCut, frame time on the "minimum laptop" scene |
| Hardware matrix (manual, per milestone) | Your desktop (RTX-class), an Intel integrated-graphics laptop, an AMD integrated-graphics laptop if available, and at least one real printer plus Microsoft Print to PDF | Things CI cannot cover |

**Definition of done for a feature:** implemented, tests added and passing in CI, documented in the user guide, and listed in the milestone report with evidence (test names, screenshots, printed sample). Nothing is called "implemented" before that.

## 7. Build automation (GitHub Actions)

| Workflow | Trigger | Runner | Steps |
|---|---|---|---|
| `ci.yml` | every PR / push to `dev/*` | `windows-latest` (+ `ubuntu-latest` for fast pure-Rust checks) | fmt, clippy, cargo test, cargo deny (licences, advisories), gitleaks, pnpm lint/typecheck/test, Playwright smoke, golden tests |
| `render-worker.yml` | changes under `render-worker/` | `windows-latest` | CMake build of the Cycles worker (cached), smoke render of a reference scene (CPU) |
| `nightly.yml` | schedule | `windows-latest` | full golden suite, benchmarks, WebView2/Edge Beta forward-compatibility smoke test |
| `release.yml` | tag `v*` on `main` | `windows-latest` | build, code-sign, NSIS installer, updater manifest, GitHub Release draft |

The repository is private, so Actions minutes count against the owner's plan, and Windows runners use that allowance faster than Linux. Check the plan's allowance. Cycles builds are the expensive step, so they are cached and only rebuilt when `render-worker/` changes.

## 8. Windows installer strategy

- **Format:** NSIS per-user installer (`-setup.exe`) from the Tauri bundler. This needs no admin rights, which suits office laptops, and integrates with the Tauri updater.
- **WebView2:** pre-installed on Windows 11. The installer embeds the small bootstrapper as a fallback for Windows 10 machines that lack it. For offline installs, an "offline installer" variant embeds the full runtime (adds about 127 MB).
- **Render worker and PDFium:** shipped as sidecar binaries in the same installer. GPU render kernels (CUDA/OptiX/HIP) are a large download, so they are split into an optional "GPU rendering pack" that the app offers when it detects a supported GPU.
- **Code signing:** Authenticode signing avoids SmartScreen warnings. Options include a cloud signing service (such as Microsoft's Azure-based signing service) or a certificate from a commercial CA. Eligibility rules for these services change, so confirm before the first public build. Internal family builds can be unsigned at first.
- **Updates:** Tauri updater with signed update manifests hosted on GitHub Releases. The app checks for updates and asks before installing, and never updates during an active session.
- **Uninstall:** removes the app but never projects or the user's data folder.

## 9. Documentation

- `docs/architecture` and `docs/adr`: living documents. An ADR is never edited after acceptance; a new ADR supersedes it.
- `docs/milestones/Mx-report.md`: what was built, what was tested and how, known limitations. This is the factual record of what exists.
- `docs/user-guide`: written for a non-CAD user as each feature ships.
- Rustdoc and TSDoc for code-level API documentation, built in CI.
