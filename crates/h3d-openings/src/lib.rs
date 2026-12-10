//! Doors, windows and openings (see `docs/architecture/15-openings-and-architectural-features.md`).
//!
//! * [`defaults`] gives typical UK sizes for each kind.
//! * An opening is positioned by a **measured distance from a corner** (as a
//!   fitter measures it) and resolved to a span along the wall with [`span`].
//! * [`validate`] checks it fits the host wall, sits below the ceiling and
//!   doesn't overlap other openings, with plain-English messages.
//! * [`components`] produces the parametric parts (lining, architraves, door
//!   leaves on their hinges, window frame, glass, window board, handles) in the
//!   wall's local frame; `h3d-geometry` turns them into meshes.
//!
//! **Wall-local frame:** `u` runs along the wall's interior face from its start
//! corner, `v` is height above the floor, `w` is depth into the wall from the
//! interior face (0) to the exterior face (thickness). Looking at the wall from
//! inside the room, `u` increases to the **left**: the wall's start corner is on
//! the right and its end corner on the left (walls run counter-clockwise).

use h3d_room_model::*;
use h3d_units::{format_length, Length, Unit};

/// Typical UK structural-opening sizes and settings for a kind of opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningDefaults {
    /// Structural opening width.
    pub width: Length,
    /// Structural opening height.
    pub height: Length,
    /// Sill height above the floor.
    pub sill_height: Length,
    /// Architrave or frame face width.
    pub frame_width: Length,
    /// Default opening angle shown in 3D.
    pub leaf_open_degrees: i32,
}

/// Defaults per kind (doors are shown **closed**: opening is a per-door choice):
/// a 762 mm (2'6") door in a lined opening, a 1500 mm
/// pair of French doors, a 1200 × 1050 casement at 900 mm sill height, etc.
pub fn defaults(kind: OpeningKind) -> OpeningDefaults {
    let mm = Length::from_mm;
    match kind {
        OpeningKind::SingleDoor => OpeningDefaults {
            width: mm(838),
            height: mm(2040),
            sill_height: Length::ZERO,
            frame_width: mm(70),
            leaf_open_degrees: 0,
        },
        OpeningKind::DoubleDoor => OpeningDefaults {
            width: mm(1500),
            height: mm(2040),
            sill_height: Length::ZERO,
            frame_width: mm(70),
            leaf_open_degrees: 0,
        },
        OpeningKind::CasementWindow => OpeningDefaults {
            width: mm(1200),
            height: mm(1050),
            sill_height: mm(900),
            frame_width: mm(60),
            leaf_open_degrees: 0,
        },
        OpeningKind::FixedWindow => OpeningDefaults {
            width: mm(600),
            height: mm(1050),
            sill_height: mm(900),
            frame_width: mm(60),
            leaf_open_degrees: 0,
        },
        OpeningKind::SquareOpening => OpeningDefaults {
            width: mm(900),
            height: mm(2040),
            sill_height: Length::ZERO,
            frame_width: Length::ZERO,
            leaf_open_degrees: 0,
        },
    }
}

/// Label prefix: D for doors, W for windows, O for openings.
pub fn label_prefix(kind: OpeningKind) -> &'static str {
    match kind {
        OpeningKind::SingleDoor | OpeningKind::DoubleDoor => "D",
        OpeningKind::CasementWindow | OpeningKind::FixedWindow => "W",
        OpeningKind::SquareOpening => "O",
    }
}

/// Next free label in a room, e.g. "D2".
pub fn next_label(room: &Room, kind: OpeningKind) -> String {
    let prefix = label_prefix(kind);
    let mut n = 1;
    loop {
        let l = format!("{prefix}{n}");
        if !room.openings.iter().any(|o| o.label == l) {
            return l;
        }
        n += 1;
    }
}

