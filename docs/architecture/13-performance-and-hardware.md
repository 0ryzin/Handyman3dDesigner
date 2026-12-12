# 13 · Performance Requirements and Hardware Specifications

## 1. Design goal

> **Revision 2 (2026-12-09):** development hardware confirmed (Ryzen 5 5500, RTX 4060, 16 GB). The minimum was raised slightly, per the owner, so that quality is not compromised just to claim support for very old hardware.

The designer must be able to work on a **reasonably current office laptop**: integrated graphics from the last few years, 8 GB RAM (16 GB recommended), a mainstream 4-core CPU. On such a machine:

- **Design Mode still looks realistic**: real colours, textures, finishes, lighting and shadows, with lighter shadow and occlusion settings.
- **Render Mode still works**, on the CPU with denoising. It is slower, so renders can run in the background or be queued.
- 2D drawing, quotations, PDFs, printing, catalogue browsing and matching are fully fast; they do not depend on the GPU.

We do **not** reduce product appearance, material quality or drawing accuracy to run on very old machines. Lower tiers reduce lighting effects only.

## 2. Hardware specifications

> Proposed figures, to be confirmed by measurements in Milestone 1 on the RTX 4060 desktop and on an office laptop.

| | **Minimum (office laptop)** | **Recommended (= development PC)** | **High-end** |
|---|---|---|---|
| OS | Windows 11 64-bit (Windows 10 22H2 may work but is not supported; it reached end of support in October 2025) | Windows 11 64-bit | Windows 11 64-bit |
| CPU | 4 cores / 8 threads: Intel Core i5 11th gen or newer, AMD Ryzen 5 5000-series (mobile) or newer | 6 cores / 12 threads, e.g. **AMD Ryzen 5 5500** | 8+ cores |
| RAM | 8 GB (dual-channel strongly advised: integrated GPUs share it) | **16 GB** | 32 GB |
| GPU | Integrated, DirectX 12: Intel Iris Xe or newer (Arc-based iGPU), AMD Radeon integrated (Vega 7 or RDNA 2/3) | Dedicated 8 GB, e.g. **NVIDIA RTX 4060** (OptiX ray tracing for final renders) | RTX 4070 or better, 12–16 GB |
| Storage | SSD, 10 GB free | SSD, 30 GB free | NVMe SSD, 50 GB+ |
| Display | 1920 × 1080 | 1920 × 1080 or 2560 × 1440 | 2560 × 1440 / 4K |
| Network | Only for the Retailer Browser, capturing products, price checks and updates | Same | Same |

### What each tier experiences

| Activity | Minimum | Recommended (RTX 4060) | High-end |
|---|---|---|---|
| 2D plan, drawings, quotes, catalogue, matching, printing | Smooth | Smooth | Smooth |
| Design Mode | **Standard-Lite** tier: full materials and textures (2K), 1–2 soft-shadowed key lights, half-res AO, ~30–60 fps | **High**: soft shadows on several lights, full AO, reflections, 4K textures, 60 fps+ at 1080p/1440p | **High+** |
| Quick Render | Slow to converge; use reduced resolution | Good | Fast |
| Final Render (Cycles) 1080p | CPU + denoise; minutes; background/queue | OptiX on RTX; fast | Fastest |
| Final Render 4K presentation set | Queue (overnight for large sets) | Minutes to tens of minutes | Minutes |

Render times are qualitative until Milestone 1 measures them. The RTX 4060's 8 GB of video memory is ample for single-room kitchen and bathroom scenes. Very large multi-room 4K scenes may need Cycles' out-of-core handling or CPU fallback; this will be measured.

## 3. Performance budgets (measured continuously)

Reference scenes, stored as fixtures:

- **S1:** galley kitchen, 14 units;
- **S2:** L-shaped kitchen with island, 30 units, 3 appliances, tiled splashback;
- **S3:** open-plan kitchen-diner with 60+ items;
- **S4:** loft en-suite with two ceiling slopes and full tiling.

| Metric | Budget on minimum laptop | Budget on recommended |
|---|---|---|
| App cold start to dashboard | < 4 s | < 2 s |
| Open project S3 | < 3 s | < 1.5 s |
| Design Mode frame time S2 while orbiting | ≤ 33 ms (30 fps) at Standard-Lite | ≤ 16.7 ms (60 fps) at High |
| Wall drag preview latency | ≤ 33 ms | ≤ 16.7 ms |
| Single-wall geometry rebuild | < 16 ms | < 8 ms |
| Fit/Clearance re-check after a move | < 50 ms | < 25 ms |
| Quote PDF generation | < 2 s | < 1 s |
| A3 drawing set (6 sheets) PDF | < 5 s | < 2 s |
| Memory, S3 open in Design Mode | < 2.5 GB total app | < 4 GB |

## 4. Techniques that keep it fast

| Area | Techniques |
|---|---|
| Efficient geometry | Analytic generation of simple walls and openings; booleans only where needed; incremental rebuild; mesh merging per material for static room shells |
| Optimised product models | LOD0–LOD2; meshopt compression; vertex quantisation; instancing; product polygon budgets enforced at import (warnings above limits) |
| Textures | KTX2/Basis (compressed in GPU memory); mipmaps; resolution caps per tier; shared materials |
| Background calculations | Rust thread pool for geometry, Smart systems and documents; separate render worker process; nothing heavy on the UI thread |
| Memory management | Reference-counted GPU resources with explicit disposal; asset cache with size limit; project assets loaded on demand |
| Efficient rendering | Frustum and room-based culling; shadow casters limited per tier; dynamic resolution; render on demand (no continuous redraw when nothing changes, which also saves laptop battery) |
| Scalable quality | Automatic tier detection with manual override; Final Render device auto-selection (OptiX/HIP/oneAPI/CPU) |

## 5. Development and test machines

- **Development / recommended reference:** AMD Ryzen 5 5500, NVIDIA RTX 4060 (8 GB), 16 GB DDR4. It is used for the Recommended-tier budgets and for OptiX final-render measurements.
- **Minimum reference:** an office laptop with Intel Iris Xe or AMD Radeon integrated graphics and 8–16 GB RAM, ideally borrowed for each milestone's performance check.
- There is no High-end test machine at present. High-end behaviour is extrapolated, with no claims made until it is tested.
