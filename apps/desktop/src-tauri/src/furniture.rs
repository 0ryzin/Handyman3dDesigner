//! Bathroom and bedroom products built from their real parts, in the same product frame as the
//! kitchen generator (x along the width from the left side, y up from the floor, z from the back
//! against the wall to the front).
//!
//! Each product is shaped from its own details: a vanity unit's width, height, depth, wall-hung or
//! floor-standing, basin type, doors or drawers, handles and colour; a toilet's pan and cistern
//! type; a bath's length and width; a wardrobe's doors and drawers. The shapes are simplified but
//! keep what makes the product recognisable.

use crate::products::{bx, carcass, front, HandleAt, Part, ProductConfig, Shape, DOOR_T};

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

fn cyl(name: &str, material: &str, base: [f64; 3], radius: f64, height: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Cylinder { base, radius, height },
    }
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
fn doors(out: &mut Vec<Part>, c: &ProductConfig, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, count: u32, prefix: &str) {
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
fn gap_shadow(out: &mut Vec<Part>, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) {
    out.push(bx("front-gaps", "shadow.gap", [x0 + 2.0, y0 + 1.0, z - 1.5], [x1 - 2.0, y1 - 1.0, z - 0.2]));
}

fn small_plinth(out: &mut Vec<Part>, c: &ProductConfig, w: f64, d: f64, h: f64) {
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    out.push(bx("plinth", m, [10.0, 0.0, 30.0], [w - 10.0, h, d - 40.0]));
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
            // Ceramic top slightly larger than the cabinet, with a rounded bowl and a tap hole.
            out.push(prism("basin", s, rounded_rect(-4.0, 0.0, w + 4.0, d + 8.0, 22.0), body_top, e + h, 1.0));
            out.push(prism(
                "basin-bowl",
                "sanitary.bowl",
                rounded_rect(70.0, 110.0, w - 70.0, d - 40.0, 70.0),
                e + h - 0.5,
                e + h + 0.6,
                1.0,
            ));
            out.push(cyl("tap-hole", "metal.black", [w / 2.0, e + h, 60.0], 17.0, 0.8));
        }
        "countertop" => {
            let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
            out.push(bx("vanity-top", m, [0.0, body_top, 0.0], [w, body_top + 20.0, d]));
            let bw = (w * 0.7).min(500.0);
            let bdp = (d * 0.8).min(380.0);
            let cx = w / 2.0;
            let cz = d / 2.0 + 10.0;
            out.push(prism("basin", s, rounded_rect(cx - bw / 2.0, cz - bdp / 2.0, cx + bw / 2.0, cz + bdp / 2.0, 60.0), body_top + 20.0, body_top + 140.0, 0.85));
            out.push(prism(
                "basin-bowl",
                "sanitary.bowl",
                rounded_rect(cx - bw / 2.0 + 18.0, cz - bdp / 2.0 + 18.0, cx + bw / 2.0 - 18.0, cz + bdp / 2.0 - 18.0, 45.0),
                body_top + 139.5,
                body_top + 140.6,
                1.0,
            ));
        }
        _ => {
            let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
            out.push(bx("vanity-top", m, [0.0, body_top, 0.0], [w, body_top + 20.0, d]));
        }
    }
    out
}

