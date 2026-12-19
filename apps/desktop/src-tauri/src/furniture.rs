//! Bathroom and bedroom products built from their real parts, in the same product frame as the
//! kitchen generator (x along the width from the left side, y up from the floor, z from the back
//! against the wall to the front).
//!
//! Each product is shaped from its own details: a vanity unit's width, height, depth, wall-hung or
//! floor-standing, basin type, doors or drawers, handles and colour; a toilet's pan and cistern
//! type; a bath's length and width; a wardrobe's doors and drawers. The shapes are simplified but
//! keep what makes the product recognisable.

use crate::products::{bx, carcass, front, rbx, HandleAt, Part, ProductConfig, Shape, DOOR_T};

/// Height of a vanity basin's top above the floor when the unit is wall-hung (mm).
pub const VANITY_TOP: f64 = 850.0;
/// Underside of a wall-hung toilet pan (mm).
pub const WC_HUNG_BOTTOM: f64 = 230.0;
/// Seat height of a floor-standing toilet (mm).
const SEAT: f64 = 410.0;

fn sanitary(c: &ProductConfig) -> &str {
    if c.sanitary.is_empty() {
        "sanitary.white"
    } else {
        c.sanitary.as_str()
    }
}

/// A plan outline of a rectangle with rounded corners, anticlockwise seen from above.
pub fn rounded_rect(x0: f64, z0: f64, x1: f64, z1: f64, r: f64) -> Vec<[f64; 2]> {
    let r = r.min((x1 - x0) / 2.0).min((z1 - z0) / 2.0).max(0.0);
    let mut out = Vec::new();
    let corners = [
        (x1 - r, z1 - r, 0.0),
        (x0 + r, z1 - r, 90.0),
        (x0 + r, z0 + r, 180.0),
        (x1 - r, z0 + r, 270.0),
    ];
    for (cx, cz, start) in corners {
        for k in 0..=6 {
            let a = (start + k as f64 * 15.0_f64).to_radians();
            out.push([cx + r * a.cos(), cz + r * a.sin()]);
        }
    }
    out
}

/// A rounded rectangle whose front corners (at `z1`) are elliptical arcs `frx` × `frz` and whose
/// back corners have radius `br`: with large front arcs it is a D-shaped basin, with equal small
/// ones a square-ish pan. Same 28 points as `rounded_rect`, so the two can be joined.
pub fn shaped_rect(x0: f64, z0: f64, x1: f64, z1: f64, frx: f64, frz: f64, br: f64) -> Vec<[f64; 2]> {
    let frx = frx.min((x1 - x0) / 2.0).max(0.0);
    let frz = frz.min((z1 - z0) - br).max(0.0);
    let br = br.min((x1 - x0) / 2.0).min((z1 - z0) / 2.0).max(0.0);
    let mut out = Vec::new();
    let corners = [
        (x1 - frx, z1 - frz, frx, frz, 0.0),
        (x0 + frx, z1 - frz, frx, frz, 90.0),
        (x0 + br, z0 + br, br, br, 180.0),
        (x1 - br, z0 + br, br, br, 270.0),
    ];
    for (cx, cz, rx, rz, start) in corners {
        for k in 0..=6 {
            let a = (start + k as f64 * 15.0_f64).to_radians();
            out.push([cx + rx * a.cos(), cz + rz * a.sin()]);
        }
    }
    out
}

/// A basin's outline in plan from its shape: "d" (straight back, curved front), "round"/"oval",
/// or a soft rectangle.
fn basin_outline(shape: &str, x0: f64, z0: f64, x1: f64, z1: f64, r: f64) -> Vec<[f64; 2]> {
    match shape {
        "d" => shaped_rect(x0, z0, x1, z1, (x1 - x0) * 0.48, (z1 - z0) * 0.72, 18.0),
        "round" | "oval" => shaped_rect(x0, z0, x1, z1, (x1 - x0) * 0.5, (z1 - z0) * 0.5, (x1 - x0).min(z1 - z0) * 0.5),
        _ => rounded_rect(x0, z0, x1, z1, r),
    }
}

/// An ellipse in plan.
pub fn ellipse(cx: f64, cz: f64, rx: f64, rz: f64) -> Vec<[f64; 2]> {
    (0..32)
        .map(|i| {
            let a = i as f64 / 32.0 * std::f64::consts::TAU;
            [cx + rx * a.cos(), cz + rz * a.sin()]
        })
        .collect()
}

/// A toilet pan in plan: square-ish at the back, rounded to the front.
fn pan_outline(cx: f64, z0: f64, z1: f64, half: f64) -> Vec<[f64; 2]> {
    let len = z1 - z0;
    let mut out = Vec::new();
    // Front half: half an ellipse.
    let fz = z0 + len * 0.45;
    for i in 0..=16 {
        let a = i as f64 / 16.0 * std::f64::consts::PI;
        out.push([cx + half * a.cos(), fz + (z1 - fz) * a.sin()]);
    }
    // Back: slightly narrower straight sides.
    out.push([cx - half * 0.82, z0]);
    out.push([cx + half * 0.82, z0]);
    out
}

fn prism(name: &str, material: &str, outline: Vec<[f64; 2]>, y0: f64, y1: f64, taper: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Extrude { outline, y0, y1, taper },
    }
}

fn rim(name: &str, material: &str, outer: Vec<[f64; 2]>, inner: Vec<[f64; 2]>, y0: f64, y1: f64) -> Part {
    Part { name: name.into(), material: material.into(), shape: Shape::Rim { outer, inner, y0, y1 } }
}

/// The same outline with exactly `n` points (so two outlines can be joined point to point).
fn resample(outline: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    let m = outline.len();
    let mut len = vec![0.0];
    for i in 0..m {
        let (a, b) = (outline[i], outline[(i + 1) % m]);
        len.push(len[i] + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt());
    }
    let total = len[m];
    (0..n)
        .map(|k| {
            let t = total * k as f64 / n as f64;
            let i = (0..m).find(|&i| len[i + 1] >= t).unwrap_or(m - 1);
            let seg = (len[i + 1] - len[i]).max(1e-9);
            let f = (t - len[i]) / seg;
            let (a, b) = (outline[i], outline[(i + 1) % m]);
            [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
        })
        .collect()
}

fn scaled(outline: &[[f64; 2]], k: f64) -> Vec<[f64; 2]> {
    let n = outline.len() as f64;
    let cx = outline.iter().map(|p| p[0]).sum::<f64>() / n;
    let cz = outline.iter().map(|p| p[1]).sum::<f64>() / n;
    outline.iter().map(|p| [cx + (p[0] - cx) * k, cz + (p[1] - cz) * k]).collect()
}

fn cyl(name: &str, material: &str, base: [f64; 3], radius: f64, height: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Cylinder { base, radius, height },
    }
}


/// A single-lever basin mixer standing at (x, y) on a surface, `z` from the back, reaching forward.
fn mixer_tap(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, reach: f64) {
    crate::fittings::basin_mixer(out, name, x, y, z, reach);
}

/// Hot and cold pillar taps either side of `x`.
fn pillar_taps(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, gap: f64) {
    crate::fittings::pillar_taps(out, name, x, y, z, gap);
}

pub(crate) fn tap_for(out: &mut Vec<Part>, c: &ProductConfig, x: f64, y: f64, z: f64, reach: f64) {
    // A real tap chosen from the catalogue is drawn from its own facts.
    if let Some(t) = crate::taps::chosen(c) {
        crate::taps::draw(out, &t, x, y, z);
        return;
    }
    match c.tap.as_str() {
        "mixer" => mixer_tap(out, "tap", x, y, z, reach),
        "pillars" => pillar_taps(out, "tap", x, y, z, 160.0),
        "threeHole" => crate::fittings::three_hole_mixer(out, "tap", "metal.chrome", x, y, z, reach, 100.0),
        _ => {}
    }
}

/// Where a basin's tap holes are across its width, from the number it has (stated by the product,
/// else from the tap chosen): one in the middle, two for pillar taps, three for a three-hole mixer.
fn tap_holes(c: &ProductConfig, cx: f64) -> Vec<f64> {
    let n = c.options.get("tapHoles").map(String::as_str).unwrap_or(match c.tap.as_str() {
        "pillars" => "2",
        "threeHole" => "3",
        _ => "1",
    });
    match n {
        "0" => vec![],
        "2" => vec![cx - 80.0, cx + 80.0],
        "3" => vec![cx - 100.0, cx, cx + 100.0],
        _ => vec![cx],
    }
}