/// Builds a new opening with default sizes, centred on the wall.
pub fn new_opening(id: OpeningId, label: String, kind: OpeningKind, wall: WallId) -> Opening {
    let d = defaults(kind);
    Opening {
        id,
        label,
        kind,
        wall,
        position_from: PositionFrom::Centred,
        distance: Length::ZERO,
        width: d.width,
        height: d.height,
        sill_height: d.sill_height,
        frame_width: d.frame_width,
        hinge: HingeSide::Left,
        swing: Swing::Inward,
        leaf_open_degrees: d.leaf_open_degrees,
    }
}

/// What an opening's host wall offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostWall {
    /// Interior face length (mm).
    pub length: f64,
    /// Usable range along the wall (mm, from the start corner): the overlap of
    /// the interior and exterior faces, so an opening never cuts a wall end.
    pub usable_from: f64,
    /// End of the usable range (mm).
    pub usable_to: f64,
    /// Wall thickness (mm).
    pub thickness: f64,
    /// Ceiling height (mm).
    pub ceiling_height: f64,
}

/// Opening span along the wall: `(u_start, u_end)` in mm from the start corner.
pub fn span(o: &Opening, wall_length: f64) -> (f64, f64) {
    let w = o.width.mm_f64();
    let d = o.distance.mm_f64();
    let start = match o.position_from {
        PositionFrom::RightCorner => d,
        PositionFrom::LeftCorner => wall_length - d - w,
        PositionFrom::Centred => (wall_length - w) / 2.0,
    };
    (start, start + w)
}

/// Severity of an opening problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OpeningSeverity {
    /// Worth checking, but buildable.
    Warning,
    /// Not possible as entered.
    Error,
}

/// A validation finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningIssue {
    /// Severity.
    pub severity: OpeningSeverity,
    /// Plain-English message.
    pub message: String,
}

