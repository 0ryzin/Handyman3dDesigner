//! 3D room geometry.
//!
//! From a room, its level and the solved corner positions this crate builds:
//!
//! * one **closed, watertight solid per wall**, mitred at the corners (outer
//!   corners where the walls' outside faces meet, convex or reflex), with every
//!   door, window and opening **cut right through** — side reveals, head, sill,
//!   and no wall under doors. Faces are split on a shared grid so that every
//!   edge is matched exactly (no cracks, no T-junctions), which
//!   [`check_closed`] verifies;
//! * the floor and ceiling;
//! * door and window parts (linings, architraves, leaves, frames, glass,
//!   boards, handles) placed in the room;
//! * real-world texture coordinates (1 unit = 1 metre of surface) so tiles,
//!   boards and wallpaper show at true size;
//! * [`Quantities`]: areas, perimeter, volume, skirting length.
//!
//! Coordinates are millimetres in the plan frame (x, y horizontal, z up).
//! `h3d-scene` converts to the renderer's frame.

mod mesh;

pub use mesh::{check_closed, enclosed_volume, find_coplanar_overlaps, CoplanarOverlap, Mesh};

use h3d_openings::{
    components_within, validate, HostWall, OpeningIssue, OpeningSeverity, Part, PartRole,
};
use h3d_room_model::*;
use h3d_room_solver::RoomSolution;
use h3d_units::Unit;
use mesh::{cross, dot, normalize, overlap_area, sub, triangulate};

/// What a surface is (stable identity for picking and finishes).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceId {
    /// Room-side face of a wall.
    WallInterior(WallId),
    /// Outside face of a wall.
    WallExterior(WallId),
    /// Top of a wall.
    WallTop(WallId),
    /// Bottom of a wall.
    WallBottom(WallId),
    /// Mitred end at the wall's start corner.
    WallStartEnd(WallId),
    /// Mitred end at the wall's end corner.
    WallEndEnd(WallId),
    /// Reveals (jambs, head, sill) of an opening.
    Reveal(OpeningId),
    /// Floor.
    Floor(RoomId),
    /// Ceiling.
    Ceiling(RoomId),
    /// A part of a door or window.
    OpeningPart(OpeningId, String),
}

/// A mesh with identity and material.
#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    /// Identity.
    pub id: SurfaceId,
    /// Material key.
    pub material: String,
    /// Geometry.
    pub mesh: Mesh,
}

/// Placement of a wall in plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallFrame {
    /// Wall.
    pub wall: WallId,
    /// Interior start corner (mm).
    pub origin: [f64; 2],
    /// Unit direction along the wall.
    pub u: [f64; 2],
    /// Unit direction from interior to exterior face.
    pub w: [f64; 2],
    /// Interior face length (mm).
    pub length: f64,
    /// Thickness (mm).
    pub thickness: f64,
    /// Exterior face start, along `u` (mm; negative at convex corners).
    pub exterior_from: f64,
    /// Exterior face end, along `u` (mm).
    pub exterior_to: f64,
}

impl WallFrame {
    /// Wall-local (u, v, w) → world (x, y, z).
    pub fn to_world(&self, p: [f64; 3]) -> [f64; 3] {
        [
            self.origin[0] + p[0] * self.u[0] + p[2] * self.w[0],
            self.origin[1] + p[0] * self.u[1] + p[2] * self.w[1],
            p[1],
        ]
    }

    fn dir_world(&self, d: [f64; 3]) -> [f64; 3] {
        [
            d[0] * self.u[0] + d[2] * self.w[0],
            d[0] * self.u[1] + d[2] * self.w[1],
            d[1],
        ]
    }

    /// The host description used by opening validation.
    pub fn host(&self, ceiling_height: f64) -> HostWall {
        HostWall {
            length: self.length,
            usable_from: self.exterior_from.max(0.0),
            usable_to: self.exterior_to.min(self.length),
            thickness: self.thickness,
            ceiling_height,
        }
    }
}