/// Open tap holes (shown when no tap is drawn in them).
fn holes(out: &mut Vec<Part>, c: &ProductConfig, cx: f64, y: f64, z: f64) {
    if c.tap.is_empty() || c.tap == "none" {
        for (i, x) in tap_holes(c, cx).into_iter().enumerate() {
            out.push(cyl(&format!("tap-hole{i}"), "metal.black", [x, y, z], 17.0, 0.8));
        }
    }
}

/// A basin bowl's section: a smooth curve (a quarter ellipse) from the rim, nearly upright, down to
/// a floor `end` the size of the rim. Enough rings that the curve shows no steps.
fn bowl_profile(depth: f64, end: f64) -> Vec<(f64, f64)> {
    let n = match crate::products::detail() {
        3 => 18,
        2 => 12,
        _ => 8,
    };
    (1..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            (depth * t, end + (1.0 - end) * (1.0 - t * t).max(0.0).sqrt())
        })
        .collect()
}

/// A bath tub's section: sides sloping gently and straight, rounding into the floor near the bottom.
fn tub_profile(depth: f64, end: f64) -> Vec<(f64, f64)> {
    let mut p: Vec<(f64, f64)> = vec![(depth * 0.08, 1.0 - (1.0 - end) * 0.08)];
    let n = 6;
    for i in 0..=n {
        let a = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
        // The last 20% of the depth turns from the slope into the floor.
        let t = 0.8 + 0.2 * a.sin();
        let k = 0.75 + 0.25 * (1.0 - a.cos());
        p.push((depth * t, 1.0 - (1.0 - end) * k));
    }
    p
}

/// A ceramic bowl sunk into a surface at `top`: curved sides, a plug waste and an overflow slot.
fn bowl(out: &mut Vec<Part>, outline: Vec<[f64; 2]>, top: f64, depth: f64) {
    let cx = outline.iter().map(|p| p[0]).sum::<f64>() / outline.len() as f64;
    let cz = outline.iter().map(|p| p[1]).sum::<f64>() / outline.len() as f64;
    let back = outline.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
    out.push(Part {
        name: "basin-bowl".into(),
        material: "sanitary.bowl".into(),
        shape: Shape::Recess {
            outline,
            y_top: top + 0.4,
            profile: bowl_profile(depth, 0.45),
        },
    });
    crate::fittings::waste(out, "basin-waste", cx, top - depth + 0.4, cz, 21.0);
    crate::fittings::overflow(out, "basin", cx, top - depth * 0.22, back + (cz - back) * 0.085);
}

/// Stacks `count` fronts (drawers from the top down) between `y0` and `y1`.
#[allow(clippy::too_many_arguments)]
fn drawer_stack(out: &mut Vec<Part>, c: &ProductConfig, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, count: u32, prefix: &str) {
    let n = count.max(1) as f64;
    let h = (y1 - y0) / n;
    for i in 0..count.max(1) {
        let top = y1 - h * i as f64;
        front(out, c, &format!("{prefix}{i}"), x0, x1, top - h, top, z, HandleAt::Top);
    }
}

/// Doors side by side across `[x0, x1]`, hinged on the outside edges.
#[allow(clippy::too_many_arguments)]
pub(crate) fn doors(out: &mut Vec<Part>, c: &ProductConfig, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, count: u32, prefix: &str) {
    let n = count.max(1);
    let w = (x1 - x0) / n as f64;
    for i in 0..n {
        let (a, b) = (x0 + w * i as f64, x0 + w * (i + 1) as f64);
        // Pairs open from the middle; an odd door opens from its left edge.
        let at = if n == 1 || (i % 2 == 0 && i + 1 == n) {
            HandleAt::Left
        } else if i % 2 == 0 {
            HandleAt::Right
        } else {
            HandleAt::Left
        };
        front(out, c, &format!("{prefix}{i}"), a, b, y0, y1, z, at);
    }
}

/// A dark panel just behind a run of fronts, so the gaps between doors and drawers read as lines.
pub(crate) fn gap_shadow(out: &mut Vec<Part>, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) {
    out.push(bx("front-gaps", "shadow.gap", [x0 + 2.0, y0 + 1.0, z - 1.5], [x1 - 2.0, y1 - 1.0, z - 0.2]));
}

pub(crate) fn small_plinth(out: &mut Vec<Part>, c: &ProductConfig, w: f64, d: f64, h: f64) {
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    match c.options.get("base").map(String::as_str) {
        // Slim legs (metal or wood) at the corners, the body standing clear of the floor.
        Some("legs") | Some("woodLegs") => {
            let mat = if c.options.get("base").is_some_and(|b| b == "legs") { "metal.black" } else { m };
            for (i, (x, z)) in [(30.0, 30.0), (w - 30.0, 30.0), (30.0, d - 30.0), (w - 30.0, d - 30.0)].into_iter().enumerate() {
                out.push(rbx(&format!("leg{i}"), mat, [x - 14.0, 0.0, z - 14.0], [x + 14.0, h, z + 14.0], 4.0));
            }
        }
        // Turned feet under a moulded base rail (traditional furniture).
        Some("feet") => {
            out.push(rbx("base-rail", m, [0.0, h * 0.45, -2.0], [w, h, d + 6.0], 2.0));
            for (i, (x, z)) in [(35.0, 40.0), (w - 35.0, 40.0), (35.0, d - 35.0), (w - 35.0, d - 35.0)].into_iter().enumerate() {
                out.push(Part { name: format!("foot{i}"), material: m.into(), shape: Shape::Cylinder { base: [x, 0.0, z], radius: 22.0, height: h * 0.45 + 1.0 } });
            }
        }
        // A plinth flush with the front (most flat-pack furniture).
        _ => out.push(rbx("plinth", m, [10.0, 0.0, 30.0], [w - 10.0, h, d - 40.0], 1.5)),
    }
}

/// A cornice standing proud along the top front and sides (`options["top"] == "crown"`).
fn crown(out: &mut Vec<Part>, c: &ProductConfig, w: f64, d: f64, h: f64) {
    if c.options.get("top").is_some_and(|t| t == "crown") {
        let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
        out.push(rbx("cornice", m, [-12.0, h - 45.0, 0.0], [w + 12.0, h, d + 14.0], 3.0));
    }
}

pub fn vanity_unit(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let s = sanitary(c);
    let wall = c.mounting == "wall";
    // Basin: an inset basin forms the top (and is counted in the height); a countertop basin sits
    // on a flat top above the stated height.
    let basin_t = if c.basin == "inset" { 30.0 } else { 0.0 };
    let body_top = e + h - basin_t;
    let foot = if wall { 0.0 } else { 80.0 };
    let body_bottom = e + foot;
    let bd = d - DOOR_T;
    carcass(&mut out, c, w, bd, body_bottom, body_top, 0);
    if !wall {
        small_plinth(&mut out, c, w, bd, foot);
    }
    let fz = bd;
    let (y0, y1) = (body_bottom, body_top);
    gap_shadow(&mut out, 0.0, w, y0, y1, fz);
    if c.drawers > 0 {
        drawer_stack(&mut out, c, 0.0, w, y0, y1, fz, c.drawers, "drawer");
    } else {
        doors(&mut out, c, 0.0, w, y0, y1, fz, c.doors.clamp(1, 2), "door");
    }
    match c.basin.as_str() {
        "inset" => {
            // Ceramic top slightly larger than the cabinet, with a sunken bowl, waste, overflow
            // and (when there is one) the tap behind the bowl.
            let depth = (h * 0.25).clamp(90.0, 150.0);
            let inner = rounded_rect(70.0, 110.0, w - 70.0, d - 40.0, 70.0);
            // The cabinet has no top panel under the basin, so the bowl can be seen into.
            out.retain(|p| p.name != "top");
            out.push(rim("basin", s, rounded_rect(-4.0, 0.0, w + 4.0, d + 8.0, 22.0), inner.clone(), body_top, e + h));
            bowl(&mut out, inner, e + h, depth);
            if c.tap.is_empty() || c.tap == "none" {
                out.push(cyl("tap-hole", "metal.black", [w / 2.0, e + h, 62.0], 17.0, 0.8));
            }
            tap_for(&mut out, c, w / 2.0, e + h, 62.0, 115.0);
        }
        "countertop" => {
            let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
            out.push(rbx("vanity-top", m, [0.0, body_top, 0.0], [w, body_top + 20.0, d], 3.0));
            let bw = (w * 0.7).min(500.0);
            let bdp = (d * 0.8).min(380.0);
            let cx = w / 2.0;
            let cz = d / 2.0 + 10.0;
            let outer = rounded_rect(cx - bw / 2.0, cz - bdp / 2.0, cx + bw / 2.0, cz + bdp / 2.0, 60.0);
            let inner = rounded_rect(cx - bw / 2.0 + 14.0, cz - bdp / 2.0 + 14.0, cx + bw / 2.0 - 14.0, cz + bdp / 2.0 - 14.0, 48.0);
            out.push(prism("basin", s, outer.clone(), body_top + 20.0, body_top + 32.0, 0.85));
            out.push(rim("basin-rim", s, outer, inner.clone(), body_top + 32.0, body_top + 140.0));
            bowl(&mut out, inner, body_top + 140.0, 105.0);
            tap_for(&mut out, c, cx, body_top + 20.0, (cz - bdp / 2.0 - 45.0).max(25.0), 140.0);
        }
        _ => {
            let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
            out.push(rbx("vanity-top", m, [0.0, body_top, 0.0], [w, body_top + 20.0, d], 3.0));
        }
    }
    out
}