/// Checks an opening against its wall and the other openings on that wall.
pub fn validate(
    o: &Opening,
    host: &HostWall,
    others: &[&Opening],
    unit: Unit,
) -> Vec<OpeningIssue> {
    let f = |mm: f64| format_length(Length::from_mm_f64(mm), unit).text;
    let mut out = Vec::new();
    let mut warnings: Vec<OpeningIssue> = Vec::new();
    let mut err = |m: String| {
        out.push(OpeningIssue {
            severity: OpeningSeverity::Error,
            message: m,
        })
    };
    let name = format!("{} ({})", o.label, o.kind.display_name().to_lowercase());
    let min = Length::from_mm(300);
    if o.width < min || o.height < min {
        err(format!(
            "{name} is too small: openings must be at least {} wide and high.",
            f(300.0)
        ));
    }
    if o.kind.is_floor_level() && o.sill_height != Length::ZERO {
        err(format!("{name} must start at floor level."));
    }
    if o.kind.is_window() && !o.sill_height.is_positive() {
        err(format!("{name} needs a sill height above the floor."));
    }
    if !(0..=MAX_LEAF_ANGLE).contains(&o.leaf_open_degrees) {
        err(format!(
            "{name} can be shown open between 0° (closed) and {MAX_LEAF_ANGLE}°."
        ));
    }
    let top = (o.sill_height + o.height).mm_f64();
    if top > host.ceiling_height + 1e-6 {
        err(format!(
            "{name} is too tall: its top would be at {}, above the {} ceiling.",
            f(top),
            f(host.ceiling_height)
        ));
    }
    let (s, e) = span(o, host.length);
    if s < host.usable_from - 1e-6 || e > host.usable_to + 1e-6 {
        let room_for = (host.usable_to - host.usable_from).max(0.0);
        if o.width.mm_f64() > room_for {
            err(format!(
                "{name} is {} wide but the wall only has {} available.",
                f(o.width.mm_f64()),
                f(room_for)
            ));
        } else {
            err(format!(
                "{name} runs past the end of the wall. Reduce the distance from the corner to at \
                 most {}.",
                f(room_for - o.width.mm_f64())
            ));
        }
    }
    for other in others.iter().filter(|x| x.id != o.id && x.wall == o.wall) {
        let (os, oe) = span(other, host.length);
        let otop = (other.sill_height + other.height).mm_f64();
        let osill = other.sill_height.mm_f64();
        let overlap_u = s < oe - 1e-6 && os < e - 1e-6;
        let overlap_v = o.sill_height.mm_f64() < otop - 1e-6 && osill < top - 1e-6;
        if overlap_u {
            // M1a keeps openings side by side on a wall (no stacking).
            let _ = overlap_v;
            err(format!("{name} overlaps {} on the same wall.", other.label));
        } else {
            let gap = if e <= os { os - e } else { s - oe };
            let need = (o.frame_width + other.frame_width).mm_f64();
            if gap < MIN_PIER - 1e-6 {
                err(format!(
                    "There must be at least {} of wall between {name} and {} (currently {}). For \
                     one wide opening, use a single opening instead.",
                    f(MIN_PIER),
                    other.label,
                    f(gap)
                ));
            } else if gap < need - 1e-6 {
                warnings.push(OpeningIssue {
                    severity: OpeningSeverity::Warning,
                    message: format!(
                        "{name} is only {} from {}: their architraves or frames ({} needed) will \
                         clash.",
                        f(gap),
                        other.label,
                        f(need)
                    ),
                });
            }
        }
    }
    let fw = o.frame_width.mm_f64();
    if fw > 0.0 {
        let left_gap = s - host.usable_from;
        let right_gap = host.usable_to - e;
        if (left_gap >= -1e-6 && left_gap < fw - 1e-6)
            || (right_gap >= -1e-6 && right_gap < fw - 1e-6)
        {
            warnings.push(OpeningIssue {
                severity: OpeningSeverity::Warning,
                message: format!(
                    "{name} is closer than {} to a corner, so a full architrave or frame won't fit.",
                    f(fw)
                ),
            });
        }
        if top <= host.ceiling_height + 1e-6 && host.ceiling_height - top < fw - 1e-6 {
            warnings.push(OpeningIssue {
                severity: OpeningSeverity::Warning,
                message: format!(
                    "{name} is too close to the ceiling for a full architrave or frame."
                ),
            });
        }
    }
    out.extend(warnings);
    out.sort_by_key(|i| std::cmp::Reverse(i.severity));
    out
}

/// Which side of the wall a part is on (for display and quantities).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartRole {
    /// Lining or frame inside the opening.
    Lining,
    /// Architrave on the room side.
    Architrave,
    /// Door leaf.
    Leaf,
    /// Window frame.
    WindowFrame,
    /// Glass.
    Glass,
    /// Internal window board (sill).
    WindowBoard,
    /// Handle.
    Handle,
}

/// A rectangular part in the wall-local frame.
///
/// The box spans `[0, size.x] × [0, size.y] × [0, size.z]` in its own frame,
/// whose origin is placed at `origin = (u, v, w)` and whose x axis points in
/// direction `yaw` (radians) in the `u–w` plane (0 = +u, π/2 = +w). The y axis
/// is vertical; z completes the frame (`yaw` 0 → +w).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Name, unique within the opening (e.g. "leaf-left").
    pub name: String,
    /// Role.
    pub role: PartRole,
    /// Material key.
    pub material: String,
    /// Size along the part's own x, y, z (mm).
    pub size: [f64; 3],
    /// Origin in wall-local `(u, v, w)` (mm).
    pub origin: [f64; 3],
    /// Rotation about the vertical axis (radians).
    pub yaw: f64,
}

impl Part {
    fn boxed(name: &str, role: PartRole, material: &str, min: [f64; 3], max: [f64; 3]) -> Part {
        Part {
            name: name.into(),
            role,
            material: material.into(),
            size: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
            origin: min,
            yaw: 0.0,
        }
    }

