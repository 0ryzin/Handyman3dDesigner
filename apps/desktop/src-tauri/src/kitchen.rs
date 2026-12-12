//! How kitchen units fit together in a room, worked out from where they actually stand:
//!
//! * **Corner joins.** Where one run of base units meets another at a corner, the worktop of the
//!   unit running into the corner ("A") carries on to the wall, and the worktop of the first unit on
//!   the other wall ("B") butts against it on a straight cut, as a fitter joins two lengths. The
//!   rounded front edge turns the corner as one mitred edge (A's stops where B's starts), a joint
//!   line is drawn on the surface, and the grain changes direction at the joint. The kickboards meet
//!   in the corner instead of leaving a hole under it.
//! * **Sinks** are separate products placed on a worktop: the unit under the sink gets a cut-out
//!   sized from the sink and its mounting (inset, undermount or flush).
//! * **Checks**: doors and drawers that a unit on the other wall would stop opening, and sinks that
//!   the worktop or the cabinet under them can't take.

use crate::design::PlacedItem;
use crate::products::{bx, footprint_depth, is_l_corner, Part, ProductConfig, Shape, WORKTOP_D, WORKTOP_T};

const FLOOR: [&str; 4] = ["baseCabinet", "drawerCabinet", "sinkCabinet", "ovenCabinet"];
/// Front-edge strip: its centre line sits this far from the wall (the worktop slab stops there).
const EDGE_Z: f64 = WORKTOP_D - WORKTOP_T / 2.0;

/// A unit's frame: x along its width, z from its back (the wall) to its front.
struct Fr {
    c: [f64; 2],
    a: [f64; 2],
    f: [f64; 2],
    w: f64,
    d: f64,
}

fn fr(it: &PlacedItem) -> Fr {
    let r = it.rotation_deg.to_radians();
    Fr { c: [it.x_mm, it.y_mm], a: [r.cos(), r.sin()], f: [r.sin(), -r.cos()], w: it.config.width_mm as f64, d: footprint_depth(&it.config) }
}

impl Fr {
    fn plan(&self, x: f64, z: f64) -> [f64; 2] {
        let (u, v) = (x - self.w / 2.0, z - self.d / 2.0);
        [self.c[0] + self.a[0] * u + self.f[0] * v, self.c[1] + self.a[1] * u + self.f[1] * v]
    }
    fn local(&self, p: [f64; 2]) -> [f64; 2] {
        let v = [p[0] - self.c[0], p[1] - self.c[1]];
        [v[0] * self.a[0] + v[1] * self.a[1] + self.w / 2.0, v[0] * self.f[0] + v[1] * self.f[1] + self.d / 2.0]
    }
}

/// A base unit carrying its own straight worktop (not an L-shaped corner unit).
fn worktop_unit(c: &ProductConfig) -> bool {
    FLOOR.contains(&c.kind.as_str()) && c.worktop && !is_l_corner(c)
}

fn perpendicular(a: &PlacedItem, b: &PlacedItem) -> bool {
    let d = ((a.rotation_deg - b.rotation_deg).rem_euclid(180.0) - 90.0).abs();
    d < 1.0
}

/// Where unit `b`'s end meets unit `a`'s front at a corner: which end of `b` (0 or its width), and
/// `b`'s footprint across `a` (a's x range). None when they don't meet that way.
fn butts(a: &PlacedItem, b: &PlacedItem) -> Option<(f64, f64, f64)> {
    if !perpendicular(a, b) {
        return None;
    }
    let (fa, fb) = (fr(a), fr(b));
    for end in [0.0, fb.w] {
        let p = fa.local(fb.plan(end, fb.d / 2.0));
        if (p[1] - fa.d).abs() < 6.0 && p[0] > -5.0 && p[0] < fa.w + 5.0 {
            let xs: Vec<f64> = [fb.plan(0.0, 0.0), fb.plan(fb.w, 0.0), fb.plan(0.0, fb.d), fb.plan(fb.w, fb.d)].iter().map(|q| fa.local(*q)[0]).collect();
            let lo = xs.iter().cloned().fold(f64::MAX, f64::min);
            let hi = xs.iter().cloned().fold(f64::MIN, f64::max);
            return Some((end, lo, hi));
        }
    }
    None
}

