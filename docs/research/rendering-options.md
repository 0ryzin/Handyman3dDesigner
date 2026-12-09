# Research: Rendering Approaches Compared

**Question:** how do we get a realistic everyday Design Mode *and* a substantially more realistic Render Mode from the **same scene**, on hardware ranging from office laptops to RTX desktops?

## 1. Real-time candidates (Design Mode)

| Criterion | three.js | Babylon.js | Native (wgpu/Bevy, Filament) in child window |
|---|---|---|---|
| Licence | MIT | Apache 2.0 | MIT/Apache |
| PBR materials | `MeshPhysicalMaterial`: clearcoat, transmission, sheen, iridescence | PBR + OpenPBR support | Yes |
| Shadows / AO / reflections | Shadow maps, post-processing AO/SSR via addons | Shadow maps, **IBL shadows** (added in 8.0, dynamic in 9.0), SSR, area lights, GI via reflective shadow maps | Varies; more control |
| WebGPU | `WebGPURenderer` with automatic WebGL 2 fallback | WebGPU and WebGL engines | Native D3D12/Vulkan |
| Picking/snapping acceleration | three-mesh-bvh | Built-in picking, octrees | Build our own |
| Path tracer on the same scene | **three-gpu-pathtracer** (MIT) | No equivalent mature companion found | Build our own |
| Ecosystem size | Largest web 3D library | Large, Microsoft-backed | Small for this use |
| Integration cost in Tauri | Low | Low | High (window compositing, input, DPI) |

**Finding:** three.js and Babylon.js are both credible. three.js wins on the path-tracer companion and BVH tooling. Babylon.js's IBL shadows and GI features are attractive and worth revisiting if Design Mode realism on three.js disappoints in the Milestone 1 spike.

**WebGPU status:**

- WebGPU is available by default in Chromium-based Edge/Chrome on Windows (Direct3D 12) from version 113, and now in all major browsers.
- three.js's `WebGPURenderer` falls back to WebGL 2.
- Some three.js forum reports from 2026 describe higher CPU overhead than `WebGLRenderer` in many-mesh scenes.
- three-gpu-pathtracer currently targets WebGL 2; its author has shown early WebGPU compute work.

Hence WebGL 2 first.

**Older note:** a 2023 Tauri issue says WebGPU in WebView2 then required non-stable channels or flags. WebView2 is the Edge engine, so WebGPU should now be available in the stable runtime. **This must be verified in the M1 spike**; we do not rely on WebGPU until then.

## 2. Photorealistic candidates (Render Mode)

| Criterion | **Cycles (via C++ API, worker process)** | Blender (whole app) as subprocess | In-browser path tracer only | LuxCoreRender | Mitsuba 3 | Cloud render |
|---|---|---|---|---|---|---|
| Licence | **Apache 2.0** | GPL (app) | MIT | Apache 2.0 | BSD-style | Service terms |
| Quality | Production | Production | Good preview | Production | Research-grade, excellent physics | Varies |
| GPU support | OptiX/CUDA, HIP, oneAPI, CPU | Same | WebGL 2 shaders, no hardware RT | OpenCL/CUDA, CPU | CUDA/LLVM | Remote |
| Denoise | OIDN (Apache 2.0) / OptiX | Same | Basic | OIDN | External | Varies |
| Commercial embedding precedent | **Rhino 7/8 "Rhino Render" is built on Cycles** | – | – | Some | Few | – |
| Offline | Yes | Yes | Yes | Yes | Yes | **No** |
| Install size | Medium (GPU kernels large; split into optional pack) | Very large | None extra | Medium | Medium | None |
| Integration effort | Medium-high (C++ shim, build pipeline) | Medium (scene export + Python) | Low | Medium-high | High | Medium |

**Finding:** Cycles is the strongest final-render engine that is permissively licensed, offline and proven inside commercial design software.

- Cycles' developer documentation says the standalone app is a work in progress and recommends the C++ API for integration. Our render-worker shim follows that advice.
- Builds use Blender's precompiled libraries.
- GPU kernels need the CUDA Toolkit, with the OptiX SDK 8.0+ for RTX acceleration.

**Risk noted from Rhino users:** new GPU generations (for example RTX 50-series laptop GPUs) were not detected until a newer Cycles was integrated. Budget regular Cycles updates, and always keep CPU fallback.

## 3. Why two engines (Quick + Final) instead of one

- Quick Render reuses the live three.js scene, so it gives instant feedback with the customer present.
- Final Render needs hardware ray tracing, production denoising, high sample counts and background operation, which suits a native worker.
- Both read from the same Scene Description, so consistency is architectural.

## 4. Making Design Mode itself look realistic

Common practice in three.js architectural visualisation:

- HDRI environment lighting;
- physically based materials;
- shadow-mapped key lights;
- ambient occlusion;
- **baked lightmaps** for the highest realism.

Fully dynamic global illumination in a browser engine remains limited, and baking is the standard route to near-render-quality lighting.

Our plan uses PBR + IBL + shadows + AO in all tiers. It adds an optional later feature where Cycles bakes indirect lighting in the background for Design Mode.

## Sources

- three.js WebGPURenderer manual: https://threejs.org/manual/en/webgpurenderer
- three-gpu-pathtracer: https://github.com/gkjohnson/three-gpu-pathtracer
- three.js forum (WebGPURenderer performance, 2026): https://discourse.threejs.org/tag/webgpu-renderer/1686
- three-gpu-pathtracer WebGPU work: https://discourse.threejs.org/t/three-gpu-pathtracer-a-modular-shader-based-path-tracing-extension-for-three-js/36903?page=3
- WebGPU availability: https://web.dev/blog/webgpu-supported-major-browsers
- Tauri WebGPU issue (2023): https://github.com/tauri-apps/tauri/issues/6381
- Babylon.js 8.0: https://blogs.windows.com/windowsdeveloper/2025/03/27/announcing-babylon-js-8-0/ ; feature list: https://babylonjs.com/specifications/
- Cycles licence and integration: https://cycles-renderer.org/ ; https://developer.blender.org/docs/features/cycles/standalone/ ; https://wiki.blender.org/features/cycles/standalone/
- Cycles GPU builds: https://developer.blender.org/docs/handbook/building_blender/cycles_gpu_binaries/
- Open Image Denoise: https://github.com/RenderKit/oidn
- Rhino Render on Cycles: https://discourse.mcneel.com/t/rhino-8-cycles-renders-look-so-different/170311 ; GPU detection issue: https://discourse.mcneel.com/t/rhino-8-render-not-showing-nvidia-gpu-rhino-7-does/218525
- Interior lighting practice in three.js: https://discourse.threejs.org/t/achieving-realistic-ambience-in-architectural-three-js-scenes/89753