/// A toilet pan in plan for its shape: "square" (soft square, e.g. Lanzo, Santoro) or round.
fn wc_outline(c: &ProductConfig, cx: f64, z0: f64, z1: f64, half: f64) -> Vec<[f64; 2]> {
    if c.options.get("shape").is_some_and(|s| s == "square") {
        shaped_rect(cx - half, z0, cx + half, z1, 75.0, 75.0, 30.0)
    } else {
        pan_outline(cx, z0, z1, half)
    }
}

/// Seat ring and closed lid on a pan whose rim is at `top - 20`, with hinge posts at the back. Thin
/// dark lines between the pan, seat and lid keep the three parts readable.
fn seat_and_lid(out: &mut Vec<Part>, c: &ProductConfig, cx: f64, z0: f64, z1: f64, half: f64, top: f64) {
    let seat = wc_outline(c, cx, z0, z1, half + 4.0);
    out.push(prism("seat-gap", "shadow.gap", scaled(&seat, 0.97), top - 20.0, top - 17.5, 1.0));
    // Seat and lid with rounded-over top edges (a softly tapered band on top of each).
    // A slim seat is a thin flat ring and lid; a standard or soft-close seat is thicker with a
    // rounded-over edge.
    let slim = c.options.get("seat").is_some_and(|x| x == "slim");
    let (ring_t, lid_t, round) = if slim { (5.0, 6.0, 1.5) } else { (6.5, 11.0, 5.0) };
    out.push(prism("seat", "sanitary.seat", seat.clone(), top - 17.5, top - 17.5 + ring_t, 1.0));
    out.push(prism("seat-round", "sanitary.seat", scaled(&seat, 0.985), top - 17.5 + ring_t, top - 8.0, 1.0 / 0.985));
    let lid = wc_outline(c, cx, z0 + 6.0, z1 - 4.0, half - 2.0);
    out.push(prism("lid-gap", "shadow.gap", scaled(&lid, 0.97), top - 8.0, top - 6.0, 1.0));
    out.push(prism("lid", "sanitary.seat", lid.clone(), top - 6.0, top - 6.0 + lid_t, 1.0));
    out.push(prism("lid-round", "sanitary.seat", scaled(&lid, 0.975), top - 6.0 + lid_t, top - 6.0 + lid_t + round, 1.0 / 0.975));
    // Hinges: a chrome post fixed through the pan on each side, carrying the seat's barrel.
    for dx in [-half * 0.55, half * 0.55] {
        let k = if dx < 0.0 { "-l" } else { "-r" };
        out.push(Part { name: format!("hinge{k}"), material: "metal.chrome".into(), shape: Shape::Lathe { centre: [cx + dx, z0 - 4.0], profile: vec![(0.0, top - 20.0), (13.0, top - 20.0), (13.0, top - 18.0), (9.0, top - 14.0), (9.0, top - 4.0), (0.0, top - 3.0)] } });
        out.push(Part { name: format!("hinge{k}-barrel"), material: "metal.chrome".into(), shape: Shape::Tube { from: [cx + dx - 16.0, top - 8.0, z0 - 4.0], to: [cx + dx + 16.0, top - 8.0, z0 - 4.0], radius: 7.0 } });
    }
}

/// The pan body from the floor to its rim: an open-back pan has a bowl on a narrower foot (the trap
/// shows at the sides); a shrouded ("comfort", back-to-wall) pan is boxed in down to the floor.
fn pan_body(out: &mut Vec<Part>, c: &ProductConfig, s: &str, outline: Vec<[f64; 2]>, bottom: f64, rim: f64, default_open: bool) {
    let open = match c.options.get("pan").map(String::as_str) {
        Some("open") => true,
        Some("shrouded") => false,
        _ => default_open,
    };
    if open && rim - bottom > 250.0 {
        let band = 160.0;
        out.push(prism("pan", s, outline.clone(), rim - band, rim, 0.9));
        let back = outline.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let foot: Vec<[f64; 2]> = scaled(&outline, 0.62).into_iter().map(|p| [p[0], back + (p[1] - back) * 0.85]).collect();
        out.push(prism("pan-foot", s, foot, bottom, rim - band + 2.0, 1.12));
    } else {
        out.push(prism("pan", s, outline, bottom, rim, 0.96));
    }
}

