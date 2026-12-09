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

```text
┌──────────────────────────────────────────────────────────────────────────────────┐
│ Handyman 3D Designer · Project ▾ · Room ▾ (Kitchen ▾)   [3D] [2D] [Split] [Render] │
├────────────┬──────────────────────────────────────────────────────┬──────────────┤
│ Left panel │                                                      │ Inspector    │
│ (context): │                 3D WORKSPACE (default)               │ (selection): │
│ • Rooms    │   orbit · walk · top · elevation · section cut       │ wall / door /│
│ • Product  │   on-object dimension labels & handles               │ window /     │
│   Browser  │   live warnings (clearance, fit)                     │ product /    │
│ • Finishes │                                                      │ finish:      │
│ • Lighting │                                                      │ exact numeric│
│ • Layers   │                                                      │ fields       │
├────────────┴──────────────────────────────────────────────────────┴──────────────┤
│ Status bar: units (mm/cm/m) · snapping · quality tier · warnings · price total     │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- **Top bar:** project and room switcher; room type; workspace toggles **3D / 2D / Split (3D + plan side by side) / Render**.
- **Left panel:** context tools; the Product Browser (room type → retailer → category → product); finishes; lighting.
- **Inspector:** exact numbers for whatever is selected. This is where precision lives, so the 3D view never needs fiddly mouse precision.
- **Navigation:**
  - orbit, pan and zoom (default);
  - **walk-through** at eye height with collision;
  - **top view**, plus a perspective/orthographic toggle;
  - **elevation views** per wall (select a wall, then "look at");
  - **section cut**, which hides the walls nearest the camera, or cuts at a height so the interior is visible;
  - saved views.
- **Selection:** click walls, floors, ceilings, openings, features or products. Selection is shared with 2D and the inspector through the same entity ID.
- **Measurement tools:** distance, angle and area, computed from the model, never from pixels. Any element can show its dimensions on demand.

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
