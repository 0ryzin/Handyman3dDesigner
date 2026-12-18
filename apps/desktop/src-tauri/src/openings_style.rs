//! Door and window types beyond the engine's plain ones: the engine still places, checks and
//! opens every door and window (its frame, lining, board and architraves); a chosen style replaces
//! the frame, sashes and glass of a window, or the leaf of a door, with the parts of that type.
//! Everything is in the wall's own frame: u along the wall (mm from its start), v up from the
//! floor, w into the wall from its inside face (the room is at w < 0).

use crate::products::{Part, Shape};
use h3d_openings::Part as EPart;
use std::collections::BTreeMap;

/// Window styles offered (value, label).
pub const WINDOW_STYLES: &[(&str, &str)] = &[
    ("", "Casement (opening + fixed)"),
    ("sideHung", "Side-hung (one opening sash)"),
    ("topHung", "Top-hung"),
    ("tiltTurn", "Tilt-and-turn"),
    ("french", "French casement (two sashes, no middle post)"),
    ("sliding", "Sliding"),
    ("sash", "Traditional sliding sash"),
    ("fixed", "Fixed"),
];

/// Door styles offered (value, label).
pub const DOOR_STYLES: &[(&str, &str)] = &[
    ("", "Panel door"),
    ("flush", "Flush door"),
    ("glazed", "Glazed door"),
    ("partGlazed", "Part-glazed door"),
    ("external", "External door (glazed top)"),
    ("sliding", "Sliding door (on the wall)"),
    ("pocket", "Pocket door (slides into the wall)"),
    ("bifold", "Bifold door"),
];

fn frame_material(options: &BTreeMap<String, String>) -> &'static str {
    match options.get("frame").map(String::as_str) {
        Some("anthracite") => "front.graphite",
        Some("oak") => "front.oak",
        Some("black") => "metal.black",
        _ => "front.white-matt",
    }
}

fn glass(options: &BTreeMap<String, String>) -> &'static str {
    if options.get("glass").is_some_and(|g| g == "frosted") {
        "glass.frosted"
    } else {
        "glass.clear"
    }
}

fn panes(options: &BTreeMap<String, String>) -> (u32, u32) {
    let p = options.get("panes").map(String::as_str).unwrap_or("1x1");
    let mut it = p
        .split('x')
        .map(|n| n.trim().parse::<u32>().unwrap_or(1).clamp(1, 6));
    (it.next().unwrap_or(1), it.next().unwrap_or(1))
}

fn bx(name: &str, mat: &str, min: [f64; 3], max: [f64; 3]) -> Part {
    Part {
        name: name.into(),
        material: mat.into(),
        shape: Shape::Box { min, max },
    }
}

/// A box in a door leaf's own frame (x along the leaf, y up, z through it), turned with the leaf.
fn leaf_box(
    leaf: &EPart,
    name: &str,
    mat: &str,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z0: f64,
    z1: f64,
) -> Part {
    let outline: Vec<[f64; 2]> = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
        .iter()
        .map(|p| {
            let w = leaf.to_wall([p[0], 0.0, p[1]]);
            [w[0], w[2]]
        })
        .collect();
    // Keep the outline anticlockwise (in u, w) so its faces point outwards.
    let area: f64 = (0..4)
        .map(|i| outline[i][0] * outline[(i + 1) % 4][1] - outline[(i + 1) % 4][0] * outline[i][1])
        .sum();
    let outline = if area < 0.0 {
        outline.into_iter().rev().collect()
    } else {
        outline
    };
    let base = leaf.origin[1];
    Part {
        name: name.into(),
        material: mat.into(),
        shape: Shape::Extrude {
            outline,
            y0: base + y0,
            y1: base + y1,
            taper: 1.0,
        },
    }
}

