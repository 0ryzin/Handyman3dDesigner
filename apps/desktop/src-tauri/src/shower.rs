//! Shower assemblies. A shower tray is the start: it can carry a glass enclosure (fixed walk-in
//! panel, hinged, pivot, sliding, folding or double doors, corner entry, quadrant or offset
//! quadrant) and the shower itself (bar mixer and rail, rigid riser with an overhead head,
//! concealed valve with a wall arm, body jets, or an electric shower), all drawn as one product.
//!
//! These are generic parts drawn from typical UK sizes, not a particular retailer's enclosure.
//! Which choices suit which tray, and why, is decided here and shown to the person in plain words.

use crate::options::{value, Builder, OptionGroup, ProductOptions};
use crate::products::{bx, rbx, Part, ProductConfig, Shape};

/// Distance from the tray edge to the middle of the glass.
const INSET: f64 = 25.0;

fn tube(name: &str, material: &str, from: [f64; 3], to: [f64; 3], radius: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Tube { from, to, radius },
    }
}

fn cyl(name: &str, material: &str, base: [f64; 3], radius: f64, height: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Cylinder {
            base,
            radius,
            height,
        },
    }
}

fn quad(name: &str, material: &str, outline: Vec<[f64; 2]>, y0: f64, y1: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Extrude {
            outline,
            y0,
            y1,
            taper: 1.0,
        },
    }
}

fn is_quadrant(c: &ProductConfig) -> bool {
    c.style == "quadrant"
}

/// Radius of a quadrant tray's curved front (550 mm on a 900 mm tray).
fn quadrant_radius(c: &ProductConfig) -> f64 {
    ((c.width_mm.min(c.depth_mm) as f64) * 0.61).round()
}

/// Outline of the tray in plan, x across and z out from the back wall. A quadrant is drawn with
/// its square corner at the back left (walls at x = 0 and z = 0); `mirror_all` flips it for the right.
pub fn tray_outline(c: &ProductConfig) -> Vec<[f64; 2]> {
    let (w, d) = (c.width_mm as f64, c.depth_mm as f64);
    if is_quadrant(c) {
        let r = quadrant_radius(c);
        let seg = if crate::products::detail() >= 2 {
            32
        } else {
            18
        };
        let mut o = vec![[0.0, 0.0], [w, 0.0]];
        for i in 0..=seg {
            let a = i as f64 / seg as f64 * std::f64::consts::FRAC_PI_2;
            o.push([w - r + r * a.cos(), d - r + r * a.sin()]);
        }
        o.push([0.0, d]);
        o.dedup_by(|a, b| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01);
        o
    } else {
        let r = 10.0;
        let mut o = Vec::new();
        let n = 4;
        for (cx, cz, a0) in [
            (w - r, r, -90.0f64),
            (w - r, d - r, 0.0),
            (r, d - r, 90.0),
            (r, r, 180.0),
        ] {
            for i in 0..=n {
                let a = (a0 + 90.0 * i as f64 / n as f64).to_radians();
                o.push([cx + r * a.cos(), cz + r * a.sin()]);
            }
        }
        o
    }
}

/// Flips every part left to right within a product `w` wide.
pub fn mirror_all(parts: &mut [Part], w: f64) {
    let fx = |x: f64| w - x;
    for p in parts.iter_mut() {
        match &mut p.shape {
            Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => {
                let (a, b) = (fx(max[0]), fx(min[0]));
                min[0] = a;
                max[0] = b;
            }
            Shape::Cylinder { base, .. } => base[0] = fx(base[0]),
            Shape::Tube { from, to, .. } => {
                from[0] = fx(from[0]);
                to[0] = fx(to[0]);
            }
            Shape::Extrude { outline, .. } => outline.iter_mut().for_each(|q| q[0] = fx(q[0])),
            Shape::Panel { path, .. } => path.iter_mut().for_each(|q| q[0] = fx(q[0])),
            Shape::Sweep { path, .. } => path.iter_mut().for_each(|q| q[0] = fx(q[0])),
            Shape::Recess { outline, .. } => outline.iter_mut().for_each(|q| q[0] = fx(q[0])),
            Shape::Rim { outer, inner, .. } => {
                outer.iter_mut().for_each(|q| q[0] = fx(q[0]));
                inner.iter_mut().for_each(|q| q[0] = fx(q[0]));
            }
            Shape::Lathe { centre, .. } => centre[0] = fx(centre[0]),
        }
    }
}

fn ok() -> Option<String> {
    None
}

fn no(why: impl Into<String>) -> Option<String> {
    Some(why.into())
}

