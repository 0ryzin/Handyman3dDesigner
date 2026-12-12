# 07 · Rendering Strategy

> Evidence and the full comparison of alternatives are in [research/rendering-options.md](../research/rendering-options.md). The decision is recorded in [ADR-0004](../adr/0004-realtime-3d-threejs.md) and [ADR-0005](../adr/0005-render-pipeline-shared-scene.md).

## 1. Goals

1. **Design Mode** (everyday working view) is attractive and realistic: real product colours, textures and finishes, proper lighting and soft shadows. It is smooth to navigate on an ordinary office laptop. It is never a viewport of white or grey boxes.
2. **Render Mode** takes the *same* scene and produces substantially more realistic images: global illumination, accurate reflections and refraction, soft area-light shadows, glass, metal and gloss, at high resolution, for customer presentations.
3. Switching between them never requires rebuilding, re-exporting or re-assigning anything.
4. Everything works on the minimum spec (slower) and takes full advantage of a strong GPU.

## 2. The core idea: one Scene Description, three renderers

```mermaid
flowchart LR
  Doc[Design document] --> SD["Scene Description (Rust)<br/>geometry · instances · materials ·<br/>lights · cameras · environment"]
  SD -->|"binary mesh buffers +<br/>material params"| DM["Design Mode<br/>three.js rasteriser<br/>real-time"]
  SD -->|"same three.js scene objects"| QR["Quick Render<br/>in-app progressive path tracer<br/>(three-gpu-pathtracer)"]
  SD -->|"serialised scene package"| FR["Final Render<br/>Cycles render worker<br/>GPU (OptiX/CUDA/HIP/oneAPI) or CPU<br/>+ Open Image Denoise"]
  FR --> Out[(Render outputs:<br/>PNG/JPEG/EXR + passes)]
  QR --> Out
```

The Scene Description is our own renderer-neutral format, produced by the Rust core. Each renderer has a **translator**, and no renderer owns the scene. This gives three things:

- the "never rebuild" guarantee is structural, not a feature someone has to remember to maintain;
- renderers can be upgraded or replaced independently. For example, Design Mode can move from WebGL 2 to WebGPU, or Quick Render can move to a WebGPU compute path tracer, without touching the design data;
- materials are defined once and mapped consistently.

## 3. Design Mode (real-time, three.js)

### 3.1 Techniques

| Technique | What it gives | Notes |
|---|---|---|
| Physically based materials (three.js `MeshPhysicalMaterial`) | Correct look of matt, satin and gloss doors, metals, laminate, stone, glass, clearcoat | Same parameters as the Final Render material |
| Image-based lighting (HDRI environment, prefiltered) | Soft, natural ambient light and believable reflections | Interior HDRIs (CC0 from Poly Haven) plus a procedural daylight option |
| Shadow-mapped key lights (sun through windows, main ceiling lights) | Contact and cast shadows that ground products in the room | Soft shadows (PCF/PCSS) on every tier; resolution and number of shadowed lights scale by tier |
| Screen-space ambient occlusion (GTAO-class) | Darkening in corners, under wall units and between units, which is a big realism win | Half resolution on Standard-Lite |
| Baked ambient occlusion for products | Detail AO inside products at zero runtime cost | Done once per product asset at import |
| Tone mapping (AgX or Khronos PBR Neutral) + sRGB output | Natural highlight roll-off, consistent with Final Render | The **same** view transform is used in Cycles so the two modes look like the same room |
| Anti-aliasing (MSAA/SMAA/TAA by tier) | Clean edges on worktops and handles | |
| Real-world-scaled UVs | Wood grain, tile and stone textures correct in size on every surface | From the geometry pipeline |
| Screen-space reflections (High tier) | Reflections in gloss doors and tiles | Optional; falls back to environment reflections |
| **Enhanced lighting bake (later milestone)** | Cycles bakes indirect light into lightmaps in the background when the design is idle; Design Mode then shows near-render-quality lighting | Optional; only on machines with spare capacity |

