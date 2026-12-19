# ADR-0003: UI is React + TypeScript + Vite

- **Status:** Proposed
- **Date:** 2026-12-09

## Decision

React with TypeScript (strict mode), built with Vite. The component library is our own, on accessible headless primitives (Radix UI, MIT), with theming from brand tokens supplied by the BusinessProfile.

## Reasons

- The largest ecosystem for complex business UIs (tables, forms, virtualised lists, accessibility tooling).
- The best-documented path for AI-assisted development and long-term hiring if the business ever grows.
- three.js integration stays **imperative** behind our scene-manager API. We deliberately do *not* let React own the 3D scene graph, which keeps viewport performance predictable and three.js replaceable.

## Alternatives

- **Svelte / Solid:** smaller and faster runtimes, but smaller ecosystems.
- **Vue:** viable.

The UI is thin by design (ADR-0002), so this choice is lower-stakes than the core choices.
