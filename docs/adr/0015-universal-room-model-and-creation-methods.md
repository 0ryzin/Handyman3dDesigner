# ADR-0015: One universal room model; five creation methods are authoring front-ends over shared commands and a constraint solver

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

The owner requires five room-creation methods:

- Basic Room Shapes;
- Predefined Layouts;
- Guided Room Builder;
- Custom Room Builder;
- Direct 3D Creation.

No method may force floor-plan drawing. Rooms must be editable later with other methods (for example a rectangle that gains a diagonal corner). Doors, windows and features are essential. Every residential room type must be supported by the same engine. Dimensions are in millimetres, and geometry must come from measurements, not the screen.

## Decision

1. **One model:** wall graph + rooms + hosted openings + parametric features + ceiling zones + floor zones + **dimension constraints** ([05](../architecture/05-room-geometry.md)).
2. **Five authoring front-ends:** each translates user input into the **same room commands** (`CreateRoomFromLoop`, `SetWallLength`, `SetCornerAngle`, `InsertCorner`, `MoveNode`, `AddOpening`, `AddFeature`…) and **constraints** ([14](../architecture/14-room-creation-workflows.md)). No front-end owns geometry.
3. **A room solver** (2D geometric constraint solver with least-squares adjustment, shared with SmartMeasure):
   - computes geometry from the measurements entered;
   - reconciles redundant measurements;
   - explains over- and under-constrained situations in plain English.
4. **Template provenance:** rooms remember their basic or predefined template while they still match it, so the simple form stays available. Edits beyond the template keep all geometry and simply retire the form.
5. **Openings and features are hosted by walls or ceiling planes**, positioned by measured references, and cut real geometry ([15](../architecture/15-openings-and-architectural-features.md)).
6. **Room types are packs** of content and rules over the same engine ([16](../architecture/16-room-types.md)).

## Alternatives considered

- **Separate generators per method** (for example a rectangle generator producing its own mesh): fastest to demo, but creates five incompatible formats and makes method switching impossible. Rejected.
- **Pure direct-manipulation model without constraints** (geometry is just points): simpler, but loses the user's measured intent. Editing one wall would silently change others, and guided closure checks would have nothing to reason about. Rejected.
- **Full parametric CAD constraint system** (general 3D constraints): far more than interiors need, with high complexity and solver fragility. Rejected in favour of a focused 2D plan solver plus parametric heights and ceilings.

## Consequences

- The room solver is new, critical code. It needs thorough tests: known-answer fixtures, property tests, and over- and under-constrained cases.
- Cross-method round-trip tests become part of CI.
- Each front-end is thin and independently testable. New templates are data.