pub fn toilet(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    let cx = w / 2.0;
    let half = (w / 2.0).min(190.0);
    let square = c.options.get("shape").is_some_and(|x| x == "square");
    match c.style.as_str() {
        "wallHung" => {
            let bottom = c.elevation_mm.max(0) as f64;
            let top = bottom + h;
            // A wall-hung pan: a full-size bowl at the top, and below it the body sweeping back to the
            // wall, so its underside rises towards the front; only the part at the wall reaches down.
            let outline = wc_outline(c, cx, 0.0, d, half);
            let split = (top - 20.0 - 170.0).max(bottom + 40.0);
            out.push(prism("pan", s, outline.clone(), split, top - 20.0, 0.9));
            let back: Vec<[f64; 2]> = scaled(&outline, 0.86).into_iter().map(|p| [p[0], p[1] * 0.62]).collect();
            out.push(prism("pan-body", s, back.clone(), (bottom + 60.0).min(split - 20.0), split + 2.0, 0.9));
            out.push(prism("pan-base", s, scaled(&back, 0.9).into_iter().map(|p| [p[0], p[1] * 0.7]).collect(), bottom, (bottom + 62.0).min(split - 18.0), 0.92));
            seat_and_lid(&mut out, c, cx, 20.0, d + 5.0, half, top);
            // Flush plate on the wall above.
            out.push(rbx("flush-plate", "metal.chrome", [cx - 120.0, top + 380.0, 0.0], [cx + 120.0, top + 545.0, 9.0], 4.0));
            out.push(rbx("flush-button-l", "metal.chrome", [cx - 70.0, top + 425.0, 8.0], [cx - 6.0, top + 500.0, 13.0], 3.0));
            out.push(rbx("flush-button-r", "metal.chrome", [cx + 6.0, top + 425.0, 8.0], [cx + 70.0, top + 500.0, 13.0], 3.0));
        }
        "backToWall" => {
            let top = h.min(SEAT + 20.0);
            pan_body(&mut out, c, s, wc_outline(c, cx, 0.0, d, half), 0.0, top - 20.0, false);
            seat_and_lid(&mut out, c, cx, 30.0, d + 5.0, half, top);
        }
        _ => {
            // Close-coupled: pan in front, cistern on its back. The cistern's shape follows the
            // product: rounded, square, traditional (moulded lid, lever) or low-level (raised on
            // a flush pipe above the pan).
            let cistern = c.options.get("cistern").map(String::as_str).unwrap_or(if square { "square" } else { "rounded" });
            let cistern_d = 180.0_f64.min(d * 0.3);
            let low_level = cistern == "lowLevel";
            let top = if low_level { SEAT } else { SEAT.min(h - 200.0).max(300.0) };
            let traditional = c.options.get("look").is_some_and(|l| l == "traditional");
            pan_body(&mut out, c, s, wc_outline(c, cx, cistern_d * 0.6, d, half), 0.0, top - 20.0, !traditional);
            if traditional {
                // A period pan's moulded foot.
                out.push(prism("pan-plinth", s, scaled(&wc_outline(c, cx, cistern_d * 0.6, d, half), 0.7), 0.0, 40.0, 1.0));
            }
            seat_and_lid(&mut out, c, cx, cistern_d + 10.0, d + 5.0, half, top);
            let r = match cistern {
                "square" => 6.0,
                "traditional" | "lowLevel" => 18.0,
                _ => 45.0,
            };
            let cw = if low_level || traditional { half + 30.0 } else { half };
            let y0 = if low_level { (h - 300.0).max(top + 150.0) } else { top - 40.0 };
            out.push(prism("cistern", s, rounded_rect(cx - cw, 10.0, cx + cw, cistern_d, r), y0, h - 20.0, 1.0));
            out.push(prism("cistern-lid-gap", "shadow.gap", rounded_rect(cx - cw + 2.0, 12.0, cx + cw - 2.0, cistern_d - 2.0, r), h - 21.0, h - 19.0, 1.0));
            out.push(prism("cistern-lid", s, rounded_rect(cx - cw - 3.0, 7.0, cx + cw + 3.0, cistern_d + 4.0, r + 2.0), h - 19.0, h, 1.0));
            if cistern == "traditional" || low_level {
                // Moulded lid: a second, smaller step on top, and a lever on the front left.
                out.push(prism("cistern-lid-step", s, rounded_rect(cx - cw + 12.0, 16.0, cx + cw - 12.0, cistern_d - 8.0, r), h, h + 10.0, 0.97));
                let ly = h - 70.0;
                out.push(Part { name: "flush-lever-boss".into(), material: "metal.chrome".into(), shape: Shape::Tube { from: [cx - cw + 40.0, ly, cistern_d], to: [cx - cw + 40.0, ly, cistern_d + 14.0], radius: 14.0 } });
                out.push(Part { name: "flush-lever".into(), material: "metal.chrome".into(), shape: Shape::Tube { from: [cx - cw + 40.0, ly, cistern_d + 12.0], to: [cx - cw - 50.0, ly - 12.0, cistern_d + 12.0], radius: 5.0 } });
                if low_level {
                    // The flush pipe down from the cistern into the back of the pan.
                    out.push(Part { name: "flush-pipe".into(), material: "metal.chrome".into(), shape: Shape::Tube { from: [cx, y0 + 2.0, cistern_d * 0.55], to: [cx, top - 60.0, cistern_d * 0.55], radius: 19.0 } });
                }
                return out;
            }
            // Dual flush button.
            out.push(cyl("flush-button", "metal.chrome", [cx, h, cistern_d / 2.0 + 5.0], 22.0, 4.0));
            out.push(bx("flush-split", "shadow.gap", [cx - 0.8, h + 3.9, cistern_d / 2.0 - 15.0], [cx + 0.8, h + 4.4, cistern_d / 2.0 + 25.0]));
        }
    }
    out
}

pub fn basin(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    let e = c.elevation_mm.max(0) as f64;
    let top = e + h;
    let bowl_h = 175.0_f64.min(h);
    let r = (d * 0.35).min(120.0);
    // Body curving in underneath, a flat rim with a tap deck at the back, and a sunken bowl.
    if c.style == "countertop" {
        // A bowl standing on a surface: round, oval or soft square, thin rim, waste in the middle.
        let (outer, inner) = match c.basin.as_str() {
            "round" | "oval" => (ellipse(w / 2.0, d / 2.0, w / 2.0, d / 2.0), ellipse(w / 2.0, d / 2.0, w / 2.0 - 14.0, d / 2.0 - 14.0)),
            _ => (rounded_rect(0.0, 0.0, w, d, 40.0), rounded_rect(14.0, 14.0, w - 14.0, d - 14.0, 30.0)),
        };
        let (outer, inner) = (resample(&outer, 32), resample(&inner, 32));
        let depth = (h - 25.0).max(40.0);
        out.push(prism("basin", s, outer.clone(), e, top - depth - 2.0, 0.92));
        out.push(rim("basin-rim", s, outer, inner.clone(), top - depth - 2.0, top));
        out.push(Part {
            name: "basin-bowl".into(),
            material: "sanitary.bowl".into(),
            shape: Shape::Recess { outline: inner, y_top: top + 0.4, profile: bowl_profile(depth, 0.4) },
        });
        crate::fittings::waste(&mut out, "basin-waste", w / 2.0, top - depth + 0.4, d / 2.0, 22.0);
        tap_for(&mut out, c, w / 2.0, e, -60.0, 150.0);
        return out;
    }
    let shape = c.options.get("shape").map(String::as_str).unwrap_or("");
    if c.style == "vanityTop" {
        // A ceramic top for a vanity unit with the bowl moulded in: a thin slab the full size of
        // the unit, the bowl sunk into it and hanging down inside the unit, tap deck behind.
        let slab = h.clamp(15.0, 40.0);
        let bw = (w * 0.62).min(560.0).max(260.0);
        let (zb0, zb1) = ((d * 0.24).max(90.0), d - 45.0);
        let outer = rounded_rect(0.0, 0.0, w, d, 10.0);
        let inner = basin_outline(if shape == "round" || shape == "oval" { "oval" } else { "" }, w / 2.0 - bw / 2.0, zb0, w / 2.0 + bw / 2.0, zb1, 70.0);
        let dep = 135.0;
        out.push(rim("basin-top", s, outer, inner.clone(), top - slab, top));
        out.push(prism("basin-under", s, scaled(&inner, 1.06), top - dep - 12.0, top - slab + 1.0, 0.85));
        bowl(&mut out, inner, top, dep);
        holes(&mut out, c, w / 2.0, top, zb0 / 2.0);
        tap_for(&mut out, c, w / 2.0, top, zb0 / 2.0, (zb1 - zb0) * 0.32);
        return out;
    }
    let depth = (bowl_h - 35.0).max(60.0);
    let outer = basin_outline(shape, 0.0, 0.0, w, d, r);
    let inner = basin_outline(shape, 48.0, 95.0, w - 48.0, d - 28.0, (r - 20.0).max(40.0));
    if c.style == "semiRecessed" {
        // Part-way into a unit's top: the back sits down inside the unit; the front stands out
        // past the unit with a tall front face.
        let front: Vec<[f64; 2]> = outer.iter().map(|p| [p[0], p[1].max(d * 0.55)]).collect();
        out.push(prism("basin", s, front, top - bowl_h, top - depth - 2.0, 0.9));
        out.push(prism("basin-back", s, scaled(&outer, 0.96), top - bowl_h + 30.0, top - depth - 2.0, 0.9));
    } else {
        out.push(prism("basin", s, outer.clone(), top - bowl_h, top - depth - 2.0, 0.78));
    }
    out.push(rim("basin-rim", s, outer.clone(), inner.clone(), top - depth - 2.0, top));
    if c.options.get("look").is_some_and(|l| l == "traditional") {
        // A rolled rim round the front, as on period basins.
        out.push(rim("basin-roll", s, scaled(&outer, 1.015), scaled(&outer, 0.94), top - 14.0, top + 6.0));
    }
    bowl(&mut out, inner, top, depth);
    holes(&mut out, c, w / 2.0, top, 52.0);
    tap_for(&mut out, c, w / 2.0, top, 52.0, 110.0);
    if c.style == "semiPedestal" && top - bowl_h - e > 60.0 {
        // Semi-pedestal: a short shroud under the bowl that stops above the floor.
        let pw = 85.0;
        out.push(prism("pedestal", s, rounded_rect(w / 2.0 - pw, 15.0, w / 2.0 + pw, 15.0 + 2.0 * pw * 0.95, 45.0), (top - bowl_h - 230.0).max(e), top - bowl_h + 2.0, 0.9));
    } else if c.style != "wallHung" && c.style != "semiPedestal" && top - bowl_h > 100.0 {
        // Full pedestal: a column flaring towards the floor, set back against the wall.
        let pw = 90.0;
        out.push(prism("pedestal", s, rounded_rect(w / 2.0 - pw, 15.0, w / 2.0 + pw, 15.0 + 2.0 * pw * 0.9, 55.0), 0.0, top - bowl_h + 2.0, 1.22));
    }
    out
}