fn x_range(p: &Part) -> Option<(f64, f64)> {
    match &p.shape {
        Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => Some((min[0], max[0])),
        Shape::Tube { from, to, .. } => Some((from[0].min(to[0]), from[0].max(to[0]))),
        _ => None,
    }
}

/// Sets the x of whichever end of a box or along-x tube lies at `at` (within 1 mm) to `to`.
fn move_end(p: &mut Part, at: f64, to: f64) {
    match &mut p.shape {
        Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => {
            if (min[0] - at).abs() < 1.0 {
                min[0] = to;
            } else if (max[0] - at).abs() < 1.0 {
                max[0] = to;
            }
        }
        Shape::Tube { from, to: t, .. } => {
            if (from[0] - at).abs() < 1.0 {
                from[0] = to;
            } else if (t[0] - at).abs() < 1.0 {
                t[0] = to;
            }
        }
        _ => {}
    }
}

/// Keeps only the part of a box or along-x tube between `lo` and `hi` in x.
fn clamp_x(p: &mut Part, lo: f64, hi: f64) {
    match &mut p.shape {
        Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => {
            min[0] = min[0].max(lo);
            max[0] = max[0].min(hi);
        }
        Shape::Tube { from, to, .. } => {
            let (a, b) = (from[0].min(to[0]).max(lo), from[0].max(to[0]).min(hi));
            if from[0] <= to[0] {
                from[0] = a;
                to[0] = b;
            } else {
                from[0] = b;
                to[0] = a;
            }
        }
        _ => {}
    }
}

fn is_worktop_slab(p: &Part) -> bool {
    p.material.starts_with("worktop.") && p.name.starts_with("worktop") && p.name != "worktop-edge" && !p.name.contains("joint")
}

/// The model of a product as it stands in this room: its own parts, adjusted where it meets other
/// units at a corner, and with a cut-out for a sink standing on its worktop.
pub fn parts_in_room(items: &[PlacedItem], me: &PlacedItem) -> Vec<Part> {
    let cut = if worktop_unit(&me.config) { sink_cutout(items, me) } else { None };
    let mut parts = crate::products::generate_with_cutout(&me.config, cut);
    if !worktop_unit(&me.config) {
        return parts;
    }
    let fa = fr(me);
    let top = parts.iter().filter(|p| is_worktop_slab(p)).filter_map(|p| if let Shape::Box { max, .. } = p.shape { Some(max[1]) } else { None }).fold(f64::MIN, f64::max);
    for other in items.iter().filter(|o| o.id != me.id && worktop_unit(&o.config)) {
        // `me` runs into the corner; `other` butts against its front.
        if let Some((end, lo, hi)) = butts(me, other) {
            let fb = fr(other);
            // The other unit's front-edge centre line, and its kickboard's front face, across `me`.
            let xc = fa.local(fb.plan(end, EDGE_Z))[0];
            let back_high = fa.local(fb.plan(end, 0.0))[0] > xc;
            for p in parts.iter_mut() {
                if p.name == "worktop-edge" {
                    if back_high {
                        clamp_x(p, f64::MIN, xc);
                    } else {
                        clamp_x(p, xc, f64::MAX);
                    }
                }
                if p.name == "plinth" && other.config.plinth {
                    let xp = fa.local(fb.plan(end, other.config.depth_mm as f64 - 50.0))[0];
                    if back_high {
                        clamp_x(p, f64::MIN, xp);
                    } else {
                        clamp_x(p, xp, f64::MAX);
                    }
                }
            }
            if top > 0.0 {
                // The butt joint, on the surface along this worktop's front line.
                let (x0, x1) = if back_high { (xc, hi.min(fa.w)) } else { (lo.max(0.0), xc) };
                if x1 - x0 > 1.0 {
                    parts.push(bx("worktop-joint", "shadow.gap", [x0, top, EDGE_Z - 0.6], [x1, top + 0.25, EDGE_Z + 0.6]));
                }
            }
        }
        // `other` runs into the corner; `me` butts against its front: carry my worktop, front edge
        // and kickboard on to meet it.
        if let Some((end, _, _)) = butts(other, me) {
            let fo = fr(other);
            // My end, in the other unit's frame, then the lines I should reach.
            let here = fo.local(fa.plan(end, fa.d / 2.0));
            let reach = |z: f64| fa.local(fo.plan(here[0], z))[0];
            let slab_to = reach(EDGE_Z);
            for p in parts.iter_mut() {
                if is_worktop_slab(p) || p.name == "worktop-edge" {
                    if let Some((a, b)) = x_range(p) {
                        if (a - end).abs() < 1.0 || (b - end).abs() < 1.0 {
                            move_end(p, end, slab_to);
                        }
                    }
                }
                if p.name == "plinth" && other.config.plinth {
                    let to = reach(other.config.depth_mm as f64 - 66.0);
                    move_end(p, end, to);
                }
            }
        }
    }
    parts
}