    /// Maps a point in the part's own frame to wall-local `(u, v, w)`.
    pub fn to_wall(&self, p: [f64; 3]) -> [f64; 3] {
        let (s, c) = self.yaw.sin_cos();
        [
            self.origin[0] + p[0] * c - p[2] * s,
            self.origin[1] + p[1],
            self.origin[2] + p[0] * s + p[2] * c,
        ]
    }

    /// The eight corners in wall-local coordinates.
    pub fn corners(&self) -> [[f64; 3]; 8] {
        let [x, y, z] = self.size;
        let mut out = [[0.0; 3]; 8];
        for (i, c) in out.iter_mut().enumerate() {
            let p = [
                if i & 1 != 0 { x } else { 0.0 },
                if i & 2 != 0 { y } else { 0.0 },
                if i & 4 != 0 { z } else { 0.0 },
            ];
            *c = self.to_wall(p);
        }
        out
    }
}

/// Least wall left between two openings on the same wall (mm).
pub const MIN_PIER: f64 = 50.0;
/// Lining (door frame) thickness.
pub const LINING: f64 = 32.0;
/// Architrave projection from the wall face.
pub const ARCHITRAVE_DEPTH: f64 = 18.0;
/// Door leaf thickness.
pub const LEAF_THICKNESS: f64 = 40.0;
/// Gap around a door leaf.
pub const LEAF_GAP: f64 = 3.0;
/// Gap under a door leaf.
pub const FLOOR_GAP: f64 = 8.0;
/// Window frame depth.
pub const WINDOW_FRAME_DEPTH: f64 = 70.0;
/// Glass (double-glazed unit) thickness.
pub const GLASS: f64 = 24.0;
/// Window board projection into the room.
pub const BOARD_NOSING: f64 = 30.0;
/// Window board thickness.
pub const BOARD_THICKNESS: f64 = 25.0;

const M_LINING: &str = "wood.white-painted";
const M_LEAF: &str = "wood.door-white";
const M_HANDLE: &str = "metal.brushed-steel";
const M_WINDOW: &str = "upvc.white";
const M_GLASS: &str = "glass.clear";
const M_BOARD: &str = "wood.window-board";

/// Largest door opening angle offered (degrees).
pub const MAX_LEAF_ANGLE: i32 = 120;

/// Width of a door's stiles and its top and middle rails (mm).
pub const STILE: f64 = 110.0;
/// Height of a door's bottom rail (mm).
pub const BOTTOM_RAIL: f64 = 200.0;
/// How far a door's stiles and rails stand proud of its panels (mm).
pub const PANEL_RELIEF: f64 = 6.0;
/// Width of an opening window sash's frame (mm).
pub const SASH: f64 = 48.0;
/// How far an opening sash stands proud of the window frame on the room side (mm).
pub const SASH_PROUD: f64 = 12.0;

/// Parametric parts for an opening hosted on a wall.
pub fn components(o: &Opening, host: &HostWall) -> Vec<Part> {
    components_within(o, host, 0.0, host.length)
}

