# 15 · Doors, Windows, Openings and Architectural Features

> **New in revision 3 (2026-12-09).**
>
> - **Principle:** a room is never an empty box. Openings and architectural features are first-class parts of the room model.
> - They **cut real holes** in walls, appear in 3D, plans, elevations, measurements and drawings, and constrain product placement.

## 1. What is supported

| Category | Types | Milestone |
|---|---|---|
| Doors | Single hinged; **double / French**; **sliding** (pocket or surface track); bi-fold; stable; glazed door; external door with sidelight | M1: single, double, sliding; M2: others |
| Windows | Casement (side- or top-hung); fixed; tilt-and-turn; sash; bay assembly; **roof window** (in sloped ceiling) | M1: casement, fixed; M2: others incl. roof window |
| Openings without doors | Archway (square or round head), pass-through, serving hatch | M1: square opening; M2: arched, hatch |
| Large openings | Bi-fold or sliding patio doors, garage doors (up-and-over, roller, sectional) | M2 / M10 |
| Architectural features | Chimney breast, fireplace (with hearth and surround), alcove, recess, column/pillar, bulkhead, boxing-in (pipes), step/level change, dwarf wall (conservatory) | M2 (alcoves and recesses as plain wall geometry in M1) |
| Ceiling variations | Flat zones at different heights, sloped planes, vaulted, dormer, roof lantern | M2 (sloped/zones), M10 (dormer, lantern) |

## 2. How an opening is represented

```text
Opening {
  id, kind (door.single | door.double | door.sliding | window.casement | window.fixed | opening.square | ...),
  host: Wall id (or Ceiling plane id for roof windows),
  position: { reference: CornerStart | CornerEnd | Opening(id) | WallCentre, edge: Left|Right|Centre, distance_mm },
  width_mm, height_mm,          // structural opening, or frame outside size (user chooses which they measured)
  sill_height_mm (windows), head_height_mm (derived or entered),
  frame: { profile, width_mm, depth_mm, position_in_wall: inner|centre|outer|offset_mm },
  reveal: { depth (derived from wall thickness), lining?, sill board? },
  leaves: [ { width_share, hinge_side: Left|Right, opens: In|Out, swing_angle_max, glazing? } ],
  sliding?: { track: surface|pocket, direction },
  hardware: { handle_side, handle_height } (for drawings and clearance),
  catalogue_ref?: product variant (for actual door/window products and pricing),
  constraints: [measured references the user typed]
}
```

**Key decisions and why:**

- **Position is a measured reference, not a coordinate.** The user types "door 150 mm from the left corner", exactly as they measured it. If the wall is later lengthened from the other end, the door stays 150 mm from that corner. The reference can be changed (for example "centre on wall", "600 mm from window W1").
- **The user chooses what their width means:** the structural opening (as measured on site with the old door removed) or the frame outside size. The system derives the other from the frame profile, preventing a classic installer error.
- **Openings are hosted by walls**, so they move, rotate and resize with their wall and are removed with it.

## 3. Real openings in the geometry

1. **Wall cutting:** the opening's structural rectangle (or arch profile) is cut through the wall solid. Simple rectangular openings in straight walls are generated analytically (exact and fast). Arches, openings near slopes or corners, and openings in angled or curved walls use Manifold boolean operations.
2. **Reveals and sills:** the cut faces become reveal surfaces, with their own semantic IDs, so they can take paint, tiles or plaster finishes. Window boards and sills are generated.
3. **Frames, leaves and glass:** parametric 3D components are generated from the opening parameters:
   - frame profile, door leaf (panelled or flush, finish), glazing (glass material with correct thickness and IOR for Render Mode), handle, threshold;
   - door leaves are shown at a chosen opening angle (closed by default; open in presentations if wanted).
4. **Validation:**
   - openings must fit inside the wall, below the ceiling (including slopes) and clear of other openings and wall junctions by a minimum distance;
   - the head must sit at least a minimum distance below the ceiling (warning, not error, since lintels vary);
   - conflicts are shown with explanations and suggested fixes.

## 4. Adding and editing openings (intuitive input)

**During room creation (all five methods):** a **Doors & Windows** step lists the room's walls (A, B, C… as labelled on the diagram). For each opening:

1. Choose type (picture tiles: door, double door, sliding door, window, opening…).
2. Choose the wall (click on the diagram or pick from the list).
3. Enter width and height (and sill height for windows).
4. Enter the **distance from a corner** (the diagram shows which corner is "left" when facing the wall from inside) or choose "centred".
5. Choose opening direction and hinge side with **visual toggles** showing the swing in plan (in/out × left/right).
6. Optionally adjust the frame (profile, width, position in wall).

A live diagram and 3D preview update as values are typed.

**After creation (3D or 2D):**

- select an opening to get handles and an inspector;
- drag along the wall with live distances to both corners and neighbouring openings;
- resize by edge handles;
- type exact values at any time;
- flip swing or hinge with one click;
- duplicate, move to another wall, or delete.

All edits are undoable commands.

## 5. In drawings and measurements

| Output | Representation |
|---|---|
| Floor plan | Wall break with jambs; door leaf line and **swing arc** (to convention); sliding doors with track lines; windows with frame and glazing lines and sill line; openings labelled (D1, W1…) |
| Wall elevations | Opening outline with frame, leaf and glazing divisions; sill and head heights dimensioned; hinge side indicated |
| Dimensions | Automatic opening dimensions (position from corners, width, height, sill); running dimensions along walls |
| Schedules | Door and window schedule (type, size, swing, frame, finish) for technical drawing sets |
| Quantities | Wall areas net of openings; skirting net of door openings; architrave lengths |

## 6. Interaction with products and placement

- Each opening generates **clearance volumes**:
  - door swing arc (as a 3D wedge to door height);
  - sliding door stack zone;
  - window opening sweep;
  - access zone in front of doors;
  - the opening's own void (nothing may sit inside it).
- **Placement rules:**
  - products cannot be placed through an opening void (blocked with explanation);
  - products intersecting a swing or access zone are **flagged** with severity: warning for a wall unit over a window, error for a base unit blocking a door swing;
  - a "move clear" fix is offered where possible.
- **Window-aware rules:**
  - for example, a wall unit must not cover a window, and a tall unit must not block a window;
  - a tap must clear an inward-opening casement over the sink (via SmartClearance);
  - a radiator must not sit in a door swing.
- These checks are part of SmartClearance ([09](09-smart-systems.md)) and run continuously as products move.

## 7. Architectural features

| Feature | Representation | Notes |
|---|---|---|
| Chimney breast | Projection from a wall: width, depth, height (to ceiling or partial); optional hearth and fireplace opening | Creates new wall surfaces (front and returns) and two alcoves automatically |
| Fireplace | Opening in a chimney breast + hearth (floor zone) + optional surround product | Clearance zone in front of the hearth |
| Alcove / recess | Inward offset of a wall span: width, depth, height (full or partial, e.g. a niche) | Full-height alcoves are ordinary wall geometry; partial ones (niches) are features |
| Column / pillar | Free-standing or wall-attached prism: section and height | Blocks placement; finishable surfaces |
| Bulkhead / boxing-in | Box along a wall or ceiling: section and length | Typical for pipes; affects wall-unit heights (SmartFit) |
| Step / level change | Floor zone with height offset | Affects door heights and product floor level |
| Sloped ceiling / roof window | Ceiling plane with pitch; roof window hosted by the plane | Walls and tall units trimmed and checked |
| Dwarf wall (conservatory) | Wall with low height and glazed frame above | Represented as a wall + window band |

Features are parametric and hosted, so they move with their walls and keep their measured dimensions.