// ---------------------------------------------------------------------------------------------
// Sinks

/// Where the bowls of a sink lie across its width (see `sink::bowl_zone`).
pub fn sink_bowl_zone(c: &ProductConfig) -> (f64, f64) {
    crate::sink::bowl_zone(c)
}

/// How far the bowls reach forward from the back of the sink (its own frame).
pub fn sink_bowl_front(c: &ProductConfig) -> f64 {
    c.depth_mm as f64 - if c.style == "undermount" { 8.0 } else { 25.0 }
}

/// How far from the back of the worktop to put a sink: centred in the worktop's depth, but far
/// enough back that its bowls clear the front of the cabinet under it (whose depth is `host_depth`).
pub fn sink_setback(c: &ProductConfig, host_depth: f64) -> f64 {
    let centred = ((WORKTOP_D - c.depth_mm as f64) / 2.0).max(20.0);
    let limit = host_depth - crate::products::DOOR_T - 23.0 - sink_bowl_front(c);
    centred.min(limit).max(20.0)
}

/// The hole a sink needs in the worktop, in the sink's own frame [x0, x1, z0, z1].
pub fn sink_hole(c: &ProductConfig) -> [f64; 4] {
    let (w, d) = (c.width_mm as f64, c.depth_mm as f64);
    match c.style.as_str() {
        // Undermount: the worktop edge shows round the bowls, 3 mm back from the bowl's edge.
        "undermount" => {
            let (b0, b1) = sink_bowl_zone(c);
            [b0 + 3.0, b1 - 3.0, 3.0, d - 3.0]
        }
        // Flush: rebated so the rim sits level with the worktop, filling the hole.
        "flush" => [0.0, w, 0.0, d],
        // Inset (drop-in): the rim overlaps the worktop by about 20 mm all round.
        _ => [20.0, w - 20.0, 20.0, d - 20.0],
    }
}

/// The cut-out in `me`'s worktop for a sink standing on it, in `me`'s frame (clipped to the unit).
fn sink_cutout(items: &[PlacedItem], me: &PlacedItem) -> Option<[f64; 4]> {
    let fa = fr(me);
    for s in items.iter().filter(|o| o.config.kind == "sink") {
        let fs = fr(s);
        let [x0, x1, z0, z1] = sink_hole(&s.config);
        let pts: Vec<[f64; 2]> = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].iter().map(|(x, z)| fa.local(fs.plan(*x, *z))).collect();
        let lo = [pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min), pts.iter().map(|p| p[1]).fold(f64::MAX, f64::min)];
        let hi = [pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max), pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max)];
        // Only a sink standing on this unit's worktop (at its height).
        let level = (s.config.elevation_mm as f64 - crate::products::band(&me.config).1).abs() < 5.0;
        if level && hi[0] > 1.0 && lo[0] < fa.w - 1.0 && hi[1] > 1.0 && lo[1] < EDGE_Z {
            let a = lo[0].max(0.0);
            let b = hi[0].min(fa.w);
            // A hole reaching the unit's end leaves no strip of worktop there.
            return Some([if a < 1.0 { -1.0 } else { a }, if b > fa.w - 1.0 { fa.w + 1.0 } else { b }, lo[1].max(0.0), hi[1].min(EDGE_Z)]);
        }
    }
    None
}