pub fn bath(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    if c.style == "freestanding" {
        out.push(prism("tub", s, rounded_rect(0.0, 0.0, w, d, d * 0.45), 60.0, 138.0, 0.86));
        out.push(rim("tub-rim", s, rounded_rect(0.0, 0.0, w, d, d * 0.45), rounded_rect(55.0, 55.0, w - 55.0, d - 55.0, d * 0.4), 138.0, h));
        for (i, (x, z)) in [(160.0, 130.0), (w - 160.0, 130.0), (160.0, d - 130.0), (w - 160.0, d - 130.0)].iter().enumerate() {
            out.push(cyl(&format!("foot{i}"), "metal.chrome", [*x, 0.0, *z], 25.0, 62.0));
        }
        out.push(Part {
            name: "tub-inside".into(),
            material: "sanitary.bowl".into(),
            shape: Shape::Recess {
                outline: rounded_rect(55.0, 55.0, w - 55.0, d - 55.0, d * 0.4),
                y_top: h + 0.4,
                profile: tub_profile(h - 140.0, 0.8),
            },
        });
        crate::fittings::waste(&mut out, "waste", w / 2.0, 141.5, d / 2.0, 32.0);
    } else {
        // Straight bath: a broad rim round an inner tub with sloping sides, a plain front panel,
        // and the waste at the tap end. A P-shaped shower bath widens into a curved front at the
        // shower end (left for "pShapedLeft"), giving room to stand under the shower.
        // An L-shaped shower bath is the same, with a square shower end instead of a curved one.
        let l_shaped = c.style.starts_with("lShaped");
        let p_shaped = c.style.starts_with("pShaped") || l_shaped;
        let narrow = c.options.get("narrowMm").and_then(|v| v.parse::<f64>().ok()).unwrap_or(if d > 760.0 { 700.0 } else { d - 120.0 }).clamp(500.0, d);
        let xs = (w * 0.5).clamp(600.0, 900.0);
        let (outer, inner) = if p_shaped {
            (
                shaped_outline(0.0, 0.0, w, narrow, d, xs, 25.0, l_shaped),
                shaped_outline(75.0, 70.0, w - 75.0, narrow - 70.0, d - 75.0, xs, 140.0, l_shaped),
            )
        } else {
            (rounded_rect(0.0, 0.0, w, d, 25.0), rounded_rect(75.0, 70.0, w - 75.0, d - 70.0, 150.0))
        };
        out.push(prism("tub", s, outer.clone(), 0.0, 68.0, 1.0));
        out.push(rim("tub-rim", s, outer.clone(), inner.clone(), 68.0, h));
        out.push(Part {
            name: "tub-inside".into(),
            material: "sanitary.bowl".into(),
            shape: Shape::Recess { outline: inner, y_top: h + 0.4, profile: tub_profile(h - 70.0, 0.86) },
        });
        // Panels sit under the rim's lip, inside the bath's own size; a plinth recess at the foot.
        let panels = c.options.get("panels").map(String::as_str).unwrap_or("front");
        let p = "front.white-gloss";
        if panels != "none" && p_shaped {
            // The curved front panel follows the bath's front, a little inside its edge.
            let path: Vec<[f64; 2]> = outer.iter().filter(|q| q[1] >= narrow - 30.0).map(|q| [q[0].clamp(8.0, w - 8.0), q[1] - 15.0]).collect();
            if path.len() >= 2 {
                out.push(Part { name: "bath-panel".into(), material: p.into(), shape: Shape::Panel { path, thickness: 18.0, y0: 0.0, y1: h - 22.0 } });
            }
        } else if panels != "none" {
            out.push(rbx("bath-panel", p, [8.0, 60.0, d - 24.0], [w - 8.0, h - 22.0, d - 6.0], 3.0));
            out.push(bx("bath-panel-plinth", p, [8.0, 0.0, d - 44.0], [w - 8.0, 60.0, d - 26.0]));
        }
        if panels == "frontEndLeft" || panels == "frontEndRight" {
            let x = if panels == "frontEndLeft" { 6.0 } else { w - 24.0 };
            out.push(rbx("bath-end-panel", p, [x, 60.0, 8.0], [x + 18.0, h - 22.0, d - 24.0], 3.0));
        }
        // Waste and overflow at the tap end; tap holes in the rim when no taps are chosen.
        crate::fittings::waste(&mut out, "waste", w * 0.14, 71.5, d / 2.0, 32.0);
        // The overflow: a round chrome cover on the tap-end wall of the tub.
        out.push(Part { name: "overflow".into(), material: "metal.chrome".into(), shape: Shape::Tube { from: [74.0, h - 110.0, d / 2.0], to: [79.0, h - 110.0, d / 2.0], radius: 28.0 } });
        out.push(Part { name: "overflow-dome".into(), material: "metal.chrome".into(), shape: Shape::Tube { from: [79.0, h - 110.0, d / 2.0], to: [82.0, h - 110.0, d / 2.0], radius: 22.0 } });
        // Taps on the rim at the tap end: a bath filler, a bath shower mixer (with its handset)
        // or a pair of ¾" pillar taps, on standard 180 mm centres.
        let shower = c.options.get("bathShower").map(String::as_str).unwrap_or("none");
        let tz = if p_shaped { narrow / 2.0 } else { d / 2.0 };
        let kit = c.options.get("showerKey").and_then(|k| crate::taps::shower_kit(k));
        let metal = match &kit {
            // A chosen shower kit's finish (the taps, if chosen from the catalogue, have their own).
            Some(k) => k.1,
            None if c.handle_finish.is_empty() || !c.handle_finish.starts_with("metal.") => "metal.chrome",
            None => c.handle_finish.as_str(),
        };
        if let Some(t) = crate::taps::chosen(c) {
            crate::taps::draw(&mut out, &t, 38.0, h, tz);
        } else if !c.tap.is_empty() && c.tap != "none" {
            let kind = if shower == "deckMixer" { "showerMixer" } else if c.tap == "pillars" { "pillars" } else { "filler" };
            crate::fittings::bath_taps(&mut out, "tap", metal, 38.0, h, tz, kind);
        } else {
            for (i, z) in [tz - 90.0, tz + 90.0].iter().enumerate() {
                out.push(cyl(&format!("tap-hole{i}"), "shadow.gap", [38.0, h, *z], 17.0, 0.8));
            }
        }
        // A shower over the bath on the back wall at the tap end: a thermostatic bar mixer with a
        // rigid riser, an overhead head and a handset on a sliding holder.
        if shower == "riser" {
            let x = 420.0_f64.min(w / 2.0);
            let outlet = crate::fittings::thermostatic_bar(&mut out, "shower-valve", metal, x, h + 520.0, true);
            crate::fittings::rigid_riser(&mut out, "shower-riser", metal, outlet, 2050.0_f64.max(h + 1350.0), 100.0, true);
        }
        if p_shaped && (c.style == "pShapedRight" || c.style == "lShapedRight") {
            crate::shower::mirror_all(&mut out, w);
        }
    }
    out
}

/// A P-shaped shower bath's plan outline: the back from `x0` to `x1` at `z0`, the narrow end's
/// front at `zn`, and at the shower end (towards `x0`, the first `xs` mm) a curved front reaching
/// out to `z1`. Corners rounded `r`. The same number of points for any size, so an outer and an
/// inner outline can be joined.
pub fn p_outline(x0: f64, z0: f64, x1: f64, zn: f64, z1: f64, xs: f64, r: f64) -> Vec<[f64; 2]> {
    shaped_outline(x0, z0, x1, zn, z1, xs, r, false)
}

