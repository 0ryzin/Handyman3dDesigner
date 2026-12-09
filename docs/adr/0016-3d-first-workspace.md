# ADR-0016: The application is 3D-first; the 2D plan is an optional workspace

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

The owner wants the 3D design workspace to be the primary experience. After room creation, the user should immediately navigate, inspect, select walls, measure and place products in 3D. The 2D floor plan should be an additional workspace for precise editing and technical drawings, never compulsory.

## Decision

- **Default view:** the 3D workspace opens inside the newly created room. Precision comes from an **inspector with exact numeric fields**, on-object dimension labels, typed values during drags, and measurement tools that compute from the model.
- **Direct 3D editing** of walls, corners, heights, openings and products is available for every room, whatever method created it.
- **2D workspace:** available as a toggle or in Split view. It edits the same model with the same commands. Technical drawings are generated from the model regardless of whether the 2D workspace is used.
- **Avoiding hidden 2D steps:** Basic Shapes, Predefined Layouts and the Guided Builder use forms, diagrams and live previews, not a drawing canvas.

## Why

- It matches how customers and non-CAD users think about rooms.
- Precision is preserved through numbers, not mouse placement, so 3D-first does not reduce accuracy.
- A single model with shared commands makes "3D-first, 2D-optional" cheap to maintain. Both are views.

## Consequences

- 3D editing UX (handles, snapping, section cut, numeric entry during drags) is a significant part of Milestone 1 and needs usability testing with a first-time user (your dad).
- Drawing quality cannot depend on users having drawn in 2D. It is generated from the model, with automatic dimensioning rules.