/// One sash: a frame of `bar` mm round glass, glazing bars for its panes, at depth [z0, z1].
#[allow(clippy::too_many_arguments)]
fn sash(
    out: &mut Vec<Part>,
    name: &str,
    fm: &str,
    gl: &str,
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
    z0: f64,
    z1: f64,
    panes: (u32, u32),
) {
    let b = 52.0;
    out.push(bx(&format!("{name}-l"), fm, [u0, v0, z0], [u0 + b, v1, z1]));
    out.push(bx(&format!("{name}-r"), fm, [u1 - b, v0, z0], [u1, v1, z1]));
    out.push(bx(
        &format!("{name}-t"),
        fm,
        [u0 + b, v1 - b, z0],
        [u1 - b, v1, z1],
    ));
    out.push(bx(
        &format!("{name}-b"),
        fm,
        [u0 + b, v0, z0],
        [u1 - b, v0 + b, z1],
    ));
    let zg = (z0 + z1) / 2.0;
    out.push(bx(
        &format!("{name}-glass"),
        gl,
        [u0 + b, v0 + b, zg - 2.0],
        [u1 - b, v1 - b, zg + 2.0],
    ));
    // Glazing bars on both faces.
    let (nx, ny) = panes;
    for i in 1..nx {
        let u = u0 + b + (u1 - u0 - 2.0 * b) * i as f64 / nx as f64;
        out.push(bx(
            &format!("{name}-bar-v{i}"),
            fm,
            [u - 11.0, v0 + b, z0 + 4.0],
            [u + 11.0, v1 - b, z1 - 4.0],
        ));
    }
    for j in 1..ny {
        let v = v0 + b + (v1 - v0 - 2.0 * b) * j as f64 / ny as f64;
        out.push(bx(
            &format!("{name}-bar-h{j}"),
            fm,
            [u0 + b, v - 11.0, z0 + 4.0],
            [u1 - b, v + 11.0, z1 - 4.0],
        ));
    }
}

fn handle_upright(out: &mut Vec<Part>, name: &str, u: f64, v: f64, z: f64) {
    out.push(bx(
        &format!("{name}-base"),
        "metal.chrome",
        [u - 14.0, v - 40.0, z - 12.0],
        [u + 14.0, v + 40.0, z],
    ));
    out.push(bx(
        &format!("{name}-lever"),
        "metal.chrome",
        [u - 9.0, v - 110.0, z - 30.0],
        [u + 9.0, v + 5.0, z - 18.0],
    ));
}

