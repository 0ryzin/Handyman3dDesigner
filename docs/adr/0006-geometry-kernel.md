# ADR-0006: Geometry is our own wall-graph model on Clipper2 + Manifold, with integer micrometre storage

- **Status:** Proposed
- **Date:** 2026-12-09

## Decision

- **Model:** a planar wall graph (nodes, walls with thickness, alignment and height profile), rooms detected as faces, openings hosted on walls, boundary features, and ceiling planes. Details in [05](../architecture/05-room-geometry.md).
- **2D polygon operations** (wall joins, offsets, room regions): **Clipper2** (Boost Software License), via Rust bindings or the pure-Rust port.
- **3D booleans** (complex openings, slopes, features): **Manifold** (Apache 2.0), which guarantees manifold (watertight) output. Simple cases are generated analytically.
- **Units:** stored as `i64` micrometres; computed in `f64` with central tolerances.
- **Stable semantic surface IDs** for finishes, dimensions and annotations.

## Alternatives

- **OpenCascade:** full B-rep CAD kernel, but LGPL, large, and steep to integrate. Overkill for interiors.
- **CGAL:** GPL or commercial licence.
- **truck** (Rust B-rep): promising but not yet mature enough to bet on.
- **Plain floating-point boxes:** what simple room planners do. They fail on angled joins and real houses.

## Consequences

We own the domain model (good: it fits interiors exactly) and must test it heavily (property tests, fixture rooms).