/// Room quantities (for checks now, quotes and cutting lists later).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantities {
    /// Floor area (m²).
    pub floor_area_m2: f64,
    /// Ceiling area (m²).
    pub ceiling_area_m2: f64,
    /// Interior perimeter (m).
    pub perimeter_m: f64,
    /// Room volume (m³).
    pub volume_m3: f64,
    /// Interior wall area before openings (m²).
    pub wall_area_gross_m2: f64,
    /// Area of openings (m²).
    pub openings_area_m2: f64,
    /// Interior wall area after openings (m²).
    pub wall_area_net_m2: f64,
    /// Skirting length: perimeter less floor-level openings (m).
    pub skirting_m: f64,
    /// Number of doors.
    pub doors: usize,
    /// Number of windows.
    pub windows: usize,
}

/// An opening that was not cut because it doesn't fit.
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningProblem {
    /// Opening.
    pub opening: OpeningId,
    /// Findings (errors first).
    pub issues: Vec<OpeningIssue>,
}

/// Room geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomGeometry {
    /// All surfaces.
    pub surfaces: Vec<Surface>,
    /// Wall placements in loop order.
    pub walls: Vec<WallFrame>,
    /// Quantities.
    pub quantities: Quantities,
    /// Opening findings (openings with errors are left out of the geometry).
    pub opening_problems: Vec<OpeningProblem>,
    /// Doors whose open leaves would hit something (also reported as warnings).
    pub swing_clashes: Vec<SwingClash>,
    /// Which wall hosts each cut opening.
    reveal_hosts: Vec<(OpeningId, WallId)>,
}

/// What an open door leaf would hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClashTarget {
    /// Another opening (its leaf, frame or architrave).
    Opening(OpeningId),
    /// A wall of the room.
    Wall(WallId),
}

/// A door whose leaf, at its current opening angle, would hit something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwingClash {
    /// The door.
    pub opening: OpeningId,
    /// What it hits.
    pub target: ClashTarget,
}

impl RoomGeometry {
    /// Meshes forming the solid of one wall.
    pub fn wall_solid(&self, wall: WallId) -> Vec<&Mesh> {
        self.surfaces
            .iter()
            .filter(|s| match &s.id {
                SurfaceId::WallInterior(w)
                | SurfaceId::WallExterior(w)
                | SurfaceId::WallTop(w)
                | SurfaceId::WallBottom(w)
                | SurfaceId::WallStartEnd(w)
                | SurfaceId::WallEndEnd(w) => *w == wall,
                _ => false,
            })
            .map(|s| &s.mesh)
            .chain(
                self.surfaces
                    .iter()
                    .filter(|s| matches!(&s.id, SurfaceId::Reveal(_)))
                    .filter(|s| self.reveal_wall(&s.id) == Some(wall))
                    .map(|s| &s.mesh),
            )
            .collect()
    }

    fn reveal_wall(&self, id: &SurfaceId) -> Option<WallId> {
        match id {
            SurfaceId::Reveal(o) => self
                .reveal_hosts
                .iter()
                .find(|(x, _)| x == o)
                .map(|(_, w)| *w),
            _ => None,
        }
    }

    /// Finds a surface.
    pub fn surface(&self, id: &SurfaceId) -> Option<&Surface> {
        self.surfaces.iter().find(|s| &s.id == id)
    }
}

/// Geometry errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryError {
    /// Solution and room disagree.
    Mismatch(String),
    /// A wall is too short for its neighbours' thickness (plain English).
    WallTooShort(String),
}