/// Parts a styled window or door replaces (by name) and the parts it adds, or None when the plain
/// engine look is kept. `open` is how far a door is shown open (0–90°).
pub fn restyle(
    kind: &str,
    style: &str,
    options: &BTreeMap<String, String>,
    engine: &[EPart],
    wall_t: f64,
    open: f64,
) -> Option<(Vec<String>, Vec<Part>)> {
    let is_window = matches!(kind, "window" | "fixedWindow");
    let is_door = matches!(kind, "door" | "doubleDoor");
    if style.is_empty() && options.is_empty() {
        return None;
    }
    let find = |n: &str| engine.iter().find(|p| p.name == n);
    let mut remove = Vec::new();
    let mut add = Vec::new();
    if is_window {
        let (fr, fl) = (find("frame-right")?, find("frame-left")?);
        let (s, fw) = (fr.origin[0], fr.size[0].abs());
        let e = fl.origin[0] + fl.size[0];
        let (sill, top) = (fr.origin[1], fr.origin[1] + fr.size[1]);
        let (w0, w1) = (fr.origin[2], fr.origin[2] + fr.size[2]);
        for p in engine {
            if p.name.starts_with("frame-")
                || p.name.starts_with("glass")
                || p.name.starts_with("sash-")
                || p.name == "handle"
            {
                remove.push(p.name.clone());
            }
        }
        let fm = frame_material(options);
        let gl = glass(options);
        let pn = panes(options);
        // Outer frame.
        add.push(bx("frame-right", fm, [s, sill, w0], [s + fw, top, w1]));
        add.push(bx("frame-left", fm, [e - fw, sill, w0], [e, top, w1]));
        add.push(bx(
            "frame-head",
            fm,
            [s + fw, top - fw, w0],
            [e - fw, top, w1],
        ));
        add.push(bx(
            "frame-sill",
            fm,
            [s + fw, sill, w0],
            [e - fw, sill + fw, w1],
        ));
        let (a, b, lo, hi) = (s + fw, e - fw, sill + fw, top - fw);
        let mid = (a + b) / 2.0;
        // Opening sashes stand a little proud on the room side.
        let (zo0, zo1) = (w0 - 12.0, w0 + 40.0);
        let (zf0, zf1) = (w0 + 10.0, w1 - 10.0);
        match kind {
            "fixedWindow" => sash(&mut add, "sash-fixed", fm, gl, a, b, lo, hi, zf0, zf1, pn),
            _ => match style {
                "fixed" => sash(&mut add, "sash-fixed", fm, gl, a, b, lo, hi, zf0, zf1, pn),
                "sideHung" => {
                    sash(&mut add, "sash-main", fm, gl, a, b, lo, hi, zo0, zo1, pn);
                    handle_upright(&mut add, "handle", b - 26.0, (lo + hi) / 2.0, zo0);
                }
                "tiltTurn" => {
                    sash(&mut add, "sash-main", fm, gl, a, b, lo, hi, zo0, zo1, pn);
                    // Tilt-and-turn handle on the side, a little below the middle.
                    handle_upright(&mut add, "handle", b - 26.0, lo + (hi - lo) * 0.45, zo0);
                }
                "topHung" => {
                    sash(&mut add, "sash-main", fm, gl, a, b, lo, hi, zo0, zo1, pn);
                    add.push(bx(
                        "handle-base",
                        "metal.chrome",
                        [mid - 40.0, lo + 14.0, zo0 - 12.0],
                        [mid + 40.0, lo + 40.0, zo0],
                    ));
                    add.push(bx(
                        "handle-lever",
                        "metal.chrome",
                        [mid - 5.0, lo + 18.0, zo0 - 30.0],
                        [mid + 110.0, lo + 34.0, zo0 - 18.0],
                    ));
                }
                "french" => {
                    sash(&mut add, "sash-l", fm, gl, a, mid, lo, hi, zo0, zo1, pn);
                    sash(&mut add, "sash-r", fm, gl, mid, b, lo, hi, zo0, zo1, pn);
                    handle_upright(&mut add, "handle", mid - 26.0, (lo + hi) / 2.0, zo0);
                }
                "sliding" => {
                    // Two sashes on two tracks, overlapping 60 mm in the middle.
                    sash(
                        &mut add,
                        "sash-back",
                        fm,
                        gl,
                        a,
                        mid + 30.0,
                        lo,
                        hi,
                        zf0 + 22.0,
                        zf1,
                        pn,
                    );
                    sash(
                        &mut add,
                        "sash-front",
                        fm,
                        gl,
                        mid - 30.0,
                        b,
                        lo,
                        hi,
                        zo0 + 20.0,
                        zf0 + 18.0,
                        pn,
                    );
                    add.push(bx(
                        "handle-pull",
                        "metal.chrome",
                        [mid - 10.0, lo + (hi - lo) * 0.4, zo0],
                        [mid + 4.0, lo + (hi - lo) * 0.6, zo0 + 20.0],
                    ));
                }
                "sash" => {
                    // Upper sash on the outer track, lower on the inner; they meet at mid-height.
                    let mv = (lo + hi) / 2.0;
                    sash(
                        &mut add,
                        "sash-upper",
                        fm,
                        gl,
                        a,
                        b,
                        mv - 25.0,
                        hi,
                        zf0 + 20.0,
                        zf1,
                        pn,
                    );
                    sash(
                        &mut add,
                        "sash-lower",
                        fm,
                        gl,
                        a,
                        b,
                        lo,
                        mv + 25.0,
                        zo0 + 10.0,
                        zf0 + 18.0,
                        pn,
                    );
                    // Horns below the upper sash's stiles, and the fastener and lifts.
                    for (n, u) in [("horn-l", a + 26.0), ("horn-r", b - 26.0)] {
                        add.push(bx(
                            n,
                            fm,
                            [u - 20.0, mv - 70.0, zf0 + 22.0],
                            [u + 20.0, mv - 25.0, zf1 - 2.0],
                        ));
                    }
                    add.push(bx(
                        "fastener",
                        "metal.brass",
                        [mid - 35.0, mv + 25.0, zo0],
                        [mid + 35.0, mv + 40.0, zo0 + 30.0],
                    ));
                    for (n, u) in [("lift-l", a + 120.0), ("lift-r", b - 120.0)] {
                        add.push(bx(
                            n,
                            "metal.brass",
                            [u - 20.0, lo + 30.0, zo0 - 18.0],
                            [u + 20.0, lo + 45.0, zo0 + 10.0],
                        ));
                    }
                }
                _ => {
                    // Casement: a fixed light and an opening sash split by a mullion.
                    add.push(bx(
                        "frame-mullion",
                        fm,
                        [mid - fw / 2.0, lo, w0],
                        [mid + fw / 2.0, hi, w1],
                    ));
                    sash(
                        &mut add,
                        "sash-fixed",
                        fm,
                        gl,
                        a,
                        mid - fw / 2.0,
                        lo,
                        hi,
                        zf0,
                        zf1,
                        pn,
                    );
                    sash(
                        &mut add,
                        "sash-open",
                        fm,
                        gl,
                        mid + fw / 2.0,
                        b,
                        lo,
                        hi,
                        zo0,
                        zo1,
                        pn,
                    );
                    handle_upright(
                        &mut add,
                        "handle",
                        mid + fw / 2.0 + 26.0,
                        (lo + hi) / 2.0,
                        zo0,
                    );
                }
            },
        }
        return Some((remove, add));
    }
    if !is_door {
        return None;
    }
    let leaves: Vec<&EPart> = engine
        .iter()
        .filter(|p| p.name == "leaf" || p.name == "leaf-left" || p.name == "leaf-right")
        .collect();
    if leaves.is_empty() {
        return None;
    }
    let colour = match options.get("colour").map(String::as_str) {
        Some("oak") => "front.oak",
        Some("grey") => "front.graphite",
        Some("navy") => "front.navy",
        Some("sage") => "front.sage",
        Some("black") => "metal.black",
        _ => "front.white-matt",
    };
    let gl = glass(options);
    match style {
        "sliding" | "pocket" | "bifold" => {
            // Not hinged: the engine's leaves and handles are replaced; "open" slides or folds it.
            for p in engine {
                if p.name.starts_with("leaf") {
                    remove.push(p.name.clone());
                }
            }
            let lining_r = find("lining-right")?;
            let lining_l = find("lining-left")?;
            let (s, e) = (lining_r.origin[0] + lining_r.size[0], lining_l.origin[0]);
            let head = find("lining-head")?;
            let top = head.origin[1];
            let w = e - s;
            let f = (open / 90.0).clamp(0.0, 1.0);
            match style {
                "sliding" => {
                    // A leaf hung on a rail across the room face, sliding along the wall.
                    let lw = w + 80.0;
                    let off = f * (lw - 40.0);
                    let (u0, u1) = (s - 40.0 + off, s - 40.0 + off + lw);
                    add.push(bx(
                        "leaf-slide",
                        colour,
                        [u0, 8.0, -62.0],
                        [u1, top + 30.0, -22.0],
                    ));
                    add.push(bx(
                        "rail",
                        "metal.black",
                        [s - 60.0, top + 40.0, -30.0],
                        [e + lw + 20.0, top + 75.0, -8.0],
                    ));
                    add.push(bx(
                        "leaf-pull",
                        "metal.black",
                        [u0 + 40.0, 950.0, -80.0],
                        [u0 + 60.0, 1250.0, -62.0],
                    ));
                }
                "pocket" => {
                    // A leaf inside the wall that slides into it (the wall must be thick enough).
                    let off = f * (w - 60.0);
                    let zc = (wall_t / 2.0).max(25.0);
                    add.push(bx(
                        "leaf-pocket",
                        colour,
                        [s + off, 8.0, zc - 20.0],
                        [e + off, top - 4.0, zc + 20.0],
                    ));
                    add.push(bx(
                        "leaf-pull",
                        "metal.chrome",
                        [s + off + 20.0, 980.0, zc - 22.0],
                        [s + off + 40.0, 1060.0, zc - 20.0],
                    ));
                }
                _ => {
                    // Bifold: two leaves folding against the hinge side as it opens.
                    let half = w / 2.0;
                    let ang = f * 80f64.to_radians();
                    let (c, sn) = (ang.cos(), ang.sin());
                    let p1 = [s + half * c, -half * sn];
                    let p2 = [p1[0] + half * c, 0.0];
                    for (n, a, b2) in [("leaf-fold-1", [s, 0.0], p1), ("leaf-fold-2", p1, p2)] {
                        let (dx, dz) = (b2[0] - a[0], b2[1] - a[1]);
                        let len = (dx * dx + dz * dz).sqrt().max(1.0);
                        let (nx, nz) = (-dz / len * 20.0, dx / len * 20.0);
                        let mut outline = vec![
                            [a[0] - nx, a[1] - nz],
                            [b2[0] - nx, b2[1] - nz],
                            [b2[0] + nx, b2[1] + nz],
                            [a[0] + nx, a[1] + nz],
                        ];
                        let area: f64 = (0..4)
                            .map(|i| {
                                outline[i][0] * outline[(i + 1) % 4][1]
                                    - outline[(i + 1) % 4][0] * outline[i][1]
                            })
                            .sum();
                        if area < 0.0 {
                            outline.reverse();
                        }
                        add.push(Part {
                            name: n.into(),
                            material: colour.into(),
                            shape: Shape::Extrude {
                                outline,
                                y0: 8.0,
                                y1: top - 4.0,
                                taper: 1.0,
                            },
                        });
                    }
                    add.push(bx(
                        "leaf-knob",
                        "metal.chrome",
                        [p2[0] - 30.0, 990.0, p2[1] - 40.0],
                        [p2[0] - 10.0, 1030.0, p2[1] - 20.0],
                    ));
                }
            }
        }
        _ => {
            for leaf in leaves {
                let (lw, lh, lt) = (leaf.size[0], leaf.size[1], leaf.size[2]);
                // Recolour the leaf (and its panel mouldings).
                for p in engine
                    .iter()
                    .filter(|p| p.name.starts_with(&leaf.name) && !p.name.contains("handle"))
                {
                    remove.push(p.name.clone());
                }
                let (za, zb) = if lt < 0.0 { (lt, 0.0) } else { (0.0, lt) };
                add.push(leaf_box(leaf, &leaf.name, colour, 0.0, lw, 0.0, lh, za, zb));
                let panelled = style.is_empty() || style == "external";
                if panelled && lw > 400.0 {
                    // Two raised panels on each face.
                    for (side, z0, z1) in [("room", za - 6.0, za), ("far", zb, zb + 6.0)] {
                        for (k, y0, y1) in [
                            (0, 200.0, lh * 0.42 - 20.0),
                            (1, lh * 0.42 + 110.0, lh - 110.0),
                        ] {
                            if style == "external" && k == 1 {
                                continue;
                            }
                            add.push(leaf_box(
                                leaf,
                                &format!("{}-panel{k}-{side}", leaf.name),
                                colour,
                                110.0,
                                lw - 110.0,
                                y0,
                                y1,
                                z0,
                                z1,
                            ));
                        }
                    }
                }
                let glass_from = match style {
                    "glazed" => Some(220.0),
                    "partGlazed" => Some(lh * 0.48),
                    "external" => Some(lh * 0.62),
                    _ => None,
                };
                if let Some(g0) = glass_from {
                    add.push(leaf_box(
                        leaf,
                        &format!("{}-glass", leaf.name),
                        gl,
                        120.0,
                        lw - 120.0,
                        g0,
                        lh - 140.0,
                        za - 1.5,
                        zb + 1.5,
                    ));
                }
            }
        }
    }
    Some((remove, add))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(name: &str, min: [f64; 3], max: [f64; 3]) -> EPart {
        EPart {
            name: name.into(),
            role: h3d_openings::PartRole::WindowFrame,
            material: "upvc.white".into(),
            size: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
            origin: min,
            yaw: 0.0,
        }
    }

    #[test]
    fn window_styles_replace_the_engine_frame_inside_its_opening() {
        let engine = vec![
            frame("frame-right", [1000.0, 900.0, 5.0], [1060.0, 1950.0, 75.0]),
            frame("frame-left", [2140.0, 900.0, 5.0], [2200.0, 1950.0, 75.0]),
            frame("glass-left", [1060.0, 960.0, 38.0], [2140.0, 1890.0, 42.0]),
        ];
        let mut opts = BTreeMap::new();
        opts.insert("panes".to_string(), "3x2".to_string());
        opts.insert("frame".to_string(), "anthracite".to_string());
        for (style, _) in WINDOW_STYLES {
            let (rm, add) = restyle("window", style, &opts, &engine, 100.0, 0.0).expect("styled");
            assert!(rm.contains(&"glass-left".to_string()));
            assert!(
                add.iter().any(|p| p.material.starts_with("glass.")),
                "{style}: no glass"
            );
            for p in &add {
                if let Shape::Box { min, max } = &p.shape {
                    assert!(
                        min[0] >= 999.0 && max[0] <= 2201.0 && min[1] >= 899.0 && max[1] <= 1951.0,
                        "{style}: {} outside the opening",
                        p.name
                    );
                }
            }
        }
        let (_, add) = restyle("window", "sash", &opts, &engine, 100.0, 0.0).expect("sash");
        assert!(
            add.iter().any(|p| p.name.starts_with("sash-upper"))
                && add.iter().any(|p| p.name.starts_with("horn"))
        );
        assert_eq!(
            add.iter()
                .filter(|p| p.name.starts_with("sash-lower-bar-v"))
                .count(),
            2,
            "three panes across"
        );
        assert!(
            restyle("window", "", &BTreeMap::new(), &engine, 100.0, 0.0).is_none(),
            "no style keeps the engine's"
        );
    }
}
