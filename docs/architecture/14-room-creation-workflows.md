# 14 · Room Creation Workflows (Five Methods, One Room Model)

> **New in revision 3 (2026-12-09).**
>
> - **Principle:** users are never forced to draw a floor plan. They pick the method that suits the room and their experience, and every method produces the same universal room model ([05](05-room-geometry.md)).
> - **Decision:** [ADR-0015](../adr/0015-universal-room-model-and-creation-methods.md).

## 1. Overview

```mermaid
flowchart LR
  subgraph Front["Authoring front-ends (UI + small Rust 'author' modules)"]
    M1["1 · Basic Room Shapes<br/>numbers only"]
    M2["2 · Predefined Layouts<br/>diagram + section dims"]
    M3["3 · Guided Room Builder<br/>wall-by-wall wizard"]
    M4["4 · Custom Room Builder<br/>draw & edit in 2D"]
    M5["5 · Direct 3D Creation<br/>build & edit in 3D"]
  end
  CMD["Room commands<br/>(CreateRoomFromLoop, SetWallLength,<br/>SetCornerAngle, InsertCorner, MoveNode,<br/>AddOpening, AddFeature, …)"]
  SOL["Room solver<br/>(constraints → geometry,<br/>conflict explanations)"]
  MOD[("Universal room model<br/>wall graph · rooms · openings ·<br/>features · ceilings · constraints")]
  OUT["3D Design Mode · Render Mode · 2D plans ·<br/>elevations · quantities · placement · quotes"]

  M1 & M2 & M3 & M4 & M5 --> CMD --> SOL --> MOD --> OUT
  MOD -->|"current room shown in<br/>any compatible method"| Front
```

- Every method emits the **same commands**, which become undoable entries in the project journal.
- Every entered value becomes a **dimension constraint** with source "user".
- The **room solver** turns constraints into geometry, and explains conflicts in plain English.
- Every method ends with the same step: **add doors, windows and features**, then **Create room**. The room appears immediately in the 3D workspace.

### Common flow (all methods)