/// The options a shower tray offers, worked out in order (walls → enclosure → glass → shower).
pub fn options(c: &ProductConfig) -> ProductOptions {
    let (w, d) = (c.width_mm, c.depth_mm);
    let quadrant = is_quadrant(c);
    let mut b = Builder::new(c);
    let corner_only = if quadrant {
        no("A quadrant tray fits into a corner, with walls on two sides")
    } else {
        ok()
    };
    let walls = b.group(
        "walls",
        "Walls round the shower",
        "Where the tray sits decides which sides need glass.",
        if quadrant || w < 1100 {
            "corner"
        } else {
            "recess"
        },
        vec![
            ("recess", "Three walls (alcove)", corner_only.clone()),
            ("corner", "Two walls (corner)", ok()),
            ("back", "One wall", corner_only),
        ],
    );
    let side_label = if quadrant {
        "Square corner on the"
    } else if walls == "corner" {
        "Side wall on the"
    } else {
        "Way in at the"
    };
    let side = b.group(
        "side",
        side_label,
        "Seen from the front of the shower.",
        "left",
        vec![("left", "Left", ok()), ("right", "Right", ok())],
    );
    // Where the waste can be: only positions this tray really allows. A tray's waste is moulded in;
    // turning a rectangular tray round puts an end waste at the other end and a corner waste in the
    // opposite corner, and a square tray can go in any of four ways. A centre waste, a quadrant
    // tray's waste and a waste the retailer doesn't state stay where they are.
    let stated = c.waste.as_str();
    let square = w == d;
    let positions: Vec<(&str, &str)> = match stated {
        "end" if !quadrant => vec![("front", "End, at the front"), ("rear", "End, at the back")],
        "corner" if !quadrant && square => vec![
            ("frontRight", "Front right"),
            ("frontLeft", "Front left"),
            ("rearRight", "Back right"),
            ("rearLeft", "Back left"),
        ],
        "corner" if !quadrant => vec![("frontRight", "Front right"), ("rearLeft", "Back left")],
        _ => Vec::new(),
    };
    if !positions.is_empty() {
        let help = if stated == "end" {
            "The tray can be fitted either way round."
        } else if square {
            "A square tray can be turned to put its waste in any corner."
        } else {
            "Turning the tray round moves its corner waste to the opposite corner."
        };
        b.group(
            "wastePos",
            "Waste position",
            help,
            positions[0].0,
            positions.into_iter().map(|(v, l)| (v, l, ok())).collect(),
        );
    }

    // Enclosure types and what each needs.
    let rect_only = |what: &str| {
        if quadrant {
            no(format!("A quadrant tray has a curved front, so {what} won't fit; choose a quadrant enclosure"))
        } else {
            ok()
        }
    };
    let between = |lo: i64, hi: i64, what: &str| -> Option<String> {
        if quadrant {
            return rect_only(what);
        }
        if w < lo {
            no(format!(
                "{what} needs a tray at least {lo} mm wide (this one is {w} mm)"
            ))
        } else if w > hi {
            no(format!(
                "{what} is made up to {hi} mm wide (this tray is {w} mm)"
            ))
        } else {
            ok()
        }
    };
    let walk_in = if quadrant {
        rect_only("a walk-in panel")
    } else if walls == "back" {
        no("A walk-in panel has to be fixed to a side wall")
    } else if w < 1200 {
        no(format!("A walk-in needs a tray at least 1200 mm long, for the glass and a comfortable way in (this one is {w} mm)"))
    } else if d < 700 {
        no("A walk-in needs a tray at least 700 mm deep")
    } else {
        ok()
    };
    let corner_entry = if quadrant {
        rect_only("corner entry doors")
    } else if walls != "corner" {
        no("Corner entry doors meet at an open corner, so the tray must be in a corner (two walls)")
    } else if (w - d).abs() > 200 || w.min(d) < 760 {
        no("Corner entry needs a square or nearly square tray, at least 760 mm each way")
    } else {
        ok()
    };
    let quad_choice = if !quadrant {
        no("Needs a quadrant tray (this one is rectangular)")
    } else if w != d {
        no(format!(
            "This tray is offset ({w} × {d} mm), so it needs an offset quadrant enclosure"
        ))
    } else {
        ok()
    };
    let offset_choice = if !quadrant {
        no("Needs an offset quadrant tray (this one is rectangular)")
    } else if w == d {
        no("This tray is equal-sided, so a regular quadrant enclosure fits it")
    } else {
        ok()
    };
    let preferred = if quadrant {
        if w == d {
            "quadrant"
        } else {
            "offsetQuadrant"
        }
    } else if w >= 1000 {
        "sliding"
    } else {
        "hinged"
    };
    let enclosure = b.group(
        "enclosure",
        "Glass enclosure",
        "Doors are shown closed. Sizes follow the tray.",
        preferred,
        vec![
            ("none", "Tray only", ok()),
            ("walkIn", "Walk-in panel", walk_in),
            ("hinged", "Hinged door", between(700, 1700, "A hinged door")),
            ("pivot", "Pivot door", between(700, 1000, "A pivot door")),
            (
                "sliding",
                "Sliding door",
                between(1000, 1800, "A sliding door"),
            ),
            (
                "bifold",
                "Folding door",
                between(700, 1000, "A folding door"),
            ),
            (
                "twoDoors",
                "Double doors",
                between(900, 1800, "A pair of doors"),
            ),
            ("cornerEntry", "Corner entry", corner_entry),
            ("quadrant", "Quadrant", quad_choice),
            ("offsetQuadrant", "Offset quadrant", offset_choice),
        ],
    );

    let glassy = enclosure != "none";
    let sliding_kind = matches!(
        enclosure.as_str(),
        "sliding" | "quadrant" | "offsetQuadrant" | "cornerEntry"
    );
    if glassy {
        b.group(
            "glass",
            "Glass",
            "Frosted glass gives privacy; tinted glass is a smoky grey.",
            "clear",
            vec![
                ("clear", "Clear", ok()),
                ("frosted", "Frosted", ok()),
                ("tinted", "Tinted", ok()),
            ],
        );
        let frame = b.group(
            "frame",
            "Frame",
            "Frameless glass has only small fixings; framed glass has a metal edge all round.",
            "semiFrameless",
            vec![
                (
                    "frameless",
                    "Frameless",
                    if sliding_kind || enclosure == "bifold" { no("Sliding and folding doors run on a metal track, so they need at least a top rail") } else { ok() },
                ),
                ("semiFrameless", "Semi-frameless", ok()),
                ("framed", "Framed", ok()),
            ],
        );
        let thin_ok = if enclosure == "walkIn" {
            no("A walk-in panel stands with one free edge, so it's made in 8 mm glass or thicker")
        } else if frame == "frameless" {
            no("Frameless glass has no frame to stiffen it, so it needs 8 mm glass or thicker")
        } else {
            ok()
        };
        let thick_ok = if sliding_kind || enclosure == "bifold" {
            no("Sliding and folding doors are made in 6 or 8 mm glass")
        } else {
            ok()
        };
        b.group(
            "thickness",
            "Glass thickness",
            "Thicker glass feels sturdier and is heavier to fit.",
            "8",
            vec![
                ("6", "6 mm", thin_ok),
                ("8", "8 mm", ok()),
                ("10", "10 mm", thick_ok),
            ],
        );
        b.group(
            "glassHeight",
            "Glass height",
            "Measured from the top of the tray.",
            "1900",
            vec![
                ("1850", "1850 mm", ok()),
                ("1900", "1900 mm", ok()),
                ("1950", "1950 mm", ok()),
                ("2000", "2000 mm", ok()),
            ],
        );
    }

    let shower = b.group(
        "shower",
        "Shower",
        "The valve and heads go on a wall of the shower.",
        "mixerBar",
        vec![
            ("none", "None yet", ok()),
            ("mixerBar", "Bar mixer and rail", ok()),
            ("rigidRiser", "Rigid riser kit", ok()),
            ("concealed", "Concealed valve", ok()),
            ("electric", "Electric shower", ok()),
        ],
    );
    if shower != "none" {
        let handheld_only = matches!(shower.as_str(), "mixerBar" | "electric");
        let why_handheld = if shower == "electric" {
            "An electric shower feeds a handheld head on a rail; choose a concealed valve or rigid riser for an overhead head"
        } else {
            "A bar mixer on a slide rail has a handheld head only; choose the rigid riser kit for an overhead head"
        };
        let fixed = |extra: Option<String>| {
            if handheld_only {
                no(why_handheld)
            } else {
                extra
            }
        };
        let head = b.group(
            "head",
            "Overhead head",
            "A rainfall head needs good water pressure to feel generous.",
            if handheld_only { "none" } else { "rain200" },
            vec![
                ("none", "None", if shower == "rigidRiser" { no("A rigid riser kit always has an overhead head") } else { ok() }),
                ("standard", "Standard round", fixed(ok())),
                ("rain200", "Rainfall 200 mm", fixed(ok())),
                ("rain300", "Rainfall 300 mm", fixed(if w.min(d) < 800 { no("A 300 mm head needs a tray at least 800 mm each way, or it showers outside the tray") } else { ok() })),
            ],
        );
        b.group(
            "handheld",
            "Handheld head",
            "A handheld on a hose makes rinsing the shower easier.",
            "yes",
            vec![
                ("yes", "Yes", ok()),
                (
                    "no",
                    "No",
                    if handheld_only {
                        no("This kind of shower is a handheld head on a rail")
                    } else if head == "none" {
                        no("With no overhead head you need the handheld")
                    } else {
                        ok()
                    },
                ),
            ],
        );
        if shower == "concealed" {
            b.group(
                "bodyJets",
                "Body jets",
                "Body jets usually need a pump or an unvented hot water system.",
                "0",
                vec![
                    ("0", "None", ok()),
                    ("2", "2 jets", ok()),
                    ("4", "4 jets", ok()),
                ],
            );
        }
        let side_wall = if quadrant || walls != "back" {
            ok()
        } else {
            no("There's no side wall: the shower only has a back wall")
        };
        b.group(
            "controls",
            "Valve on the",
            "Put it where you can reach it without stepping under the water.",
            "back",
            vec![
                ("back", "Back wall", ok()),
                ("side", "Side wall", side_wall),
            ],
        );
    }
    let components = components(c, &b.groups);
    // Where the walls are, so the preview can show them faintly (plan lines, mm).
    let (wf, df) = (w as f64, d as f64);
    let mut wall_lines = vec![[0.0, 0.0, wf, 0.0]];
    let left = quadrant && side == "left"
        || !quadrant && (walls == "recess" || walls == "corner" && side == "left");
    let right = quadrant && side == "right"
        || !quadrant && (walls == "recess" || walls == "corner" && side == "right");
    if left {
        wall_lines.push([0.0, 0.0, 0.0, df]);
    }
    if right {
        wall_lines.push([wf, 0.0, wf, df]);
    }
    ProductOptions {
        groups: b.groups,
        components,
        walls: wall_lines,
    }
}

fn label(groups: &[OptionGroup], key: &str) -> String {
    groups
        .iter()
        .find(|g| g.key == key)
        .and_then(|g| g.choices.iter().find(|ch| ch.value == g.value))
        .map(|ch| ch.label.clone())
        .unwrap_or_default()
}

