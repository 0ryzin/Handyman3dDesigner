# 05 · Universal Room Model and Geometry Engine

> **Revision 3 (2026-12-09).** Replaces earlier versions.
>
> - One universal room representation serves **all five room-creation methods**, every residential room type, Design Mode, Render Mode, drawings, quantities and product placement.
> - Related documents: [14 · Room creation workflows](14-room-creation-workflows.md), [15 · Openings and architectural features](15-openings-and-architectural-features.md), [06 · 3D-first workspace](06-2d-3d-scene-architecture.md), [16 · Room types](16-room-types.md).
> - Decision: [ADR-0015](../adr/0015-universal-room-model-and-creation-methods.md).

## 1. Why one model matters

If each creation method produced its own kind of room, every later system would have to understand five formats. That covers editing, measurement, openings, product placement, drawings, renders, quotes and cutting lists. Rooms could also not move from one method to another; for example, a "rectangle" could never gain a diagonal corner. So:

- **There is exactly one room model.** The five creation methods are *authoring front-ends*. Each one produces ordinary edit commands against that model.
- **No downstream system knows or cares how a room was created.**
- **Any room can be edited with any method that can express it** (see [14 §7](14-room-creation-workflows.md#7-switching-methods-on-an-existing-room)).

## 2. Units and precision

| Aspect | Rule |
|---|---|
| Canonical unit | **Millimetres.** Every length in the model, file format and API is a millimetre value |
| Storage | Fixed-point millimetres with three decimal places (internally an integer count of 0.001 mm). Typed values such as "2.45 m" are stored *exactly* (2450.000 mm). Long chains of angled walls don't accumulate floating-point drift. **This is storage exactness, not a claim of measuring accuracy** (see §3.4) |
| Computation | Double-precision floating point, with tolerances defined in one place (0.01 mm for coincidence, 0.001° for parallelism) |
| Input and display | **Millimetres, centimetres or metres** (the three supported units), chosen per user. Any input accepts explicit units ("245cm", "2.45 m", "2450"); a bare number uses the user's chosen unit. Display defaults to practical precision (whole mm / 0.1 cm / 0.001 m) and never feeds back into stored values |
| Angles | Stored as exact directions where possible; degrees with 0.001° precision where entered |
| Truth source | All geometry is computed from entered measurements. **Nothing is derived from screen positions** except while dragging, and even then the committed value is snapped and shown as an editable number |

## 3. The model

```mermaid
classDiagram
  class Project { units, levels[], variants[] }
  class Level { name, floor_elevation_mm, default_ceiling_mm }
  class WallGraph { nodes[], walls[] }
  class WallNode { id, x_mm, y_mm }
  class Wall { id, start, end, thickness_mm, alignment, height_profile, construction, curve? }
  class Room { id, room_type, name, boundary: WallLoop, floor, ceiling, features[], template?, constraints[] }
  class Opening { id, host_wall, kind, position_ref, width, height, sill, frame, leaves[], swing }
  class Feature { id, kind: chimney_breast|alcove|recess|column|fireplace|bulkhead|boxing|step|..., geometry }
  class Ceiling { zones[]: flat height | sloped plane | vaulted planes }
  class Floor { finish_zones[], levels/steps }
  class Constraint { kind: length|angle|parallel|perpendicular|fixed|equal|distance, refs[], value, source }
  class SurfaceId { semantic id: wall/side/span, floor/zone, ceiling/plane }

  Project --> Level
  Level --> WallGraph
  WallGraph --> WallNode
  WallGraph --> Wall
  Level --> Room
  Room --> Opening : via host walls
  Room --> Feature
  Room --> Ceiling
  Room --> Floor
  Room --> Constraint
```

### 3.1 Wall graph and rooms

- A **level** contains a **wall graph**: nodes (points in plan) joined by walls. Each wall has:
  - a thickness;
  - an **alignment**, meaning which face its length refers to (interior face by default, since tradespeople measure inside);
  - a **height profile**: constant, or different start and end heights, for walls under slopes;
  - a construction type: solid, stud or cavity;
  - an optional curve (arc), added in a later milestone.
- A **room** is a closed loop of wall faces in the graph, detected automatically. One level can hold several rooms. Adjacent rooms share walls, which allows an open-plan kitchen-diner, an en-suite off a bedroom, or an extension.
- A **room type** (kitchen, bathroom, bedroom, conservatory, garage…) is a property of the room, not a different model ([16](16-room-types.md)).

### 3.2 Ceilings and floors

- **Ceiling zones:**
  - flat, at any height;
  - **sloped planes**: pitch, eaves height and direction, for loft rooms, en-suites under the eaves and conservatory roofs;
  - **vaulted**: multiple planes.

  Wall height profiles and openings are trimmed by the ceiling automatically.
- **Floor zones:** finish areas, steps and level changes (for example a sunken extension).

### 3.3 Openings and features

- **Openings** (doors, windows, archways, pass-throughs, sliding, bi-fold and double doors, roof windows) are *hosted* by a wall or ceiling plane. Their position is a **measured reference** ("750 mm from the left corner"), not a free coordinate. Full design: [15](15-openings-and-architectural-features.md).
- **Features** (chimney breasts, fireplaces, alcoves, recesses, columns, bulkheads, boxing-in, steps) are parametric solids that add or remove space and create new wall surfaces.

### 3.4 Measurements: driving, derived and reference dimensions

Every dimension in the model has exactly one **role**:

| Role | Meaning | Examples | Edited by the user? |
|---|---|---|---|
| **Driving** | A measurement that **defines** the geometry. The solver must satisfy it exactly | Wall lengths typed in Basic Shapes; corner angles in the Guided Builder; ceiling height; a window's distance from a corner | Yes. Changing it changes the room |
| **Derived** | A value **calculated** from the geometry, never stored as truth | The fourth wall of a rectangle; the length of a chamfer's hypotenuse; floor area; perimeter; net wall area; the derived edge of an L-shape | No (shown greyed). The user can *promote* it to driving, which then demotes another driving value or creates a conflict to resolve |
| **Reference** | A measurement taken on site to **check** the room, not to define it | A diagonal; a second measurement of the same wall; a running measurement to a window | Yes. It never moves geometry; it is compared with the derived value |

**How the solver uses them:**

1. **Solve from driving dimensions only.** For each room it checks whether the driving set is:
   - **well-defined:** exactly one shape;
   - **under-defined:** "the shape isn't fixed yet; enter the angle at corner C or a diagonal";
   - **over-defined:** more values than needed. Extra driving values are checked for consistency; consistent ones are accepted and inconsistent ones are reported as conflicts.
2. **Compare every reference measurement** with the solved geometry. The difference is judged against a **practical measurement tolerance**:
   - default ±3 mm for lengths up to 5 m, ±5 mm above that, and ±0.5° for angles;
   - adjustable per measurement method (tape, laser).
3. **Report in plain English:**
   - *within tolerance:* "Diagonal checks out (measured 4,327 mm, room gives 4,325 mm)";
   - *outside tolerance:* a **conflict**, explained with the likely causes, ranked by how well each single correction would resolve every disagreement. For example: "The diagonal is 38 mm longer than walls A and B allow if the corner is square. Either corner A–B is about 1° out of square, or wall A or B was measured about 38 mm short. Re-measure wall A, or tick 'corner not square' to let the diagonal set the angle."
4. **No silent fixes.** The user chooses one:
   - correct a value;
   - change a measurement's role (for example, let the diagonal drive the corner angle);
   - accept the discrepancy (it is recorded in the project and shown on drawings if wanted).

**Practical precision, honestly presented:**

- **Units are millimetres, centimetres and metres only.** Input accepts any of the three; display uses the user's choice.
- **Display precision** defaults to **whole millimetres** (or 0.1 cm, or 0.001 m), the practical resolution of a tape or laser measure. Finer display is not offered for room dimensions.
- **Internal storage** uses three decimal places of a millimetre purely so that typed values are stored exactly and calculations don't drift. **It is not a claim of accuracy.**
- Derived values are **rounded for display** with "≈" when they are not whole millimetres (for example a chamfer hypotenuse "≈ 566 mm").
- Each measurement carries an **expected accuracy** (default from its method). Drawings can show tolerances, and checks use tolerances, never raw floating-point equality.

### 3.5 Template provenance (optional)

A room created from a basic shape or predefined layout remembers its **template**, for example `L-shape` with section dimensions A–F. While the room still matches the template, those parameters stay editable in the simple template form. If the user makes an edit the template cannot express, such as making one corner diagonal, the room **keeps all its geometry and constraints** and simply stops offering the template form, with a message ("this room is now a custom shape"). Nothing is lost.

## 4. From model to geometry (pipeline)

```mermaid
flowchart TB
  A["Wall graph + constraints"] --> S["1 · Room solver<br/>node positions from measurements"]
  S --> B["2 · Wall footprints<br/>thickness + alignment offsets"]
  B --> C["3 · Joins<br/>Clipper2 polygon booleans → clean L/T/X/angled junctions"]
  C --> D["4 · Room faces<br/>half-edge loops → floor polygons per room"]
  D --> E["5 · Extrusion<br/>height profiles, ceiling planes, floor steps"]
  E --> F["6 · Openings & features<br/>real cuts: analytic for simple cases,<br/>Manifold booleans for complex ones;<br/>reveals, sills, frames"]
  F --> G["7 · Semantic surfaces<br/>stable IDs for finishes, tiles, dimensions"]
  G --> H["Outputs: 3D meshes · Drawing IR (plans, elevations) ·<br/>quantities · placement & clearance data"]
```

- **Openings are real holes** in the wall solids, with reveals and sills, not objects laid over an intact wall ([15](15-openings-and-architectural-features.md)).
- **Incremental rebuild:** editing one wall or opening rebuilds only the affected region. Target: under 16 ms per edit on the recommended PC.

### Stable surface identity

Finishes, tile layouts, dimensions and annotations bind to **semantic surface IDs** (wall, side, span between openings), never to mesh triangles. Moving a window does not lose the tiling on that wall. This known CAD problem, "topological naming", is designed in from the start.

## 5. Outputs used by other systems

| Consumer | Output |
|---|---|
| 3D Design Mode and both renderers | Meshes per semantic surface with real-world UVs (textures are correctly sized everywhere) |
| Drawing IR | Floor plans with wall poché, opening symbols (door swings, window glazing), dimensions; elevations per wall with openings, features and products |
| Placement, SmartFit, SmartClearance | Clear spaces, wall planes, opening envelopes (door swing volumes, window zones) |
| Quantities | Floor area per zone, net wall areas (minus openings), skirting length (minus door openings), ceiling area including slopes, room volume |
| Measurement tools | Exact distances, angles and areas from the model, never from pixels |

## 6. Testing

- **Fixture rooms of increasing difficulty:**
  - rectangle;
  - L and U shapes;
  - out-of-square;
  - 45° bay;
  - chimney breast with alcoves;
  - loft en-suite with two slopes and a roof window;
  - conservatory with low walls and a glazed roof;
  - open-plan with extension.

  Each has hand-checked areas and lengths.
- **Round-trip tests across creation methods:** the same room built by Basic Shape, Predefined Layout, Guided Builder, Custom Builder and Direct 3D must produce identical geometry and constraints.
- **Property tests:** random valid rooms always close; wall solids never overlap; openings stay inside host walls; net areas ≤ gross areas; meshes are watertight.
- **Solver tests:** known over- and under-constrained cases produce the right explanations.

## 7. Staging

| Stage | Milestone | Scope |
|---|---|---|
| R1 | M1 | Straight walls at any angle; thickness and alignment; joins; room detection; flat ceilings per room; constraints and solver v1; doors and windows with real openings; units mm/cm/m |
| R2 | M2 | Features (chimney breasts, alcoves, recesses, columns, fireplaces, boxing, bulkheads); sloped and multi-zone ceilings; varying wall heights; floor steps; roof windows |
| R3 | M10 | Curved walls, curved bays, multiple storeys and stairs |