impl std::fmt::Display for GeometryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GeometryError::Mismatch(s) => write!(f, "geometry mismatch: {s}"),
            GeometryError::WallTooShort(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for GeometryError {}

/// Material used for unseen construction faces (outside, tops, mitres).
pub const STRUCTURE_MATERIAL: &str = "plaster.unfinished";

/// Rectangle of an opening on its wall (mm).
#[derive(Clone, Copy, Debug)]
struct Cut {
    id: OpeningId,
    s: f64,
    e: f64,
    sill: f64,
    top: f64,
}

/// Builds the room's geometry from its solved corners.
pub fn build_room(
    level: &Level,
    room: &Room,
    solution: &RoomSolution,
    unit: Unit,
) -> Result<RoomGeometry, GeometryError> {
    let n = room.corners.len();
    if solution.corners.len() != n {
        return Err(GeometryError::Mismatch("corner count".into()));
    }
    let pts = solution.points();
    let h = room.ceiling_height.mm_f64();

    // Wall frames and outer corners.
    let mut frames = Vec::with_capacity(n);
    for i in 0..n {
        let wall = level
            .walls
            .get(&room.walls[i])
            .ok_or_else(|| GeometryError::Mismatch(format!("wall {} missing", room.walls[i])))?;
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 1.0 {
            return Err(GeometryError::Mismatch(format!(
                "wall {} has no length",
                wall.label
            )));
        }
        let u = [d[0] / len, d[1] / len];
        frames.push(WallFrame {
            wall: wall.id,
            origin: a,
            u,
            w: [u[1], -u[0]],
            length: len,
            thickness: wall.thickness.mm_f64(),
            exterior_from: 0.0,
            exterior_to: len,
        });
    }
    let outer: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let prev = &frames[(i + n - 1) % n];
            let cur = &frames[i];
            let p = pts[i];
            // Offset lines: p + t·w + s·u for each wall; intersect.
            let a0 = [
                p[0] + prev.w[0] * prev.thickness,
                p[1] + prev.w[1] * prev.thickness,
            ];
            let b0 = [
                p[0] + cur.w[0] * cur.thickness,
                p[1] + cur.w[1] * cur.thickness,
            ];
            let denom = prev.u[0] * cur.u[1] - prev.u[1] * cur.u[0];
            if denom.abs() < 1e-9 {
                b0 // straight continuation
            } else {
                let diff = [b0[0] - a0[0], b0[1] - a0[1]];
                let s = (diff[0] * cur.u[1] - diff[1] * cur.u[0]) / denom;
                [a0[0] + prev.u[0] * s, a0[1] + prev.u[1] * s]
            }
        })
        .collect();
    for i in 0..n {
        let f = &mut frames[i];
        let rel = |q: [f64; 2]| (q[0] - f.origin[0]) * f.u[0] + (q[1] - f.origin[1]) * f.u[1];
        let a = rel(outer[i]);
        let b = rel(outer[(i + 1) % n]);
        f.exterior_from = a;
        f.exterior_to = b;
        if b - a < 1.0 {
            let label = &level.walls[&f.wall].label;
            return Err(GeometryError::WallTooShort(format!(
                "Wall {label} is too short for the thickness of the walls either side of it."
            )));
        }
    }

    // Openings: validate, keep only those that fit.
    let mut problems = Vec::new();
    let mut cuts: Vec<Vec<Cut>> = vec![Vec::new(); n];
    let mut accepted: Vec<(usize, &Opening)> = Vec::new();
    for o in &room.openings {
        let Some(i) = room.wall_index(o.wall) else {
            problems.push(OpeningProblem {
                opening: o.id,
                issues: vec![OpeningIssue {
                    severity: OpeningSeverity::Error,
                    message: format!("{} is on a wall that isn't part of this room.", o.label),
                }],
            });
            continue;
        };
        let mut host = frames[i].host(h);
        // Keep a 1 mm nib at wall ends so an opening never coincides with a mitre.
        host.usable_from += 1.0;
        host.usable_to -= 1.0;
        let earlier: Vec<&Opening> = accepted
            .iter()
            .filter(|(w, _)| *w == i)
            .map(|(_, o)| *o)
            .collect();
        let issues = validate(o, &host, &earlier, unit);
        let fatal = issues.iter().any(|x| x.severity == OpeningSeverity::Error);
        if !issues.is_empty() {
            problems.push(OpeningProblem {
                opening: o.id,
                issues,
            });
        }
        if fatal {
            continue;
        }
        let (s, e) = h3d_openings::span(o, frames[i].length);
        let sill = o.sill_height.mm_f64();
        cuts[i].push(Cut {
            id: o.id,
            s,
            e,
            sill,
            top: (sill + o.height.mm_f64()).min(h),
        });
        accepted.push((i, o));
    }

    let mut surfaces = Vec::new();
    let mut reveal_hosts = Vec::new();
    for i in 0..n {
        let f = &frames[i];
        let finish = room.wall_finish(f.wall).to_string();
        wall_solid(f, h, &cuts[i], &finish, &mut surfaces);
        for c in &cuts[i] {
            reveal_hosts.push((c.id, f.wall));
        }
    }

    // Floor and ceiling.
    let tris = triangulate(&pts);
    let mut floor = Mesh::default();
    let mut ceiling = Mesh::default();
    for t in &tris {
        let p = |k: usize, z: f64| [pts[t[k]][0], pts[t[k]][1], z];
        let uv = |k: usize| [pts[t[k]][0] / 1000.0, pts[t[k]][1] / 1000.0];
        floor.tri(
            [p(0, 0.0), p(1, 0.0), p(2, 0.0)],
            [uv(0), uv(1), uv(2)],
            [0.0, 0.0, 1.0],
        );
        ceiling.tri(
            [p(0, h), p(1, h), p(2, h)],
            [uv(0), uv(1), uv(2)],
            [0.0, 0.0, -1.0],
        );
    }
    surfaces.push(Surface {
        id: SurfaceId::Floor(room.id),
        material: room.finishes.floor.clone(),
        mesh: floor,
    });
    surfaces.push(Surface {
        id: SurfaceId::Ceiling(room.id),
        material: room.finishes.ceiling.clone(),
        mesh: ceiling,
    });

    // Door and window parts. Architraves of neighbouring openings meet halfway.
    let mut placed: Vec<(OpeningId, usize, Vec<Part>)> = Vec::new();
    for (i, o) in &accepted {
        let f = &frames[*i];
        let me = cuts[*i].iter().find(|c| c.id == o.id).copied();
        // At outside-facing (convex) room corners, stop short of where the
        // other wall's architraves sit.
        let convex = |a: &WallFrame, b: &WallFrame| a.u[0] * b.u[1] - a.u[1] * b.u[0] > 1e-9;
        let prev = &frames[(*i + n - 1) % n];
        let next = &frames[(*i + 1) % n];
        let margin = h3d_openings::ARCHITRAVE_DEPTH;
        let mut lo = if convex(prev, f) { margin } else { 0.0 };
        let mut hi = if convex(f, next) {
            f.length - margin
        } else {
            f.length
        };
        if let Some(me) = me {
            for c in cuts[*i].iter().filter(|c| c.id != o.id) {
                if c.e <= me.s {
                    lo = f64::max(lo, (c.e + me.s) / 2.0);
                } else if c.s >= me.e {
                    hi = f64::min(hi, (me.e + c.s) / 2.0);
                }
            }
        }
        let parts = components_within(o, &f.host(h), lo, hi);
        for part in &parts {
            surfaces.push(Surface {
                id: SurfaceId::OpeningPart(o.id, part.name.clone()),
                material: part.material.clone(),
                mesh: part_mesh(f, part),
            });
        }
        placed.push((o.id, *i, parts));
    }

    // Open door leaves must not hit other openings or walls.
    let mut swing_clashes = Vec::new();
    for (oid, wi, parts) in &placed {
        let f = &frames[*wi];
        // Moving parts: leaves and the handles on them.
        for leaf in parts
            .iter()
            .filter(|p| matches!(p.role, PartRole::Leaf | PartRole::Handle))
        {
            let (fp, lv) = footprint(f, leaf);
            let hit = |target: ClashTarget, swing_clashes: &mut Vec<SwingClash>| {
                let c = SwingClash {
                    opening: *oid,
                    target,
                };
                if !swing_clashes.contains(&c) {
                    swing_clashes.push(c);
                }
            };
            for (wj, g) in frames.iter().enumerate() {
                if wj == *wi {
                    continue;
                }
                let trap: Vec<[f64; 2]> = [
                    [0.0, 0.0],
                    [g.length, 0.0],
                    [g.exterior_to, g.thickness],
                    [g.exterior_from, g.thickness],
                ]
                .iter()
                .map(|q| {
                    let w = g.to_world([q[0], 0.0, q[1]]);
                    [w[0], w[1]]
                })
                .collect();
                if overlap_area(&fp, &trap) > 1.0 {
                    hit(ClashTarget::Wall(g.wall), &mut swing_clashes);
                }
            }
            for (other, oj, oparts) in &placed {
                if other == oid {
                    continue;
                }
                let g = &frames[*oj];
                for p in oparts {
                    let (ofp, ov) = footprint(g, p);
                    let vertical = lv.0 < ov.1 && ov.0 < lv.1;
                    if vertical && overlap_area(&fp, &ofp) > 1.0 {
                        hit(ClashTarget::Opening(*other), &mut swing_clashes);
                        break;
                    }
                }
            }
        }
    }
    let label_of = |id: OpeningId| {
        room.opening(id)
            .map(|o| o.label.clone())
            .unwrap_or_default()
    };
    for c in &swing_clashes {
        let me = room.opening(c.opening);
        let angle = me.map(|o| o.leaf_open_degrees).unwrap_or(0);
        let what = match &c.target {
            ClashTarget::Opening(o) => label_of(*o),
            ClashTarget::Wall(w) => format!(
                "wall {}",
                level.walls.get(w).map(|x| x.label.as_str()).unwrap_or("?")
            ),
        };
        let issue = OpeningIssue {
            severity: OpeningSeverity::Warning,
            message: format!(
                "{} would hit {what} when open at {angle}°. Reduce the angle, change the hinge side or \
                 opening direction, or move it.",
                label_of(c.opening)
            ),
        };
        match problems.iter_mut().find(|p| p.opening == c.opening) {
            Some(p) => p.issues.push(issue),
            None => problems.push(OpeningProblem {
                opening: c.opening,
                issues: vec![issue],
            }),
        }
    }

    // Quantities.
    let area = solution.floor_area_mm2();
    let perimeter: f64 = frames.iter().map(|f| f.length).sum();
    let gross: f64 = frames.iter().map(|f| f.length * h).sum();
    let openings_area: f64 = cuts
        .iter()
        .flatten()
        .map(|c| (c.e - c.s) * (c.top - c.sill))
        .sum();
    let floor_level_width: f64 = cuts
        .iter()
        .flatten()
        .filter(|c| c.sill <= 0.0)
        .map(|c| c.e - c.s)
        .sum();
    let quantities = Quantities {
        floor_area_m2: area / 1e6,
        ceiling_area_m2: area / 1e6,
        perimeter_m: perimeter / 1000.0,
        volume_m3: area * h / 1e9,
        wall_area_gross_m2: gross / 1e6,
        openings_area_m2: openings_area / 1e6,
        wall_area_net_m2: (gross - openings_area) / 1e6,
        skirting_m: (perimeter - floor_level_width) / 1000.0,
        doors: accepted
            .iter()
            .filter(|(_, o)| matches!(o.kind, OpeningKind::SingleDoor | OpeningKind::DoubleDoor))
            .count(),
        windows: accepted.iter().filter(|(_, o)| o.kind.is_window()).count(),
    };

    Ok(RoomGeometry {
        surfaces,
        walls: frames,
        quantities,
        opening_problems: problems,
        swing_clashes,
        reveal_hosts,
    })
}

