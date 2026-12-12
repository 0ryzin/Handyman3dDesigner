# 06 · 3D-First Workspace, 2D Integration and Scene Architecture

> **Revision 3 (2026-12-09).** The application is **3D-first**. The 3D workspace is the primary experience. The 2D floor plan is an optional workspace for precise geometry editing and technical drawings; it is never compulsory. Decision: [ADR-0016](../adr/0016-3d-first-workspace.md).

## 1. The normal workflow

```mermaid
flowchart LR
  A[Create / open project] --> B[Choose room-creation method<br/>1 Basic · 2 Layout · 3 Guided · 4 Custom · 5 Direct 3D]
  B --> C[Enter measurements]
  C --> D[Add doors, windows, features]
  D --> E[Room generated in 3D<br/>camera placed inside the room]
  E --> F[Design: browse & place products,<br/>apply finishes, lighting]
  F -.optional.-> G[2D plan workspace:<br/>precise edits, dimensions, drawings]
  G -.same model.-> F
  F --> H[Render Mode · Export Centre · Print]
```

Steps A–F need no 2D drawing at all. Methods 1–3 use forms and diagrams, and Method 5 works entirely in 3D. The 2D workspace is one click away for users who want it.

## 2. Workspace layout and navigation

> **Revision 3.1 (2026-12-09):** layout refined for the owner's visual and usability requirements (§2.1, §10). These are **M1a acceptance requirements**.

```text
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ ◧ Handyman 3D Designer   Smith Kitchen ▾  · Kitchen ▾     ↶ ↷     [Design] Render  Plan   │
│                                                                   Saved ✓   ⚙   Advanced ○ │
├──────────┬──────────────────────────────────────────────────────────────────┬─────────────┤
│  BUILD   │                                                                  │ INSPECTOR   │
│          │                                                                  │ (only when  │
│ ▣ Room   │                                                                  │ something is│
│ ▯ Doors  │              3D ROOM VIEW (clean, solid, lit)                    │ selected)   │
│ ▭ Windows│                                                                  │             │
│ ◐ Walls  │      no vertices, wireframes, outlines or handles                │ Door D1     │
│ ▦ Floor  │      selected item: soft highlight + its own controls            │ 838 × 2040  │
│ ○ Ceiling│                                                                  │ From right  │
│          │                                                                  │ corner 300  │
│ (later:  │                                                                  │ Hinge ◉L ○R │
│ Products)│    ┌────────────────────────────────────────────────────┐        │ Opens ◉In ○Out│
│          │    │ ⌂ Overview  ⬒ Top  🚶 Walk  │ Walls: Up · Cutaway · Down │ ⛶ │     │ ● Closed ○ Open│
│          │    └────────────────────────────────────────────────────┘        │ Angle 90°  ━━○ │
├──────────┴──────────────────────────────────────────────────────────────────┴─────────────┤
│ 13.4 m² · 2.40 m ceiling     ⚠ 1 note                                    mm ▾   Quality ▾  │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

### 2.1 Principles

- **One clean, solid, lit view.** Everyday design (Design Mode) shows finished surfaces only: walls, floors, ceilings, joinery, glass, products. It never shows vertices, wireframes, mesh edges, outlines, geometry handles, cross-sections or debug overlays.
- **Simple building, like a game's build mode; finish like an interior-design tool.** Big icon tiles on the left (*Build* panel) add or change things: room, doors, windows, wall finish, floor, ceiling (and products from M1d). A placed door or window can be dragged along its wall, and it snaps to sensible positions.
- **Precision lives in the Inspector.** It appears only when something is selected and shows exact values (practical mm display) with plain controls (toggles, radio buttons, sliders with typed values). It disappears when nothing is selected.
- **Temporary helpers only.** When an item is selected or dragged, a soft highlight and its own helpers appear: a distance-to-corner label, and a swing arc for a door. They disappear on deselect.
- **Advanced editing is deliberate.** An **Advanced** switch (top bar, off by default) turns on technical overlays: corner points, dimension lines with driving/derived/reference badges, wall thickness labels, opening position dimensions, and in later milestones geometry handles and the Custom Builder. Switching it off returns to the clean view. Nothing is lost: the same model and precision are underneath.

### 2.2 Navigation

- **Camera bar** (bottom centre of the view): **Overview** (orbit around the room), **Top**, **Walk** (eye height 1.6 m, collision with walls, through doorways), **Fit**.
- **Mouse:** left-drag orbits; right-drag or middle-drag pans; the wheel zooms towards the cursor. **Keys:** W A S D or the arrow keys move in Walk; F fits; Esc deselects. Motion is smoothed and the camera can't pass through walls, under the floor or above the roof in Overview.
- **Walls: Up · Cutaway · Down** (like a game's wall toggle). *Cutaway* lowers the walls between the camera and the room centre so the room is always visible; *Down* shows all walls cut at a low height. Cut walls get proper finished **caps** (generated by the geometry engine at the cut height, not hidden by shader tricks), so you never see inside a wall.
- **Elevation** of a wall: select the wall, then *Look at wall*. **Saved views** come later.
- **Selection:** click to select (walls, floor, ceiling, doors, windows; products later). Hover shows a subtle highlight; selection shows a soft coloured outline on the selected item only. Selection is shared with the 2D plan and the Inspector by entity ID.
- **Measure** (in the camera bar's ⋯ menu): distance between picked points, computed from the model, shown in whole mm.

## 3. The 2D workspace (optional)

**Purpose:** precise geometry editing (Custom Room Builder), dimensioning, annotation and technical drawings.

- **Same model, same commands:** an edit in 2D is the same command as in 3D. Both views update together; in Split view they update simultaneously.
- **Rendering:** a custom Canvas 2D renderer drawing the **Drawing IR**, with retained display lists, culling and a spatial index for hit-testing and snapping.
- **Tools:** the Custom Room Builder tools ([14 §5](14-room-creation-workflows.md#5-method-4-custom-room-builder-advanced-drawing-based)); opening placement; dimensions; notes; measuring.
- **Precision:** typed lengths and angles while drawing; editable dimension labels; snapping; constraint glyphs. Nothing is rounded silently.
- **Not compulsory:** a user can complete a full design, quote and print without ever opening it. Drawings for print are generated from the model whether or not the 2D workspace was used.

## 4. One document, several derived representations

```mermaid
flowchart LR
  Doc["Design document<br/>(universal room model + products)"] --> Geo["Derived geometry<br/>(geometry crate)"]
  Geo --> SD["Scene Description<br/>meshes · instances · materials ·<br/>lights · cameras · environment"]
  Geo --> IR["Drawing IR<br/>vector: lines, arcs, fills, hatches,<br/>text, parametric dimensions"]
  SD --> V3D["3D workspace · Design Mode<br/>(three.js)"]
  SD --> QR["Quick Render (in-app path tracer)"]
  SD --> FR["Final Render (Cycles worker)"]
  IR --> P2D["2D workspace canvas"]
  IR --> PDF["PDF / Print (true scale)"]
  IR --> DXF["DXF / SVG"]