### 3.2 Quality tiers (automatic, user-overridable)

| Tier | Target hardware | Settings |
|---|---|---|
| **Standard-Lite (office laptop)** | Intel Iris Xe / Arc iGPU, AMD Radeon integrated | Full materials with 2K textures; 1–2 soft-shadowed key lights at 1024–2048 px; half-resolution AO; SMAA; LOD1 for distant products; dynamic resolution while moving, full resolution when still |
| **High (development PC, RTX 4060 class)** | Dedicated 8 GB GPU | Several soft-shadowed lights at 2048–4096 px; full-resolution AO; screen-space reflections; TAA; 4K textures; 60 fps+ at 1080p/1440p |
| **High+** | RTX 4070 or better | Higher shadow, AO and reflection quality; more shadowed lights; optional baked-lighting refinement |

The tier is chosen at first run from a short benchmark plus GPU identification, and adapts if frame time stays poor. **Every tier shows real materials, textures and colours.** Lower tiers reduce lighting effects, not product appearance.

### 3.3 Graphics API

- **Now:** three.js `WebGLRenderer` (WebGL 2), the most mature and most compatible option. It is also required by the in-app path tracer, which today targets WebGL 2.
- **Later:** three.js `WebGPURenderer` (WebGPU on Direct3D 12, available in Chromium-based engines including Edge and WebView2 since version 113) once:
  - it matches WebGL performance for our scenes (three.js forum reports in 2026 still show slower CPU-side performance in many-mesh scenes);
  - a WebGPU path tracer is mature.

  Our scene manager isolates this switch.

## 4. Quick Render (in-app progressive path tracer)

- **Engine:** `three-gpu-pathtracer` (MIT), built on three-mesh-bvh. It supports physically based materials, textures, normal maps, emission, environment maps, area and spot lights, and tiled rendering.
- **Use:** press "Quick Render" and the *current* Design Mode view converges progressively in the viewport within seconds to minutes. This is good for checking a look with the customer present.
- **Same scene:** it consumes the actual three.js scene objects of Design Mode, so there is no translation step.
- **Limits:** WebGL 2 GPU path tracing without hardware ray tracing; no production denoiser built in (we can add an AI denoise pass via the core using Open Image Denoise on the readback). Quality and speed are below Cycles. It is a preview tool, not the presentation renderer.

## 5. Final Render (Cycles render worker)

### 5.1 Why Cycles

- **Production quality:** Blender's path tracer, also the engine behind Rhino's built-in "Rhino Render" since Rhino 7. That is strong evidence it can be embedded in commercial design software.
- **Licence:** Apache 2.0, so it can be integrated into commercial and closed-source software. This differs from Blender itself, which is GPL.
- **Hardware:**
  - NVIDIA through CUDA and OptiX (hardware ray tracing on RTX cards);
  - AMD through HIP (and HIP RT);
  - Intel Arc through oneAPI;
  - CPU everywhere.
- **Denoising:** Intel Open Image Denoise (Apache 2.0) runs on CPU and on NVIDIA, AMD and Intel GPUs. Clean images need far fewer samples, which is crucial on laptops.

### 5.2 Architecture

```mermaid
sequenceDiagram
  participant UI as Render Mode UI
  participant Core as Core (render-bridge)
  participant W as Render worker (Cycles)
  UI->>Core: RenderRequest{camera(s), variant, resolution, quality, passes}
  Core->>Core: build Scene Description snapshot → scene package<br/>(meshes, instances, materials, textures, lights)
  Core->>W: start job (local pipe) + package path
  W-->>Core: progress (samples, ETA) + preview tiles
  Core-->>UI: progress stream (preview image updates)
  W->>W: denoise (OIDN), tone map (same view transform as Design Mode)
  W-->>Core: final image + passes (beauty, alpha, cryptomatte-like IDs)
  Core->>Core: store in renders\, link to project camera view
  Core-->>UI: done → available to Presentation export
```