/// The outline of a P-shaped (curved) or L-shaped (square) shower bath; see `p_outline`.
#[allow(clippy::too_many_arguments)]
pub fn shaped_outline(x0: f64, z0: f64, x1: f64, zn: f64, z1: f64, xs: f64, r: f64, square: bool) -> Vec<[f64; 2]> {
    let r = r.min((zn - z0) / 2.0).max(0.0);
    let mut out = Vec::new();
    let arc = |out: &mut Vec<[f64; 2]>, cx: f64, cz: f64, rx: f64, rz: f64, from: f64, to: f64, n: usize| {
        for k in 0..=n {
            let a = (from + (to - from) * k as f64 / n as f64).to_radians();
            out.push([cx + rx * a.cos(), cz + rz * a.sin()]);
        }
    };
    arc(&mut out, x1 - r, zn - r, r, r, 0.0, 90.0, 6);
    // The shower end: half an ellipse from the end of the straight front round to the end, or for
    // an L-shape a square step out and along (the same number of points, so outlines still join).
    let rx = (xs - x0) / 2.0;
    if square {
        let c = r.min(rx / 2.0).min((z1 - zn) / 2.0).max(1.0);
        let path = [[xs, zn], [xs, z1 - c], [xs - c, z1], [x0 + c, z1], [x0, z1 - c], [x0, zn]];
        let len: Vec<f64> = path.windows(2).map(|p| ((p[1][0] - p[0][0]).powi(2) + (p[1][1] - p[0][1]).powi(2)).sqrt()).collect();
        let total: f64 = len.iter().sum();
        for k in 0..=14 {
            let mut t = total * k as f64 / 14.0;
            let mut i = 0;
            while i < len.len() - 1 && t > len[i] {
                t -= len[i];
                i += 1;
            }
            let f = if len[i] > 0.0 { (t / len[i]).clamp(0.0, 1.0) } else { 0.0 };
            out.push([path[i][0] + (path[i + 1][0] - path[i][0]) * f, path[i][1] + (path[i + 1][1] - path[i][1]) * f]);
        }
    } else {
        arc(&mut out, x0 + rx, zn, rx, z1 - zn, 0.0, 180.0, 14);
    }
    arc(&mut out, x0 + r, z0 + r, r, r, 180.0, 270.0, 6);
    arc(&mut out, x1 - r, z0 + r, r, r, 270.0, 360.0, 6);
    out
}

pub fn wardrobe(c: &ProductConfig) -> Vec<Part> {
    if c.style == "sliding" {
        return sliding_wardrobe(c);
    }
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let foot = c.options.get("foot").and_then(|f| f.parse::<f64>().ok()).unwrap_or(70.0).clamp(0.0, 400.0);
    let bd = d - DOOR_T;
    carcass(&mut out, c, w, bd, foot, h, 1);
    small_plinth(&mut out, c, w, bd, foot);
    gap_shadow(&mut out, 0.0, w, foot, h, bd);
    let crowned = c.options.get("top").is_some_and(|t| t == "crown");
    let ftop = if crowned { h - 45.0 } else { h };
    crown(&mut out, c, w, bd, h);
    if let Some(cells) = crate::fronts::for_config(c, 0.0, w, foot, ftop) {
        crate::fronts::draw(&mut out, c, &cells, bd);
        return out;
    }
    let mut y = foot;
    if c.drawers > 0 {
        let dh = 180.0 * c.drawers as f64;
        drawer_stack(&mut out, c, 0.0, w, foot, foot + dh, bd, c.drawers, "drawer");
        y += dh;
    }
    doors(&mut out, c, 0.0, w, y, h, bd, c.doors.clamp(1, 4), "door");
    out
}

/// A wardrobe with sliding doors: overlapping panels on two tracks, a head rail and a floor track
/// across the front, and a finger grip on each panel's free edge instead of a handle.
/// Internal drawers (if any) sit behind the doors, so they aren't drawn.
pub fn sliding_wardrobe(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let foot = 70.0;
    let tracks = 60.0; // depth taken by the two door tracks in front of the carcass
    let bd = (d - tracks).max(200.0);
    carcass(&mut out, c, w, bd, foot, h, 1);
    small_plinth(&mut out, c, w, bd, foot);
    let mat = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    let metal = if c.handle_finish.is_empty() { "metal.steel" } else { c.handle_finish.as_str() };
    let (rail_h, track_h) = (45.0, 18.0);
    out.push(rbx("head-rail", metal, [0.0, h - rail_h, bd], [w, h, d], 2.0));
    out.push(rbx("floor-track", metal, [0.0, 0.0, bd], [w, track_h, d], 2.0));
    let n = c.doors.clamp(2, 4) as f64;
    let overlap = 40.0;
    let pw = (w - 8.0 + overlap * (n - 1.0)) / n;
    let (y0, y1) = (track_h + 4.0, h - rail_h - 4.0);
    for i in 0..n as usize {
        let x0 = 4.0 + i as f64 * (pw - overlap);
        let x1 = x0 + pw;
        // Alternate panels run on the back and front tracks.
        let z = if i % 2 == 0 { bd + 6.0 } else { bd + 6.0 + 26.0 };
        let name = format!("slider{i}");
        out.push(rbx(&name, mat, [x0, y0, z], [x1, y1, z + DOOR_T], 2.0));
        // Thin metal edge profiles: what makes a sliding door read as one.
        out.push(rbx(&format!("{name}-edge-l"), metal, [x0, y0, z - 1.0], [x0 + 16.0, y1, z + DOOR_T + 2.0], 1.5));
        out.push(rbx(&format!("{name}-edge-r"), metal, [x1 - 16.0, y0, z - 1.0], [x1, y1, z + DOOR_T + 2.0], 1.5));
        // Finger grip on the edge that isn't hidden behind a neighbour.
        let gx = if i == 0 { x0 + 20.0 } else { x1 - 32.0 };
        let gy = (y0 + y1) / 2.0;
        out.push(bx(&format!("{name}-grip"), "shadow.gap", [gx, gy - 150.0, z + DOOR_T + 1.5], [gx + 12.0, gy + 150.0, z + DOOR_T + 2.6]));
    }
    out
}

/// A small table (bedside tables such as IKEA TONSTAD, KRONÖREN, BLÅSTASEN): four legs, a top, a
/// drawer under the top and a shelf low down, with no side panels.
fn side_table(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    let leg = 38.0;
    for (i, (x, z)) in [(0.0, 0.0), (w - leg, 0.0), (0.0, d - leg), (w - leg, d - leg)].into_iter().enumerate() {
        out.push(rbx(&format!("leg{i}"), m, [x + 6.0, 0.0, z + 6.0], [x + leg - 6.0, h - 20.0, z + leg - 6.0], 3.0));
    }
    out.push(rbx("top-board", m, [0.0, h - 20.0, 0.0], [w, h, d], 3.0));
    let dh = c.options.get("drawerH").and_then(|v| v.parse::<f64>().ok()).unwrap_or(110.0);
    let y0 = h - 20.0 - dh;
    // The drawer box between the legs, and its front.
    out.push(bx("apron", m, [leg - 4.0, y0, leg - 4.0], [w - leg + 4.0, h - 20.0, d - leg]));
    if c.drawers > 0 {
        front(&mut out, c, "drawer0", leg, w - leg, y0, h - 22.0, d - leg - DOOR_T + 10.0, if c.handle == "knob" { HandleAt::Centre } else { HandleAt::Top });
    }
    let sy = c.options.get("shelfY").and_then(|v| v.parse::<f64>().ok()).unwrap_or(150.0);
    out.push(rbx("low-shelf", m, [leg - 4.0, sy, leg - 4.0], [w - leg + 4.0, sy + 16.0, d - leg + 4.0], 2.0));
    out
}