/// The assembly in plain words, for the item card and the quote.
fn components(c: &ProductConfig, g: &[OptionGroup]) -> Vec<String> {
    let mut out = Vec::new();
    let shape = if is_quadrant(c) {
        if c.width_mm == c.depth_mm {
            "Quadrant"
        } else {
            "Offset quadrant"
        }
    } else {
        "Rectangular"
    };
    out.push(format!(
        "{shape} shower tray {} × {} mm, waste {}",
        c.width_mm,
        c.depth_mm,
        if c.waste.is_empty() {
            "centre"
        } else {
            c.waste.as_str()
        }
    ));
    let enc = value(g, "enclosure");
    if enc != "none" {
        out.push(format!(
            "{} enclosure: {} glass, {} mm, {}, {} mm high",
            label(g, "enclosure"),
            label(g, "glass").to_lowercase(),
            value(g, "thickness"),
            label(g, "frame").to_lowercase(),
            value(g, "glassHeight")
        ));
        out.push(format!(
            "Frame and fittings in {}",
            finish_name(&c.handle_finish)
        ));
    }
    match value(g, "shower").as_str() {
        "none" | "" => {}
        s => {
            let mut line = label(g, "shower");
            let head = value(g, "head");
            if head != "none" && !head.is_empty() {
                line += &format!(", {} overhead head", label(g, "head").to_lowercase());
            }
            if value(g, "handheld") == "yes" {
                line += if s == "mixerBar" || s == "electric" {
                    ", handheld head on a slide rail with hose"
                } else {
                    ", handheld head with hose"
                };
            }
            let jets = value(g, "bodyJets");
            if !jets.is_empty() && jets != "0" {
                line += &format!(", {jets} body jets");
            }
            line += &format!(", on the {}", label(g, "controls").to_lowercase());
            out.push(line);
        }
    }
    out
}

fn finish_name(key: &str) -> &'static str {
    match finish(key) {
        "metal.black" => "matt black",
        "metal.brass" => "brushed brass",
        "metal.brushed-steel" => "brushed nickel",
        _ => "chrome",
    }
}

/// Frame and fittings finish (shares the product's handle-finish setting).
fn finish(key: &str) -> &'static str {
    match key {
        "metal.black" | "black" => "metal.black",
        "metal.brass" | "brass" => "metal.brass",
        "metal.brushed-steel" | "steel" => "metal.brushed-steel",
        _ => "metal.chrome",
    }
}

/// The tray plus everything chosen for it.
pub fn tray(c: &ProductConfig) -> Vec<Part> {
    let opts = options(c);
    let g = &opts.groups;
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let s = if c.sanitary.is_empty() {
        "sanitary.white"
    } else {
        c.sanitary.as_str()
    };
    let quadrant = is_quadrant(c);
    let right = value(g, "side") == "right";
    let mut out = Vec::new();

    // The tray: body, raised rim, a shallow standing area and the waste.
    let outline = tray_outline(c);
    let inner: Vec<[f64; 2]> = {
        let n = outline.len() as f64;
        let cx = outline.iter().map(|p| p[0]).sum::<f64>() / n;
        let cz = outline.iter().map(|p| p[1]).sum::<f64>() / n;
        outline
            .iter()
            .map(|p| [cx + (p[0] - cx) * 0.95, cz + (p[1] - cz) * 0.95])
            .collect()
    };
    out.push(quad("tray", s, outline.clone(), 0.0, h - 10.0));
    out.push(Part {
        name: "tray-rim".into(),
        material: s.into(),
        shape: Shape::Rim {
            outer: outline,
            inner: inner.clone(),
            y0: h - 10.0,
            y1: h,
        },
    });
    out.push(Part {
        name: "tray-surface".into(),
        material: "sanitary.bowl".into(),
        shape: Shape::Recess {
            outline: inner,
            y_top: h + 0.2,
            profile: vec![(4.0, 0.98), (8.0, 0.96)],
        },
    });
    let pos = value(g, "wastePos");
    let (wx, wz) = match c.waste.as_str() {
        "corner" if quadrant => (w.min(d) * 0.26, w.min(d) * 0.26),
        "end" if pos == "rear" => (w / 2.0, 110.0),
        "end" => (w / 2.0, d - 110.0),
        "corner" => match pos.as_str() {
            "frontLeft" => (120.0, d - 120.0),
            "rearRight" => (w - 120.0, 120.0),
            "rearLeft" => (120.0, 120.0),
            _ => (w - 120.0, d - 120.0),
        },
        _ if quadrant => (w * 0.42, d * 0.42),
        _ => (w / 2.0, d / 2.0),
    };
    // The waste: a chrome flange in a shallow dished seat, the dark drain opening, and a slotted
    // cover standing just proud of it.
    let ws = h - 9.5;
    out.push(Part {
        name: "waste-seat".into(),
        material: "sanitary.bowl".into(),
        shape: Shape::Lathe {
            centre: [wx, wz],
            profile: vec![(70.0, h + 0.25), (58.0, h - 3.0), (48.0, ws + 0.3)],
        },
    });
    out.push(Part {
        name: "waste".into(),
        material: "metal.chrome".into(),
        shape: Shape::Lathe {
            centre: [wx, wz],
            profile: vec![
                (36.0, ws),
                (48.0, ws),
                (48.0, ws + 1.0),
                (46.0, ws + 1.8),
                (38.0, ws + 1.8),
            ],
        },
    });
    out.push(cyl(
        "waste-opening",
        "shadow.gap",
        [wx, ws - 0.6, wz],
        37.0,
        0.4,
    ));
    out.push(Part {
        name: "waste-cover".into(),
        material: "metal.chrome".into(),
        shape: Shape::Lathe {
            centre: [wx, wz],
            profile: vec![
                (0.0, ws + 0.6),
                (33.0, ws + 0.6),
                (34.0, ws + 1.4),
                (32.0, ws + 2.2),
                (0.0, ws + 2.6),
            ],
        },
    });
    for k in 0..5 {
        let z = wz - 20.0 + k as f64 * 10.0;
        let half = (33.0_f64.powi(2) - (z - wz).powi(2)).max(0.0).sqrt() - 7.0;
        out.push(bx(
            &format!("waste-slot{k}"),
            "shadow.gap",
            [wx - half, ws + 2.62, z - 1.6],
            [wx + half, ws + 2.8, z + 1.6],
        ));
    }
    if quadrant && right {
        mirror_all(&mut out, w);
    }

    let mut kit = Vec::new();
    enclosure(c, g, &mut kit);
    hardware(c, g, &mut kit);
    if quadrant && right {
        mirror_all(&mut kit, w);
    }
    out.extend(kit);
    out
}