/// Like [`components`], with architraves and window-board horns trimmed to
/// `[from, to]` along the wall: where two openings are close their
/// architraves meet halfway, and at corners they stop short of the other wall's.
pub fn components_within(o: &Opening, host: &HostWall, from: f64, to: f64) -> Vec<Part> {
    let (s, e) = span(o, host.length);
    let sill = o.sill_height.mm_f64();
    let top = sill + o.height.mm_f64();
    let t = host.thickness;
    let fw = o.frame_width.mm_f64();
    let mut parts = Vec::new();
    match o.kind {
        OpeningKind::SingleDoor | OpeningKind::DoubleDoor => {
            // Lining: two jambs and a head across the full wall depth.
            parts.push(Part::boxed(
                "lining-right",
                PartRole::Lining,
                M_LINING,
                [s, 0.0, 0.0],
                [s + LINING, top, t],
            ));
            parts.push(Part::boxed(
                "lining-left",
                PartRole::Lining,
                M_LINING,
                [e - LINING, 0.0, 0.0],
                [e, top, t],
            ));
            parts.push(Part::boxed(
                "lining-head",
                PartRole::Lining,
                M_LINING,
                [s + LINING, top - LINING, 0.0],
                [e - LINING, top, t],
            ));
            architraves(&mut parts, host, (from, to), s, e, 0.0, top, fw, true);
            let clear_s = s + LINING + LEAF_GAP;
            let clear_e = e - LINING - LEAF_GAP;
            let leaf_h = top - LINING - LEAF_GAP - FLOOR_GAP;
            let open = (o.leaf_open_degrees as f64).to_radians();
            let inward = o.swing == Swing::Inward;
            // Hinge axis sits on the room side (inward) or the far side (outward).
            let w_axis = if inward { 0.0 } else { t };
            let leaf = |name: &str, hinge_u: f64, width: f64, hinge_on_left: bool| -> Vec<Part> {
                // Closed, the leaf points from its hinge towards the latch along ±u.
                // Opening rotates it towards the room (−w) or away (+w).
                let base = if hinge_on_left {
                    std::f64::consts::PI
                } else {
                    0.0
                };
                let towards = if inward { -1.0 } else { 1.0 };
                let sign = if hinge_on_left { -towards } else { towards };
                let yaw = base + sign * open;
                // The leaf's own z (thickness) points into the wall when closed.
                let thickness_dir = if hinge_on_left { -1.0 } else { 1.0 };
                let mut leaf = Part {
                    name: name.into(),
                    role: PartRole::Leaf,
                    material: M_LEAF.into(),
                    size: [width, leaf_h, LEAF_THICKNESS * thickness_dir],
                    origin: [hinge_u, FLOOR_GAP, w_axis],
                    yaw,
                };
                if !inward {
                    leaf.size[2] = -leaf.size[2];
                }
                // Handles on both faces near the latch edge, standing on the stile when the
                // leaf is panelled (never on the same plane as it: no flicker).
                let panelled =
                    width > 2.0 * STILE + 60.0 && leaf_h > BOTTOM_RAIL + 3.0 * STILE + 200.0;
                let relief = if panelled { PANEL_RELIEF } else { 0.0 };
                let sz = leaf.size[2].signum();
                let lx = width - 60.0;
                let mut out = vec![leaf.clone()];
                for (side, z0, z1) in [
                    ("room", -(55.0 + relief) * sz, -relief * sz),
                    (
                        "far",
                        leaf.size[2] + relief * sz,
                        leaf.size[2] + (55.0 + relief) * sz,
                    ),
                ] {
                    let (za, zb) = if z0 < z1 { (z0, z1) } else { (z1, z0) };
                    out.push(Part {
                        name: format!("{name}-handle-{side}"),
                        role: PartRole::Handle,
                        material: M_HANDLE.into(),
                        size: [-120.0, 20.0, zb - za],
                        origin: leaf.to_wall([lx, 1000.0 - FLOOR_GAP, za]),
                        yaw: leaf.yaw,
                    });
                }
                // Stiles and rails on both faces, so the leaf reads as a panelled door.
                if panelled {
                    let face = sz;
                    let inner = width - 2.0 * STILE;
                    let rails = [
                        ("stile-hinge", 0.0, 0.0, STILE, leaf_h),
                        ("stile-latch", width - STILE, 0.0, STILE, leaf_h),
                        ("rail-bottom", STILE, 0.0, inner, BOTTOM_RAIL),
                        ("rail-middle", STILE, leaf_h * 0.42, inner, STILE),
                        ("rail-top", STILE, leaf_h - STILE, inner, STILE),
                    ];
                    for (side, z0, z1) in [
                        ("room", -PANEL_RELIEF * face, 0.0),
                        ("far", leaf.size[2], leaf.size[2] + PANEL_RELIEF * face),
                    ] {
                        let (za, zb) = if z0 < z1 { (z0, z1) } else { (z1, z0) };
                        for (piece, x, y, w, h) in rails {
                            out.push(Part {
                                name: format!("{name}-{piece}-{side}"),
                                role: PartRole::Leaf,
                                material: M_LEAF.into(),
                                size: [w, h, zb - za],
                                origin: leaf.to_wall([x, y, za]),
                                yaw: leaf.yaw,
                            });
                        }
                    }
                }
                out
            };
            if o.kind == OpeningKind::SingleDoor {
                let full = clear_e - clear_s;
                let width = full - (swing_gap(full, 1.0) - LEAF_GAP);
                let hinge_on_left = o.hinge == HingeSide::Left;
                let hinge_u = if hinge_on_left { clear_e } else { clear_s };
                parts.extend(leaf("leaf", hinge_u, width, hinge_on_left));
            } else {
                // Both leaves swing towards each other at the meeting stiles.
                let first = (clear_e - clear_s - LEAF_GAP) / 2.0;
                let width = (clear_e - clear_s - swing_gap(first, 2.0)) / 2.0;
                parts.extend(leaf("leaf-right", clear_s, width, false));
                parts.extend(leaf("leaf-left", clear_e, width, true));
            }
        }
        OpeningKind::CasementWindow | OpeningKind::FixedWindow => {
            // Frame set back towards the outside of the wall.
            let w0 = (t - WINDOW_FRAME_DEPTH - 25.0).max(0.0);
            let w1 = w0 + WINDOW_FRAME_DEPTH;
            parts.push(Part::boxed(
                "frame-right",
                PartRole::WindowFrame,
                M_WINDOW,
                [s, sill, w0],
                [s + fw, top, w1],
            ));
            parts.push(Part::boxed(
                "frame-left",
                PartRole::WindowFrame,
                M_WINDOW,
                [e - fw, sill, w0],
                [e, top, w1],
            ));
            parts.push(Part::boxed(
                "frame-head",
                PartRole::WindowFrame,
                M_WINDOW,
                [s + fw, top - fw, w0],
                [e - fw, top, w1],
            ));
            parts.push(Part::boxed(
                "frame-sill",
                PartRole::WindowFrame,
                M_WINDOW,
                [s + fw, sill, w0],
                [e - fw, sill + fw, w1],
            ));
            let gw = (w0 + w1 - GLASS) / 2.0;
            if o.kind == OpeningKind::CasementWindow {
                // Mullion splitting an opening sash from a fixed light.
                let mid = (s + e) / 2.0;
                parts.push(Part::boxed(
                    "frame-mullion",
                    PartRole::WindowFrame,
                    M_WINDOW,
                    [mid - fw / 2.0, sill + fw, w0],
                    [mid + fw / 2.0, top - fw, w1],
                ));
                parts.push(Part::boxed(
                    "glass-right",
                    PartRole::Glass,
                    M_GLASS,
                    [s + fw, sill + fw, gw],
                    [mid - fw / 2.0, top - fw, gw + GLASS],
                ));
                parts.push(Part::boxed(
                    "glass-left",
                    PartRole::Glass,
                    M_GLASS,
                    [mid + fw / 2.0, sill + fw, gw],
                    [e - fw, top - fw, gw + GLASS],
                ));
                // The opening sash: a frame round the left-hand light, standing
                // proud of the outer frame on the room side.
                let (a, b) = (mid + fw / 2.0, e - fw);
                let (lo, hi) = (sill + fw, top - fw);
                // Proud of the frame, but never out of the wall's own depth.
                let (z0, z1) = ((w0 - SASH_PROUD).max(0.0), w0 + 15.0);
                let sash = b - a > 2.0 * SASH + 20.0 && hi - lo > 2.0 * SASH + 20.0;
                if sash {
                    for (name, min, max) in [
                        ("sash-right", [a, lo, z0], [a + SASH, hi, z1]),
                        ("sash-left", [b - SASH, lo, z0], [b, hi, z1]),
                        ("sash-head", [a + SASH, hi - SASH, z0], [b - SASH, hi, z1]),
                        ("sash-bottom", [a + SASH, lo, z0], [b - SASH, lo + SASH, z1]),
                    ] {
                        parts.push(Part::boxed(name, PartRole::WindowFrame, M_WINDOW, min, max));
                    }
                }
                let hw = if sash { z0 } else { w0 };
                parts.push(Part::boxed(
                    "handle",
                    PartRole::Handle,
                    M_HANDLE,
                    [a + 10.0, (sill + top) / 2.0 - 60.0, hw - 30.0],
                    [a + 30.0, (sill + top) / 2.0 + 60.0, hw],
                ));
            } else {
                parts.push(Part::boxed(
                    "glass",
                    PartRole::Glass,
                    M_GLASS,
                    [s + fw, sill + fw, gw],
                    [e - fw, top - fw, gw + GLASS],
                ));
            }
            // Window board resting on the structural sill, from the frame to a
            // small nosing in the room (never coplanar with the sill: no flicker).
            parts.push(Part::boxed(
                "window-board",
                PartRole::WindowBoard,
                M_BOARD,
                [(s - BOARD_NOSING).max(from.max(0.0)), sill, -BOARD_NOSING],
                [
                    (e + BOARD_NOSING).min(to.min(host.length)),
                    sill + BOARD_THICKNESS,
                    w0,
                ],
            ));
            // Architraves stand on the window board.
            architraves(
                &mut parts,
                host,
                (from, to),
                s,
                e,
                sill + BOARD_THICKNESS,
                top,
                fw.min(45.0),
                false,
            );
        }
        OpeningKind::SquareOpening => {}
    }
    parts
}