pub fn chest(c: &ProductConfig) -> Vec<Part> {
    if c.options.get("body").is_some_and(|b| b == "table") {
        return side_table(c);
    }
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let foot = c.options.get("foot").and_then(|f| f.parse::<f64>().ok()).unwrap_or(60.0).clamp(0.0, 400.0);
    let bd = d - DOOR_T;
    carcass(&mut out, c, w, bd, foot, h - 20.0, 0);
    small_plinth(&mut out, c, w, bd, foot);
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    out.push(rbx("top-board", m, [-5.0, h - 20.0, 0.0], [w + 5.0, h, d + 5.0], 3.0));
    gap_shadow(&mut out, 0.0, w, foot, h - 20.0, bd);
    if let Some(cells) = crate::fronts::for_config(c, 0.0, w, foot, h - 20.0) {
        crate::fronts::draw(&mut out, c, &cells, bd);
        return out;
    }
    if c.style == "twoColumns" && w >= 700.0 {
        // Two small drawers side by side at the top, full-width drawers below (e.g. 2 + 4 = 6).
        let rows = c.drawers.max(3) - 2;
        let row_h = (h - 20.0 - foot) / (rows + 1) as f64;
        let top = h - 20.0;
        front(&mut out, c, "drawer-tl", 0.0, w / 2.0, top - row_h, top, bd, HandleAt::Top);
        front(&mut out, c, "drawer-tr", w / 2.0, w, top - row_h, top, bd, HandleAt::Top);
        drawer_stack(&mut out, c, 0.0, w, foot, top - row_h, bd, rows, "drawer");
    } else if c.style == "grid" && w >= 600.0 {
        // Two columns of equal drawers (e.g. a wide chest of 6 as 2 × 3).
        let rows = c.drawers.max(2).div_ceil(2);
        drawer_stack(&mut out, c, 0.0, w / 2.0, foot, h - 20.0, bd, rows, "drawer-l");
        drawer_stack(&mut out, c, w / 2.0, w, foot, h - 20.0, bd, rows, "drawer-r");
    } else {
        drawer_stack(&mut out, c, 0.0, w, foot, h - 20.0, bd, c.drawers.max(1), "drawer");
    }
    out
}

/// A bed frame seen as it stands: headboard against the wall (z = 0), side rails and foot along
/// the length (depth), legs, slats hidden under the mattress, a mattress, and — unless chosen
/// off — made-up bedding (a duvet folded back at the head and two pillows). Styles: "upholstered"
/// (a padded headboard and rails in fabric), "panel" (a plain board headboard, the default) and
/// "storage" (deep side drawers along both sides).
pub fn bed(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let frame = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    let upholstered = c.style == "upholstered";
    let skin = if upholstered { c.options.get("fabric").map(String::as_str).filter(|f| f.starts_with("fabric.")).unwrap_or("fabric.grey") } else { frame };
    let rail_t = 30.0;
    let board_t = if upholstered { 90.0 } else { 40.0 };
    // Rails: their top is at the mattress base.
    let deck = c.options.get("deck").and_then(|v| v.parse::<f64>().ok()).unwrap_or(if c.style == "storage" { 330.0 } else { 280.0 }).clamp(120.0, 500.0);
    let rail_low = if c.style == "storage" { 20.0 } else { (deck - 160.0).max(80.0) };
    // Headboard (full height), footboard (just above the deck, unless a storage bed).
    if h >= deck + 150.0 {
        out.push(rbx("headboard", skin, [0.0, if upholstered { 80.0 } else { 0.0 }, 0.0], [w, h, board_t], if upholstered { 25.0 } else { 4.0 }));
    } else {
        // No headboard (a low platform frame): just the head rail.
        out.push(rbx("head-rail", skin, [0.0, rail_low, 0.0], [w, deck, board_t], 4.0));
    }
    out.push(rbx("rail-left", skin, [0.0, rail_low, board_t], [rail_t, deck, d], 4.0));
    out.push(rbx("rail-right", skin, [w - rail_t, rail_low, board_t], [w, deck, d], 4.0));
    out.push(rbx("foot-rail", skin, [rail_t, rail_low, d - rail_t], [w - rail_t, deck, d], 4.0));
    if c.style == "storage" {
        // Two deep drawers each side, a shadow gap between them.
        let len = (d - board_t - 20.0) / 2.0;
        for (side, x0, x1) in [("l", -2.0, 0.0), ("r", w, w + 2.0)] {
            for k in 0..2 {
                let z0 = board_t + 10.0 + k as f64 * len;
                out.push(bx(&format!("drawer-{side}{k}"), frame, [x0, rail_low + 15.0, z0 + 3.0], [x1, deck - 15.0, z0 + len - 3.0]));
            }
        }
    } else {
        // Legs at the corners, a little in from the rails.
        for (n, x, z) in [("leg-fl", rail_t, d - rail_t), ("leg-fr", w - rail_t, d - rail_t), ("leg-bl", rail_t, board_t + 20.0), ("leg-br", w - rail_t, board_t + 20.0)] {
            out.push(bx(n, if upholstered { "metal.black" } else { frame }, [x - 22.0, 0.0, z - 22.0], [x + 22.0, rail_low + 2.0, z + 22.0]));
        }
    }
    // Mattress: sits inside the frame on the slats.
    let m_h = c.options.get("mattress").and_then(|v| v.parse::<f64>().ok()).unwrap_or(200.0).clamp(80.0, 350.0);
    let (mx0, mx1, mz0, mz1) = (rail_t + 5.0, w - rail_t - 5.0, board_t + 5.0, d - rail_t - 5.0);
    out.push(rbx("mattress", "fabric.mattress", [mx0, deck - 40.0, mz0], [mx1, deck - 40.0 + m_h, mz1], 30.0));
    if c.options.get("bedding").map(String::as_str) != Some("none") {
        let top = deck - 40.0 + m_h;
        let linen = c.options.get("bedding").map(String::as_str).filter(|f| f.starts_with("fabric.")).unwrap_or("fabric.white");
        // Duvet over the mattress, hanging a little down the sides, folded back at the head.
        out.push(rbx("duvet", linen, [mx0 - 25.0, top - 120.0, mz0 + 380.0], [mx1 + 25.0, top + 45.0, mz1 + 25.0], 35.0));
        out.push(rbx("duvet-fold", linen, [mx0 - 20.0, top + 30.0, mz0 + 330.0], [mx1 + 20.0, top + 85.0, mz0 + 560.0], 25.0));
        let pw = ((mx1 - mx0) / 2.0 - 40.0).clamp(300.0, 700.0);
        let pillows = if mx1 - mx0 >= 1100.0 { 2 } else { 1 };
        for k in 0..pillows {
            let cx = if pillows == 1 { (mx0 + mx1) / 2.0 } else if k == 0 { mx0 + 20.0 + pw / 2.0 } else { mx1 - 20.0 - pw / 2.0 };
            out.push(rbx(&format!("pillow{k}"), "fabric.white", [cx - pw / 2.0, top, mz0 + 40.0], [cx + pw / 2.0, top + 140.0, mz0 + 360.0], 60.0));
        }
    }
    out
}

/// An open shelving unit (bookcase): two sides, a top and a base, and `shelves` evenly spaced
/// shelves between them; an optional back panel.
pub fn shelving(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    let t = 18.0;
    out.push(bx("side-left", m, [0.0, 0.0, 0.0], [t, h, d]));
    out.push(bx("side-right", m, [w - t, 0.0, 0.0], [w, h, d]));
    out.push(bx("top", m, [t, h - t, 0.0], [w - t, h, d]));
    out.push(bx("base", m, [t, 0.0, 0.0], [w - t, 60.0, d]));
    if c.options.get("back").map(String::as_str) != Some("open") {
        out.push(bx("back", m, [t, 60.0, 0.0], [w - t, h - t, 6.0]));
    }
    let n = c.options.get("shelves").and_then(|v| v.parse::<usize>().ok()).unwrap_or(((h - 80.0) / 380.0).floor().max(2.0) as usize - 1).min(12);
    let (y0, y1) = (60.0, h - t);
    for k in 1..=n {
        let y = y0 + (y1 - y0) * k as f64 / (n + 1) as f64;
        out.push(bx(&format!("shelf{k}"), m, [t, y - t / 2.0, 6.0], [w - t, y + t / 2.0, d - 10.0]));
    }
    out
}

