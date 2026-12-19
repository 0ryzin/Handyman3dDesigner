# ADR-0002: Rust core crates; the native core owns the design document

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

Geometry, Smart systems, documents and printing must be correct, fast, testable without a UI, and shared with background workers. The design document needs one authority for validation, undo and persistence.

## Decision

1. All domain logic lives in a Cargo workspace of focused crates (see [03](../architecture/03-repository-and-development.md)). Domain crates have no UI or infrastructure dependencies.
2. The **authoritative design document lives in the native core process.** The UI holds a read model updated by change-sets. Every change is a command with an inverse, appended to the project journal.

## Alternatives

- **TypeScript everywhere:** a single language, but weaker for robust geometry and optimisation, with no shared native code for workers.
- **Document in the UI (WASM core in the WebView):** lowest interaction latency, but two copies of state, and persistence and printing are further from the data.
- **C# or C++ core:** viable; Rust chosen for memory safety, a strong type system for AI-assisted development, and native/WASM dual targets.

## Consequences

- Interaction latency depends on IPC. Mitigation: binary channels, provisional drag commands and incremental rebuild, **measured in Milestone 1**.
- **Contingency:** the same crates compile to WebAssembly. If measured latency misses budget, previews run in a Web Worker in the UI while the core stays the authority for commits.