/// Worktops that are solid enough to take an undermount or flush sink.
fn solid_worktop(key: &str) -> bool {
    let k = if key.is_empty() { "worktop.oak" } else { key };
    ["quartz", "granite", "marble", "oak", "walnut", "solid", "stone", "concrete", "composite"].iter().any(|s| k.contains(s))
}

/// Why a sink can't go where it is, in plain words (None when it can).
pub fn sink_problem(items: &[PlacedItem], s: &PlacedItem) -> Option<String> {
    let fs = fr(s);
    let units: Vec<&PlacedItem> = items.iter().filter(|o| o.id != s.id && worktop_unit(&o.config)).collect();
    let level = |u: &PlacedItem| (s.config.elevation_mm as f64 - crate::products::band(&u.config).1).abs() < 5.0;
    // Every corner of the sink must be over a worktop.
    let on_worktop = |x: f64, z: f64| {
        let p = fs.plan(x, z);
        units.iter().copied().any(|u| {
            let q = fr(u).local(p);
            level(u) && q[0] > -1.0 && q[0] < u.config.width_mm as f64 + 1.0 && q[1] > -1.0 && q[1] < WORKTOP_D + 1.0
        })
    };
    let (w, d) = (fs.w, fs.d);
    if ![(1.0, 1.0), (w - 1.0, 1.0), (w - 1.0, d - 1.0), (1.0, d - 1.0)].iter().all(|(x, z)| on_worktop(*x, *z)) {
        return Some("The sink has to sit fully on a worktop: move it onto the worktop of the base units, clear of the ends.".into());
    }
    if d > WORKTOP_D - 40.0 {
        return Some(format!("A {} mm deep sink is too deep for a 600 mm worktop; it needs at least 20 mm of worktop in front and behind.", d as i64));
    }
    // The bowls need a cabinet with room under the worktop: a sink unit or a base unit with doors.
    let (b0, b1) = sink_bowl_zone(&s.config);
    let mid = fs.plan((b0 + b1) / 2.0, d / 2.0);
    let host = units.iter().copied().find(|u| {
        let q = fr(u).local(mid);
        level(*u) && q[0] >= 0.0 && q[0] <= u.config.width_mm as f64 && q[1] >= 0.0 && q[1] <= WORKTOP_D
    });
    let Some(host) = host else {
        return Some("The sink's bowl has to be over a cabinet.".into());
    };
    let hc = &host.config;
    let blocked = match hc.kind.as_str() {
        "drawerCabinet" => Some("a drawer unit"),
        "ovenCabinet" => Some("an oven housing"),
        "baseCabinet" if hc.drawers > 0 => Some("a unit with a drawer at the top"),
        "baseCabinet" if hc.style.starts_with("corner") => Some("a corner unit"),
        _ => None,
    };
    if let Some(what) = blocked {
        return Some(format!("The sink's bowl would sit over {what} ({}); bowls need a sink unit or a base unit with doors under them.", host.id));
    }
    // The bowls must fit inside that one cabinet (they can't straddle two carcasses).
    let fh = fr(host);
    let xs: Vec<f64> = [b0 + 10.0, b1 - 10.0].iter().map(|x| fh.local(fs.plan(*x, d / 2.0))[0]).collect();
    if xs.iter().any(|x| *x < 18.0 || *x > fh.w - 18.0) {
        return Some(format!(
            "The bowl would cross the side of the cabinet under it ({}, {} mm wide). Centre it over the cabinet, or choose a wider sink unit.",
            host.id, hc.width_mm
        ));
    }
    // Front to back, the bowls must stay inside the cabinet, clear of its front rail and doors.
    let bowl_front = sink_bowl_front(&s.config);
    let zf = fh.local(fs.plan((b0 + b1) / 2.0, bowl_front))[1];
    let limit = hc.depth_mm as f64 - crate::products::DOOR_T - 23.0;
    if zf > limit + 0.5 {
        return Some(format!(
            "The bowl would reach past the front of the cabinet under it ({} is {} mm deep). Push the sink back, choose a shallower sink, or use a standard-depth sink unit.",
            host.id, hc.depth_mm
        ));
    }
    if matches!(s.config.style.as_str(), "undermount" | "flush") && !solid_worktop(&hc.worktop_finish) {
        return Some(format!(
            "{} sinks need a stone, quartz or solid wood worktop; a laminate worktop can't be cut and sealed for one.",
            if s.config.style == "undermount" { "Undermount" } else { "Flush-mounted" }
        ));
    }
    None
}

