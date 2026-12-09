# 05 · Room Geometry Architecture

Room geometry is the foundation every other system stands on: drawings, 3D, product fitting, clearances, quantities, cutting and quotes. It must handle real houses, not idealised boxes. This document defines how.

## 1. Requirements

| Must support (v1) | Must support (later milestones) |
|---|---|
| Rectangular and **any-angled** rooms (non-90° corners, out-of-square rooms) | Curved walls (arc segments), bay windows with curved returns |
| Walls of any thickness; internal and external walls; stud/solid types | Multiple storeys and stairs |
| Wall joins (L, T, X, angled) that stay watertight | Sloped walls (attic knee walls) |
| Openings: doors, windows, arches, serving hatches, with sill/head heights, frames, reveals | Dormers |
| Chimney breasts, alcoves, boxing-in (pipes), pillars, bulkheads | Imported survey data (laser measure device files) |
| Flat ceilings at any height; **sloped/pitched ceiling planes** (loft rooms, en-suites under eaves) | Vaulted ceilings with multiple planes |
| Floors with level changes (step down) | |
| Accurate areas, perimeters, wall areas net of openings, volumes | |

## 2. Units and precision

- **Stored lengths:** integer **micrometres** (`i64`), so 1 mm = 1,000 units. Integers avoid cumulative floating-point drift: a wall typed as 3,600 mm stays exactly 3,600 mm forever.
- **Computation:** `f64` with explicit tolerances: 0.01 mm for coincidence and 0.001° for parallelism. All comparisons go through one `tol` module.
- **Display:** millimetres by default, metres, or feet and inches, with user-chosen rounding. Display rounding never feeds back into stored values.
- **Angles:** stored as exact direction vectors where possible, and as degrees with 1e-6 precision where the user enters angles.

## 3. The model: a wall graph, not a list of boxes

```mermaid
flowchart LR
  N1((Node A)) -- "Wall 1 (100 mm, interior face aligned)" --> N2((Node B))
  N2 -- "Wall 2 (100 mm)" --> N3((Node C))
  N3 -- "Wall 3 (275 mm external)" --> N4((Node D))
  N4 -- "Wall 4" --> N1
  N2 -- "Wall 5 (partition)" --> N5((Node E))
```

- **WallNode:** a point in plan (x, y) per level.
- **Wall:** connects two nodes and has:
  - a thickness;
  - an *alignment*, meaning which line the user measured: interior face, centre line or exterior face. Tradespeople measure interior faces, so that is the default;
  - a height profile (constant, or start and end heights for walls under slopes);
  - a construction type (solid, stud, external cavity), used for fixing advice;
  - optional *features* along its length: a chimney breast projection, an alcove or a recess.
- **Room:** a face of the planar wall graph, found automatically with a half-edge structure: closed loops of wall faces become rooms. Users can also draw a room outline directly and walls are created from it.
- **Opening:** belongs to one wall, at a position along it, with width, height and sill height. The opening type (door, window, arch, hatch) defines frame and reveal geometry and its 2D symbol (swing arc, glazing lines).
- **Boundary features:** chimney breasts, boxing and pillars are solids attached to walls or floors that subtract from room space and create new wall *surfaces* to dimension and finish.
- **Ceiling:** one or more planes per room. A flat ceiling is one horizontal plane. A loft room adds sloped planes defined by a pitch, an eaves height and a direction. Walls are trimmed by the ceiling planes.

## 4. From graph to geometry (the pipeline)

```mermaid
flowchart TB
  A[Wall graph + parameters] --> B[1. Wall footprints<br/>offset each wall to its thickness]
  B --> C[2. Joins<br/>resolve L/T/X/angled junctions<br/>by polygon booleans: Clipper2]
  C --> D[3. Room faces<br/>half-edge face detection<br/>interior polygons per room]
  D --> E[4. Extrusion<br/>wall solids to height profile,<br/>trimmed by ceiling planes]
  E --> F[5. Openings<br/>cut via boolean difference: Manifold;<br/>add reveals, frames, sills]
  F --> G[6. Surfaces<br/>split into named surface regions<br/>for finishes, tiles, dimensions]
  G --> H[Outputs: 3D meshes · 2D plan IR ·<br/>elevations IR · quantities · rule inputs]
```