- The **render worker** is a separate executable built from the Cycles source with a thin C++ shim. The shim translates our scene package into Cycles nodes through the Cycles C++ API. Cycles' own documentation recommends the C++ API rather than the standalone app for integration.
- **Jobs are queued** in `app.db`: renders keep going while the user designs, and can be left overnight. Batch jobs are supported: all saved cameras × all design variants for a presentation.
- **Isolation:** if a GPU driver crashes the worker, the design session is unaffected, and the job retries on CPU.

### 5.3 Device selection

| Hardware | Device | Expected behaviour (to be measured in Milestone 1) |
|---|---|---|
| NVIDIA RTX | OptiX | Fastest: high-resolution presentation images in minutes |
| AMD Radeon RX 6000+ | HIP (HIP RT where supported) | Fast |
| Intel Arc | oneAPI | Fast-ish; driver support varies |
| Integrated GPU / office laptop | CPU + OIDN | Works; slower. Default to 1080p, moderate samples and denoise; offer "render in background" and "render overnight" |

GPU kernels are large, so they ship as an optional "GPU rendering pack" ([03](03-repository-and-development.md#8-windows-installer-strategy)).

### 5.4 What Final Render adds over Design Mode

- Full global illumination: light bouncing off a white ceiling and coloured walls.
- Accurate glossy and mirror reflections, glass refraction (shower screens, glazed doors), brushed and polished metals (taps, handles).
- Soft shadows from real area lights (LED panels, windows as portals), IES light profiles for downlights (via SmartLighting).
- Real geometry for fine detail where it matters: grout lines, door profiles, worktop edge profiles.
- High resolution (4K+), depth of field, accurate camera exposure.

## 6. Material model

One material definition per finish, close to the industry-standard "principled/OpenPBR" parameter set:

| Parameter group | Fields |
|---|---|
| Base | base colour (sRGB swatch or texture), metalness, roughness, specular level |
| Surface | normal map, bump, displacement (Final Render only), ambient occlusion |
| Coat | clearcoat weight and roughness (lacquered and gloss doors) |
| Transmission | transmission, IOR, thickness, tint (glass, acrylic) |
| Sheen | for fabrics (bedrooms, living rooms) |
| Emission | light-emitting surfaces |
| Texture placement | real-world size (mm), rotation, grain direction (also consumed by SmartCut), random offset per panel |

Mappings:

- → three.js `MeshPhysicalMaterial` (Design Mode and Quick Render);
- → Cycles **Principled BSDF** (Final Render).

A **golden-scene test** renders a calibration room in both renderers. It checks:

- base colours match within tolerance;
- gloss and matt read the same;
- tone mapping agrees.

That prevents the classic "the render doesn't look like the design" complaint.

## 7. Outputs

- PNG (presentation), JPEG (email), EXR (archive and post-processing).
- Multiple cameras per project, saved as named views; variants rendered from identical cameras for side-by-side comparison in presentations.
- Each render records the scene hash, settings and app version, so a presentation can always say what design it shows.

## 8. Rejected or deferred alternatives (short form)

| Option | Status | Reason |
|---|---|---|
| Blender (whole app) as a background renderer | Rejected as the primary path | GPL application, very large install, Python and scene-file overhead. Cycles alone gives the same render quality under Apache 2.0 |
| Only an in-browser path tracer | Rejected as the presentation renderer | No hardware RT, limited features and denoising; good as Quick Render |
| Babylon.js | Strong alternative for Design Mode | IBL shadows, area lights, global-illumination features; no equivalent mature path-tracer companion. See research note |
| Native engine (Unreal, Godot, Filament) | Rejected | Weak fit for the document-heavy app; heavy; licensing or toolchain cost |
| Cloud rendering | Deferred | Violates offline-first; adds cost and data handling. Could be an optional add-on later |