1. Choose a **room type** (kitchen, bathroom, bedroom… or "Other"). This only sets defaults (wall thickness, ceiling height, suggested products); it can be changed later.
2. Choose a **creation method**.
3. Enter the **measurements** (in mm, cm or m; every field accepts units).
4. **Doors and windows** step: a simple panel per wall ([15](15-openings-and-architectural-features.md)).
5. **Create room** → the 3D view opens inside the room, with the camera at a natural viewpoint.
6. Start designing. Any room can be refined later using any method that can express it ([§7](#7-switching-methods-on-an-existing-room)).

Defaults (editable at every step):

- ceiling height 2,400 mm;
- internal wall thickness 100 mm;
- external wall thickness 300 mm;
- lengths measured to interior faces.

## 2. Method 1: Basic Room Shapes (beginners, no drawing)

**For:** simple rooms such as a rectangular bathroom or a square bedroom.

| Shape | Inputs |
|---|---|
| Rectangle | Length, width, ceiling height |
| Square | Side, ceiling height |
| Rectangle with one angled (chamfered) corner | Length, width, chamfer leg lengths (or chamfer length + angle) |
| Rectangle with recess | Length, width, recess width, depth, position |
| Rectangle with projection (for example a chimney breast) | Length, width, projection width, depth, position |
| Regular polygon (for example an octagonal turret or a hexagonal garden room) | Sides, side length or across-flats, height |

**Screen:** a shape picker with simple icons, then a form beside a live, labelled diagram that updates as numbers are typed. Each wall is labelled A, B, C… so the doors-and-windows step can refer to them.

**Validation:** positive lengths, recess smaller than its wall, and so on, with messages next to the field.

**Result:** a `CreateRoomFromLoop` command plus constraints, with template metadata `rectangle {length, width}`.

## 3. Method 2: Predefined Room Layouts

**For:** common irregular geometries.

| Layout | Sections and dimensions shown on the diagram |
|---|---|
| L-shape | 6 edge dimensions (A–F); the diagram highlights which pairs must add up |
| U-shape | 8 edge dimensions |
| T-shape | 8 edge dimensions |
| Rectangle + rear extension (full or partial width) | Main room L×W; extension L×W; offset from left wall |
| Rectangle + side return extension | As above, side return |
| Room with bay window (square, 45° or curved-later) | Room L×W; bay width, depth, splay angle |
| Room with chimney breast and two alcoves | Room L×W; breast width, depth; alcove widths (derived/validated) |
| Galley with end window | Length, width |
| Open-plan kitchen-diner (two zones) | Zone dimensions and partial partition |
| Conservatory (Victorian 3-facet, 5-facet, Edwardian, lean-to) | Width, projection, facets, dwarf-wall height, roof pitch |

**Screen:**

- A gallery of layout diagrams.
- Selecting one shows a **large diagram with every section labelled and an input box positioned on each edge**.
- As the user types, a **live 3D preview** updates beside the diagram.

**Validation:** the system knows each layout's closure rules. For example, in an L-shape A = C + E and B = D + F. It shows which inputs are free and which are **derived**: derived values are calculated and shown greyed, and the user can override them, in which case the solver reports the mismatch.

> "Wall A (4,200 mm) should equal C + E (2,400 + 1,750 = 4,150 mm). Either A or one of C/E is wrong by 50 mm. Which did you measure most recently?"

**Result:** the same `CreateRoomFromLoop` command, with constraints and template metadata. All dimensions remain editable later in the same diagram form while the room still matches the template.

## 4. Method 3: Guided Room Builder (recommended workflow)

**For:** rooms that don't fit a template, built by someone who has never used design software. It should feel like **measuring the room with a helper**, not like CAD.

### 4.1 The workflow

```mermaid
flowchart TB
  S["Start: 'Stand in a corner and face along a wall.'<br/>Enter ceiling height (and wall thickness if known)"] --> W["Wall 1: enter its length"]
  W --> T{"At the end of this wall,<br/>which way does the next wall go?"}
  T -->|"Turn left 90°"| N[Next wall]
  T -->|"Turn right 90°"| N
  T -->|"Angled corner → enter angle or pick 45°/135°"| N
  T -->|"Carries straight on<br/>(e.g. wall changes thickness/material)"| N
  N --> F{"Add features to this wall now?<br/>(door, window, opening, recess, chimney breast)"}
  F -->|optional| W2["Enter feature + position from this corner"]
  F --> W
  W --> C{"Back where you started?"}
  C -->|"'Close the room'"| X["Closure check:<br/>does the outline close?"]
  X -->|"closes within tolerance"| D["Review screen"]
  X -->|"gap or overlap"| E["Plain-English fix-up:<br/>which measurement is likely wrong,<br/>suggest a diagonal check, or auto-close options"]
  E --> D
  D --> R["Create room → 3D"]
```

### 4.2 Screen design

- **Left: one question at a time,** in plain language with a small illustration. For example: *"Measure the wall in front of you, from the corner to the next corner. Measure at about waist height, above any skirting."*
- **Right: a live top-down sketch.** It grows wall by wall, the current wall is highlighted, and every entered length is labelled. It also shows a **live mini 3D preview**.
- **Big, friendly turn buttons:** ⟲ *Turn left*, ⟳ *Turn right*, ↗ *Angled corner…*, ↑ *Continues straight*. The angled option shows a protractor graphic with common presets (45°, 135°) and an exact angle box. It can also accept "I don't know the angle". The builder then asks for a **check measurement** (a diagonal or a set-back distance) and computes the angle.
- **Back / Edit any wall:** click any wall in the sketch or list to change it. Later walls stay attached and the solver re-closes.
- **Add a section:** shortcuts for "add an alcove here", "add a chimney breast here" and "add a bay here". These insert the right group of walls with labelled inputs, so users don't have to construct them wall by wall.
- **Progress hint:** "You've measured 5 walls. When you're back at your starting corner, press **Close the room**."

### 4.3 Closure and inconsistency detection

When the user closes the room, the solver checks the outline:

- **Closes within tolerance** (default ±10 mm, configurable): accepted; the small difference is spread across the walls by least squares and reported ("closed with a 4 mm adjustment").
- **Gap or overlap beyond tolerance:** the builder explains it in plain English and offers fixes:
  - **Which value is suspect:** the solver identifies the measurement(s) whose change best closes the room, for example "Wall 4 looks 120 mm too short, or the corner between walls 3 and 4 isn't exactly 90°".
  - **Ask for a check measurement:** "Measure the diagonal from the corner by the door to the far corner". One diagonal usually fixes an out-of-square room, and the solver uses it.
  - **Auto-close options:** (a) adjust the last wall; (b) make the last corner not-quite-square; (c) spread the error. Each choice is previewed on the sketch.
- **Impossible shapes** (self-intersecting, zero-area): the sketch highlights the crossing walls and suggests the turn that was probably entered wrongly.

### 4.4 Why this design

- It matches how people physically measure a room: walking round, wall by wall.
- One decision per screen, and turns are chosen by direction rather than by coordinate.
- Diagonals and check measurements are introduced only when needed, which teaches good practice without jargon.
- It produces the same constraints as an expert would enter in the Custom Builder.

## 5. Method 4: Custom Room Builder (advanced, drawing-based)

**For:** experienced users and unusual geometry (diagonal walls, conservatories, complex extensions).

- **Workspace:** the 2D plan view ([06](06-2d-3d-scene-architecture.md#3-the-2d-workspace-optional)).
- **Tools:**
  - draw walls (click-click, or **type a length and an angle at each point**);
  - draw a room outline;
  - add a point on a wall;
  - move points (drag or type coordinates and offsets);
  - split or join walls;
  - set an individual wall's length, angle, thickness or height;
  - chamfer a corner;
  - insert an alcove, recess, chimney breast or bay;
  - offset a wall;
  - mirror.
- **Precision:**
  - every drawn element shows editable dimensions; click a dimension, type a new value and the model updates;
  - snapping to points, midpoints, perpendicular, parallel, extension lines and a grid;
  - constraint glyphs (⊥, ∥, fixed length) can be added or removed;
  - nothing is committed from mouse position without showing the exact value.
- **Supports:**
  - diagonal walls and angled corners;
  - irregular shapes;
  - alcoves and recesses (as wall geometry in M1, as parametric features from M2);
  - chimney breasts;
  - extensions (multiple rooms sharing walls);
  - conservatory facets;
  - unusual arrangements.
- **Validation:** the solver's under- and over-constrained warnings are shown on the drawing (red dimension = conflict, dashed = not yet fixed by a measurement).

## 6. Method 5: Direct 3D Room Creation and Editing

**For:** users who think in 3D, and for adjusting any room without leaving the 3D workspace. This method is also the editing layer for rooms created by Methods 1–4.

### 6.1 Creating in 3D

1. Choose **Create room in 3D**.
2. A floor grid appears in the 3D view, with a ghosted default room (4 × 3 m) to start from or clear.
3. **Draw on the floor:** click to place corners on the floor plane. A floating **dimension label** follows the cursor; type a number at any time to fix the length, and an angle to fix direction. Walls rise to the ceiling height as they are drawn.
4. **Close** by clicking the first corner or pressing **Close**. Then add openings directly on walls.

### 6.2 Editing in 3D (any room)

| Interaction | Behaviour |
|---|---|
| Select a wall | Wall highlights; on-wall labels show length, height and thickness; an **inspector** panel gives exact numeric fields |
| Drag a wall's face handle | Moves the wall parallel to itself; neighbouring walls stretch; live dimension to the opposite wall; type a number while dragging for an exact value |
| Drag a corner handle (shown on the floor) | Moves the corner; can make a corner angled; numeric entry for exact position or angle |
| Split / add corner | Click a point on a wall's base line to insert a corner, for example when a corner turns out to be diagonal |
| Wall height / ceiling | Drag the top edge or type; ceiling zones and slopes adjusted from the ceiling inspector |
| Openings | Drag along the wall with live distances to both corners; resize by edge handles; **type exact distance from a chosen reference** |
| Measure tool | Click two points: exact distance from the model; angle tool; area tool |
| Section view | Optional cut-away (hide the nearest walls or show a plan-height cut) so the interior is always visible and editable |

Every 3D edit is the same command used by the other methods, so the 2D plan, drawings and constraints stay in sync.

## 7. Switching methods on an existing room

| Room's current state | Can be edited with |
|---|---|
| Still matches its basic shape | Basic Shapes form ✔, Predefined form (if applicable) ✔, Guided ✔, Custom ✔, Direct 3D ✔ |
| Still matches its predefined layout | Predefined form ✔, Guided ✔, Custom ✔, Direct 3D ✔ |
| Any closed straight-walled room | Guided (as a wall-by-wall list, starting from any corner) ✔, Custom ✔, Direct 3D ✔ |
| Room with features, curves or multi-room arrangements | Custom ✔, Direct 3D ✔. Guided shows the outline but routes feature edits to the inspector |

**Example from the brief:** a user creates a 3.6 × 2.4 m rectangular bathroom, then discovers one corner is diagonal.

1. In 3D (or Custom), they click **Add corner** on the wall near that corner, or select the corner and choose **Chamfer corner**.
2. They type the two chamfer legs (for example 400 mm and 400 mm).
3. The room keeps its doors, windows, finishes and products. The template form is retired with a notice, and everything else continues unchanged.

The Guided Builder can also reopen the room as its wall list, where the user changes "turn right 90°" at that corner to "angled corner".

## 8. Implementation notes

- **Front-ends:** front-end code is TypeScript UI plus small Rust **author modules**: `basic-shapes`, `layouts`, `guided`. These translate inputs into commands and constraints. All geometry is in the shared Rust crates.
- **Layout templates:** templates are data (TOML: edges, closure equations, diagram SVG, default values), so new layouts can be added without code.
- **Testing:** each front-end has tests proving it produces the expected constraints, and cross-method round-trip tests prove the same room results ([05 §6](05-room-geometry.md#6-testing)).
- **Accessibility:** all builders are fully usable from the keyboard with typed values. The mouse is never required for precision.