fn sorted_unique(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    v
}

/// Triangulates the strip between two parallel chains of points along `u`
/// at `w = 0` (interior) and `w = t` (exterior), at height `v`.
fn stitch(m: &mut Mesh, f: &WallFrame, v: f64, inner: &[f64], outer: &[f64], normal: [f64; 3]) {
    if inner.is_empty() || outer.is_empty() {
        return;
    }
    let t = f.thickness;
    let pi = |u: f64| f.to_world([u, v, 0.0]);
    let po = |u: f64| f.to_world([u, v, t]);
    let uvi = |u: f64| [u / 1000.0, 0.0];
    let uvo = |u: f64| [u / 1000.0, t / 1000.0];
    let (mut i, mut j) = (0, 0);
    while i + 1 < inner.len() || j + 1 < outer.len() {
        let advance_inner = if i + 1 >= inner.len() {
            false
        } else if j + 1 >= outer.len() {
            true
        } else {
            inner[i + 1] <= outer[j + 1]
        };
        if advance_inner {
            m.tri(
                [pi(inner[i]), pi(inner[i + 1]), po(outer[j])],
                [uvi(inner[i]), uvi(inner[i + 1]), uvo(outer[j])],
                normal,
            );
            i += 1;
        } else {
            m.tri(
                [pi(inner[i]), po(outer[j + 1]), po(outer[j])],
                [uvi(inner[i]), uvo(outer[j + 1]), uvo(outer[j])],
                normal,
            );
            j += 1;
        }
    }
}