/// Glass panels, doors, rails, hinges and handles. Quadrants are drawn for a left-hand corner.
fn enclosure(c: &ProductConfig, g: &[OptionGroup], out: &mut Vec<Part>) {
    let enc = value(g, "enclosure");
    if enc == "none" || enc.is_empty() {
        return;
    }
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let glass = format!("glass.{}", value(g, "glass"));
    let t: f64 = value(g, "thickness").parse().unwrap_or(8.0);
    let y0 = h;
    let y1 = h + value(g, "glassHeight").parse::<f64>().unwrap_or(1900.0);
    let fm = finish(&c.handle_finish);
    let frame = value(g, "frame");
    let framed = frame == "framed";
    let semi = frame == "semiFrameless";
    let walls = value(g, "walls");
    let side = value(g, "side");
    let gap = 4.0;

    // A straight glass panel along x (at z = zc) or along z (at x = xc).
    let px = |out: &mut Vec<Part>, name: &str, x0: f64, x1: f64, zc: f64| {
        out.push(rbx(
            name,
            &glass,
            [x0, y0 + 6.0, zc - t / 2.0],
            [x1, y1, zc + t / 2.0],
            1.5,
        ));
        if framed {
            out.push(rbx(
                &format!("{name}-frame-top"),
                fm,
                [x0, y1 - 18.0, zc - t / 2.0 - 6.0],
                [x1, y1 + 4.0, zc + t / 2.0 + 6.0],
                2.0,
            ));
            out.push(rbx(
                &format!("{name}-frame-bottom"),
                fm,
                [x0, y0, zc - t / 2.0 - 6.0],
                [x1, y0 + 18.0, zc + t / 2.0 + 6.0],
                2.0,
            ));
            out.push(rbx(
                &format!("{name}-frame-l"),
                fm,
                [x0, y0, zc - t / 2.0 - 6.0],
                [x0 + 18.0, y1 + 4.0, zc + t / 2.0 + 6.0],
                2.0,
            ));
            out.push(rbx(
                &format!("{name}-frame-r"),
                fm,
                [x1 - 18.0, y0, zc - t / 2.0 - 6.0],
                [x1, y1 + 4.0, zc + t / 2.0 + 6.0],
                2.0,
            ));
        }
    };
    let pz = |out: &mut Vec<Part>, name: &str, z0: f64, z1: f64, xc: f64| {
        out.push(rbx(
            name,
            &glass,
            [xc - t / 2.0, y0 + 6.0, z0],
            [xc + t / 2.0, y1, z1],
            1.5,
        ));
        if framed {
            out.push(rbx(
                &format!("{name}-frame-top"),
                fm,
                [xc - t / 2.0 - 6.0, y1 - 18.0, z0],
                [xc + t / 2.0 + 6.0, y1 + 4.0, z1],
                2.0,
            ));
            out.push(rbx(
                &format!("{name}-frame-bottom"),
                fm,
                [xc - t / 2.0 - 6.0, y0, z0],
                [xc + t / 2.0 + 6.0, y0 + 18.0, z1],
                2.0,
            ));
            out.push(rbx(
                &format!("{name}-frame-f"),
                fm,
                [xc - t / 2.0 - 6.0, y0, z1 - 18.0],
                [xc + t / 2.0 + 6.0, y1 + 4.0, z1],
                2.0,
            ));
        }
    };
    // Where glass meets a wall: a slim channel (framed / semi-frameless) or two small clamps.
    // The wall channel is a U-section: a web screwed to the wall and two lips either side of the
    // glass, so the glass edge shows sitting in it.
    let wall_fix_x = |out: &mut Vec<Part>, name: &str, x: f64, zc: f64, at_low_x: bool| {
        if framed || semi {
            let (a, b) = if at_low_x {
                (x, x + 24.0)
            } else {
                (x - 24.0, x)
            };
            let (wa, wb) = if at_low_x { (x, x + 3.0) } else { (x - 3.0, x) };
            out.push(rbx(
                name,
                fm,
                [wa, y0, zc - t / 2.0 - 5.0],
                [wb, y1 + 2.0, zc + t / 2.0 + 5.0],
                0.8,
            ));
            out.push(rbx(
                &format!("{name}-lip0"),
                fm,
                [a, y0, zc - t / 2.0 - 5.0],
                [b, y1 + 2.0, zc - t / 2.0 - 1.0],
                1.2,
            ));
            out.push(rbx(
                &format!("{name}-lip1"),
                fm,
                [a, y0, zc + t / 2.0 + 1.0],
                [b, y1 + 2.0, zc + t / 2.0 + 5.0],
                1.2,
            ));
        } else {
            let (a, b) = if at_low_x {
                (x, x + 40.0)
            } else {
                (x - 40.0, x)
            };
            for (i, y) in [y0 + 300.0, y1 - 300.0].into_iter().enumerate() {
                out.push(rbx(
                    &format!("{name}-clamp{i}"),
                    fm,
                    [a, y - 25.0, zc - t / 2.0 - 8.0],
                    [b, y + 25.0, zc + t / 2.0 + 8.0],
                    4.0,
                ));
            }
        }
    };
    let wall_fix_z = |out: &mut Vec<Part>, name: &str, xc: f64| {
        if framed || semi {
            out.push(rbx(
                name,
                fm,
                [xc - t / 2.0 - 5.0, y0, 0.0],
                [xc + t / 2.0 + 5.0, y1 + 2.0, 3.0],
                0.8,
            ));
            out.push(rbx(
                &format!("{name}-lip0"),
                fm,
                [xc - t / 2.0 - 5.0, y0, 0.0],
                [xc - t / 2.0 - 1.0, y1 + 2.0, 24.0],
                1.2,
            ));
            out.push(rbx(
                &format!("{name}-lip1"),
                fm,
                [xc + t / 2.0 + 1.0, y0, 0.0],
                [xc + t / 2.0 + 5.0, y1 + 2.0, 24.0],
                1.2,
            ));
        } else {
            for (i, y) in [y0 + 300.0, y1 - 300.0].into_iter().enumerate() {
                out.push(rbx(
                    &format!("{name}-clamp{i}"),
                    fm,
                    [xc - t / 2.0 - 8.0, y - 25.0, 0.0],
                    [xc + t / 2.0 + 8.0, y + 25.0, 40.0],
                    4.0,
                ));
            }
        }
    };
    // A vertical bar handle through the glass at x, on the front run (zc).
    let handle_x = |out: &mut Vec<Part>, name: &str, x: f64, zc: f64| {
        let (lo, hi) = (950.0, 1250.0);
        for (k, s) in [(0, 1.0), (1, -1.0)] {
            let z = zc + s * (t / 2.0 + 30.0);
            out.push(tube(
                &format!("{name}-bar{k}"),
                fm,
                [x, lo, z],
                [x, hi, z],
                9.0,
            ));
            out.push(tube(
                &format!("{name}-post{k}a"),
                fm,
                [x, lo + 20.0, zc],
                [x, lo + 20.0, z],
                6.0,
            ));
            out.push(tube(
                &format!("{name}-post{k}b"),
                fm,
                [x, hi - 20.0, zc],
                [x, hi - 20.0, z],
                6.0,
            ));
        }
    };
    // Glass hinges: a plate either side of the glass, screwed through it, and the round knuckle
    // the door turns on, on the joint line.
    let hinges_x = |out: &mut Vec<Part>, name: &str, x: f64, zc: f64| {
        for (i, y) in [y0 + 280.0, y1 - 280.0].into_iter().enumerate() {
            out.push(rbx(
                &format!("{name}-hinge{i}"),
                fm,
                [x - 32.0, y - 30.0, zc + t / 2.0],
                [x + 32.0, y + 30.0, zc + t / 2.0 + 7.0],
                4.0,
            ));
            out.push(rbx(
                &format!("{name}-hinge{i}-back"),
                fm,
                [x - 32.0, y - 30.0, zc - t / 2.0 - 7.0],
                [x + 32.0, y + 30.0, zc - t / 2.0],
                4.0,
            ));
            out.push(Part {
                name: format!("{name}-hinge{i}-knuckle"),
                material: fm.into(),
                shape: Shape::Lathe {
                    centre: [x, zc],
                    profile: vec![
                        (0.0, y - 34.0),
                        (8.0, y - 34.0),
                        (10.5, y - 31.0),
                        (10.5, y + 31.0),
                        (8.0, y + 34.0),
                        (0.0, y + 34.0),
                    ],
                },
            });
            for (k, dx) in [(0, -18.0), (1, 18.0)] {
                out.push(Part {
                    name: format!("{name}-hinge{i}-screw{k}"),
                    material: fm.into(),
                    shape: Shape::Tube {
                        from: [x + dx, y, zc + t / 2.0 + 7.0],
                        to: [x + dx, y, zc + t / 2.0 + 8.2],
                        radius: 4.0,
                    },
                });
            }
        }
    };

    if enc == "quadrant" || enc == "offsetQuadrant" {
        let r = quadrant_radius(c);
        let (cx, cz) = (w - r, d - r);
        let rc = r - INSET;
        // Straight fixed panels along the open straight edges.
        if d - r > 60.0 {
            pz(out, "side-panel", INSET, cz, w - INSET);
            wall_fix_z(out, "side-wall-channel", w - INSET);
        }
        if w - r > 60.0 {
            px(out, "front-panel", INSET, cx, d - INSET);
            wall_fix_x(out, "front-wall-channel", 0.0, d - INSET, true);
        }
        let seg = if crate::products::detail() >= 2 {
            28
        } else {
            14
        };
        // One smooth curved panel per piece of glass or rail.
        let arc = |out: &mut Vec<Part>,
                   name: &str,
                   mat: &str,
                   rad: f64,
                   th: f64,
                   a0: f64,
                   a1: f64,
                   ya: f64,
                   yb: f64| {
            let path: Vec<[f64; 2]> = (0..=seg)
                .map(|i| a0 + (a1 - a0) * i as f64 / seg as f64)
                .map(|a| [cx + rad * a.cos(), cz + rad * a.sin()])
                .collect();
            out.push(Part {
                name: name.into(),
                material: mat.into(),
                shape: Shape::Panel {
                    path,
                    thickness: th,
                    y0: ya,
                    y1: yb,
                },
            });
        };
        let deg = |x: f64| x.to_radians();
        // As fitted on real quadrant enclosures: a fixed curved panel at each wall end on the outer
        // track and two curved sliding doors on the inner track, meeting in the middle and
        // overlapping the fixed panels, with a handle on each door's meeting edge.
        let rd = rc - t - 10.0;
        arc(
            out,
            "fixed-a",
            &glass,
            rc,
            t,
            deg(0.0),
            deg(27.0),
            y0 + 6.0,
            y1 - 4.0,
        );
        arc(
            out,
            "fixed-b",
            &glass,
            rc,
            t,
            deg(63.0),
            deg(90.0),
            y0 + 6.0,
            y1 - 4.0,
        );
        arc(
            out,
            "door-a",
            &glass,
            rd,
            t,
            deg(21.0),
            deg(46.0),
            y0 + 6.0,
            y1 - 4.0,
        );
        arc(
            out,
            "door-b",
            &glass,
            rd,
            t,
            deg(44.0),
            deg(69.0),
            y0 + 6.0,
            y1 - 4.0,
        );
        arc(
            out,
            "top-rail",
            fm,
            rc - t / 2.0 - 5.0,
            2.0 * t + 24.0,
            0.0,
            deg(90.0),
            y1 - 6.0,
            y1 + 26.0,
        );
        arc(
            out,
            "bottom-guide",
            fm,
            rc - t / 2.0 - 5.0,
            2.0 * t + 18.0,
            0.0,
            deg(90.0),
            y0,
            y0 + 14.0,
        );
        // The rails carry on, straight, over the straight panels of an offset or long-sided
        // quadrant, to a bracket on each wall, so no rail stops short in mid-air.
        let (rr, rw) = (rc - t / 2.0 - 5.0, t + 12.0);
        let xs = cx + rr;
        let zf = cz + rr;
        if cz > 30.0 {
            out.push(rbx(
                "top-rail-side",
                fm,
                [xs - rw, y1 - 6.0, 0.0],
                [xs + rw, y1 + 26.0, cz],
                3.0,
            ));
            out.push(rbx(
                "bottom-guide-side",
                fm,
                [xs - rw + 3.0, y0, 0.0],
                [xs + rw - 3.0, y0 + 14.0, cz],
                2.0,
            ));
        }
        if cx > 30.0 {
            out.push(rbx(
                "top-rail-front",
                fm,
                [0.0, y1 - 6.0, zf - rw],
                [cx, y1 + 26.0, zf + rw],
                3.0,
            ));
            out.push(rbx(
                "bottom-guide-front",
                fm,
                [0.0, y0, zf - rw + 3.0],
                [cx, y0 + 14.0, zf + rw - 3.0],
                2.0,
            ));
        }
        out.push(rbx(
            "top-rail-wall-bracket-side",
            fm,
            [xs - rw - 4.0, y1 - 14.0, 0.0],
            [xs + rw + 4.0, y1 + 34.0, 10.0],
            3.0,
        ));
        out.push(rbx(
            "top-rail-wall-bracket-front",
            fm,
            [0.0, y1 - 14.0, zf - rw - 4.0],
            [10.0, y1 + 34.0, zf + rw + 4.0],
            3.0,
        ));
        if framed {
            for (n, a) in [("post-a", 0.0), ("post-b", 90.0)] {
                arc(
                    out,
                    n,
                    fm,
                    rc - t / 2.0 - 5.0,
                    2.0 * t + 24.0,
                    deg(a - 2.0),
                    deg(a + 2.0),
                    y0,
                    y1 + 26.0,
                );
            }
        }
        // Rollers on the doors under the top rail.
        for (i, a) in [24.0f64, 41.0, 49.0, 66.0].into_iter().enumerate() {
            let (x, z) = (cx + (rd + t) * deg(a).cos(), cz + (rd + t) * deg(a).sin());
            out.push(cyl(
                &format!("roller{i}"),
                fm,
                [x, y1 - 50.0, z],
                14.0,
                10.0,
            ));
        }
        // Upright handles on the outside of each door, just short of where they meet.
        for (n, a) in [("handle-a", 42.5f64), ("handle-b", 47.5)] {
            let ro = rd + t / 2.0 + 30.0;
            let (x, z) = (cx + ro * deg(a).cos(), cz + ro * deg(a).sin());
            let (xi, zi) = (
                cx + (rd + t / 2.0) * deg(a).cos(),
                cz + (rd + t / 2.0) * deg(a).sin(),
            );
            out.push(tube(
                &format!("{n}-bar"),
                fm,
                [x, 960.0, z],
                [x, 1240.0, z],
                9.0,
            ));
            out.push(tube(
                &format!("{n}-post-lo"),
                fm,
                [xi, 980.0, zi],
                [x, 980.0, z],
                6.0,
            ));
            out.push(tube(
                &format!("{n}-post-hi"),
                fm,
                [xi, 1220.0, zi],
                [x, 1220.0, z],
                6.0,
            ));
        }
        return;
    }

    // Rectangular trays: which sides are open, and where the way in is.
    let wall_left = walls == "recess" || (walls == "corner" && side == "left");
    let wall_right = walls == "recess" || (walls == "corner" && side == "right");
    // In a corner the way in is at the open end; otherwise the person chose it.
    let door_left = if walls == "corner" {
        side == "right"
    } else {
        side == "left"
    };
    let zc = d - INSET;
    let walk = enc == "walkIn";
    // Side panels on open sides (none for a walk-in, which is open at one end by design).
    let corner_entry = enc == "cornerEntry";
    if !walk && !corner_entry {
        if !wall_left {
            pz(out, "side-panel-l", 0.0, zc - t / 2.0 - gap, INSET);
            wall_fix_z(out, "side-wall-channel-l", INSET);
        }
        if !wall_right {
            pz(out, "side-panel-r", 0.0, zc - t / 2.0 - gap, w - INSET);
            wall_fix_z(out, "side-wall-channel-r", w - INSET);
        }
    }
    // Where a side panel meets the front: a corner post (framed and semi-frameless enclosures) or
    // two 90° glass clamps (frameless), so the panels are joined rather than just touching.
    if !walk && !corner_entry {
        for (k, open, x) in [("l", !wall_left, INSET), ("r", !wall_right, w - INSET)] {
            if !open {
                continue;
            }
            if framed || semi {
                out.push(rbx(
                    &format!("corner-post-{k}"),
                    fm,
                    [x - t / 2.0 - 6.0, y0, zc - t / 2.0 - 6.0],
                    [x + t / 2.0 + 6.0, y1 + 2.0, zc + t / 2.0 + 6.0],
                    2.5,
                ));
            } else {
                for (i, y) in [y0 + 300.0, y1 - 300.0].into_iter().enumerate() {
                    out.push(rbx(
                        &format!("corner-clamp-{k}{i}"),
                        fm,
                        [x - t / 2.0 - 9.0, y - 26.0, zc - t / 2.0 - 9.0],
                        [x + t / 2.0 + 9.0, y + 26.0, zc + t / 2.0 + 9.0],
                        4.0,
                    ));
                }
            }
        }
    }
    let a = if wall_left { 0.0 } else { INSET - t / 2.0 };
    let b = if wall_right { w } else { w - INSET + t / 2.0 };
    // A walk-in panel is fixed only at its own end; the way in stays open.
    if wall_left && !(walk && door_left) {
        wall_fix_x(out, "front-wall-channel-l", 0.0, zc, true);
    }
    if wall_right && !(walk && !door_left) {
        wall_fix_x(out, "front-wall-channel-r", w, zc, false);
    }
    let fa = if wall_left { a + 22.0 } else { a };
    let fb = if wall_right { b - 22.0 } else { b };
    let len = fb - fa;
    match enc.as_str() {
        "walkIn" => {
            // A fixed panel from the wall end, open at the other end, braced to the back wall.
            let pl = (len - 500.0).clamp(700.0, 1200.0);
            let (x0, x1, free) = if door_left {
                (fb - pl, fb, fb - pl)
            } else {
                (fa, fa + pl, fa + pl)
            };
            px(out, "walk-in-panel", x0, x1, zc);
            let ys = y1 - 30.0;
            out.push(tube(
                "stabiliser-bar",
                fm,
                [free + if door_left { 40.0 } else { -40.0 }, ys, zc],
                [free + if door_left { 40.0 } else { -40.0 }, ys, 0.0],
                9.0,
            ));
            out.push(rbx(
                "stabiliser-wall-plate",
                fm,
                [free + if door_left { 15.0 } else { -65.0 }, ys - 25.0, 0.0],
                [free + if door_left { 65.0 } else { -15.0 }, ys + 25.0, 8.0],
                3.0,
            ));
        }
        "hinged" | "pivot" => {
            let dw = if len <= 1000.0 { len } else { 800.0 };
            let (dx0, dx1) = if door_left {
                (fa, fa + dw)
            } else {
                (fb - dw, fb)
            };
            if len > 1000.0 {
                let (p0, p1) = if door_left {
                    (dx1 + gap, fb)
                } else {
                    (fa, dx0 - gap)
                };
                px(out, "inline-panel", p0, p1, zc);
            }
            px(out, "door", dx0 + gap, dx1 - gap, zc);
            let (hinge_x, handle) = if door_left {
                (dx0 + 30.0, dx1 - 70.0)
            } else {
                (dx1 - 30.0, dx0 + 70.0)
            };
            if enc == "hinged" {
                hinges_x(out, "door", hinge_x, zc);
            } else {
                let px_ = if door_left {
                    dx0 + dw * 0.2
                } else {
                    dx1 - dw * 0.2
                };
                out.push(cyl("pivot-bottom", fm, [px_, y0, zc], 14.0, 14.0));
                out.push(cyl("pivot-top", fm, [px_, y1 - 10.0, zc], 14.0, 14.0));
            }
            handle_x(out, "door-handle", handle, zc);
        }
        "sliding" => {
            // Fixed panel on the inner track, sliding door on the outer track, overlapping 80 mm.
            let half = len / 2.0 + 40.0;
            let (f0, f1, s0, s1) = if door_left {
                (fb - half, fb, fa, fa + half)
            } else {
                (fa, fa + half, fb - half, fb)
            };
            px(out, "fixed-panel", f0, f1, zc - t - 8.0);
            px(out, "sliding-door", s0, s1, zc);
            // The top rail runs the full width: from wall to wall in an alcove, or onto the corner
            // post over a side panel, with an end cap at each end.
            let (ra, rb) = (
                if wall_left {
                    0.0
                } else {
                    INSET - t / 2.0 - 6.0
                },
                if wall_right {
                    w
                } else {
                    w - INSET + t / 2.0 + 6.0
                },
            );
            out.push(rbx(
                "top-rail",
                fm,
                [ra, y1 - 4.0, zc - 1.5 * t - 18.0],
                [rb, y1 + 30.0, zc + t / 2.0 + 10.0],
                3.0,
            ));
            out.push(rbx(
                "bottom-guide",
                fm,
                [fa, y0, zc - 1.5 * t - 14.0],
                [fb, y0 + 10.0, zc + t / 2.0 + 6.0],
                2.0,
            ));
            for (k, x) in [("l", ra), ("r", rb)] {
                let (x0, x1) = if k == "l" { (x, x + 8.0) } else { (x - 8.0, x) };
                out.push(rbx(
                    &format!("top-rail-end-{k}"),
                    fm,
                    [x0, y1 - 8.0, zc - 1.5 * t - 22.0],
                    [x1, y1 + 34.0, zc + t / 2.0 + 14.0],
                    2.5,
                ));
            }
            for (i, x) in [s0 + 120.0, s1 - 120.0].into_iter().enumerate() {
                out.push(tube(
                    &format!("roller{i}"),
                    fm,
                    [x, y1 - 40.0, zc + t / 2.0],
                    [x, y1 - 40.0, zc + t / 2.0 + 14.0],
                    18.0,
                ));
            }
            let hx = if door_left { s0 + 90.0 } else { s1 - 90.0 };
            handle_x(out, "door-handle", hx, zc);
        }
        "bifold" => {
            let leaf = len / 2.0;
            px(out, "leaf-1", fa + gap, fa + leaf - gap, zc);
            px(out, "leaf-2", fa + leaf + gap, fb - gap, zc);
            out.push(rbx(
                "fold-hinge-strip",
                fm,
                [fa + leaf - 8.0, y0 + 40.0, zc - t / 2.0 - 4.0],
                [fa + leaf + 8.0, y1 - 40.0, zc + t / 2.0 + 4.0],
                3.0,
            ));
            let (ra, rb) = (
                if wall_left {
                    0.0
                } else {
                    INSET - t / 2.0 - 6.0
                },
                if wall_right {
                    w
                } else {
                    w - INSET + t / 2.0 + 6.0
                },
            );
            out.push(rbx(
                "top-track",
                fm,
                [ra, y1 - 2.0, zc - t / 2.0 - 10.0],
                [rb, y1 + 24.0, zc + t / 2.0 + 10.0],
                3.0,
            ));
            let (hinge_x, handle) = if door_left {
                (fb - 30.0, fa + 70.0)
            } else {
                (fa + 30.0, fb - 70.0)
            };
            hinges_x(out, "leaf", hinge_x, zc);
            handle_x(out, "leaf-handle", handle, zc);
        }
        "twoDoors" => {
            let mid = (fa + fb) / 2.0;
            px(out, "door-l", fa + gap, mid - gap, zc);
            px(out, "door-r", mid + gap, fb - gap, zc);
            hinges_x(out, "door-l", fa + 30.0, zc);
            hinges_x(out, "door-r", fb - 30.0, zc);
            handle_x(out, "door-l-handle", mid - 60.0, zc);
            handle_x(out, "door-r-handle", mid + 60.0, zc);
        }
        "cornerEntry" => {
            // Front and side each have a fixed panel at the wall and a sliding door at the open corner.
            let corner_right = side == "left"; // wall on the left → open corner at the front right
            let ox = if corner_right { w - INSET } else { INSET };
            let run = (ox - if corner_right { fa } else { fb }).abs();
            let half = run / 2.0 + 40.0;
            let (f0, f1, s0, s1) = if corner_right {
                (fa, fa + half, ox - half, ox)
            } else {
                (ox + half, fb, ox, ox + half)
            };
            let (f0, f1) = (f0.min(f1), f0.max(f1));
            let (s0, s1) = (s0.min(s1), s0.max(s1));
            px(out, "front-fixed", f0, f1, zc - t - 8.0);
            px(out, "front-door", s0, s1, zc);
            let zrun = zc;
            let zhalf = zrun / 2.0 + 40.0;
            pz(
                out,
                "side-fixed",
                0.0,
                zhalf,
                if corner_right {
                    ox + t + 8.0
                } else {
                    ox - t - 8.0
                },
            );
            pz(out, "side-door", zrun - zhalf, zrun, ox);
            wall_fix_z(out, "side-wall-channel", ox);
            out.push(rbx(
                "front-top-rail",
                fm,
                [f0.min(s0), y1 - 4.0, zc - 1.5 * t - 18.0],
                [f1.max(s1), y1 + 30.0, zc + t / 2.0 + 10.0],
                3.0,
            ));
            let (rx0, rx1) = if corner_right {
                (ox - t / 2.0 - 10.0, ox + 1.5 * t + 18.0)
            } else {
                (ox - 1.5 * t - 18.0, ox + t / 2.0 + 10.0)
            };
            out.push(rbx(
                "side-top-rail",
                fm,
                [rx0, y1 - 4.0, 0.0],
                [rx1, y1 + 30.0, zc],
                3.0,
            ));
            handle_x(
                out,
                "front-door-handle",
                if corner_right { s1 - 90.0 } else { s0 + 90.0 },
                zc,
            );
            let hz = zrun - 90.0;
            for (k, s) in [(0, 1.0), (1, -1.0)] {
                let x = ox + s * (t / 2.0 + 30.0);
                out.push(tube(
                    &format!("side-door-handle-bar{k}"),
                    fm,
                    [x, 950.0, hz],
                    [x, 1250.0, hz],
                    9.0,
                ));
            }
        }
        _ => {}
    }
}