/// Architraves, trimmed (as a joiner would) so they never run past the wall's
/// ends or above the ceiling. Pieces narrower than 5 mm are left out.
#[allow(clippy::too_many_arguments)]
fn architraves(
    parts: &mut Vec<Part>,
    host: &HostWall,
    limit: (f64, f64),
    s: f64,
    e: f64,
    bottom: f64,
    top: f64,
    fw: f64,
    to_floor: bool,
) {
    if fw <= 0.0 {
        return;
    }
    let d = ARCHITRAVE_DEPTH;
    let v0 = if to_floor { 0.0 } else { bottom };
    let v1 = (top + fw).min(host.ceiling_height);
    let left = (s - fw).max(limit.0.max(0.0));
    let right = (e + fw).min(limit.1.min(host.length));
    const MIN: f64 = 5.0;
    if s - left >= MIN {
        parts.push(Part::boxed(
            "architrave-right",
            PartRole::Architrave,
            M_LINING,
            [left, v0, -d],
            [s, v1, 0.0],
        ));
    }
    if right - e >= MIN {
        parts.push(Part::boxed(
            "architrave-left",
            PartRole::Architrave,
            M_LINING,
            [e, v0, -d],
            [right, v1, 0.0],
        ));
    }
    if v1 - top >= MIN {
        parts.push(Part::boxed(
            "architrave-head",
            PartRole::Architrave,
            M_LINING,
            [s, top, -d],
            [e, v1, 0.0],
        ));
    }
}

/// Gap needed at a leaf's free edge so a square-edged leaf of width `w` and
/// thickness [`LEAF_THICKNESS`] clears what it closes against while swinging
/// (its far corner moves out by about t²/2w), never less than [`LEAF_GAP`].
fn swing_gap(w: f64, sides: f64) -> f64 {
    let t = LEAF_THICKNESS;
    (sides * t * t / (2.0 * w.max(1.0)) + 1.0).max(LEAF_GAP)
}

#[cfg(test)]
mod tests;