```

Both the Scene Description and the Drawing IR are produced in Rust from the same document. **Neither view invents geometry.** That is why the 3D room, the 2D plan, the printed drawing and the photorealistic render always agree.

### 4.1 Drawing IR

- **Primitives:** polylines, arcs, filled polygons with holes, hatches, text sized in paper-mm, images.
- **Semantic layers:** walls-cut, walls-beyond, openings, features, products, services, dimensions, annotations.
- **Line weights** in paper-mm.
- **Parametric dimensions** bound to model references.
- **Sheet composition:** title block from the business profile, scale, scale bar, north point.

### 4.2 Drawing views (generated from the room model)

| View | Contents |
|---|---|
| Floor plan | Walls cut at a configurable height; doors with swing arcs, windows, openings; features; products in plan (wall units dashed); room dimensions; opening positions |
| Wall elevations | Per wall: outline, openings with sill and head heights, features, ceiling slope, products, finishes |
| Installation / setting-out | Product and appliance positions dimensioned from corners and openings; services; clearances |
| Door and window schedule | From opening entities |
| Specialist views (by room type) | Worktop plan, tile setting-out, wardrobe interior elevations, lighting plan (later milestones) |

## 5. Scene Description and the 3D viewport

- **Content:** the scene crate converts derived geometry and placed products into mesh resources, instances, materials ([07 §6](07-rendering-strategy.md#6-material-model)), lights, cameras and environment.
- **Streaming:** it is streamed to the UI as **binary buffers** over Tauri's raw IPC channels, and unchanged meshes are never resent.
- **Scene manager:** a three.js scene manager mirrors the Scene Description by ID. React talks to it through a small typed API, so three.js stays replaceable.
- **Openings:** these appear as real holes in the walls, with frames, leaves and glass ([15](15-openings-and-architectural-features.md)).

## 6. Product placement (all room types)

- **Placing:** drag from the Product Browser into 3D (or 2D). Products use **semantic snapping** defined by their category:
  - against walls (cabinets, wardrobes, vanity units, radiators);
  - into corners;
  - to standard heights (wall units, shelves, mirrors);
  - onto the floor centred in a zone (beds, tables, rugs);
  - into housings (appliances);
  - to set-out distances from walls (WCs, basins).
- **Feedback:** instant collision feedback in the UI (BVH). Authoritative fit and clearance checks run in the core: SmartFit, plus SmartClearance including door swings and window zones.
- **Blocked or flagged placement:** products cannot sit inside an opening void. Conflicts with swings, windows and walkways are flagged with fixes.
- **Runs and assemblies** (cabinet runs, wardrobe runs, vanity plus basin plus tap) generate dependent items automatically: worktops, plinths, end panels, fillers.

## 7. Realism in Design Mode (no grey placeholders)

Real colours, textures and finishes with lighting and shadows at every quality tier ([07](07-rendering-strategy.md)). This applies to room surfaces from the moment a room is created: the default finishes are real materials (painted plaster, a neutral floor), not grey.

## 8. Level of detail and memory

| Technique | Purpose |
|---|---|
| Product LODs (LOD0, LOD1, LOD2) | Distant or small items cost less; Standard-Lite uses LOD1 for distant products |
| Instancing | Repeated items drawn in one call |
| KTX2 / Basis Universal textures | Textures stay compressed in GPU memory |
| Texture caps per tier | 2K on Standard-Lite, 4K on High and High+ (Final Render always uses full resolution) |
| Tiled textures for tiles in Design Mode | Real tile geometry only where Final Render needs it |
| Resource reference counting | GPU resources are disposed when unused |
| Room-based visibility | Render the current room plus what is visible through openings |


## 9. Synchronisation and responsiveness

- The core sends **ChangeSets** containing entity updates, IR deltas and mesh buffer deltas. 3D, 2D, the inspector and quote totals all update in the same frame.
- **During drags** (in 3D or 2D), the UI moves the visual object immediately, the core returns lightweight previews (geometry, dimensions, warnings), and one undoable command is committed on release. Typed values during a drag are applied exactly.

## 10. Visual standard and rendering quality (M1a acceptance)

The live view must look like a finished room, not a modelling tool. `room.png` from the engine work was a **geometry-debugging plot** (matplotlib: flat shading, drawn mesh edges, no textures, no shadows, painter's-algorithm sorting that causes slivers). None of that style or tooling is used in the application.

| Requirement | How it is achieved |
|---|---|
| Solid, finished surfaces | Watertight wall solids (engine-tested); smooth, uninterrupted faces; no edges drawn (no `EdgesGeometry` or wireframe in Design Mode); per-surface materials keyed by stable surface IDs; skirting boards along walls (except at doorways) |
| Real materials and textures | three.js `MeshPhysicalMaterial` (PBR); CC0 texture sets (wood floor, tile, painted plaster with subtle normal map); real-world UV scale from the engine (1 unit = 1 m); KTX2 compression; anisotropic filtering; texture colour in sRGB, lighting in linear |
| Natural lighting and shadows | Image-based lighting from a CC0 interior/sky HDRI (PMREM); sun (directional) through windows with soft shadows (PCF soft, tuned bias and normal bias); warm ceiling light; ambient occlusion (GTAO) for contact shadows in corners and under joinery; filmic tone mapping (AgX or ACES); MSAA/SMAA anti-aliasing |
| No textures showing through walls | Closed solid walls with thickness (never single planes); correct face orientation and back-face culling; shadow bias tuned per quality tier; walls cast and receive shadows; light can't leak at joins because mitred solids meet exactly |
| No Z-fighting or flicker | **Engine rule, automatically tested:** no two visible faces may share a plane and overlap. A detector runs on fixture rooms and on thousands of random rooms in CI. Joinery is modelled as it is built (boards rest on sills, architraves stand on boards, architraves are trimmed at corners and meet halfway between close openings). Depth precision: near plane 5 cm, far plane bounded to the scene, with reversed-Z where WebGPU allows |
| Correct wall joins | Mitred solids meeting at the outer corner (convex and reflex), tested for watertightness and exact volume |
| No exposed internal geometry | Cutaway and section views use engine-generated caps at the cut height; the camera can't enter wall solids (collision) |
| Correct material assignments | Every surface has a material by finish key; unknown keys are flagged in the UI, never shown as grey; a test checks each surface type gets its expected finish |
| Openings look right | Real holes with reveals finished like the wall; linings, architraves, sills, boards, frames, glass (physically based transmission); trimmed joinery; doors **closed by default**; open leaves rotate about the correct hinge; swing clashes reported, not drawn as broken geometry |
| Clean selection | Hover and selection use a soft outline pass on the selected object only; no handles or vertices unless **Advanced** is on |

### 10.1 Doors

- **Closed by default** (engine default since 2026-12-09).
- Door Inspector: **Closed / Open** toggle; **opening angle** slider (0–120°) with a typed value; **Opens inward / outward**; **Hinge left / right**, as seen from inside the room, with a small picture; size and position.
- The leaf rotates about its real hinge line (engine-tested for every hinge/swing combination); handles on both faces.
- **Swing arcs:** an optional "Show door swings" overlay in 3D (a subtle arc on the floor) and in the 2D plan (standard architectural arc and leaf line). On in the plan by default, off in 3D by default; shown temporarily while a door is selected.
- **Clearance:** the engine reports a door whose open leaf (or handle) would hit another door, joinery or a wall ("D1 would hit D2 when open at 120°…"). Furniture clearance joins this check when products arrive (SmartClearance).