/// Valve, rails, heads and jets on the chosen wall. Quadrants are drawn for a left-hand corner.
fn hardware(c: &ProductConfig, g: &[OptionGroup], out: &mut Vec<Part>) {
    let shower = value(g, "shower");
    if shower == "none" || shower.is_empty() {
        return;
    }
    let (w, d) = (c.width_mm as f64, c.depth_mm as f64);
    let quadrant = is_quadrant(c);
    let walls = value(g, "walls");
    let side = value(g, "side");
    let on_side = value(g, "controls") == "side";
    let fm = finish(&c.handle_finish);
    // Which wall, and where along it. u runs along the wall, v out from it.
    let side_is_left =
        quadrant || (walls == "corner" && side == "left") || (walls == "recess" && side == "right");
    let (u0, run) = if on_side {
        (if quadrant { d * 0.38 } else { d / 2.0 }, d)
    } else if quadrant {
        (w * 0.36, w)
    } else {
        (w / 2.0, w)
    };
    let at = |u: f64, y: f64, v: f64| -> [f64; 3] {
        if !on_side {
            [u, y, v]
        } else if side_is_left {
            [v, y, u]
        } else {
            [w - v, y, u]
        }
    };
    let bxw =
        |name: &str, mat: &str, u: (f64, f64), y: (f64, f64), v: (f64, f64), r: f64| -> Part {
            let (a, b) = (at(u.0, y.0, v.0), at(u.1, y.1, v.1));
            rbx(
                name,
                mat,
                [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
                [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
                r,
            )
        };
    let head = value(g, "head");
    let handheld = value(g, "handheld") == "yes";
    let valve_y = 1100.0;
    let rail_u = (u0 + 260.0).min(run - 120.0);

    // A bar mixer: a chrome bar on two wall legs with a control at each end.
    let bar_mixer = |out: &mut Vec<Part>| {
        out.push(tube(
            "bar-mixer",
            fm,
            at(u0 - 170.0, valve_y, 60.0),
            at(u0 + 170.0, valve_y, 60.0),
            28.0,
        ));
        out.push(tube(
            "mixer-control-l",
            fm,
            at(u0 - 220.0, valve_y, 60.0),
            at(u0 - 170.0, valve_y, 60.0),
            31.0,
        ));
        out.push(tube(
            "mixer-control-r",
            fm,
            at(u0 + 170.0, valve_y, 60.0),
            at(u0 + 220.0, valve_y, 60.0),
            31.0,
        ));
        for (i, u) in [u0 - 150.0, u0 + 150.0].into_iter().enumerate() {
            out.push(tube(
                &format!("mixer-leg{i}"),
                fm,
                at(u, valve_y, 0.0),
                at(u, valve_y, 40.0),
                13.0,
            ));
            out.push(tube(
                &format!("mixer-wall-cover{i}"),
                fm,
                at(u, valve_y, 0.0),
                at(u, valve_y, 8.0),
                26.0,
            ));
        }
    };
    // A slide rail with a handheld head resting in its holder, and a hose down to the outlet.
    let rail_and_handset = |out: &mut Vec<Part>, from: [f64; 3]| {
        out.push(tube(
            "slide-rail",
            fm,
            at(rail_u, 1150.0, 42.0),
            at(rail_u, 1900.0, 42.0),
            11.0,
        ));
        for (i, y) in [1150.0, 1900.0].into_iter().enumerate() {
            out.push(tube(
                &format!("rail-bracket{i}"),
                fm,
                at(rail_u, y, 0.0),
                at(rail_u, y, 42.0),
                12.0,
            ));
        }
        out.push(bxw(
            "handset-holder",
            fm,
            (rail_u - 22.0, rail_u + 22.0),
            (1640.0, 1700.0),
            (30.0, 75.0),
            8.0,
        ));
        let (f0, f1) = (at(rail_u, 0.0, 0.0), at(rail_u, 0.0, 1.0));
        crate::fittings::handset(
            out,
            "handset",
            fm,
            at(rail_u, 1500.0, 70.0),
            [f1[0] - f0[0], f1[2] - f0[2]],
        );
        // The hose hangs in a loop from the outlet up to the handset.
        let low = at(rail_u, 1560.0, 70.0);
        let mid = at((rail_u + u0) / 2.0, from[1].min(low[1]) - 260.0, 110.0);
        let path: Vec<[f64; 3]> = (0..=16)
            .map(|i| {
                let t = i as f64 / 16.0;
                let (a, b) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t));
                let c2 = t * t;
                [
                    a * from[0] + b * mid[0] + c2 * low[0],
                    a * from[1] + b * mid[1] + c2 * low[1],
                    a * from[2] + b * mid[2] + c2 * low[2],
                ]
            })
            .collect();
        out.push(Part {
            name: "hose".into(),
            material: fm.into(),
            shape: Shape::Sweep {
                path,
                radius: 7.0,
                closed: false,
            },
        });
    };
    // A wall arm with a round head facing down.
    let arm_head = |out: &mut Vec<Part>, u: f64| {
        let (y, len) = (2050.0, if head == "rain300" { 420.0 } else { 360.0 });
        out.push(tube("shower-arm", fm, at(u, y, 0.0), at(u, y, len), 11.0));
        out.push(tube(
            "arm-wall-cover",
            fm,
            at(u, y, 0.0),
            at(u, y, 8.0),
            28.0,
        ));
        let radius = match head.as_str() {
            "rain300" => 150.0,
            "rain200" => 100.0,
            _ => 55.0,
        };
        let p = at(u, y - 14.0, len);
        crate::fittings::overhead_head(out, "overhead-head", fm, p, radius);
    };

    match shower.as_str() {
        "mixerBar" => {
            bar_mixer(out);
            rail_and_handset(out, at(u0, valve_y - 28.0, 60.0));
        }
        "rigidRiser" => {
            bar_mixer(out);
            out.push(tube(
                "riser-pipe",
                fm,
                at(u0, valve_y + 28.0, 60.0),
                at(u0, 2050.0, 60.0),
                11.0,
            ));
            out.push(tube(
                "riser-bracket",
                fm,
                at(u0, 1750.0, 0.0),
                at(u0, 1750.0, 60.0),
                10.0,
            ));
            let len = if head == "rain300" { 380.0 } else { 320.0 };
            out.push(tube(
                "riser-arm",
                fm,
                at(u0, 2050.0, 60.0),
                at(u0, 2050.0, len),
                10.0,
            ));
            let radius = match head.as_str() {
                "rain300" => 150.0,
                "rain200" => 100.0,
                _ => 55.0,
            };
            let p = at(u0, 2036.0, len);
            crate::fittings::overhead_head(out, "overhead-head", fm, p, radius);
            if handheld {
                // A sliding holder on the riser, the handset in it and the hose looping down to
                // the mixer's lower outlet.
                out.push(bxw(
                    "handset-holder",
                    fm,
                    (u0 - 20.0, u0 + 20.0),
                    (1430.0, 1480.0),
                    (44.0, 92.0),
                    8.0,
                ));
                let (f0, f1) = (at(u0, 0.0, 0.0), at(u0, 0.0, 1.0));
                crate::fittings::handset(
                    out,
                    "handset",
                    fm,
                    at(u0 + 30.0, 1330.0, 100.0),
                    [f1[0] - f0[0], f1[2] - f0[2]],
                );
                crate::fittings::hose(
                    out,
                    "hose",
                    fm,
                    at(u0, valve_y - 28.0, 60.0),
                    at(u0 + 30.0, 1330.0, 100.0),
                    220.0,
                );
            }
        }
        "concealed" => {
            // Only the plate and controls show; the valve body is in the wall.
            out.push(bxw(
                "valve-plate",
                fm,
                (u0 - 90.0, u0 + 90.0),
                (valve_y - 120.0, valve_y + 120.0),
                (0.0, 10.0),
                6.0,
            ));
            out.push(tube(
                "valve-control-temp",
                fm,
                at(u0, valve_y + 50.0, 10.0),
                at(u0, valve_y + 50.0, 60.0),
                26.0,
            ));
            out.push(tube(
                "valve-control-flow",
                fm,
                at(u0, valve_y - 55.0, 10.0),
                at(u0, valve_y - 55.0, 55.0),
                22.0,
            ));
            if head != "none" {
                arm_head(out, u0);
            }
            if handheld {
                out.push(tube(
                    "wall-outlet",
                    fm,
                    at(rail_u, 1000.0, 0.0),
                    at(rail_u, 1000.0, 45.0),
                    18.0,
                ));
                rail_and_handset(out, at(rail_u, 1000.0, 45.0));
            }
            let jets: u32 = value(g, "bodyJets").parse().unwrap_or(0);
            let spots: Vec<(f64, f64)> = match jets {
                2 => vec![(u0 - 240.0, 1150.0), (u0 - 240.0, 900.0)],
                4 => vec![
                    (u0 - 240.0, 1250.0),
                    (u0 - 240.0, 950.0),
                    (u0 + 240.0, 1250.0),
                    (u0 + 240.0, 950.0),
                ],
                _ => vec![],
            };
            for (i, (u, y)) in spots.into_iter().enumerate() {
                out.push(tube(
                    &format!("body-jet{i}"),
                    fm,
                    at(u, y, 0.0),
                    at(u, y, 18.0),
                    24.0,
                ));
            }
        }
        "electric" => {
            out.push(bxw(
                "electric-unit",
                "appliance.white",
                (u0 - 110.0, u0 + 110.0),
                (1150.0, 1480.0),
                (0.0, 95.0),
                18.0,
            ));
            out.push(tube(
                "electric-dial",
                fm,
                at(u0, 1360.0, 95.0),
                at(u0, 1360.0, 112.0),
                36.0,
            ));
            out.push(bxw(
                "electric-buttons",
                "shadow.gap",
                (u0 - 60.0, u0 + 60.0),
                (1230.0, 1270.0),
                (95.0, 99.0),
                4.0,
            ));
            rail_and_handset(out, at(u0, 1150.0, 60.0));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::{defaults, part_mesh};

    fn tray(w: i64, d: i64, style: &str) -> ProductConfig {
        let mut c = defaults()
            .into_iter()
            .find(|c| c.kind == "showerTray")
            .expect("tray");
        c.width_mm = w;
        c.depth_mm = d;
        c.style = style.into();
        c
    }

    fn group<'a>(o: &'a ProductOptions, key: &str) -> &'a OptionGroup {
        o.groups.iter().find(|g| g.key == key).expect(key)
    }

    #[test]
    fn enclosure_choices_follow_the_tray_shape() {
        let o = options(&tray(900, 900, "quadrant"));
        let e = group(&o, "enclosure");
        assert_eq!(e.value, "quadrant");
        let avail: Vec<&str> = e
            .choices
            .iter()
            .filter(|c| c.available)
            .map(|c| c.value.as_str())
            .collect();
        assert_eq!(avail, vec!["none", "quadrant"]);
        assert!(e
            .choices
            .iter()
            .find(|c| c.value == "sliding")
            .expect("s")
            .reason
            .contains("curved"));
        assert_eq!(group(&o, "walls").value, "corner");

        let o = options(&tray(1200, 800, "quadrant"));
        assert_eq!(group(&o, "enclosure").value, "offsetQuadrant");

        let o = options(&tray(1700, 800, ""));
        let e = group(&o, "enclosure");
        assert_eq!(e.value, "sliding");
        for v in ["walkIn", "hinged", "sliding", "twoDoors"] {
            assert!(
                e.choices.iter().find(|c| c.value == v).expect(v).available,
                "{v}"
            );
        }
        for v in [
            "pivot",
            "bifold",
            "quadrant",
            "offsetQuadrant",
            "cornerEntry",
        ] {
            let ch = e.choices.iter().find(|c| c.value == v).expect(v);
            assert!(!ch.available && !ch.reason.is_empty(), "{v}");
        }
        let o = options(&tray(800, 800, ""));
        let e = group(&o, "enclosure");
        assert_eq!(e.value, "hinged");
        assert!(
            e.choices
                .iter()
                .find(|c| c.value == "cornerEntry")
                .expect("c")
                .available
        );
        assert!(e
            .choices
            .iter()
            .find(|c| c.value == "walkIn")
            .expect("w")
            .reason
            .contains("1200"));
    }

    #[test]
    fn unsuitable_choices_fall_back_with_a_plain_reason() {
        let mut c = tray(800, 800, "");
        c.options.insert("enclosure".into(), "sliding".into());
        let o = options(&c);
        let e = group(&o, "enclosure");
        assert_eq!(e.value, "hinged");
        assert!(
            e.changed.contains("Sliding door") && e.changed.contains("1000"),
            "{}",
            e.changed
        );
        // Sliding doors need a top rail and thin glass.
        let mut c = tray(1400, 800, "");
        c.options.insert("frame".into(), "frameless".into());
        c.options.insert("thickness".into(), "10".into());
        let o = options(&c);
        assert_eq!(group(&o, "frame").value, "semiFrameless");
        assert_eq!(group(&o, "thickness").value, "8");
        // Walk-in panels need 8 mm glass or thicker.
        let mut c = tray(1400, 900, "");
        c.options.insert("enclosure".into(), "walkIn".into());
        c.options.insert("thickness".into(), "6".into());
        let o = options(&c);
        assert_eq!(group(&o, "enclosure").value, "walkIn");
        assert_eq!(group(&o, "thickness").value, "8");
        // A bar mixer has a handheld only.
        let mut c = tray(900, 900, "");
        c.options.insert("head".into(), "rain300".into());
        let o = options(&c);
        assert_eq!(group(&o, "head").value, "none");
        assert!(
            !group(&o, "handheld")
                .choices
                .iter()
                .find(|x| x.value == "no")
                .expect("no")
                .available
        );
    }

    #[test]
    fn every_enclosure_and_shower_builds_inside_its_footprint() {
        let cases = [
            (900, 900, "quadrant", "quadrant"),
            (1200, 800, "quadrant", "offsetQuadrant"),
            (1400, 900, "", "walkIn"),
            (900, 900, "", "hinged"),
            (900, 900, "", "pivot"),
            (1400, 800, "", "sliding"),
            (900, 900, "", "bifold"),
            (1200, 900, "", "twoDoors"),
            (900, 900, "", "cornerEntry"),
            (1200, 900, "", "hinged"),
        ];
        for (w, d, style, enc) in cases {
            for walls in ["recess", "corner", "back"] {
                for side in ["left", "right"] {
                    for shower in ["mixerBar", "rigidRiser", "concealed", "electric"] {
                        let mut c = tray(w, d, style);
                        c.options.insert("enclosure".into(), enc.into());
                        c.options.insert("walls".into(), walls.into());
                        c.options.insert("side".into(), side.into());
                        c.options.insert("shower".into(), shower.into());
                        c.options.insert("bodyJets".into(), "4".into());
                        c.options.insert("controls".into(), "side".into());
                        let parts = super::tray(&c);
                        let o = options(&c);
                        let used = group(&o, "enclosure").value.clone();
                        // Choices that suit should be kept.
                        let suits = !(enc == "cornerEntry" && walls != "corner")
                            && !(enc == "walkIn" && walls == "back");
                        if suits {
                            assert_eq!(used, enc, "{w}x{d} {walls} {side}");
                        }
                        assert!(parts.iter().any(|p| p.name.starts_with("tray")));
                        if used != "none" {
                            assert!(
                                parts.iter().any(|p| p.material.starts_with("glass.")),
                                "{enc} glass"
                            );
                        }
                        for p in &parts {
                            let (pos, _, _, idx) = part_mesh(p);
                            assert!(!pos.is_empty() && !idx.is_empty(), "{} has no mesh", p.name);
                            for q in pos {
                                assert!(
                                    q[0] > -30.0
                                        && q[0] < w as f64 + 30.0
                                        && q[2] > -1.0
                                        && q[2] < d as f64 + 30.0,
                                    "{enc} {walls} {side} {shower}: {} at {q:?}",
                                    p.name
                                );
                                assert!(
                                    q[1] >= -0.1 && q[1] < 2200.0,
                                    "{}: height {}",
                                    p.name,
                                    q[1]
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_components_list_describes_the_assembly() {
        let mut c = tray(1400, 900, "");
        c.options.insert("enclosure".into(), "walkIn".into());
        c.options.insert("shower".into(), "concealed".into());
        c.options.insert("head".into(), "rain300".into());
        c.options.insert("bodyJets".into(), "2".into());
        let o = options(&c);
        let all = o.components.join(" | ");
        assert!(all.contains("Rectangular shower tray 1400 × 900"), "{all}");
        assert!(
            all.contains("Walk-in panel enclosure: clear glass, 8 mm"),
            "{all}"
        );
        assert!(all.contains("Concealed valve, rainfall 300 mm overhead head, handheld head with hose, 2 body jets, on the back wall"), "{all}");
    }
}
