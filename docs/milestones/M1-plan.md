# Milestone 1 Plan: Checkpoints, Acceptance Criteria and Tests

> **Scheduling note (2026-12-09):** the first release is now scoped in [v0.1-plan.md](v0.1-plan.md), which supersedes the timings below and adds basic 2D editing, the four-retailer catalogue and the basket. The acceptance criteria in this file still apply.

**Approved by the owner on 2026-12-09:** M1a only. M1b–M1e need separate go-ahead after each previous checkpoint passes.

## Rules for every checkpoint

1. **A checkpoint is complete only when its acceptance criteria pass.** Compiling is not enough. Every criterion has:
   - **automated tests** (run in CI on Windows);
   - and/or **manual acceptance steps** run on Windows by the owner.

   Results are recorded in `docs/milestones/M1x-report.md`.
2. **Each checkpoint produces an installable Windows build:** an NSIS installer from CI (`release-build` artifact), versioned `0.1.0-m1a`, `0.1.0-m1b`…
3. **One development stream.** The next checkpoint starts only after the owner accepts the current one.
4. **Failures are fixed in the checkpoint they belong to,** not deferred silently. Known limitations are listed in the report.
5. **Universality guard:** from M1a, CI includes non-rectangular and non-kitchen fixtures.

---

## M1a: Foundation & Basic Rooms

### Goal

Create a project; create a basic room by entering measurements; add a real door and window; see and interact with the room in realistic 3D.

### Task breakdown

| # | Task | Output | Where it can be built and tested |
|---|---|---|---|
| 1 | Repository scaffold & CI | Cargo workspace, `rust-toolchain.toml`, `.gitignore`, `.gitattributes` (LFS rules), pnpm workspace, GitHub Actions Windows workflow: tests + NSIS installer artifact | Here + CI |
| 2 | `h3d-units` | Fixed-point mm `Length`; parsing mm/cm/m; display at practical precision; tolerances | Here (no deps) |
| 3 | `h3d-room-model` | IDs, walls, rooms, openings, dimensions with roles (driving/derived/reference), commands, undo/redo, journal records | Here (no deps) |
| 4 | `h3d-room-solver` v1 | Solve basic-shape rooms from driving dimensions; derived values; reference checks with tolerance; plain-English conflict and under/over-defined explanations | Here (no deps) |
| 5 | `h3d-room-authoring` (Basic Shapes) | Rectangle, square, chamfered-corner rectangle, rectangle with recess, rectangle with projection: validation + commands + wall labels A, B, C… | Here (no deps) |
| 6 | `h3d-openings` | Single door, double door, casement window, fixed window, square opening: parameters, measured position reference, hinge/opening direction, frame; validation (within wall, below ceiling, clear of corners and other openings) | Here (no deps) |
| 7 | `h3d-geometry` | Wall footprints with thickness and mitred joins; extrusion; **real rectangular opening cuts** with reveals, sills and heads; floor and ceiling (triangulated); semantic surface IDs; real-world UVs; quantities (floor area, perimeter, net wall areas, volume) | Here (no deps) |
| 8 | `h3d-scene` | Renderer-neutral scene description: room meshes per surface, door/window components (frame, leaf, glass, handle) as meshes, material IDs, lights, camera presets; compact binary encoding for IPC | Here (no deps) |
| 9 | Storage | SQLite project file (`.h3dproj`), command journal, autosave per command, crash recovery, app database with settings | CI (needs `rusqlite`) |
| 10 | Tauri host | IPC commands, binary scene streaming, capabilities | CI / Windows |
| 11 | UI shell | Home and projects, new project, settings (units mm/cm/m, VAT on/off + rate, optional business details), placeholder branding (palette from ADR-0012) | CI / Windows |
| 12 | Room wizard | Room type; method picker (Basic Shapes active; others shown as coming in M1b–M1d); shape forms with live labelled diagram; Doors & Windows step; Create room | CI / Windows |
| 13 | 3D workspace | three.js scene manager; PBR materials; environment lighting; window daylight; soft shadows; AO; quality tiers; orbit, walk-through (collision) and top views; selection of walls and openings; inspector with exact values; edit, add and delete openings; finish picker (≥3 wall colours, ≥3 floors); measure tool; undo/redo | CI / Windows |
| 14 | Assets | Script to fetch a small set of CC0 textures (wood floor, tile, plaster) and record them in `ASSETS.md` | CI / Windows |
| 15 | Tests & report | Automated suites; Playwright end-to-end flow on the web UI; owner acceptance checklist; `M1a-report.md`; README status update | CI + owner |

