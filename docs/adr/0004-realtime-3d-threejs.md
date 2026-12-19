# ADR-0004: Real-time 3D uses three.js; WebGL 2 first, WebGPU later

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

Design Mode must look realistic (PBR materials, textures, lighting, shadows, AO) on integrated GPUs, navigate smoothly, and share its scene with an in-app path tracer.

## Options

- **three.js (MIT)**
- **Babylon.js (Apache 2.0)**
- Native renderer (wgpu/Bevy, Filament) in a child window

## Decision

**three.js**, using `WebGLRenderer` (WebGL 2) initially. A scene-manager abstraction lets us move to `WebGPURenderer` when it is clearly better for our scenes.

## Reasons

- Largest web 3D ecosystem; the physically based `MeshPhysicalMaterial` covers clearcoat, transmission and sheen.
- **three-mesh-bvh** gives fast raycasting for picking, snapping and collision.
- **three-gpu-pathtracer** works directly on three.js scenes. This gives Quick Render with no scene translation. It currently targets WebGL 2, which is why WebGL 2 comes first.
- three.js's `WebGPURenderer` falls back to WebGL 2 automatically. However, 2026 forum reports still show higher CPU cost in many-mesh scenes, so we wait for measurements.

## Why not Babylon.js

Babylon.js is a strong, batteries-included alternative, with IBL shadows, area lights and global-illumination features, and Microsoft backing. It was not chosen mainly because:

- the three.js BVH and path-tracer ecosystem directly serves Quick Render and snapping;
- our scene manager wraps the engine anyway.

Babylon.js is the documented alternative if three.js blocks us.

## Why not a native renderer in a child window

It would mean compositing native GPU output with the WebView, plus input, focus and DPI handling. That is a large integration cost for little gain at our scene sizes.