pub fn generate(c: &ProductConfig) -> Option<Vec<Part>> {
    Some(match c.kind.as_str() {
        "vanityUnit" => vanity_unit(c),
        "toilet" => toilet(c),
        "basin" => basin(c),
        "bath" => {
            let mut parts = bath(c);
            crate::bathroom::bath_screen(c, &mut parts);
            parts
        }
        "showerTray" => crate::shower::tray(c),
        "mirror" => crate::bathroom::mirror(c),
        "mirrorCabinet" => crate::bathroom::mirror_cabinet(c),
        "bathroomWallCabinet" | "tallBathroomCabinet" => crate::bathroom::bathroom_cabinet(c),
        "towelRail" => crate::bathroom::towel_rail(c),
        "radiator" => crate::bathroom::radiator(c),
        "accessory" => crate::bathroom::accessory(c),
        "wardrobe" => wardrobe(c),
        "chestOfDrawers" | "bedsideTable" => chest(c),
        "bed" => bed(c),
        "shelving" => shelving(c),
        "hood" => crate::appliances::hood(c),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::wardrobe;
    use crate::products::{defaults, generate, part_mesh, validate, Shape};

    #[test]
    fn sliding_wardrobes_overlap_inside_their_footprint() {
        let mut c = defaults().into_iter().find(|c| c.kind == "wardrobe").expect("wardrobe");
        (c.width_mm, c.height_mm, c.depth_mm, c.doors, c.drawers) = (1180, 1990, 550, 2, 0);
        c.style = "sliding".into();
        let parts = wardrobe(&c);
        let sliders: Vec<_> = parts.iter().filter(|p| p.name.starts_with("slider") && !p.name.contains('-')).collect();
        assert_eq!(sliders.len(), 2);
        assert!(!parts.iter().any(|p| p.name.contains("handle")), "sliding doors have grips, not handles");
        for p in &parts {
            let (a, b) = match &p.shape {
                Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => (min, max),
                _ => continue,
            };
            assert!(a[0] >= -10.0 && b[0] <= 1190.0 && a[1] >= -1.0 && b[1] <= 1991.0 && b[2] <= 551.0, "{} outside the wardrobe", p.name);
        }
        c.doors = 3;
        assert_eq!(wardrobe(&c).iter().filter(|p| p.name.starts_with("slider") && !p.name.contains('-')).count(), 3);
    }

    #[test]
    fn wardrobe_handles_sit_at_hand_height_not_at_the_top() {
        let mut c = defaults().into_iter().find(|c| c.kind == "wardrobe").expect("wardrobe");
        (c.width_mm, c.height_mm, c.depth_mm, c.doors, c.drawers) = (1000, 2010, 580, 2, 0);
        c.handle = "bar".into();
        let parts = wardrobe(&c);
        let bars: Vec<_> = parts.iter().filter(|p| p.name.ends_with("-bar")).collect();
        assert_eq!(bars.len(), 2);
        for b in bars {
            let Shape::RoundedBox { min, max, .. } = &b.shape else { panic!("bar") };
            let mid = (min[1] + max[1]) / 2.0;
            assert!((mid - 1050.0).abs() < 1.0, "{} at {mid}", b.name);
        }
    }

    #[test]
    fn chests_have_as_many_drawer_fronts_as_drawers() {
        let mut c = defaults().into_iter().find(|c| c.kind == "chestOfDrawers").expect("chest");
        c.width_mm = 1400;
        c.height_mm = 750;
        for (style, n) in [("", 4), ("twoColumns", 6), ("grid", 6), ("grid", 8)] {
            c.style = style.into();
            c.drawers = n;
            // Drawer fronts are named drawer0.., drawer-l0.., drawer-r0.., drawer-tl, drawer-tr.
            let is_front = |n: &str| -> bool {
                let Some(r) = n.strip_prefix("drawer") else { return false };
                let r = r.strip_prefix("-l").or_else(|| r.strip_prefix("-r")).unwrap_or(r);
                (!r.is_empty() && r.chars().all(|ch| ch.is_ascii_digit())) || n == "drawer-tl" || n == "drawer-tr"
            };
            let fronts = generate(&c).iter().filter(|p| is_front(&p.name)).count() as u32;
            assert_eq!(fronts, n, "{style}");
        }
    }

    #[test]
    fn bathroom_and_bedroom_products_are_built_and_valid() {
        for kind in ["vanityUnit", "toilet", "basin", "bath", "showerTray", "wardrobe", "chestOfDrawers", "bedsideTable", "bed", "shelving"] {
            let c = defaults().into_iter().find(|c| c.kind == kind).unwrap_or_else(|| panic!("no default {kind}"));
            validate(&c).unwrap_or_else(|e| panic!("{kind}: {e}"));
            let parts = generate(&c);
            assert!(parts.len() >= 3, "{kind} has {} parts", parts.len());
            for p in &parts {
                let (pos, nor, uv, idx) = part_mesh(p);
                assert!(!idx.is_empty(), "{kind} {} is empty", p.name);
                assert_eq!(pos.len(), nor.len());
                assert_eq!(pos.len(), uv.len());
                assert!(idx.iter().all(|i| (*i as usize) < pos.len()));
            }
        }
    }

    #[test]
    fn a_vanity_unit_follows_its_details() {
        let mut c = defaults().into_iter().find(|c| c.kind == "vanityUnit").expect("vanity");
        let names = |c: &crate::products::ProductConfig| generate(c).into_iter().map(|p| p.name).collect::<Vec<_>>();
        c.drawers = 2;
        c.basin = "inset".into();
        let n = names(&c);
        assert!(n.contains(&"drawer0".to_string()) && n.contains(&"drawer1".to_string()));
        assert!(n.contains(&"basin".to_string()) && n.contains(&"basin-bowl".to_string()));
        assert!(!n.iter().any(|x| x.starts_with("door")));
        // Wall-hung: no plinth, nothing below the elevation.
        c.mounting = "wall".into();
        c.elevation_mm = 300;
        assert!(!names(&c).contains(&"plinth".to_string()));
        c.drawers = 0;
        c.doors = 2;
        c.basin = "countertop".into();
        let n = names(&c);
        assert!(n.contains(&"door0".to_string()) && n.contains(&"door1".to_string()));
        assert!(n.contains(&"vanity-top".to_string()));
    }

    #[test]
    fn toilet_types_differ() {
        let mut c = defaults().into_iter().find(|c| c.kind == "toilet").expect("toilet");
        let names = |c: &crate::products::ProductConfig| generate(c).into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert!(names(&c).contains(&"cistern".to_string()));
        c.style = "backToWall".into();
        assert!(!names(&c).contains(&"cistern".to_string()));
        c.style = "wallHung".into();
        c.elevation_mm = 230;
        assert!(names(&c).contains(&"flush-plate".to_string()));
    }

    #[test]
    fn beds_have_a_headboard_mattress_and_bedding_unless_chosen_off() {
        let mut c = defaults().into_iter().find(|c| c.kind == "bed").expect("bed");
        for style in ["", "upholstered", "storage"] {
            c.style = style.into();
            c.options.remove("bedding");
            let parts = generate(&c);
            for n in ["headboard", "mattress", "duvet", "pillow0"] {
                assert!(parts.iter().any(|p| p.name == n), "{style}: {n}");
            }
            assert_eq!(parts.iter().any(|p| p.name.starts_with("drawer")), style == "storage");
            c.options.insert("bedding".into(), "none".into());
            assert!(!generate(&c).iter().any(|p| p.name == "duvet"));
            // Nothing pokes out past the footprint (storage drawers by 2 mm at most).
            for p in generate(&c) {
                if let Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } = p.shape {
                    assert!(min[0] >= -2.0 && max[0] <= c.width_mm as f64 + 2.0 && min[2] >= 0.0 && max[2] <= c.depth_mm as f64 + 0.5, "{}", p.name);
                }
            }
        }
        // A single bed gets one pillow.
        c.width_mm = 960;
        c.options.remove("bedding");
        assert_eq!(generate(&c).iter().filter(|p| p.name.starts_with("pillow")).count(), 1);
    }

    #[test]
    fn shelving_has_the_shelves_asked_for() {
        let mut c = defaults().into_iter().find(|c| c.kind == "shelving").expect("shelving");
        c.options.insert("shelves".into(), "4".into());
        assert_eq!(generate(&c).iter().filter(|p| p.name.starts_with("shelf")).count(), 4);
        assert!(validate(&c).is_ok());
    }
}