### Implementation sequence

```mermaid
flowchart LR
  T1[1 Scaffold + CI] --> T2[2 units]
  T2 --> T3[3 room-model]
  T3 --> T4[4 solver v1]
  T3 --> T5[5 basic shapes]
  T4 --> T5
  T3 --> T6[6 openings]
  T5 --> T7[7 geometry + real cuts]
  T6 --> T7
  T7 --> T8[8 scene description]
  T3 --> T9[9 storage]
  T8 --> T10[10 Tauri host]
  T9 --> T10
  T10 --> T11[11 UI shell]
  T11 --> T12[12 room wizard]
  T12 --> T13[13 3D workspace]
  T14[14 assets] --> T13
  T13 --> T15[15 tests + report]
```

The core crates (2–8) come first because everything else depends on them, and they can be fully tested in isolation.

### Progress log

**2026-12-09: tasks 1–8 (core engine) implemented and tested on branch `dev/m1a`.**

| Task | Status | Evidence |
|---|---|---|
| 1 Scaffold & CI | ✅ Cargo workspace, toolchain, lints, `.gitignore` (secrets and customer projects excluded), `.gitattributes` (LFS), GitHub Actions on Windows and Linux (format, lint, tests). ⬜ Still to add with the app: pnpm workspace and the NSIS installer artifact | CI green on both platforms |
| 2 `h3d-units` | ✅ | 12 tests |
| 3 `h3d-room-model` | ✅ Model, commands, undo/redo, atomic batches. ⬜ Journal records move to task 9 (storage), where they are persisted | 4 tests |
| 4 `h3d-room-solver` v1 | ✅ Defined / under-defined (with suggested measurements) / conflict; references checked against tolerance; plain-English explanations including shape assumptions | 18 tests; `cargo run -p h3d-room-solver --example explain` |
| 5 Basic Shapes | ✅ Rectangle, square, angled corner, rectangle with recess, rectangle with projection, **plus L-shape** | 10 tests |
| 6 `h3d-openings` | ✅ All five kinds; measured position from left/right corner or centred; validation (wall ends, width, ceiling, overlap, **minimum 50 mm pier between openings**, architrave clashes); parametric parts | 9 tests |
| 7 `h3d-geometry` | ✅ Watertight mitred wall solids with real cuts; floor/ceiling; parts; UVs; quantities. Randomised test: 150 rooms per CI run; locally 110,000 rooms over 11 seeds passed after the two fixes below | 11 tests; `cargo run -p h3d-scene --example export_obj` |
| 8 `h3d-scene` | ✅ Scene (metres, Y up), materials, lights, cameras, versioned binary encoding with strict decoding | 4 tests |

Defects found by the randomised test and fixed:

1. A very short wall between thick walls (outside face lying entirely past the inside face) had its mitred end faces turned the wrong way. Fixed by orienting against the centre of the wall's plan trapezoid.
2. Two openings touching edge to edge left a zero-width strip of wall. This is now refused with a message requiring at least 50 mm of wall between openings.

