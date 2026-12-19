# Handyman 3D Designer

**A Windows desktop application for measuring, designing, pricing and presenting residential rooms (kitchens, bathrooms and bedrooms), built for a family handyman business and for people who have never used design software.**

![The 3D designer with an L-shaped kitchen built from real catalogue products](docs/screenshots/designer-3d.png)

> **Status: version `0.3.3` (automatic Smart Check and in-place updates), 19 December 2026.**
> The application installs and runs on Windows, and every feature listed under [What it can do](#what-it-can-do) is built and covered by automated tests on Windows.
> **It has not yet been tested by hand on the owner's own Windows PC.** That test is the condition for the first proper release (`0.1.0`).
> Features that are planned but not built are listed separately under [Not built yet](#not-built-yet).

**Download:** development installers are handed to the owner directly; none is published as a GitHub release yet (see [Installing](#installing-on-windows)).

---

## Contents

- [What it is for](#what-it-is-for)
- [Typical workflow](#typical-workflow)
- [What it can do](#what-it-can-do)
- [Room types and product categories](#room-types-and-product-categories)
- [Retailers and the built-in catalogue](#retailers-and-the-built-in-catalogue)
- [Installing on Windows](#installing-on-windows)
- [System requirements](#system-requirements)
- [Using the application](#using-the-application)
- [Screenshots](#screenshots)
- [Architecture and technology](#architecture-and-technology)
- [Building from source](#building-from-source)
- [Testing](#testing)
- [Known limitations](#known-limitations)
- [Not built yet](#not-built-yet)
- [Versions and releases](#versions-and-releases)
- [Documentation](#documentation)

---

## What it is for

A handyman measures a room on site. At home they want to produce, without a retailer's design appointment:

- an accurate plan of the room;
- an attractive 3D design with real products from B&Q, IKEA, Wickes and Howdens;
- material quantities and cutting plans;
- a priced, itemised quote for the customer;
- presentation pictures.

Handyman 3D Designer does this in one application, offline, in plain English, with no CAD knowledge needed.

**Intended users:** the owner's family handyman business first; anyone who designs rooms but doesn't use CAD software.

## Typical workflow

1. **Create a project** for a customer (or a one-off job) and choose the room type.
2. **Create the room** from your tape measurements: a simple rectangle, a ready-made layout, wall by wall, or by drawing it.
3. **Add doors and windows** at their measured positions.
4. **Design in 3D or on the 2D plan.** Both edit the same room with one undo history.
5. **Add products** from the built-in catalogue or make your own. They snap to the walls and line up with each other.
6. **Choose floors, walls and tiles**, see the quantities, and get a cutting plan for wall panels.
7. **Add products to the basket**, add labour, and print or save the **quote** as a PDF.
8. **Make a final render** at Full HD or 4K for the customer.

## What it can do

Everything in this section is built and covered by automated tests in the Windows build. "Checked in the interface" means the screen was also exercised in a browser build of the real interface.

### Projects and customers
- Dashboard with **"Pick up where you left off"**, project search and sorting (last edited, name, customer).
- Customers: create, edit, search and delete. A customer who still has projects can't be deleted by accident.
- One-off jobs without a saved customer, which can be saved as a customer later.
- Rename and delete projects, with a confirmation that names the project.

### Room creation (guided, in plain English)
- **Simple room**: rectangle or square from two wall lengths and a ceiling height.
- **Ready-made layouts**: L-shaped, chimney breast, alcove and angled corner.
- **Measure wall by wall**: wall lengths, with each corner square, sticking into the room or at another angle.
- **Draw it**: click corners on a grid, then correct the drawing to your tape measurements.
- Live plan preview. Measurements that don't close are explained before the room is created.
- Units are stored in millimetres and entered in mm, cm or m.

### Doors and windows
- Doors and windows positioned from a corner (as seen from inside), with standard UK sizes, hinge side and opening direction. They are drawn closed by default.
- **Window types**: casement (opening part on the left or right, as seen from inside), side-hung and tilt-and-turn (hinged left or right), top-hung, **bottom-hung awning (opens outwards)**, **multi-section** (2–5 sections, each fixed, hinged left or right, top-hung or bottom-hung, and the whole arrangement can be mirrored), French casement, sliding, traditional sliding sash and fixed. Each has a choice of panes and frame colour, and clear, frosted (satin), obscure patterned or privacy glass.
- **Door types**: panel, flush, glazed, part-glazed, external, sliding, pocket and bifold, in a choice of colours. Hinged doors hang on **butt hinges** (two, or three on external doors or when chosen) and have handles on both faces at 1 m: **lever on a round rose**, **lever on a backplate with a keyhole** or a **round knob**, in satin chrome, polished chrome, matt black or brushed brass.
- Drag along the wall in 3D or on the plan, with live distances. Windows can also be moved up and down.
- Doors open and close in 3D. You're warned if an open door would hit something.

### 2D plan editor
- Click a wall's length and type a new one; drag corners with live lengths; type a corner's position.
- Split a wall to add a corner, or remove a corner. Walls that would cross, or be shorter than 100 mm, are refused with the reason.
- Slide doors and windows and drag products on the plan.
- Every change is one undo step, shared with 3D.

### 3D designer
- Orbit, slide and zoom (with a trackpad-friendly mode); **Whole room**, **From above** and **Turn** buttons.
- Walls between you and the room are cut down automatically. You can also show all walls, or make them see-through.
- Click a wall, door, window or product to select it. Nothing technical (wireframes, handles on unselected items) is drawn.
- **Standard** and **High quality** settings. Standard renders at a lower pixel ratio with hard-edged shadows and drops to a lower resolution while you move the camera; High adds corner shading, soft shadows, finer curves and a sharper image. Standard is the default for ordinary laptops.

### Finishes, materials and quantities
- Floors (laminate, wood, LVT, vinyl, ceramic, porcelain, carpet, herringbone) and walls (paint colours, tiles, panels), on the whole room or one wall.
- **Wall panels are drawn as the real sheets**: their own width, height and thickness, laid from the wall's start corner as the materials list lays them out, with the joint between sheets, corner trims, a cap along the top when they stop short of the ceiling, and cut round doors and windows. Each sheet carries the decor from its own edge.
- **Wall panels are placed as products**: choose a panel product, then the wall and exactly which part of it (from–to along the wall, bottom–top). Panels go only where they're put: one or two walls of a shower, part of a wall, round a corner as two areas, or different panel products on different walls. "Round a shower or bath" puts them on the walls the shower or bath stands against. Each area can be removed. Showers no longer bring their own back walls.
- **Tiled band**: tiles or panelling up to a chosen height, with paint above.
- **Real retailer floors, tiles and wall panels**, laid at their real plank, tile or panel size.
- **Materials and quantities**: pieces needed (whole and cut), packs (only where the pack size is stated), cutting allowance (10% planks and tiles, 15% herringbone) and cost. A basket line added from here follows the room's size.
- **Smart Cut** for wall panels: strips packed onto as few panels as possible (3 mm saw cut, cut along the length, offcuts reused), with a cutting-plan diagram.

### Products
Products are 3D models **generated from each product's own details** (sizes, layout of doors and drawers, basin shape, handles, colour). They are not the manufacturer's models, and the app labels them as generated.

- **Kitchen**:
  - base, wall, tall, drawer, sink and oven-housing cabinets, worktops, hobs and fridge freezers
  - **tall oven housings with ovens at eye level**: single oven, single oven with a compact oven or microwave above, or a double oven, with doors below and above (offered only when the unit is 600 mm wide and tall enough, and says why when not). The oven drawn in the space is a generic built-in oven; the oven itself is a separate product
  - shaker or slab doors; bar, bow, knob or cup handles, J-pull fronts, a finger grip, or none (sold separately)
  - **handles as fitted on the real product**: where the retailer's photo shows it, its type and position (e.g. Wickes Madison and B&Q Garcinia J-pulls, Wickes Dakota bow handles across the doors, Ohio handles centred on the shaker stile); pairs of doors have their handles at the meeting edges; drawer handles are on each drawer front and sized to it (about 40% of its width, on standard fixing centres); full-height doors get a long handle at hand height; upright or across the door, and the size, can be chosen
  - adjustable legs and plinth
- **Kitchen corners**:
  - **real retailer corner units** with their own door layout (see the catalogue): Wickes Ohio and Madison 1000 mm blind corners (door, corner post and open blind part), Wickes Ohio and Madison 925 mm L-shaped corners (two doors and a corner post), B&Q Caraway and Caraway Innovo L-shaped corners, IKEA METOD 128 cm blind corner (door and a closed blind panel) and METOD carousel corner, and Howdens' 1000 mm corner carcass
  - blind corner base and wall units, with a 50 mm filler so doors and handles clear the other run
  - **L-shaped corner base and wall units** with two doors meeting in the corner; the base unit carries its own L-shaped worktop
  - **Smart Corner Join**: where two runs of base units meet, the worktops are joined the way the worktop calls for, worked out from where the units stand: a **45° mitre** for square-edged worktops (along the diagonal when the depths differ), a **mason's mitre** for worktops with a rounded (bullnose or post-formed) front edge, and a **butt joint** for solid wood or when two different worktops meet. The choice can be changed per worktop. Both lengths keep their thickness and edge profile, the grain turns at the joint, a fine joint line is drawn, and the kickboards meet in the corner. The L-shaped corner unit's own worktop is joined the same way. Selecting a unit says how its worktop is joined and why
  - **retailer worktops** (Howdens, B&Q, Wickes): each with its own thickness (12–40 mm), depth (600–620 mm), front edge and decor, drawn from the retailer's description of the décor; a kitchen has one worktop, so choosing one puts it on every base unit
  - a unit whose door or drawer the other run would block is refused, with the reason
- **Sinks** are products of their own, placed along a worktop:
  - **inset** (rim resting on the worktop), **flush-mounted** (level with it) or **undermount** (bowl under the worktop, its cut edge showing)
  - one, one-and-a-half or two bowls; drainer left, right or none, as the product allows; a tap
  - the worktop under the sink is cut out to suit its size and mounting
  - refused, with the reason, if its bowl would sit over drawers, an oven or a cabinet side, or reach past the cabinet's front, or if an undermount or flush sink is put in a laminate worktop
- **Bathroom**:
  - vanity units, toilets (close-coupled, back-to-wall, wall-hung), basins (pedestal, semi-pedestal, wall-hung, countertop) and baths with panels
  - shower trays (waste position chosen only where the tray allows it: either end, opposite corners, or any corner of a square tray; centre wastes are fixed) with a **shower configurator**:
    - enclosure: walk-in, hinged, pivot, sliding, folding, double doors, corner entry, quadrant or offset quadrant
    - glass and frame options
    - shower type: bar mixer, rigid riser, concealed valve or electric; the handset, hose, slide rail and holder, rigid riser with overhead head, and thermostatic bar valve are drawn as separate fittings
  - baths: straight, freestanding and **P-shaped shower baths** (left or right), each with **bath taps** (bath filler, bath-shower mixer with handset, or pillar taps) and an optional **shower over the bath** (deck-mounted shower mixer, or thermostatic bar with rigid riser and overhead head)
  - mirrors, mirror cabinets, bathroom cabinets, towel rails, radiators, accessories and bath screens
- **Bedroom**: wardrobes (hinged or sliding doors), chests of drawers and bedside tables.
- **Placing**:
  - Click a product to see its options with a live 3D preview, then **Add to Room** and click to put it down. You can also drag it into the room.
  - Units snap flush to walls and find the nearest gap they fit in.
  - Base units level their legs to match neighbours, including round a corner; wall units line up their tops.
  - Hobs and sinks sit in the worktop; countertop basins stand on the vanity.
  - The engine refuses a product that would go through a wall, overlap another unit, stop a door opening or cover a window, and says why.

### Basket, live total and quotation
- **The basket follows the room**: a product placed in the room appears in the basket by itself; placing another adds to the quantity; removing it takes it away. Lines you add or change by hand (a spare, a basket-only item) are yours and are left alone. Nothing is counted twice.
- **Background price checks**: about 30 seconds after the app starts, IKEA prices not checked for a week are re-read quietly in the background (a few at a time, stopping at the first refusal), without slowing start-up. Each price shows the date it was last checked. B&Q, Wickes and Howdens refuse automatic reading, so their prices come from checks made by hand and are dated.
- The **project total** is always visible top-right and updates after every change.
- Lines can be marked bought or supplied by the customer. Prices can be typed in, and each price shows whether it is checked, typed in, unconfirmed or missing.
- **Quote**:
  - every line has supplier, code, quantity, price, line total and where the price came from
  - lines are grouped by category, with labour and hand-typed items kept separate from materials
  - **VAT is never assumed**: retailer prices are shown as the retailer gives them, and VAT on labour is added only if you choose a rate
  - **Print or save as PDF** through Windows printing

### Customer proposal (PDF)
- **Your business**: trading name, logo, contact name, address, telephone, email, website and notes for the end of every proposal. Nothing is filled in for you.
- **Customer proposal…** in the designer makes a document to print or save as PDF: your business details and logo, the customer and room, rendered pictures of the finished room (eye level, the other corner, overview, from above), a floor plan with wall lengths, doors, windows and every product's footprint, wall elevations seen from inside, room measurements, and every product with a picture of its model, supplier, code, quantity, unit price and line total, grouped with subtotals; labour separate; VAT on labour only if you set it; notes and assumptions. "Prepared with Handyman 3D Designer" is in the footer.

### Final render
- A separate **Final render** mode at **4K (3840 × 2160)** or **Full HD (1920 × 1080)**, drawn at full size (never enlarged), from five views: eye level, from the other corner, overview, from above, or the view on screen.
- **Real mirror reflections**: every mirror (bathroom mirrors, mirror cabinets, mirrored wardrobe doors) reflects the room from where the camera stands, as a planar reflection drawn for the final picture only.
- The **ceiling** is drawn, with downlights spaced about every 1.4 m that light the room and cast shadows.
- Soft daylight and ceiling-light shadows, contact shading, smooth edges from 16 passes, and finer models used only for the picture.
- Shows progress, can be cancelled and saves the picture as PNG. The everyday designer stays light.

### Saving and safety
- Everything is saved automatically after every change, in a local SQLite database. The design is stored as a list of edits, so **undo and redo survive closing the app**.
- Database upgrades take a backup first and change nothing if anything fails. A database from a newer version is refused untouched.

### Finding products
- The Shop and the designer's product list sort products the same way: room, category and **subcategory** (for example Base cabinets → Corner units, Tall cabinets → Oven and appliance housings, Baths → Shower baths, Vanity units → Wall-hung), with a **retailer** filter, search, a picture, price with the date it was checked, sizes, and **versions** (sizes and colours of one product) grouped on one card with a choice of version.

## Room types and product categories

- **Project room types:** Kitchen, Bathroom, Bedroom, Utility room, Other.
- **Shop categories:**
  - Kitchen: cabinets, worktops, sinks, appliances
  - Bathroom: toilets, basins, vanity units, baths, shower trays, mirrors, towel rails, radiators
  - Bedroom: wardrobes, chests, bedside tables
  - Floors and walls

## Retailers and the built-in catalogue

- **Built-in Shop**: **646 catalogue entries** from **B&Q, IKEA, Wickes and Howdens**. Sizes, colours and decors of one range are shown as versions of one product.
- **How the data was gathered**: each entry was checked on the retailer's own product page. Only facts are kept:
  - name, code, link, width, height and depth
  - colour, the price seen and the date it was seen
  - the details needed to build the model
- **Status of each detail**: marked **Checked**, **Please check** or **Not given**. Where a size is borrowed from another version of the same product, the product says so.
- **Not copied**: no descriptions, photographs or reviews. The short summaries are written for the app.
- **Prices** are those seen on the date shown, until read again. Prices marked "to check" should be confirmed before quoting. **Howdens** is trade-only, so Howdens entries carry no prices, pictures or descriptions; the app never reads Howdens pages.
- **Pictures**: IKEA product photos are shown live from IKEA's own page, never stored. B&Q and Wickes refuse automated reading, so their products show a picture of the generated model, labelled "Model".
- **My Catalogue**: add your own products by hand, from a pasted link or page text, or by **CSV/XLSX import**. Imports show a preview and a list of problem rows.
- Automatic copying of retailer websites is **off by design**. Retailer restrictions are respected and never worked round.

## Installing on Windows

1. Get the installer (`Handyman 3D Designer_0.1.0_x64-setup.exe`): development builds are given to the owner directly. Every push also builds one on GitHub Actions: open the latest successful **Desktop app (Windows)** run on the [Actions page](https://github.com/0ryzin/Handyman3dDesigner/actions) and download **windows-installer** (needs a GitHub sign-in; it's a ZIP holding the installer).
2. Run it. The installer isn't code-signed yet, so Windows SmartScreen may warn: choose **More info → Run anyway**.
3. It installs for your user only (no administrator rights needed) and adds a Start menu shortcut.

To update, install a newer build over the old one; your projects are kept and upgraded with a backup. Uninstall from **Settings → Apps**; your projects stay in your user folder.

## System requirements

| | Minimum | Notes |
|---|---|---|
| Windows | Windows 10 or 11, 64-bit | WebView2 is built into Windows 11; on Windows 10 it's installed if missing |
| Processor | 4 cores | |
| Memory | 8 GB (16 GB advised) | A 4K final render used about 2.3 GB of memory in testing |
| Graphics | Integrated graphics (Intel Iris Xe / AMD Radeon) or better | Use Standard quality on integrated graphics |
| Disk | Under 100 MB plus your projects | |

These figures have not yet been measured on a real laptop. The 4K render was measured with software graphics (no graphics card), where it took about 3 minutes; a laptop's graphics chip should be faster.

## Using the application

1. **Projects → New project.** Choose an existing customer or a one-off job, then pick the room type.
2. **Create the room.** Pick one of the four methods and type your measurements. If they don't add up, the app tells you which one is probably wrong.
3. **Doors and windows.** Add them now or later from the **Room** tab: pick the type, click the wall, and give its distance from a corner.
4. **Design.**
   - Use **3D** or **Plan** in the toolbar. Click a wall to select it, or click a length on the plan to type a new one.
   - **Undo/Redo** are always top-left, and the **Saved** state is shown beside them.
5. **Add products.**
   - **Add to Room** tab → room → category → product. Choose its options, then **Add to Room** and click where it should go (press **R** to turn it).
   - Or open **Shop** in the left menu and use **Add to Room** from a product's page.
   - **Sinks**: Kitchen → Sinks and taps. Point at the worktop of the sink unit; the bowl centres on the unit under it, and the worktop is cut out for it. Corner units are under Base cabinet → Type.
6. **Floors and walls.** Choose a finish or a real floor, tile or panel product. **Materials and quantities** shows what you need and offers **Add to Basket**.
7. **Price it.**
   - On a placed product, choose **Add to Basket**.
   - In the **Basket** tab, set quantities, mark items supplied, type prices and add labour.
   - The total is always top-right.
8. **Quote.** In the **Basket** tab choose **Generate Quote**, set VAT on labour if needed, then **Print or save as PDF**.
9. **Present.** Click **Final render…**, choose 4K or Full HD, render, then **Save picture…**.

## Screenshots

*These screenshots were taken from a browser build of the real interface using a test room made by the Windows build. The final renders were made the same way with software graphics.*

| | |
|---|---|
| ![Projects](docs/screenshots/projects.png) **Projects** | ![2D plan](docs/screenshots/plan.png) **2D plan editor** |
| ![Kitchen render](docs/screenshots/render-kitchen.jpg) **Final render at 4K (L-shaped kitchen, blind corner, walnut laminate worktop)** | ![Bathroom render](docs/screenshots/render-bathroom.jpg) **Final render at 4K (bathroom, marble-effect wall panels)** |
| ![L-shaped corner unit](docs/screenshots/render-kitchen-l-corner.jpg) **L-shaped corner base unit, undermount sink (build 14)** | ![Corner join before and after](docs/screenshots/corner-join-before-after.jpg) **Smart Corner Join: build 14 (top), mason's mitre and 45° mitre now** |
| ![Handles](docs/screenshots/handles.jpg) **Handles as fitted on the real products** | ![Worktop and panel materials](docs/screenshots/materials.jpg) **Retailer worktop and wall panel decors** |

## Architecture and technology

| Part | Technology |
|---|---|
| Desktop shell | **Tauri 2** on Microsoft WebView2; NSIS installer (per-user) |
| Room engine | **Rust** crates in `crates/`: units and tolerances, room model with undo/redo, measurement solver, Basic Shapes, doors and windows, 3D geometry with real opening cuts, shared scene description |
| App back end | Rust (`apps/desktop/src-tauri`): storage, catalogue, product model generators, placement checks, basket, quantities, Smart Cut |
| Storage | **SQLite** (rusqlite), with versioned migrations and automatic backups |
| Interface | **React 19 + TypeScript**, built with **Vite** |
| 3D | **three.js** with its official add-ons (orbit controls, corner shading, post-processing); offline lighting |
| Spreadsheets | calamine (read), rust_xlsxwriter (write), csv |

```text
Handyman3dDesigner/
├─ crates/                 Rust room engine (7 crates, own tests)
├─ apps/desktop/
│  ├─ src/                 React interface (screens, designer, 3D viewport, plan editor)
│  ├─ src-tauri/           Rust back end, product generators, built-in catalogue (data/)
│  └─ ci/fixtures/         a real older database used to test upgrades
├─ scripts/                Windows install/launch smoke test
├─ docs/                   architecture, decisions, plans, progress report, release notes
└─ .github/workflows/      CI (engine on Windows + Linux; app build, tests, installer and smoke test on Windows)
```

## Building from source

Full Windows setup: [docs/DEVELOPMENT-WINDOWS.md](docs/DEVELOPMENT-WINDOWS.md). In short, with Git, Node 22+, Rust (MSVC) and the Visual Studio C++ Build Tools installed:

```powershell
git clone https://github.com/0ryzin/Handyman3dDesigner.git
cd Handyman3dDesigner
# Room engine
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Desktop app
cd apps/desktop
npm install
npm run typecheck
npx tauri dev          # run the app
npx tauri build        # build the installer (src-tauri/target/release/bundle/nsis/)
cd src-tauri; cargo test --release
```

## Testing

Every push is checked on GitHub Actions:

- **Engine** (Windows and Linux): formatting, lint and the engine's tests.
- **App** (Windows):
  - the interface type-check, an installer build and the app's **136 unit tests** (storage, upgrades, catalogue, room design, placement, corner joins and their coverage of the corner, sinks, products, wall panels, basket and costs, quantities, Smart Cut)
  - test rooms and every Shop product's model written out for visual review
- **Install test** (Windows): installs silently, launches, checks the database on a fresh install and after upgrading a real older database, reopens the app and uninstalls.

Screens and renders are also checked in a browser build of the interface. Results for every build are recorded in [docs/milestones/v0.1-report.md](docs/milestones/v0.1-report.md).

**Not yet done:** a hand test on the owner's Windows PC.

## Known limitations

- Not yet tested by hand on a real Windows PC. Look and speed on integrated graphics are not yet measured.
- The installer is not code-signed (SmartScreen warns). There is no automatic updater: install new builds over the old one.
- Product models are generated approximations from each product's stated details, not manufacturer files. Some are simplified, and each product states where:
  - flat-panel towel rails are drawn as ladders
  - some knobs and cup handles are simple shapes
  - glass is see-through but doesn't bend light
- Corner base units have no carousel or LeMans fittings drawn; ceramic Belfast/butler sinks aren't modelled yet (stainless inset, flush and undermount sinks are).
- Some Howdens and B&Q sink cabinets are sold without doors, and are drawn that way (an open cabinet) until doors are added.
- Only some products have been compared with the retailer's photos (Wickes Ohio, Orlando, Madison and Dakota kitchen units, B&Q Garcinia); handles on the others follow the retailer's stated details and the range's photos. B&Q and Wickes entries can't be re-read automatically.
- Worktop decors are drawn by the app from the retailer's description, not from the retailer's pictures: compare with a sample. Four Wickes worktop pages don't say which front edge they have; those are drawn rounded and say so.
- Corner drawer units aren't modelled. Kickboards meet in a corner with a butt joint (not mitred).
- Tiles have no cost or pack count where the price basis or pack size isn't recorded; enter the price in the basket.
- Cooker hoods and built-in appliances are listed for the quote but not drawn themselves (the housing goes in the room; a tall oven housing shows a generic oven).
- Obscure and privacy glass are drawn as less see-through, rougher glass; their pattern isn't drawn. Window handles and door ironmongery are generic shapes, not a particular product.
- Standard and High quality haven't been timed on real hardware (an RTX 4060 desktop or an integrated-graphics laptop); only in a browser build with software graphics.
- The catalogue is far smaller than the long-term target of about 500 kitchen and 500 bathroom products per retailer (see the report for counts).
- The plan editor has no curved walls, and all walls have the same thickness.

## Not built yet

These are planned and **not** in the application:

- technical drawings to scale (the proposal's plan and elevations are for the customer, not to a stated scale)
- an export centre
- cross-retailer matching (SmartMatch) and whole-basket price optimisation (SmartSave)
- importing manufacturer 3D models (GLB/glTF)
- an automatic updater and code signing
- architectural features (chimney breasts beyond the ready-made layout, sloped ceilings, roof windows)
- more room types with their own products
- a walk-through camera

## Versions and releases

| Version | Date | What it is |
|---|---|---|
| `0.3.3` | 19 Dec 2026 | Smart Check runs by itself at start-up (IKEA), with a status indicator and a list of price changes to review; simpler Howdens screen (automatic Howdens checking isn't possible without Howdens' permission); installer updates the installed version in place, backs up first, and is tested installing over 0.3.2; backups can be restored from Help & about |
| `0.3.2` | 19 Dec 2026 | Howdens website in its own window with copy-and-paste prices per account; product-specific toilets, basins and sinks; real taps, showers, glass, built-in appliances and hoods in the room; kitchen finishing (143 genuine plinths, cornices, panels, fillers) worked out from the room; texture classes and your own texture images; "I checked this price" for B&Q and Wickes; product photos in proposals; upgrade-from-0.3.1 test |
| `0.3.1` | 19 Dec 2026 | Accuracy and completion update, given to the owner directly. 775 genuine products added (every retailer has 250+ kitchen and bathroom products); Smart Check checks prices in the background with history and price status; Howdens prices from your own quote or price list; model confidence on every product; realistic frosted, obscure and privacy glass; bottom-hung windows shown open; wet-room trays with linear drains; IKEA beds and shelving; Smart Fit overrides; five interior proposal views and floor area on the plan; start-up animation; upgrade-from-0.3.0 test |
| `0.3.0` | 18 Dec 2026 | Quality milestone, given to the owner directly. Taskbar icon fixed; smoother 3D view (fewer draw calls, shadows only redrawn when needed, rooms built once); wall panels placed one at a time; Smart Fit (real joining profiles and trims); Smart Paint (70 real paints, coats, tins); ceilings (smooth, stippled, colours) and 21 real ceiling lights; interior proposal views and a to-scale floor plan with a product schedule; bath screen and shower at the tap end; the brief's plain categories with sticky controls; first-use tour; 1,118 genuine products (B&Q 281, Howdens 280, IKEA 268, Wickes 289) with colours sampled from product photos; database ready for Smart Check |
| `0.2.0` | 18 Dec 2026 | Development milestone, given to the owner directly. Real retailer corner units, wall panels placed per wall or part of a wall, shower fittings and shower-over-bath, bath taps, P-shaped shower baths, real mirror reflections, ceiling and downlights, five render views, basket that follows the room, background IKEA price checks, business profile and customer proposal (PDF), window and door types with real hinges and handles, tall oven housings, new logo and darker navy, product menus with subcategories |
| `0.1.0-dev.15` | 18 Dec 2026 | Development build, given to the owner directly. Smart Corner Join (mitre, mason's mitre, butt joint), retailer worktops with their own edge, thickness and decor, product-specific handles (bow, J-pull, sized to each front), wall panels drawn as real sheets, better stone, concrete and wood-print materials |
| `0.1.0-dev.14` | 12 Dec 2026 | Corner worktop joins, L-shaped corner base unit, sinks as separate products with worktop cut-outs, complete shower rails, tray drain positions (not published as a release) |
| `0.1.0-dev.13` | 12 Dec 2026 | Higher-detail models, final render at Full HD and 4K (not published as a release) |
| `0.1.0` | — | First proper release, after the hand test on the owner's Windows PC and the owner's approval |

Development builds are not published as GitHub releases for now: the installer from a build that passed the Windows install test is given to the owner directly. The workflow can still publish a pre-release from a `v*` tag, which is only done with the owner's approval.

## Documentation

- [v0.1 plan and acceptance criteria](docs/milestones/v0.1-plan.md)
- [Progress report (every build, with its checks and limitations)](docs/milestones/v0.1-report.md)
- [Windows development setup](docs/DEVELOPMENT-WINDOWS.md)
- [Documentation index](docs/README.md): architecture, decision records, research (including [retailer data access](docs/research/retailer-data-access.md))

---

*Handyman 3D Designer is a private project for a family handyman business. All rights reserved.*
