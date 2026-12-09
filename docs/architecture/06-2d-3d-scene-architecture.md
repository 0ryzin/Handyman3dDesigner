# 06 · 2D and 3D Scene Architecture

## 1. One document, three derived representations

```mermaid
flowchart LR
  Doc["Design document<br/>(core-model)"] --> Geo["Derived geometry<br/>(geometry crate)"]
  Geo --> IR["Drawing IR<br/>(drawing crate)<br/>vector: lines, arcs, fills,<br/>hatches, text, dimensions"]
  Geo --> SD["Scene Description<br/>(scene crate)<br/>meshes, instances, materials,<br/>lights, cameras, environment"]
  IR --> P2D["2D editor canvas"]
  IR --> PDF["PDF / print"]
  IR --> DXF["DXF / SVG export"]
  SD --> V3D["Design Mode<br/>(three.js)"]
  SD --> QR["Quick Render<br/>(in-app path tracer)"]
  SD --> FR["Final Render<br/>(Cycles worker)"]
```

The **Drawing IR** and the **Scene Description** are both produced by Rust code from the same document. Neither the 2D editor nor the 3D viewport invents geometry of its own. That is how the plan, the 3D view, the printed drawing and the photorealistic render always agree.

## 2. The 2D technical design system

### 2.1 Drawing IR

A renderer-neutral, units-true vector description:

- primitives: polyline, arc, circle, filled polygon (with holes), hatch pattern, text (font, size in mm on paper), image;
- semantic layers: walls-cut, walls-beyond, openings, products, worktops, appliances, services, dimensions, annotations, grid;
- line weights in mm on paper (ISO 128-style: 0.13 / 0.18 / 0.25 / 0.35 / 0.5 / 0.7), line types (continuous, hidden, centre);
- **dimension objects** that remain parametric (linear, aligned, angular, radial, chain, running/ordinate) and carry references to the model points they measure, so they update automatically;
- sheet composition: title block (from the business profile), scale, north arrow, revision table, key.

One IR feeds every output, so on-screen equals PDF equals print equals DXF.

### 2.2 Views

| View | Generated from |
|---|---|
| Floor plan | Horizontal cut through walls at a configurable height; products below the cut drawn in plan, wall units dashed (convention) |
| Wall elevations | One per wall surface: wall outline, openings, ceiling slope, base and wall units, worktop, splashback, tiles, sockets/services |
| Installation plan | Floor plan plus setting-out dimensions to cabinet edges, service positions (water, waste, gas, electrical points), clearances |
| Worktop plan | Worktop pieces with joints, cut-outs (sink, hob), edge profiles: feeds SmartCut |
| Tile setting-out | Elevation with tile grid, start lines, cut tiles highlighted: feeds SmartMaterials |
| Reflected ceiling plan (later) | Lights, extractor, ceiling slopes |

### 2.3 The 2D editor (UI side)

- **Rendering:** a custom Canvas 2D renderer with retained display lists per layer, viewport culling, and a quadtree spatial index for hit-testing and snapping. Canvas 2D is hardware-accelerated in Chromium/WebView2 and fast enough for many thousands of primitives. Moving to WebGL drawing later is possible because the renderer consumes the IR, not ad-hoc shapes.
- **Tools:** draw walls (click-click or type lengths), draw room by outline, place openings on walls, place products, dimension, measure, annotate.
- **Precision input for non-CAD users:**
  - typed lengths while drawing ("3600 ↵", then "90° ↵");
  - editable dimension labels: click a dimension, type a new value, and the model moves;
  - snapping to wall faces, ends, midpoints, intersections, perpendicular and parallel, product edges, and a 10 mm grid;
  - constraint hints ("parallel to wall 2", "aligned with sink centre") shown, not hidden.
- **Measurement guarantees:** the editor never quietly rounds. Values shown are model values, with display rounding only.

## 3. The 3D design system (Design Mode)

### 3.1 Scene Description

The scene crate converts derived geometry plus placed products into:

- mesh resources (room shell meshes per semantic surface; product meshes by asset hash);
- instances (a product placed six times is one mesh, six transforms, which is cheap to draw);
- materials, expressed in our own material model ([07](07-rendering-strategy.md#6-material-model));
- lights (ceiling downlights, pendants, under-cabinet strips, windows as sky portals), cameras, environment (HDRI, sun position, time of day).

It is streamed to the UI as **binary buffers** (vertex and index data) over Tauri's raw IPC channels, not JSON. Large JSON payloads are slow because encoding runs on the WebView's UI thread. Unchanged meshes are never resent.

### 3.2 Viewport (three.js)

- A scene manager mirrors the Scene Description: it creates, updates and disposes three.js objects by ID. Neither React nor other UI code creates 3D objects directly. React talks to the scene manager through a small typed API, which keeps three.js replaceable.
- **Navigation:** orbit, pan, zoom (default); walk-through at eye height (1.6 m) with collision against walls; top and elevation cameras; saved views.
- **Selection is shared across 2D and 3D:** selecting a unit in the plan highlights it in 3D and vice versa, through the same entity ID.

### 3.3 Object placement and snapping

- Products are placed with **semantic snapping**:
  - base units snap to walls, other base units and corners;
  - wall units snap to standard heights (configurable per business, for example the underside at 1,450 mm from the floor);
  - tall units align with wall-unit tops;
  - appliances snap into housings;
  - sanitaryware snaps to walls with its required set-out from adjacent walls.
- Collision and overlap are checked with BVH (three-mesh-bvh) in the UI for instant feedback during drags. The authoritative fit and clearance verdict comes from SmartFit and SmartClearance in the core.
- Runs: placing several base units creates a *run*, which automatically generates the worktop, plinth, end panels and fillers as parametric items (all editable).

### 3.4 Realism in Design Mode (no grey placeholders)

Design Mode shows real product colours, textures and finishes, with lighting and shadows, from the first milestone that has products in it. See [07-rendering-strategy.md](07-rendering-strategy.md) for the techniques and quality tiers.

## 4. Level of detail and memory management

| Technique | Purpose |
|---|---|
| Product LODs (LOD0 detailed, LOD1 medium, LOD2 box-with-texture) | Distant or small items cost less; Standard-Lite uses LOD1 for distant products |
| Instancing | Repeated items (handles, downlights, tiles) drawn in one call |
| KTX2 / Basis Universal textures | Textures stay compressed in GPU memory (often 4–8× less video memory than PNG/JPG) |
| Texture resolution caps per quality tier | 2K on Standard-Lite, 4K on High and High+ (Final Render always uses full resolution) |
| Tile surfaces as tiled textures + normal maps | Not one mesh per tile in Design Mode. The Cycles render can use real tile geometry where it matters |
| Resource reference counting | Meshes and textures disposed when no instance uses them (three.js does not do this automatically) |
| Frustum culling + room-based visibility | Only render the room you are in plus what is visible through openings |

## 5. Synchronisation and responsiveness

- The core sends **ChangeSets** containing entity updates, IR deltas and mesh buffer deltas.
- The UI applies them in one animation frame: the plan, 3D view and quote panel update together.
- During drags, the UI moves the visual object immediately, the core sends lightweight previews (geometry plus rule warnings), and one command is committed on release.