/// Splits the top or bottom face into pieces between openings that reach it.
fn cap(
    m: &mut Mesh,
    f: &WallFrame,
    v: f64,
    inner: &[f64],
    outer: &[f64],
    blocked: &[(f64, f64)],
    normal: [f64; 3],
) {
    let mut lo = f64::NEG_INFINITY;
    let mut pieces = Vec::new();
    for &(s, e) in blocked {
        pieces.push((lo, s));
        lo = e;
    }
    pieces.push((lo, f64::INFINITY));
    for (lo, hi) in pieces {
        let a: Vec<f64> = inner
            .iter()
            .copied()
            .filter(|u| *u >= lo - 1e-6 && *u <= hi + 1e-6)
            .collect();
        let b: Vec<f64> = outer
            .iter()
            .copied()
            .filter(|u| *u >= lo - 1e-6 && *u <= hi + 1e-6)
            .collect();
        stitch(m, f, v, &a, &b, normal);
    }
}

fn wall_solid(f: &WallFrame, h: f64, cuts: &[Cut], finish: &str, out: &mut Vec<Surface>) {
    let (l, t) = (f.length, f.thickness);
    let (a, b) = (f.exterior_from, f.exterior_to);
    let mut vb = vec![0.0, h];
    let mut ui = vec![0.0, l];
    let mut uo = vec![a, b];
    for c in cuts {
        vb.extend([c.sill, c.top]);
        ui.extend([c.s, c.e]);
        uo.extend([c.s, c.e]);
    }
    let vb = sorted_unique(vb.into_iter().filter(|v| *v >= 0.0 && *v <= h).collect());
    let ui = sorted_unique(ui);
    let uo = sorted_unique(uo);
    let inside = |u: f64, v: f64| {
        cuts.iter()
            .any(|c| u > c.s && u < c.e && v > c.sill && v < c.top)
    };

    let nw = f.dir_world([0.0, 0.0, 1.0]);
    let neg = |d: [f64; 3]| [-d[0], -d[1], -d[2]];

    // Interior and exterior faces on the shared grid.
    let faces = |us: &[f64], w: f64, normal: [f64; 3]| {
        let mut m = Mesh::default();
        for x in us.windows(2) {
            for y in vb.windows(2) {
                if inside((x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0) {
                    continue;
                }
                let p = [
                    f.to_world([x[0], y[0], w]),
                    f.to_world([x[1], y[0], w]),
                    f.to_world([x[1], y[1], w]),
                    f.to_world([x[0], y[1], w]),
                ];
                let uv = [
                    [x[0] / 1000.0, y[0] / 1000.0],
                    [x[1] / 1000.0, y[0] / 1000.0],
                    [x[1] / 1000.0, y[1] / 1000.0],
                    [x[0] / 1000.0, y[1] / 1000.0],
                ];
                m.polygon(&p, &uv, normal);
            }
        }
        m
    };
    let interior = faces(&ui, 0.0, neg(nw));
    let exterior = faces(&uo, t, nw);
    out.push(Surface {
        id: SurfaceId::WallInterior(f.wall),
        material: finish.into(),
        mesh: interior,
    });
    out.push(Surface {
        id: SurfaceId::WallExterior(f.wall),
        material: STRUCTURE_MATERIAL.into(),
        mesh: exterior,
    });

    // Top and bottom.
    let mut top = Mesh::default();
    let at_top: Vec<(f64, f64)> = cuts
        .iter()
        .filter(|c| c.top >= h - 1e-6)
        .map(|c| (c.s, c.e))
        .collect();
    cap(
        &mut top,
        f,
        h,
        &ui,
        &uo,
        &sorted_spans(at_top),
        [0.0, 0.0, 1.0],
    );
    let mut bottom = Mesh::default();
    let at_floor: Vec<(f64, f64)> = cuts
        .iter()
        .filter(|c| c.sill <= 1e-6)
        .map(|c| (c.s, c.e))
        .collect();
    cap(
        &mut bottom,
        f,
        0.0,
        &ui,
        &uo,
        &sorted_spans(at_floor),
        [0.0, 0.0, -1.0],
    );
    out.push(Surface {
        id: SurfaceId::WallTop(f.wall),
        material: STRUCTURE_MATERIAL.into(),
        mesh: top,
    });
    out.push(Surface {
        id: SurfaceId::WallBottom(f.wall),
        material: STRUCTURE_MATERIAL.into(),
        mesh: bottom,
    });

    // Mitred ends.
    // Centre of the wall's plan quadrilateral (robust for short, skewed walls).
    let body = f.to_world([(l + a + b) / 4.0, 0.0, t / 2.0]);
    let end = |u_in: f64, u_out: f64| {
        let mut m = Mesh::default();
        let p0 = f.to_world([u_in, 0.0, 0.0]);
        let p1 = f.to_world([u_out, 0.0, t]);
        let mut n = cross(sub(p1, p0), [0.0, 0.0, 1.0]);
        if dot(n, sub(body, p0)) > 0.0 {
            n = neg(n);
        }
        let n = normalize(n);
        let span = ((u_out - u_in).powi(2) + t * t).sqrt() / 1000.0;
        for y in vb.windows(2) {
            let p = [
                f.to_world([u_in, y[0], 0.0]),
                f.to_world([u_out, y[0], t]),
                f.to_world([u_out, y[1], t]),
                f.to_world([u_in, y[1], 0.0]),
            ];
            let uv = [
                [0.0, y[0] / 1000.0],
                [span, y[0] / 1000.0],
                [span, y[1] / 1000.0],
                [0.0, y[1] / 1000.0],
            ];
            m.polygon(&p, &uv, n);
        }
        m
    };
    let start = end(0.0, a);
    let finish_end = end(l, b);
    out.push(Surface {
        id: SurfaceId::WallStartEnd(f.wall),
        material: STRUCTURE_MATERIAL.into(),
        mesh: start,
    });
    out.push(Surface {
        id: SurfaceId::WallEndEnd(f.wall),
        material: STRUCTURE_MATERIAL.into(),
        mesh: finish_end,
    });

    // Reveals: jambs subdivided on the wall's height grid; head; sill.
    for c in cuts {
        let mut m = Mesh::default();
        let vs: Vec<f64> = vb
            .iter()
            .copied()
            .filter(|v| *v >= c.sill - 1e-6 && *v <= c.top + 1e-6)
            .collect();
        for (u, dir) in [(c.s, 1.0), (c.e, -1.0)] {
            let n = f.dir_world([dir, 0.0, 0.0]);
            for y in vs.windows(2) {
                let p = [
                    f.to_world([u, y[0], 0.0]),
                    f.to_world([u, y[0], t]),
                    f.to_world([u, y[1], t]),
                    f.to_world([u, y[1], 0.0]),
                ];
                let uv = [
                    [0.0, y[0] / 1000.0],
                    [t / 1000.0, y[0] / 1000.0],
                    [t / 1000.0, y[1] / 1000.0],
                    [0.0, y[1] / 1000.0],
                ];
                m.polygon(&p, &uv, n);
            }
        }
        let flat = |m: &mut Mesh, v: f64, normal: [f64; 3]| {
            let p = [
                f.to_world([c.s, v, 0.0]),
                f.to_world([c.e, v, 0.0]),
                f.to_world([c.e, v, t]),
                f.to_world([c.s, v, t]),
            ];
            let uv = [
                [c.s / 1000.0, 0.0],
                [c.e / 1000.0, 0.0],
                [c.e / 1000.0, t / 1000.0],
                [c.s / 1000.0, t / 1000.0],
            ];
            m.polygon(&p, &uv, normal);
        };
        if c.top < h - 1e-6 {
            flat(&mut m, c.top, [0.0, 0.0, -1.0]);
        }
        if c.sill > 1e-6 {
            flat(&mut m, c.sill, [0.0, 0.0, 1.0]);
        }
        out.push(Surface {
            id: SurfaceId::Reveal(c.id),
            material: finish.into(),
            mesh: m,
        });
    }
}

fn sorted_spans(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Plan footprint (world x, y) and height range of a part.
fn footprint(f: &WallFrame, part: &Part) -> (Vec<[f64; 2]>, (f64, f64)) {
    let c = part.corners().map(|p| f.to_world(p));
    let fp = [c[0], c[1], c[5], c[4]]
        .iter()
        .map(|p| [p[0], p[1]])
        .collect();
    let (a, b) = (c[0][2], c[2][2]);
    (fp, (a.min(b), a.max(b)))
}

fn part_mesh(f: &WallFrame, part: &Part) -> Mesh {
    let c = part.corners().map(|p| f.to_world(p));
    let centre = {
        let mut s = [0.0; 3];
        for p in &c {
            for k in 0..3 {
                s[k] += p[k] / 8.0;
            }
        }
        s
    };
    let mut m = Mesh::default();
    const FACES: [[usize; 4]; 6] = [
        [0, 2, 6, 4],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 1, 3, 2],
        [4, 5, 7, 6],
    ];
    for q in FACES {
        let p = [c[q[0]], c[q[1]], c[q[2]], c[q[3]]];
        let mut n = cross(sub(p[1], p[0]), sub(p[3], p[0]));
        let fc = [
            (p[0][0] + p[2][0]) / 2.0,
            (p[0][1] + p[2][1]) / 2.0,
            (p[0][2] + p[2][2]) / 2.0,
        ];
        if dot(n, sub(fc, centre)) < 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let e1 = sub(p[1], p[0]);
        let e3 = sub(p[3], p[0]);
        let l1 = dot(e1, e1).sqrt() / 1000.0;
        let l3 = dot(e3, e3).sqrt() / 1000.0;
        m.polygon(&p, &[[0.0, 0.0], [l1, 0.0], [l1, l3], [0.0, l3]], n);
    }
    m
}