**2026-12-09 (later): visual and usability requirements added as acceptance criteria A14–A19** ([06 §2](../architecture/06-2d-3d-scene-architecture.md#2-workspace-layout-and-navigation), [§10](../architecture/06-2d-3d-scene-architecture.md#10-visual-standard-and-rendering-quality-m1a-acceptance)). Engine work done for them:

- Doors are now **closed by default**; the opening angle is validated (0–120°).
- **Z-fighting detector** (`find_coplanar_overlaps`) added. It runs on a fixture room with every opening kind and on every random room. It found, and these were fixed: window board coplanar with the sill (the board now rests on the sill); window architraves starting inside the board (they now stand on it); architraves running into the next wall at corners, into neighbouring openings' architraves, and above the ceiling (now trimmed as a joiner would); window-board horns running into neighbours (trimmed).
- **Door leaf clearance:** square-edged leaves get enough gap at their free edge to swing without touching the lining or the other leaf of a pair.
- **Swing clash reporting:** doors whose open leaf or handle would hit another door, joinery or a wall are reported in plain English (`SwingClash`).
- Stress run: 100,000 random rooms over 10 seeds: all walls watertight with exact volumes and no flicker-prone faces.

**Next:** tasks 9–15 (storage, Tauri host, UI shell, room wizard, 3D workspace, assets, end-to-end tests and report). These need npm/crates.io packages, so they are built where packages can be installed (CI, a session with package installs allowed, or Claude Code on the owner's Windows PC) and tested on Windows. **None of the acceptance criteria A1–A13 is claimed as met yet**: they are judged on the installable build.

### Acceptance criteria

| ID | Criterion | Verified by |
|---|---|---|
| A1 | The NSIS installer from CI installs on Windows 11 **without admin rights**; the app launches to a Home screen titled **Handyman 3D Designer** in the placeholder palette; uninstalling leaves projects in place | Manual (owner) |
| A2 | Create a named project; every change autosaves; close and reopen restores the room exactly; after force-closing the app mid-session, reopening restores the last completed edit | Automated (storage tests) + manual |
| A3 | Units setting mm / cm / m; every length field accepts "2450", "245cm", "245 cm", "2.45m", "2.45 m"; display uses practical precision (whole mm, 0.1 cm, 0.001 m); invalid input is rejected with a message | Automated (units tests) + manual |
| A4 | Basic Shapes: rectangle, square, chamfered-corner rectangle, rectangle with recess, rectangle with projection. Each shows a labelled diagram (walls A, B, C…) that updates as values are typed; impossible values are rejected next to the field with a reason | Automated (authoring tests) + manual |
| A5 | The generated room's interior dimensions equal the driving values **exactly** (whole mm); derived values (for example the chamfer hypotenuse) are shown as derived; floor area, perimeter and net wall areas match hand calculations for the fixture rooms | Automated (solver and geometry tests) + manual spot check |
| A6 | Doors & Windows: add a **single door, double door, casement window and fixed window**, choosing wall, width, height, sill height (windows), **distance from the left or right corner**, hinge side and opening direction (doors), and frame width; the diagram shows positions | Automated (openings tests) + manual |
| A7 | Openings are **real holes**: you can see through the window from inside and outside, and walk through the door in walk mode; reveals, sills, frames, door leaves and glass are visible; invalid placements (beyond wall ends, overlapping, above the ceiling, too close to a corner) are refused with a plain-English reason | Automated (geometry: hole topology, watertightness) + manual |
| A8 | After **Create room** the 3D workspace opens with the camera inside the room within 2 seconds; orbit, pan and zoom, walk-through with wall collision, and top view all work | Manual + automated UI smoke |
| A9 | Selecting a wall shows its length, height and thickness; selecting an opening shows its parameters; editing an opening's position or size in the inspector updates 3D within 100 ms (on the RTX 4060 PC); openings can be added, moved, resized and deleted after creation; undo/redo works for every edit | Automated (command and undo tests, e2e) + manual |
| A10 | Realistic appearance: painted plaster walls, a textured floor, ceiling, window daylight with soft shadows, ambient occlusion; at least 3 wall colours and 3 floor finishes selectable; **no grey placeholder surfaces** | Manual (screenshots in report) |
| A11 | The measure tool gives model distances (whole-mm display) between picked points; a measured wall equals its entered length | Manual + automated (picking maths) |
| A12 | Performance: at least 60 fps in a furnished-free basic room at 1080p on the RTX 4060 PC; at least 30 fps on an Iris Xe-class laptop if available (otherwise recorded as "not tested") | Manual (fps overlay recorded in report) |
| A13 | Universality guard: CI fixtures include a non-rectangular basic room (chamfered, recess, projection) with openings on angled and short walls | Automated |
| **A14** | **Clean Design Mode:** the normal 3D view shows solid, lit, finished walls, floors and ceilings with real materials. **No** vertices, corner points, wireframes, mesh edges or outlines, geometry handles, wall cross-sections or technical overlays are visible unless **Advanced** is switched on, or temporarily on the selected item (soft highlight, distance label, door swing). Switching Advanced off restores the clean view | Automated (scene-graph check: no line, point or helper objects in Design Mode) + screenshots in report + owner review |
| **A15** | **Doors:** doors are **closed by default**. Selecting a door lets the user open or close it, set the opening angle (0–120°), choose inward or outward, and choose the hinge side; the leaf rotates about the correct hinge. A door whose leaf would hit another door, joinery or a wall is reported in plain English | Automated (engine tests for every hinge/swing combination and clashes) + manual |
| **A16** | **Swing arcs:** an optional "Show door swings" overlay shows each door's opening direction and arc on the floor in 3D, and temporarily while a door is selected. (In the 2D plan from M1c) | Manual + automated UI check |
| **A17** | **Rendering quality:** no Z-fighting or flicker, no textures or light showing through walls, correct wall joins, no exposed wall interiors (including Cutaway and Down views, which show finished caps), correct material on every surface, openings that look like finished openings (reveals, linings, architraves, boards, frames, glass). Checked from the Overview, Top, Walk and each wall view in every fixture room | Automated (engine: coplanar-overlap detector on fixtures and random rooms, watertightness, material-assignment test) + screenshots in report + owner review |
| **A18** | **Simple navigation:** camera bar with Overview, Top, Walk and Fit; Walls Up / Cutaway / Down; the mouse and keys as specified in [06 §2.2](../architecture/06-2d-3d-scene-architecture.md#22-navigation); the camera never ends up inside a wall or under the floor | Manual + automated UI smoke |
| **A19** | **Everyday vs advanced:** the Build panel and Inspector cover everything M1a needs without Advanced mode. Advanced mode adds dimension lines with driving/derived/reference badges, corner points and wall thickness labels, without changing the model | Manual (owner review, ideally with your dad as tester) |

### Automated test suites (M1a)

- `h3d-units`: parsing, formatting, rounding, exactness (≈40 cases).
- `h3d-room-solver`: well-, under- and over-defined cases; reference within and outside tolerance; explanation text snapshots.
- `h3d-room-authoring`: each shape → expected wall lengths, angles and derived values; validation errors.
- `h3d-openings`: positions from left and right references; validation rules; hinge and opening combinations.
- `h3d-geometry`: closed footprints; mitre joins; hole count per wall equals openings; watertight wall solids; net wall area = gross − openings; floor area and perimeter; UV scale; randomised (property-style) rooms and openings within valid ranges.
- `h3d-scene`: binary encode/decode round-trip; component counts per opening type.
- Storage (CI): save/load round-trip; journal replay; recovery after simulated crash.
- UI end-to-end (CI, Playwright on the web build): create project → rectangle 3600 × 2400 × 2400 → door 150 mm from left on wall A → window on wall C → create → inspector shows the values → move window → undo.

### Estimate

- **Core crates (tasks 1–8):** being implemented now in this cloud session, with tests. They are platform-neutral, have no external dependencies, and can be verified here.
- **App layers (tasks 9–15):** need a build environment with package access (CI, and either a session with package installs enabled or the owner's Windows Claude Code) and Windows testing.
- **Calendar:** **9–13 weeks** for an *accepted* M1a (was 8–11; +1–2 weeks for the visual and usability requirements A14–A19: Advanced mode, cutaway walls with finished caps, swing arcs, selection outline, skirting, visual checks). The estimate will be re-forecast in the progress report once the core crates and the first CI build are done.

---

## M1b: Predefined Layouts & Guided Builder (acceptance criteria)

| ID | Criterion |
|---|---|
| B1 | Layout gallery: L, U, T, rear extension, side return, chimney breast with alcoves; each shows a diagram with an input box on every edge |
| B2 | Derived edges are calculated and shown greyed; overriding one produces a conflict explanation naming the edges involved and the size of the discrepancy |
| B3 | Live 3D preview updates while typing; Create produces a room with exact driving dimensions |
| B4 | Guided Builder: start, walls with lengths, turn left/right/angled (presets and exact angle), continue straight, add section shortcuts (alcove, chimney breast, bay); live sketch and 3D preview |
| B5 | Closing: within tolerance → accepted with the adjustment reported; outside tolerance → ranked plain-English suggestions plus a diagonal check-measurement prompt that resolves an out-of-square room |
| B6 | Self-intersecting or impossible outlines are highlighted with the suspected wrong turn |
| B7 | Rooms created by layouts and the Guided Builder accept doors and windows exactly as in M1a, and reopen in their creation form while they still match |
| B8 | Cross-method round trip: the same L-shaped room built by Predefined Layout and by Guided Builder gives identical geometry |
| B9 | First-time-user session with the owner's father: creates an L-shaped room and an irregular room unaided (observations recorded) |

## M1c: 2D Workspace, Custom Builder Foundation, Plan Printing

| ID | Criterion |
|---|---|
| C1 | 2D workspace and Split view show the same room as 3D; edits in either update both |
| C2 | Custom Builder: draw an outline with typed lengths and angles; add and move points; diagonal walls; editable dimension labels; snapping; under/over-defined indicators |
| C3 | Openings fully editable in 2D and 3D; plan symbols (swing arcs, glazing lines); add sliding door and square opening types |
| C4 | Convert an M1a rectangle: add a diagonal corner in 2D; doors, windows and finishes preserved |
| C5 | Print centre v0: installed printers, preview, copies, page ranges, A4/A3/custom, portrait/landscape, colour or black-and-white |
| C6 | Floor plan at **any user-selected scale** (presets + custom 1:N); does-not-fit warning with options; "not to scale" labelling |
| C7 | A printed 1:20 plan measures correctly with a rule (±0.5 mm over 100 mm) on a real printer; PDF export matches |

## M1d: Direct 3D Creation & Editing, Representative Products

| ID | Criterion |
|---|---|
| D1 | Create a room entirely in 3D with typed lengths and angles; close the outline |
| D2 | Edit any room in 3D: move walls and corners, add or chamfer corners, change heights; inspector exact values; typed values during drags |
| D3 | Product Browser v0 over the representative products: categories, search, sort, details, place, drag into 3D |
| D4 | About 15 products across kitchen, bathroom, bedroom, living and lighting, with realistic materials and correct placement behaviours (wall-run, set-out from wall, floor-centred, ceiling) |
| D5 | Products cannot be placed through openings; conflicts with door swings and windows are flagged with explanations |
| D6 | First-time-user session: edits a room in 3D and furnishes it unaided (observations recorded) |

## M1e: Shared-Scene Rendering & Proof Report

| ID | Criterion |
|---|---|
| E1 | Quick Render converges on the current view from the same scene |
| E2 | Cycles Final Render (OptiX on the RTX 4060; CPU fallback) renders the same design without conversion; output saved and viewable |
| E3 | Material parity check on the calibration room, within agreed tolerance |
| E4 | Proof report: fps per tier (RTX 4060; laptop), edit latency, render times, print scale accuracy, known limitations; README status updated |
