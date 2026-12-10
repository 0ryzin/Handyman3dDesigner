# ADR-0005: One Scene Description feeds Design Mode, Quick Render and Final Render (Cycles)

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

The 3D design mode and photorealistic rendering must use the same underlying scene. The user must never recreate a design to render it. Final renders need production quality on GPUs and must still work on CPU-only laptops.

## Decision

1. The Rust `scene` crate produces a **renderer-neutral Scene Description** (meshes, instances, materials, lights, cameras, environment) from the design document. Each renderer has a translator.
2. **Quick Render:** three-gpu-pathtracer on the live three.js scene, used for interactive previews.
3. **Final Render:** Blender **Cycles** (Apache 2.0) integrated through its C++ API in a **separate render-worker process**. It uses Intel Open Image Denoise (Apache 2.0) and selects a device automatically: OptiX, CUDA, HIP, oneAPI or CPU.
4. One **material model** maps to three.js `MeshPhysicalMaterial` and the Cycles Principled BSDF, verified by a golden calibration scene.
5. The **same view transform** (tone mapping) is used in all modes.

## Reasons

- Cycles is production-proven and permissively licensed, and already embedded in commercial software: Rhino's own Rhino Render is built on Cycles.
- A separate process isolates GPU-driver crashes and memory spikes from the design session.
- The renderer-neutral scene makes each renderer replaceable.

## Alternatives rejected

- **Blender as a subprocess:** GPL application, very large, script overhead.
- **Browser-only path tracing as the final renderer:** no hardware ray tracing or production denoiser; quality ceiling.
- **Cloud rendering:** breaks offline-first.
- **LuxCoreRender / Mitsuba 3:** smaller communities, or research-oriented; kept as contingencies.

## Consequences

- We maintain a Windows build of Cycles: a CI job and an occasional upgrade. This is de-risked in Milestone 1.
- GPU kernels are large, so they ship as an optional GPU pack.
