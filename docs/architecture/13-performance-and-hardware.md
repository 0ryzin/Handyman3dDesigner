# 13 · Performance Requirements and Hardware Specifications

## 1. Design goal

The designer must be able to work on an **ordinary office laptop**. The minimum specification is deliberately modest: integrated graphics, 8 GB RAM, a mainstream 4-core CPU. On such a machine:

- **Design Mode still looks realistic**: real colours, textures, finishes, lighting and shadows, with lighter shadow and occlusion settings.
- **Render Mode still works**, on the CPU with denoising. It is slower, so renders can run in the background or be queued overnight.
- 2D drawing, quotations, PDFs and printing are fully fast; they do not depend on the GPU.

More powerful PCs get higher Design Mode quality and much faster GPU final renders.

## 2. Hardware specifications

> These are **proposed** figures. They will be confirmed or adjusted by measurements in Milestone 1 (spike 1) and re-checked at every milestone using the reference scenes below.

| | **Minimum (office laptop)** | **Recommended** | **High-end (e.g. your desktop)** |
|---|---|---|---|
| OS | Windows 11 64-bit, or Windows 10 22H2 64-bit (best effort; Windows 10 reached end of support in October 2025, with paid Extended Security Updates available) | Windows 11 64-bit | Windows 11 64-bit |
| CPU | 4 cores / 8 threads, e.g. Intel Core i5 8th gen or newer, AMD Ryzen 3/5 3000-series or newer | 6+ cores, e.g. Core i5 12th gen, Ryzen 5 5600 | 6–8+ cores, e.g. Ryzen 5 5500 / Ryzen 7 |
| RAM | 8 GB | 16 GB | 32 GB |
| GPU | Integrated, DirectX 12 capable: Intel UHD 620 or newer, Intel Iris Xe, AMD Radeon Vega / 600M+ integrated | Dedicated 6–8 GB (e.g. NVIDIA RTX 3060 / 4060, AMD RX 6600 / 7600) or recent high-end integrated (e.g. Radeon 780M) | NVIDIA RTX 4070/4080-class, 12–16 GB |
| Storage | SSD, 10 GB free (app, libraries, cache) | SSD, 30 GB free | NVMe SSD, 50 GB+ free (large render archives) |
| Display | 1920 × 1080 recommended; 1366 × 768 supported with compact layout | 1920 × 1080 or higher | 2560 × 1440 or 4K |
| Network | Not required for design; needed for catalogue, price and stock updates and app updates | Same | Same |

### What each tier experiences

| Activity | Minimum | Recommended | High-end |
|---|---|---|---|
| 2D plan editing, drawings, quotes, printing | Smooth | Smooth | Smooth |
| Design Mode quality | **Low tier**: textures, colours, 1–2 shadowed lights, half-res AO, ~30 fps while moving, full quality when still | **Standard**: soft shadows, full AO, 60 fps | **High**: more shadowed lights, reflections, 4K textures, 60 fps+ |
| Quick Render (in-app path tracer) | Usable but slow to converge; best at reduced resolution | Good | Fast |
| Final Render 1080p | CPU; minutes, longer for complex lighting; background/queue recommended | GPU; fast | OptiX on RTX; fastest |
| Final Render 4K presentation set (several cameras) | Overnight queue | Tens of minutes | Minutes |
| SmartCut on a full kitchen | Seconds; longer for deep optimisation | Seconds | Seconds |

The render times above are qualitative until Milestone 1 measures them on real hardware.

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
| Design Mode frame time S2 while orbiting | ≤ 33 ms (30 fps) at Low | ≤ 16.7 ms (60 fps) at Standard |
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

## 5. Your development machine

You described your PC as a Ryzen 5 5500 with an "RTX 4080 Lite". There is no NVIDIA product with that exact name, so the PowerShell output will confirm the actual GPU model and RAM. Any RTX 4080-class card sits in the **high-end** tier and supports OptiX rendering. A second, low-spec office laptop for regular testing would be valuable, since that is the machine the minimum spec promises to support.