pub fn toilet(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    let cx = w / 2.0;
    let half = (w / 2.0).min(190.0);
    match c.style.as_str() {
        "wallHung" => {
            let bottom = c.elevation_mm.max(0) as f64;
            let top = bottom + h;
            out.push(prism("pan", s, pan_outline(cx, 0.0, d, half), bottom, top - 20.0, 0.78));
            out.push(prism("seat", "sanitary.seat", pan_outline(cx, 20.0, d + 5.0, half + 4.0), top - 20.0, top, 1.0));
            out.push(prism("bowl", "sanitary.bowl", ellipse(cx, d * 0.62, half * 0.55, d * 0.27), top - 0.5, top + 0.6, 1.0));
            // Flush plate on the wall above.
            out.push(bx("flush-plate", "metal.chrome", [cx - 120.0, top + 380.0, 0.0], [cx + 120.0, top + 545.0, 8.0]));
        }
        "backToWall" => {
            let top = h.min(SEAT + 20.0);
            out.push(prism("pan", s, pan_outline(cx, 0.0, d, half), 0.0, top - 20.0, 0.8));
            out.push(prism("seat", "sanitary.seat", pan_outline(cx, 30.0, d + 5.0, half + 4.0), top - 20.0, top, 1.0));
            out.push(prism("bowl", "sanitary.bowl", ellipse(cx, d * 0.62, half * 0.55, d * 0.27), top - 0.5, top + 0.6, 1.0));
        }
        _ => {
            // Close-coupled: pan in front, cistern on its back.
            let cistern_d = 180.0_f64.min(d * 0.3);
            let top = SEAT.min(h - 200.0).max(300.0);
            out.push(prism("pan", s, pan_outline(cx, cistern_d * 0.6, d, half), 0.0, top - 20.0, 0.75));
            out.push(prism("seat", "sanitary.seat", pan_outline(cx, cistern_d + 10.0, d + 5.0, half + 4.0), top - 20.0, top, 1.0));
            out.push(prism("bowl", "sanitary.bowl", ellipse(cx, d * 0.64, half * 0.55, d * 0.24), top - 0.5, top + 0.6, 1.0));
            out.push(prism("cistern", s, rounded_rect(cx - half, 10.0, cx + half, cistern_d, 20.0), top - 40.0, h - 20.0, 1.0));
            out.push(prism("cistern-lid", s, rounded_rect(cx - half - 5.0, 5.0, cx + half + 5.0, cistern_d + 6.0, 22.0), h - 20.0, h, 1.0));
            out.push(cyl("flush-button", "metal.chrome", [cx, h, cistern_d / 2.0 + 5.0], 22.0, 4.0));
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
    let bowl_h = 160.0_f64.min(h);
    out.push(prism("basin", s, rounded_rect(0.0, 0.0, w, d, (d * 0.35).min(120.0)), top - bowl_h, top, 0.82));
    out.push(prism("basin-bowl", "sanitary.bowl", rounded_rect(55.0, 95.0, w - 55.0, d - 35.0, 90.0), top - 0.5, top + 0.6, 1.0));
    out.push(cyl("tap-hole", "metal.black", [w / 2.0, top, 55.0], 17.0, 0.8));
    if c.style == "semiPedestal" && top - bowl_h - e > 60.0 {
        // Semi-pedestal: a short column under the bowl that stops above the floor.
        let pw = 80.0;
        out.push(prism("pedestal", s, rounded_rect(w / 2.0 - pw, 20.0, w / 2.0 + pw, 20.0 + 2.0 * pw * 0.9, 45.0), e, top - bowl_h + 2.0, 0.9));
    } else if c.style != "wallHung" && c.style != "semiPedestal" && top - bowl_h > 100.0 {
        // Pedestal: a column flaring towards the floor, set back against the wall.
        let pw = 90.0;
        out.push(prism("pedestal", s, rounded_rect(w / 2.0 - pw, 20.0, w / 2.0 + pw, 20.0 + 2.0 * pw * 0.9, 50.0), 0.0, top - bowl_h + 2.0, 1.25));
    }
    out
}

pub fn bath(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    if c.style == "freestanding" {
        out.push(prism("tub", s, rounded_rect(0.0, 0.0, w, d, d * 0.45), 60.0, h, 0.88));
        for (i, (x, z)) in [(150.0, 120.0), (w - 150.0, 120.0), (150.0, d - 120.0), (w - 150.0, d - 120.0)].iter().enumerate() {
            out.push(cyl(&format!("foot{i}"), "metal.chrome", [*x, 0.0, *z], 25.0, 62.0));
        }
        out.push(prism("tub-inside", "sanitary.bowl", rounded_rect(70.0, 70.0, w - 70.0, d - 70.0, d * 0.38), h - 0.5, h + 0.6, 1.0));
    } else {
        // Straight bath: rim and inner tub, with a front bath panel.
        out.push(prism("tub", s, rounded_rect(0.0, 0.0, w, d, 30.0), 0.0, h, 1.0));
        out.push(prism("tub-inside", "sanitary.bowl", rounded_rect(80.0, 70.0, w - 80.0, d - 70.0, 140.0), h - 0.5, h + 0.6, 1.0));
        out.push(bx("bath-panel", s, [0.0, 0.0, d], [w, h - 25.0, d + 18.0]));
        out.push(cyl("waste", "metal.chrome", [180.0, h + 0.6, d / 2.0], 30.0, 0.6));
    }
    out
}

pub fn shower_tray(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = sanitary(c);
    let outline = if c.style == "quadrant" {
        // Square back corner on the left, curved front.
        let r = w.min(d);
        let mut o = vec![[0.0, 0.0], [r, 0.0]];
        for i in 0..=16 {
            let a = i as f64 / 16.0 * std::f64::consts::FRAC_PI_2;
            o.push([r * a.cos(), r * a.sin()]);
        }
        o.push([0.0, r]);
        o.dedup();
        o
    } else {
        rounded_rect(0.0, 0.0, w, d, 10.0)
    };
    out.push(prism("tray", s, outline.clone(), 0.0, h, 1.0));
    // The standing area, a fraction lower in tone than the rim.
    let inner: Vec<[f64; 2]> = {
        let cx = outline.iter().map(|p| p[0]).sum::<f64>() / outline.len() as f64;
        let cz = outline.iter().map(|p| p[1]).sum::<f64>() / outline.len() as f64;
        outline.iter().map(|p| [cx + (p[0] - cx) * 0.9, cz + (p[1] - cz) * 0.9]).collect()
    };
    out.push(prism("tray-surface", "sanitary.bowl", inner, h - 0.5, h + 0.5, 1.0));
    out.push(cyl("waste", "metal.chrome", [w / 2.0, h + 0.5, d / 2.0], 45.0, 1.0));
    out
}

pub fn wardrobe(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let foot = 70.0;
    let bd = d - DOOR_T;
    carcass(&mut out, c, w, bd, foot, h, 1);
    small_plinth(&mut out, c, w, bd, foot);
    gap_shadow(&mut out, 0.0, w, foot, h, bd);
    let mut y = foot;
    if c.drawers > 0 {
        let dh = 180.0 * c.drawers as f64;
        drawer_stack(&mut out, c, 0.0, w, foot, foot + dh, bd, c.drawers, "drawer");
        y += dh;
    }
    doors(&mut out, c, 0.0, w, y, h, bd, c.doors.clamp(1, 4), "door");
    out
}

pub fn chest(c: &ProductConfig) -> Vec<Part> {
    let mut out = Vec::new();
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let foot = 60.0;
    let bd = d - DOOR_T;
    carcass(&mut out, c, w, bd, foot, h - 20.0, 0);
    small_plinth(&mut out, c, w, bd, foot);
    let m = if c.front.is_empty() { "front.white-matt" } else { c.front.as_str() };
    out.push(bx("top-board", m, [-5.0, h - 20.0, 0.0], [w + 5.0, h, d + 5.0]));
    gap_shadow(&mut out, 0.0, w, foot, h - 20.0, bd);
    if c.style == "twoColumns" && w >= 700.0 {
        // Two small drawers side by side at the top, full-width drawers below.
        let rows = c.drawers.max(2) - 1;
        let row_h = (h - 20.0 - foot) / (rows + 1) as f64;
        let top = h - 20.0;
        front(&mut out, c, "drawer-tl", 0.0, w / 2.0, top - row_h, top, bd, HandleAt::Top);
        front(&mut out, c, "drawer-tr", w / 2.0, w, top - row_h, top, bd, HandleAt::Top);
        drawer_stack(&mut out, c, 0.0, w, foot, top - row_h, bd, rows, "drawer");
    } else {
        drawer_stack(&mut out, c, 0.0, w, foot, h - 20.0, bd, c.drawers.max(1), "drawer");
    }
    out
}

pub fn generate(c: &ProductConfig) -> Option<Vec<Part>> {
    Some(match c.kind.as_str() {
        "vanityUnit" => vanity_unit(c),
        "toilet" => toilet(c),
        "basin" => basin(c),
        "bath" => bath(c),
        "showerTray" => shower_tray(c),
        "wardrobe" => wardrobe(c),
        "chestOfDrawers" | "bedsideTable" => chest(c),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::products::{defaults, generate, part_mesh, validate};

    #[test]
    fn bathroom_and_bedroom_products_are_built_and_valid() {
        for kind in ["vanityUnit", "toilet", "basin", "bath", "showerTray", "wardrobe", "chestOfDrawers", "bedsideTable"] {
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
}