/// When placing `me` would stop another unit's doors or drawers opening (it stands in front of
/// them at a corner), why, in plain words.
pub fn blocks_other(items: &[PlacedItem], me: &PlacedItem) -> Option<String> {
    items.iter().filter(|o| o.id != me.id).find_map(|o| {
        corner_problem(items, o)
            .filter(|m| m.starts_with(&format!("{} ", me.id)) || m.contains(&format!("front of {};", me.id)))
            .map(|m| format!("It would block {}: {}", o.id, m))
    })
}

/// A unit's doors or drawers that a unit on the other wall would stop opening, in plain words.
pub fn corner_problem(items: &[PlacedItem], me: &PlacedItem) -> Option<String> {
    // L-shaped corner units are made for the corner: their doors face the inside of the L.
    if (!FLOOR.contains(&me.config.kind.as_str()) && me.config.kind != "wallCabinet") || is_l_corner(&me.config) {
        return None;
    }
    let parts = crate::products::generate(&me.config);
    let fronts: Vec<(f64, f64)> = parts
        .iter()
        .filter(|p| (p.name.starts_with("door") || p.name.starts_with("drawer")) && !p.name.contains('-') || p.name == "door0-l" || p.name == "door0-r" || p.name == "door1-l" || p.name == "door1-r")
        .filter_map(x_range)
        .collect();
    let (lo_me, hi_me) = crate::products::band(&me.config);
    for other in items.iter().filter(|o| o.id != me.id) {
        let (lo, hi) = crate::products::band(&other.config);
        if hi - lo_me <= 1.0 || hi_me - lo <= 1.0 || !perpendicular(me, other) {
            continue;
        }
        // A unit on the other wall standing against this one's front.
        let fa = fr(me);
        let fb = fr(other);
        let close = [0.0, fb.w].iter().any(|end| {
            let p = fa.local(fb.plan(*end, fb.d / 2.0));
            p[1] > fa.d - 30.0 && p[1] < fa.d + 30.0 && p[0] > -5.0 && p[0] < fa.w + 5.0
        });
        if !close {
            continue;
        }
        let xs: Vec<f64> = [fb.plan(0.0, 0.0), fb.plan(fb.w, 0.0), fb.plan(0.0, fb.d), fb.plan(fb.w, fb.d)].iter().map(|q| fa.local(*q)[0]).collect();
        let (lo, hi) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
        for (a, b) in &fronts {
            if b - 2.0 > lo && a + 2.0 < hi {
                return Some(format!(
                    "{} stands in front of this unit's door or drawer, so it couldn't open. Use a corner unit here (blank on the corner side, or L-shaped), or move {}.",
                    other.id, other.id
                ));
            }
            // Handles need room to clear the other unit's front when the door opens.
            let gap = if (a + b) / 2.0 < (lo + hi) / 2.0 { lo - b } else { a - hi };
            if gap >= -2.0 && gap < 35.0 {
                return Some(format!(
                    "This unit's door is only {} mm from the front of {}; its handle would hit it. Leave a filler of at least 50 mm (a corner unit has one).",
                    gap.max(0.0).round() as i64,
                    other.id
                ));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::defaults;

    fn unit(id: &str, kind: &str, w: i64, x: f64, y: f64, rot: f64) -> PlacedItem {
        let mut c = defaults().into_iter().find(|c| c.kind == kind).expect("kind");
        c.width_mm = w;
        PlacedItem { id: id.into(), config: c, x_mm: x, y_mm: y, rotation_deg: rot }
    }

    /// An L of base units in the corner where wall C (y = 3000, units facing -y) meets wall B
    /// (x = 4000, units facing -x): A runs into the corner along wall C; B starts on wall B in front
    /// of A.
    fn corner(wa: i64, wb: i64) -> (PlacedItem, PlacedItem) {
        // Rotation 0 faces -y (back at +y); -90 faces -x (back at +x), its x running towards -y.
        let mut a = unit("A", "baseCabinet", wa, 4000.0 - wa as f64 / 2.0, 3000.0 - 300.0, 0.0);
        a.config.style = "cornerRight".into();
        let b = unit("B", "baseCabinet", wb, 4000.0 - 300.0, 3000.0 - 600.0 - wb as f64 / 2.0, -90.0);
        (a, b)
    }

    fn get<'a>(parts: &'a [Part], name: &str) -> &'a Part {
        parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("{name}"))
    }

    #[test]
    fn worktops_meet_in_a_mitred_corner_for_any_widths() {
        // A blind corner unit needs room for its door plus a 50 mm filler beside the other run,
        // so it is 1000 mm or more (a 900 one is flagged, below).
        for (wa, wb) in [(1000, 600), (1200, 500), (1000, 800)] {
            let (a, b) = corner(wa, wb);
            let items = vec![a.clone(), b.clone()];
            assert!(butts(&a, &b).is_some(), "B butts against A ({wa}/{wb})");
            let pa = parts_in_room(&items, &a);
            let pb = parts_in_room(&items, &b);
            let fa = fr(&a);
            let fb = fr(&b);
            // A's front edge stops where B's front edge runs, and B's reaches A's: they meet at one point.
            let Shape::Tube { from, to, .. } = get(&pa, "worktop-edge").shape else { panic!() };
            let Shape::Tube { from: bf, to: bt, .. } = get(&pb, "worktop-edge").shape else { panic!() };
            let a_end = fa.plan(from[0].max(to[0]), EDGE_Z);
            let b_ends = [fb.plan(bf[0], EDGE_Z), fb.plan(bt[0], EDGE_Z)];
            assert!(b_ends.iter().any(|q| (q[0] - a_end[0]).abs() < 1.0 && (q[1] - a_end[1]).abs() < 1.0), "{wa}/{wb}: edges meet at {a_end:?}, B {b_ends:?}");
            // B's worktop reaches A's slab (no gap), and a joint line is drawn on A.
            let reach = pb.iter().filter(|p| is_worktop_slab(p)).filter_map(x_range).map(|(lo, hi)| (fb.plan(lo, 300.0), fb.plan(hi, 300.0))).collect::<Vec<_>>();
            assert!(reach.iter().any(|(p, q)| (p[1] - (3000.0 - EDGE_Z)).abs() < 1.0 || (q[1] - (3000.0 - EDGE_Z)).abs() < 1.0), "{wa}/{wb}: B's worktop reaches A's: {reach:?}");
            assert!(pa.iter().any(|p| p.name == "worktop-joint"));
            // Kickboards close the corner.
            let Shape::RoundedBox { min, max, .. } = get(&pb, "plinth").shape else { panic!() };
            let end_y = [fb.plan(min[0], 0.0)[1], fb.plan(max[0], 0.0)[1]].into_iter().fold(f64::MIN, f64::max);
            assert!((end_y - (3000.0 - (a.config.depth_mm as f64 - 66.0))).abs() < 1.0, "{wa}/{wb}: B's plinth reaches A's: {end_y}");
            // A blind corner unit leaves room for doors and handles.
            assert_eq!(corner_problem(&items, &a), None, "{wa}/{wb}");
        }
    }

    #[test]
    fn a_narrow_blind_corner_without_a_filler_is_flagged() {
        let (a, b) = corner(900, 600);
        let items = vec![a.clone(), b];
        assert!(corner_problem(&items, &a).is_some_and(|m| m.contains("filler")));
    }

    #[test]
    fn a_plain_unit_hidden_behind_the_other_run_is_flagged() {
        let (mut a, b) = corner(1000, 600);
        a.config.style = String::new();
        a.config.doors = 2;
        let items = vec![a.clone(), b];
        assert!(corner_problem(&items, &a).is_some_and(|m| m.contains("couldn't open")));
    }

    fn sink_on(items: &[PlacedItem], host: &PlacedItem, style: &str, w: i64) -> PlacedItem {
        let mut c = defaults().into_iter().find(|c| c.kind == "sink").expect("sink");
        c.width_mm = w;
        c.depth_mm = 500;
        c.style = style.into();
        c.elevation_mm = crate::products::band(&host.config).1 as i64;
        let fh = fr(host);
        let (b0, b1) = sink_bowl_zone(&c);
        // Bowl centred over the host, 50 mm from the wall.
        let along = fh.w / 2.0 - (b0 + b1) / 2.0 + w as f64 / 2.0;
        let p = fh.plan(along, sink_setback(&c, host.config.depth_mm as f64) + 250.0);
        let _ = items;
        PlacedItem { id: "S".into(), config: c, x_mm: p[0], y_mm: p[1], rotation_deg: host.rotation_deg }
    }

    #[test]
    fn a_sink_cuts_its_own_hole_and_is_checked() {
        let host = {
            let mut u = unit("U", "sinkCabinet", 1000, 1000.0, 300.0, 0.0);
            u.config.options.insert("sink".into(), "none".into());
            u
        };
        let next = unit("N", "baseCabinet", 600, 1800.0, 300.0, 0.0);
        let mut items = vec![host.clone(), next.clone()];
        let s = sink_on(&items, &host, "inset", 950);
        items.push(s.clone());
        assert_eq!(sink_problem(&items, &s), None);
        let parts = parts_in_room(&items, &host);
        assert!(parts.iter().any(|p| p.name == "worktop-back") && parts.iter().any(|p| p.name == "worktop-front"), "a cut-out in the host worktop");
        // Undermount on the default oak (solid wood) is fine; on a laminate it's refused.
        items.pop();
        let mut u = sink_on(&items, &host, "undermount", 540);
        u.config.depth_mm = 440;
        items.push(u.clone());
        assert_eq!(sink_problem(&items, &u), None);
        items[0].config.worktop_finish = "worktop.laminate-white".into();
        assert!(sink_problem(&items, &u).is_some_and(|m| m.contains("laminate")));
        // A bowl over a drawer unit is refused with the reason.
        let drawers = unit("D", "drawerCabinet", 1400, 1000.0, 300.0, 0.0);
        let s2 = sink_on(&[drawers.clone()], &drawers, "inset", 950);
        assert!(sink_problem(&[drawers, s2.clone()], &s2).is_some_and(|m| m.contains("drawer unit")));
        // Off the end of the worktop.
        let mut off = s.clone();
        off.x_mm -= 900.0;
        assert!(sink_problem(&[host.clone(), next, off.clone()], &off).is_some_and(|m| m.contains("fully on a worktop")));
    }
}