1. **Wall footprints:** each wall's centre line is offset by its thickness and alignment into a polygon band.
2. **Joins:** bands are unioned with **Clipper2** (Boost licence; robust integer-coordinate polygon clipping and offsetting). The union yields clean, mitred junctions for any angle. This step is where most naïve room planners go wrong.
3. **Room faces:** interior loops of the wall graph give each room's floor polygon (holes for pillars).
4. **Extrusion:** wall solids are built from the joined footprint and each wall's height profile, then clipped by ceiling planes.
5. **Openings:** cut with **Manifold** (Apache 2.0), a 3D mesh boolean library designed to always produce valid, watertight ("manifold") output. Simple rectangular openings in straight walls are generated analytically (faster and exact), and Manifold is used for complex cases (openings near slopes, splayed reveals, intersecting features).
6. **Surfaces:** every visible face is assigned a **semantic surface ID**, for example `wall:7f3…/interior/segment-2` or `ceiling:…/plane-1`.

### Stable surface identity (the "topological naming" problem)

If a user tiles "the wall behind the sink" and then moves a window, the tiling must stay on that wall. So finishes, tile layouts, dimensions and annotations bind to **semantic surface IDs derived from the model** (wall, side, span between openings), never to mesh triangle indices. This is a known hard problem in CAD (FreeCAD's long-running topological naming issue is the classic example). Designing it in from day one is far cheaper than retrofitting it.

## 5. Incremental rebuild

Editing one wall must not rebuild the house. The pipeline records dependencies (wall → adjacent joins → rooms → surfaces → placed products and their fit checks) and rebuilds only the affected region. Target: under 16 ms for a single-wall edit in a typical kitchen on the minimum laptop. The geometry crate exposes `rebuild(changed_ids) -> DerivedGeometryDelta`.

## 6. Measurement input (SmartMeasure integration)

Real rooms are rarely square. SmartMeasure ([09](09-smart-systems.md)) supports how tradespeople actually measure:

- wall lengths plus **diagonals** to fix out-of-square rooms (trilateration);
- corner angles from a digital angle finder;
- heights at several points (sloping floors and ceilings);
- "running" measurements along a wall to openings and features.

It solves for the most consistent geometry (least-squares adjustment), reports the residual ("this room is 14 mm out of square across the diagonal"), and flags measurements that disagree beyond tolerance.

## 7. Outputs consumed by other systems

| Consumer | Output |
|---|---|
| 3D viewport and renderers | Meshes per surface with UVs at real-world scale (1 UV unit = 1 m), so a 600 × 600 mm tile texture is correct on every wall |
| Drawing IR | Plan cut at 1.0–1.2 m (configurable): wall poché, openings with swing arcs, dimension chains. Elevations per wall: wall outline, openings, ceiling slope line, products |
| SmartFit / SmartClearance | Exact clear spaces, wall planes and opening envelopes (door swing volumes) |
| Quantities | Net wall areas (minus openings), floor area, perimeter, skirting length (minus door openings), ceiling area including slopes |

## 8. Testing strategy for geometry

- **Fixture library** of increasingly hard rooms: rectangle → L-shape → out-of-square → angled bay → chimney breast with alcoves → loft room with two slopes and a dormer → open-plan with partitions. Each fixture has hand-checked areas and lengths.
- **Property tests (proptest):** random valid wall graphs must always produce closed rooms, non-overlapping wall solids, watertight meshes, net areas that never exceed gross areas, and openings fully inside their host walls.
- **Round-trip tests:** model → Drawing IR → measure dimensions → equals model.
- **Performance benchmarks** for incremental rebuild.

## 9. Delivery in stages (complexity is not underestimated)

| Stage | Milestone | Scope |
|---|---|---|
| G1 | M1 (core) – M2 (complete) | Straight walls of any angle, thickness and alignment; joins; room detection; flat ceilings; areas |
| G2 | M2 | Openings with frames and reveals; chimney breasts, alcoves, boxing; semantic surfaces |
| G3 | M10 | Sloped ceiling planes; varying wall heights; floor level changes |
| G4 | M10+ | Curved walls; bay windows; multiple storeys |
