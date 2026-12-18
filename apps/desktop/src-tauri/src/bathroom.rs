//! More bathroom products: mirrors, mirror cabinets, bathroom wall and tall cabinets, heated
//! towel rails, radiators, accessories and bath screens. Each describes its options (with the
//! reasons a choice doesn't suit) through the shared option system, and draws a model from them.
//!
//! Wall-fixed products stand with their back on the wall (z = 0) and their front at z = depth;
//! `elevation_mm` is the height of their bottom edge above the floor.

use crate::furniture::{doors, gap_shadow, small_plinth};
use crate::options::{value, Builder, OptionGroup, ProductOptions};
use crate::products::{bx, carcass, rbx, Part, ProductConfig, Shape, DOOR_T};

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

fn ok() -> Option<String> {
    None
}

fn no(why: impl Into<String>) -> Option<String> {
    Some(why.into())
}

/// A metal or painted finish from the finish choice (shared names across products).
fn metal(key: &str) -> &'static str {
    match key {
        "white" | "appliance.white" => "appliance.white",
        "anthracite" | "metal.anthracite" => "metal.anthracite",
        "black" | "metal.black" => "metal.black",
        "brass" | "metal.brass" => "metal.brass",
        "steel" | "metal.brushed-steel" => "metal.brushed-steel",
        _ => "metal.chrome",
    }
}

/// The options each of these product types offers.
pub fn options(c: &ProductConfig) -> ProductOptions {
    let (w, h) = (c.width_mm, c.height_mm);
    let mut b = Builder::new(c);
    let mut components = Vec::new();
    match c.kind.as_str() {
        "mirror" => {
            let shape = b.group(
                "shape",
                "Shape",
                "Width and height set the size.",
                "rectangle",
                vec![
                    ("rectangle", "Rectangle", ok()),
                    ("rounded", "Rounded corners", ok()),
                    ("pill", "Pill", ok()),
                    ("round", "Round", if w != h { no(format!("A round mirror is as wide as it is tall (this one is {w} × {h} mm); choose Pill, or make the sizes equal")) } else { ok() }),
                ],
            );
            let frame = b.group(
                "frame",
                "Frame",
                "",
                "none",
                vec![
                    ("none", "No frame", ok()),
                    ("metal", "Thin metal", ok()),
                    ("oak", "Oak", ok()),
                ],
            );
            let light = b.group(
                "light",
                "Light",
                "A lit mirror needs a fused spur or a bathroom-rated circuit fitted by an electrician.",
                "none",
                vec![("none", "None", ok()), ("backlit", "Backlit glow", ok())],
            );
            components.push(format!(
                "{} mirror {w} × {h} mm{}{}",
                label(&b.groups, "shape"),
                if frame == "none" {
                    String::new()
                } else {
                    format!(", {} frame", label(&b.groups, "frame").to_lowercase())
                },
                if light == "backlit" {
                    ", backlit (needs electrics)"
                } else {
                    ""
                }
            ));
            let _ = shape;
        }
        "mirrorCabinet" => {
            let per = |n: i64| w / n;
            let fits = |n: i64| -> Option<String> {
                if per(n) > 650 {
                    no(format!(
                        "Each door would be {} mm wide; doors are made up to 650 mm",
                        per(n)
                    ))
                } else if per(n) < 200 {
                    no(format!(
                        "Each door would be only {} mm wide; doors are at least 200 mm",
                        per(n)
                    ))
                } else {
                    ok()
                }
            };
            let doors_n = b.group(
                "doors",
                "Mirror doors",
                "",
                if w <= 600 {
                    "1"
                } else if w <= 1000 {
                    "2"
                } else {
                    "3"
                },
                vec![
                    ("1", "1 door", fits(1)),
                    ("2", "2 doors", fits(2)),
                    ("3", "3 doors", fits(3)),
                ],
            );
            let light = b.group(
                "light",
                "Light",
                "Lights and shaver sockets need a bathroom-rated circuit fitted by an electrician.",
                "none",
                vec![
                    ("none", "None", ok()),
                    ("under", "Light underneath", ok()),
                    ("top", "Light on top", ok()),
                ],
            );
            components.push(format!(
                "Mirror cabinet {w} × {h} mm, {doors_n} mirror door{}{}",
                if doors_n == "1" { "" } else { "s" },
                if light == "none" {
                    ""
                } else {
                    ", with light (needs electrics)"
                }
            ));
        }
        "towelRail" => {
            b.group(
                "style",
                "Style",
                "",
                "straight",
                vec![
                    ("straight", "Straight ladder", ok()),
                    ("curved", "Curved ladder", ok()),
                ],
            );
            let finish = b.group(
                "finish",
                "Finish",
                "",
                "chrome",
                vec![
                    ("chrome", "Chrome", ok()),
                    ("white", "White", ok()),
                    ("anthracite", "Anthracite", ok()),
                    ("black", "Matt black", ok()),
                    ("brass", "Brushed brass", ok()),
                ],
            );
            let heat = b.group(
                "heating",
                "Heated by",
                "Electric rails need a fused spur; dual fuel works from the heating or on its own.",
                "central",
                vec![
                    ("central", "Central heating", ok()),
                    ("electric", "Electric", ok()),
                    ("dualFuel", "Dual fuel", ok()),
                ],
            );
            components.push(format!(
                "Heated towel rail {w} × {h} mm, {} {}, {}",
                label(&b.groups, "finish").to_lowercase(),
                label(&b.groups, "style").to_lowercase(),
                label(&b.groups, "heating").to_lowercase()
            ));
            if heat != "electric" {
                components
                    .push("Pair of radiator valves (angled or straight to suit the pipes)".into());
            }
            let _ = finish;
        }
        "radiator" => {
            let kind = b.group(
                "type",
                "Type",
                "Double panels give out more heat for the same size.",
                "double",
                vec![
                    ("single", "Single panel", ok()),
                    ("double", "Double panel", ok()),
                    (
                        "column",
                        "Column",
                        if h < 300 {
                            no("Column radiators start at 300 mm tall")
                        } else {
                            ok()
                        },
                    ),
                ],
            );
            b.group(
                "finish",
                "Finish",
                "",
                "white",
                vec![
                    ("white", "White", ok()),
                    ("anthracite", "Anthracite", ok()),
                    ("black", "Matt black", ok()),
                ],
            );
            components.push(format!(
                "{} radiator {w} × {h} mm, {}",
                label(&b.groups, "type"),
                label(&b.groups, "finish").to_lowercase()
            ));
            components.push("Thermostatic valve and lockshield valve".into());
            let _ = kind;
        }
        "accessory" => {
            let item = b.group(
                "item",
                "Accessory",
                "Width applies to towel bars and shelves.",
                "towelBar",
                vec![
                    (
                        "towelBar",
                        "Towel bar",
                        if w < 300 {
                            no("A towel bar needs at least 300 mm")
                        } else {
                            ok()
                        },
                    ),
                    ("towelRing", "Towel ring", ok()),
                    ("rollHolder", "Toilet roll holder", ok()),
                    ("robeHook", "Robe hook", ok()),
                    (
                        "glassShelf",
                        "Glass shelf",
                        if w < 250 {
                            no("A shelf needs at least 250 mm")
                        } else {
                            ok()
                        },
                    ),
                ],
            );
            components.push(format!(
                "{} in {}",
                label(&b.groups, "item"),
                finish_name(&c.handle_finish)
            ));
            let _ = item;
        }
        "bath" => {
            if c.style == "freestanding" {
                return ProductOptions::default();
            }
            let panels = b.group(
                "panels",
                "Bath panels",
                "Bath panels are usually bought separately; show the ones you'll fit.",
                "front",
                vec![
                    ("front", "Front panel", ok()),
                    ("frontEndLeft", "Front and end panel (left end)", ok()),
                    ("frontEndRight", "Front and end panel (right end)", ok()),
                    ("none", "No panels (boxed in or tiled)", ok()),
                ],
            );
            if panels != "none" {
                components.push(format!(
                    "{} (bought separately unless the bath comes with them)",
                    label(&b.groups, "panels")
                ));
            }
            // Not every bath comes with a shower: this is the shower chosen to fit over it.
            b.group(
                "bathShower",
                "Shower over the bath",
                "Taps and showers are usually bought separately; show the ones you'll fit.",
                "none",
                vec![
                    ("none", "No shower (bath only)", ok()),
                    (
                        "deckMixer",
                        "Bath shower mixer (handset on the taps)",
                        if c.tap == "none" || c.tap.is_empty() {
                            no("Choose bath taps first: the handset comes with a bath shower mixer")
                        } else {
                            ok()
                        },
                    ),
                    (
                        "riser",
                        "Thermostatic shower with riser and overhead head",
                        ok(),
                    ),
                ],
            );
            match value(&b.groups, "bathShower").as_str() {
                "deckMixer" => components.push("Bath shower mixer with handset and hose".into()),
                "riser" => components.push("Exposed thermostatic bar shower mixer, rigid riser rail, 200 mm overhead head and handset".into()),
                _ => {}
            }
            let screen = b.group(
                "screen",
                "Bath screen",
                "For a shower over the bath. The screen is fixed to the end wall.",
                "none",
                vec![
                    ("none", "None", ok()),
                    ("fixed", "Fixed screen", ok()),
                    ("hinged", "Hinged screen", ok()),
                ],
            );
            if screen != "none" {
                b.group(
                    "screenSide",
                    "Screen at the",
                    "The shower end of the bath.",
                    "left",
                    vec![("left", "Left end", ok()), ("right", "Right end", ok())],
                );
                b.group(
                    "glass",
                    "Glass",
                    "",
                    "clear",
                    vec![("clear", "Clear", ok()), ("frosted", "Frosted", ok())],
                );
                components.push(format!(
                    "{} bath screen, 1400 mm high, 6 mm {} glass",
                    label(&b.groups, "screen"),
                    label(&b.groups, "glass").to_lowercase()
                ));
            }
        }
        _ => {}
    }
    ProductOptions {
        groups: b.groups,
        components,
        walls: Vec::new(),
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

fn finish_name(key: &str) -> &'static str {
    match metal(key) {
        "metal.black" => "matt black",
        "metal.brass" => "brushed brass",
        "metal.brushed-steel" => "brushed nickel",
        "appliance.white" => "white",
        "metal.anthracite" => "anthracite",
        _ => "chrome",
    }
}

/// A flat shape on the wall (rectangle, rounded rectangle, pill or circle) from z0 to z1.
#[allow(clippy::too_many_arguments)]
fn wall_shape(
    out: &mut Vec<Part>,
    name: &str,
    mat: &str,
    shape: &str,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    z0: f64,
    z1: f64,
) {
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = match shape {
        "round" | "pill" => w.min(h) / 2.0,
        "rounded" => (w.min(h) * 0.12).min(80.0),
        _ => 0.0,
    };
    if r < 1.0 {
        out.push(rbx(
            name,
            mat,
            [x0, y0, z0],
            [x1, y1, z1],
            ((z1 - z0) / 2.0).min(2.0),
        ));
        return;
    }
    // A cross of two boxes with a disc at each corner (overlapping faces share one plane).
    if w - 2.0 * r > 0.5 {
        out.push(bx(
            &format!("{name}-mid"),
            mat,
            [x0 + r, y0, z0],
            [x1 - r, y1, z1],
        ));
    }
    if h - 2.0 * r > 0.5 {
        out.push(bx(
            &format!("{name}-band"),
            mat,
            [x0, y0 + r, z0],
            [x1, y1 - r, z1],
        ));
    }
    let mut corners = vec![
        [x0 + r, y0 + r],
        [x1 - r, y0 + r],
        [x0 + r, y1 - r],
        [x1 - r, y1 - r],
    ];
    corners.dedup_by(|a, b| (a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() < 0.5);
    for (i, p) in corners.iter().enumerate() {
        out.push(tube(
            &format!("{name}-corner{i}"),
            mat,
            [p[0], p[1], z0],
            [p[0], p[1], z1],
            r,
        ));
    }
}

pub fn mirror(c: &ProductConfig) -> Vec<Part> {
    let o = options(c);
    let g = &o.groups;
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let shape = value(g, "shape");
    let frame = value(g, "frame");
    let mut out = Vec::new();
    let glass_z = (d - 5.0).max(1.0);
    match frame.as_str() {
        "metal" | "oak" => {
            let fm = if frame == "oak" {
                "front.oak"
            } else {
                metal(&c.handle_finish)
            };
            let f = if frame == "oak" { 30.0 } else { 12.0 };
            wall_shape(
                &mut out,
                "frame",
                fm,
                &shape,
                0.0,
                e,
                w,
                e + h,
                0.0,
                d - 1.0,
            );
            wall_shape(
                &mut out,
                "mirror-glass",
                "glass.mirror",
                &shape,
                f,
                e + f,
                w - f,
                e + h - f,
                d - 6.0,
                d,
            );
        }
        _ => {
            wall_shape(
                &mut out,
                "backing",
                "shadow.gap",
                &shape,
                18.0,
                e + 18.0,
                w - 18.0,
                e + h - 18.0,
                0.0,
                glass_z,
            );
            wall_shape(
                &mut out,
                "mirror-glass",
                "glass.mirror",
                &shape,
                0.0,
                e,
                w,
                e + h,
                glass_z,
                d,
            );
        }
    }
    if value(g, "light") == "backlit" {
        wall_shape(
            &mut out,
            "backlight",
            "light.led",
            &shape,
            8.0,
            e + 8.0,
            w - 8.0,
            e + h - 8.0,
            2.0,
            glass_z - 1.0,
        );
    }
    out
}

pub fn mirror_cabinet(c: &ProductConfig) -> Vec<Part> {
    let o = options(c);
    let g = &o.groups;
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let body = if c.front.is_empty() {
        "front.white-matt"
    } else {
        c.front.as_str()
    };
    let mut out = Vec::new();
    let bd = d - 18.0;
    out.push(rbx(
        "cabinet-body",
        body,
        [0.0, e, 0.0],
        [w, e + h, bd],
        2.0,
    ));
    let n: u32 = value(g, "doors").parse().unwrap_or(1);
    let dw = w / n as f64;
    for i in 0..n {
        let (a, b) = (dw * i as f64 + 1.5, dw * (i + 1) as f64 - 1.5);
        out.push(rbx(
            &format!("door{i}"),
            body,
            [a, e + 1.5, bd],
            [b, e + h - 1.5, bd + 16.0],
            1.5,
        ));
        out.push(rbx(
            &format!("door{i}-mirror"),
            "glass.mirror",
            [a + 1.0, e + 2.5, bd + 16.0],
            [b - 1.0, e + h - 2.5, d],
            1.0,
        ));
    }
    out.push(bx(
        "door-gaps",
        "shadow.gap",
        [1.0, e + 1.0, bd - 1.0],
        [w - 1.0, e + h - 1.0, bd + 0.5],
    ));
    match value(g, "light").as_str() {
        "under" => out.push(bx(
            "underlight",
            "light.led",
            [20.0, e - 0.5, 20.0],
            [w - 20.0, e + 0.5, bd - 20.0],
        )),
        "top" => {
            out.push(rbx(
                "toplight-bar",
                body,
                [w * 0.2, e + h, bd - 30.0],
                [w * 0.8, e + h + 30.0, d + 40.0],
                6.0,
            ));
            out.push(bx(
                "toplight",
                "light.led",
                [w * 0.2 + 6.0, e + h - 0.4, d],
                [w * 0.8 - 6.0, e + h + 0.6, d + 36.0],
            ));
        }
        _ => {}
    }
    out
}

/// Bathroom wall cabinet (on the wall) or tall cabinet (on the floor), with doors and shelves.
pub fn bathroom_cabinet(c: &ProductConfig) -> Vec<Part> {
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let mut out = Vec::new();
    let bd = d - DOOR_T;
    if c.kind == "tallBathroomCabinet" {
        let foot = 70.0;
        carcass(&mut out, c, w, bd, foot, h, c.shelves.max(3));
        small_plinth(&mut out, c, w, bd, foot);
        gap_shadow(&mut out, 0.0, w, foot, h, bd);
        doors(
            &mut out,
            c,
            0.0,
            w,
            foot,
            h,
            bd,
            c.doors.clamp(1, 2),
            "door",
        );
    } else {
        let e = c.elevation_mm.max(0) as f64;
        carcass(&mut out, c, w, bd, e, e + h, c.shelves.max(1));
        gap_shadow(&mut out, 0.0, w, e, e + h, bd);
        doors(
            &mut out,
            c,
            0.0,
            w,
            e,
            e + h,
            bd,
            c.doors.clamp(1, 2),
            "door",
        );
    }
    out
}

pub fn towel_rail(c: &ProductConfig) -> Vec<Part> {
    let o = options(c);
    let g = &o.groups;
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let m = metal(&value(g, "finish"));
    let curved = value(g, "style") == "curved";
    let heat = value(g, "heating");
    let mut out = Vec::new();
    let z = (d - 30.0).max(16.0);
    let (xl, xr) = (16.0, w - 16.0);
    for (i, x) in [xl, xr].into_iter().enumerate() {
        out.push(tube(
            &format!("upright{i}"),
            m,
            [x, e, z],
            [x, e + h, z],
            15.0,
        ));
        out.push(cyl(
            &format!("upright{i}-cap"),
            m,
            [x, e + h - 2.0, z],
            14.0,
            6.0,
        ));
        for (j, y) in [e + 80.0, e + h - 80.0].into_iter().enumerate() {
            out.push(tube(
                &format!("bracket{i}{j}"),
                m,
                [x, y, 0.0],
                [x, y, z],
                8.0,
            ));
            out.push(tube(
                &format!("bracket{i}{j}-cover"),
                m,
                [x, y, 0.0],
                [x, y, 6.0],
                22.0,
            ));
        }
    }
    // Bars in groups, with a gap every five bars for hanging towels.
    let pitch = 52.0;
    let mut y = e + 40.0;
    let mut k = 0;
    while y < e + h - 30.0 {
        if k % 6 != 5 {
            if curved {
                let path = crate::products::bow([xl, y, z], [xr, y, z], [0.0, 0.0, 1.0], 28.0, 12);
                out.push(Part {
                    name: format!("bar{k}"),
                    material: m.into(),
                    shape: Shape::Sweep {
                        path,
                        radius: 11.0,
                        closed: false,
                    },
                });
            } else {
                out.push(tube(&format!("bar{k}"), m, [xl, y, z], [xr, y, z], 11.0));
            }
        }
        y += pitch;
        k += 1;
    }
    // Valves and pipes below (central heating and dual fuel); an element on electric rails.
    if heat != "electric" && e > 60.0 {
        for (i, x) in [xl, xr].into_iter().enumerate() {
            out.push(tube(
                &format!("valve{i}-tail"),
                "metal.chrome",
                [x, e, z],
                [x, e - 40.0, z],
                10.0,
            ));
            out.push(rbx(
                &format!("valve{i}"),
                "metal.chrome",
                [x - 16.0, e - 90.0, z - 16.0],
                [x + 16.0, e - 40.0, z + 16.0],
                6.0,
            ));
            out.push(tube(
                &format!("valve{i}-cap"),
                "metal.chrome",
                [x, e - 65.0, z + 16.0],
                [x, e - 65.0, z + 40.0],
                13.0,
            ));
            out.push(tube(
                &format!("pipe{i}"),
                "metal.chrome",
                [x, e - 90.0, z],
                [x, 0.0, z],
                7.5,
            ));
        }
    }
    if heat != "central" {
        let x = xr;
        out.push(rbx(
            "element-head",
            "appliance.white",
            [x - 22.0, e - 120.0, z - 22.0],
            [x + 22.0, e - 10.0, z + 22.0],
            8.0,
        ));
        out.push(tube(
            "element-cable",
            "appliance.white",
            [x, e - 100.0, z - 22.0],
            [x, e - 100.0, 0.0],
            3.5,
        ));
    }
    out
}

pub fn radiator(c: &ProductConfig) -> Vec<Part> {
    let o = options(c);
    let g = &o.groups;
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let m = metal(&value(g, "finish"));
    let kind = value(g, "type");
    let mut out = Vec::new();
    let front = d - 4.0;
    if kind == "column" {
        let pitch = 50.0;
        let n = ((w / pitch).floor() as usize).max(1);
        let gap = (w - n as f64 * pitch) / 2.0;
        for i in 0..n {
            let x0 = gap + pitch * i as f64 + 3.0;
            out.push(rbx(
                &format!("column{i}"),
                m,
                [x0, e + 40.0, 30.0],
                [x0 + pitch - 6.0, e + h - 40.0, front],
                20.0,
            ));
        }
        out.push(rbx(
            "header-top",
            m,
            [gap, e + h - 55.0, 40.0],
            [w - gap, e + h, front - 10.0],
            18.0,
        ));
        out.push(rbx(
            "header-bottom",
            m,
            [gap, e, 40.0],
            [w - gap, e + 55.0, front - 10.0],
            18.0,
        ));
    } else {
        // Panels with shallow vertical channels, and convector fins on top for double panels.
        let panels: Vec<f64> = if kind == "double" {
            vec![front - 20.0, 40.0]
        } else {
            vec![front - 20.0]
        };
        for (p, z0) in panels.iter().enumerate() {
            out.push(rbx(
                &format!("panel{p}"),
                m,
                [0.0, e, *z0],
                [w, e + h, z0 + 20.0],
                4.0,
            ));
        }
        // Raised vertical ribs of the same finish: the light picks them out, like a real panel.
        let pitch = 33.0;
        let n = ((w - 20.0) / pitch).floor() as usize;
        for i in 0..n {
            let x = 10.0 + pitch * (i as f64 + 0.5);
            out.push(rbx(
                &format!("rib{i}"),
                m,
                [x - 11.0, e + 22.0, front - 1.0],
                [x + 11.0, e + h - 22.0, front + 2.5],
                1.6,
            ));
        }
        if kind == "double" {
            out.push(bx(
                "grille",
                "shadow.gap",
                [12.0, e + h - 1.0, 62.0],
                [w - 12.0, e + h + 0.5, front - 22.0],
            ));
            out.push(rbx(
                "top-grille-frame",
                m,
                [0.0, e + h - 2.0, 40.0],
                [w, e + h + 2.0, front],
                1.0,
            ));
        }
        for (i, x) in [0.0, w - 12.0].into_iter().enumerate() {
            out.push(rbx(
                &format!("side-cover{i}"),
                m,
                [x, e, 40.0],
                [x + 12.0, e + h, front],
                3.0,
            ));
        }
    }
    // Brackets behind, a thermostatic valve on the left and a lockshield on the right.
    for (i, x) in [w * 0.15, w * 0.85].into_iter().enumerate() {
        out.push(bx(
            &format!("bracket{i}"),
            m,
            [x - 15.0, e + h * 0.6, 0.0],
            [x + 15.0, e + h * 0.6 + 60.0, 30.0],
        ));
    }
    if e > 70.0 {
        let z = d * 0.55;
        out.push(tube(
            "valve-tail-l",
            "metal.chrome",
            [25.0, e + 30.0, z],
            [-35.0, e + 30.0, z],
            10.0,
        ));
        out.push(rbx(
            "trv-body",
            "metal.chrome",
            [-55.0, e - 10.0, z - 16.0],
            [-25.0, e + 40.0, z + 16.0],
            6.0,
        ));
        out.push(cyl(
            "trv-head",
            "appliance.white",
            [-40.0, e + 40.0, z],
            24.0,
            80.0,
        ));
        out.push(tube(
            "pipe-l",
            "metal.chrome",
            [-40.0, e - 10.0, z],
            [-40.0, 0.0, z],
            7.5,
        ));
        out.push(tube(
            "valve-tail-r",
            "metal.chrome",
            [w - 25.0, e + 30.0, z],
            [w + 35.0, e + 30.0, z],
            10.0,
        ));
        out.push(rbx(
            "lockshield",
            "metal.chrome",
            [w + 25.0, e - 10.0, z - 16.0],
            [w + 55.0, e + 40.0, z + 16.0],
            6.0,
        ));
        out.push(cyl(
            "lockshield-cap",
            "appliance.white",
            [w + 40.0, e + 40.0, z],
            14.0,
            22.0,
        ));
        out.push(tube(
            "pipe-r",
            "metal.chrome",
            [w + 40.0, e - 10.0, z],
            [w + 40.0, 0.0, z],
            7.5,
        ));
    }
    out
}

pub fn accessory(c: &ProductConfig) -> Vec<Part> {
    let o = options(c);
    let g = &o.groups;
    let (w, d) = (c.width_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm.max(0) as f64;
    let m = metal(&c.handle_finish);
    let mut out = Vec::new();
    let cx = w / 2.0;
    let plate = |out: &mut Vec<Part>, name: &str, x: f64, y: f64| {
        out.push(tube(name, m, [x, y, 0.0], [x, y, 10.0], 24.0));
    };
    match value(g, "item").as_str() {
        "towelRing" => {
            plate(&mut out, "wall-plate", cx, e + 160.0);
            out.push(tube(
                "arm",
                m,
                [cx, e + 160.0, 10.0],
                [cx, e + 150.0, 60.0],
                7.0,
            ));
            let (r, n) = (85.0, 48);
            let centre = [cx, e + 90.0, 62.0];
            let path: Vec<[f64; 3]> = (0..n)
                .map(|i| {
                    let a = i as f64 / n as f64 * std::f64::consts::TAU;
                    [centre[0] + r * a.cos(), centre[1] + r * a.sin(), centre[2]]
                })
                .collect();
            out.push(Part {
                name: "ring".into(),
                material: m.into(),
                shape: Shape::Sweep {
                    path,
                    radius: 7.0,
                    closed: true,
                },
            });
        }
        "rollHolder" => {
            plate(&mut out, "wall-plate", cx - 60.0, e + 40.0);
            out.push(tube(
                "arm",
                m,
                [cx - 60.0, e + 40.0, 10.0],
                [cx - 60.0, e + 40.0, 70.0],
                8.0,
            ));
            out.push(tube(
                "spindle",
                m,
                [cx - 60.0, e + 40.0, 70.0],
                [cx + 70.0, e + 40.0, 70.0],
                7.0,
            ));
            out.push(tube(
                "paper-roll",
                "appliance.white",
                [cx - 50.0, e + 40.0, 70.0],
                [cx + 50.0, e + 40.0, 70.0],
                55.0,
            ));
        }
        "robeHook" => {
            plate(&mut out, "wall-plate", cx, e + 40.0);
            out.push(tube(
                "hook",
                m,
                [cx, e + 40.0, 10.0],
                [cx, e + 55.0, 55.0],
                9.0,
            ));
            out.push(tube(
                "hook-tip",
                m,
                [cx, e + 55.0, 55.0],
                [cx, e + 80.0, 62.0],
                9.0,
            ));
        }
        "glassShelf" => {
            for (i, x) in [30.0, w - 30.0].into_iter().enumerate() {
                out.push(rbx(
                    &format!("shelf-bracket{i}"),
                    m,
                    [x - 12.0, e, 0.0],
                    [x + 12.0, e + 30.0, d - 20.0],
                    4.0,
                ));
            }
            out.push(rbx(
                "shelf",
                "glass.clear",
                [0.0, e + 30.0, 5.0],
                [w, e + 38.0, d],
                3.0,
            ));
            out.push(tube(
                "rail",
                m,
                [20.0, e + 60.0, d - 10.0],
                [w - 20.0, e + 60.0, d - 10.0],
                5.0,
            ));
        }
        _ => {
            // Towel bar on two posts.
            for (i, x) in [30.0, w - 30.0].into_iter().enumerate() {
                plate(&mut out, &format!("wall-plate{i}"), x, e + 30.0);
                out.push(tube(
                    &format!("post{i}"),
                    m,
                    [x, e + 30.0, 10.0],
                    [x, e + 30.0, d.min(80.0) - 15.0],
                    9.0,
                ));
            }
            out.push(tube(
                "bar",
                m,
                [10.0, e + 30.0, d.min(80.0) - 15.0],
                [w - 10.0, e + 30.0, d.min(80.0) - 15.0],
                10.0,
            ));
        }
    }
    out
}

/// A glass bath screen standing on the bath rim at one end, fixed to the end wall.
pub fn bath_screen(c: &ProductConfig, out: &mut Vec<Part>) {
    let o = options(c);
    let g = &o.groups;
    let screen = value(g, "screen");
    if screen == "none" || screen.is_empty() {
        return;
    }
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let glass = format!("glass.{}", value(g, "glass"));
    let fm = metal(&c.handle_finish);
    let right = value(g, "screenSide") == "right";
    let sw = 800.0f64.min(w * 0.5);
    let z = d - 35.0;
    let (x0, x1) = if right { (w - sw, w - 2.0) } else { (2.0, sw) };
    let (y0, y1) = (h + 2.0, h + 1400.0);
    let mut parts = vec![rbx(
        "bath-screen",
        &glass,
        [x0 + if right { 0.0 } else { 26.0 }, y0, z - 3.0],
        [x1 - if right { 26.0 } else { 0.0 }, y1, z + 3.0],
        1.5,
    )];
    let wx = if right { w - 24.0 } else { 0.0 };
    parts.push(rbx(
        "screen-wall-channel",
        fm,
        [wx, y0, z - 10.0],
        [wx + 24.0, y1, z + 10.0],
        3.0,
    ));
    if screen == "hinged" {
        for (i, y) in [y0 + 250.0, y1 - 250.0].into_iter().enumerate() {
            let hx = if right { w - 30.0 } else { 30.0 };
            parts.push(rbx(
                &format!("screen-hinge{i}"),
                fm,
                [hx - 25.0, y - 30.0, z - 12.0],
                [hx + 25.0, y + 30.0, z + 12.0],
                5.0,
            ));
        }
    }
    out.extend(parts);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::{defaults, generate, part_mesh, validate};

    fn base(kind: &str) -> ProductConfig {
        defaults()
            .into_iter()
            .find(|c| c.kind == kind)
            .unwrap_or_else(|| panic!("{kind}"))
    }

    #[test]
    fn every_new_bathroom_product_builds_and_stays_in_its_box() {
        for kind in [
            "mirror",
            "mirrorCabinet",
            "bathroomWallCabinet",
            "tallBathroomCabinet",
            "towelRail",
            "radiator",
            "accessory",
        ] {
            let c = base(kind);
            validate(&c).unwrap_or_else(|e| panic!("{kind}: {e}"));
            let parts = generate(&c);
            assert!(parts.len() >= 2, "{kind}");
            let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
            let e = c.elevation_mm as f64;
            for p in &parts {
                let (pos, _, _, idx) = part_mesh(p);
                assert!(!pos.is_empty() && !idx.is_empty(), "{kind}: {}", p.name);
                for q in pos {
                    // Valves and pipes may run beside or below; nothing goes into the wall.
                    assert!(
                        q[2] > -0.5 && q[2] < d + 45.0,
                        "{kind} {} z {}",
                        p.name,
                        q[2]
                    );
                    assert!(
                        q[0] > -80.0 && q[0] < w + 80.0,
                        "{kind} {} x {}",
                        p.name,
                        q[0]
                    );
                    assert!(
                        q[1] > -0.5 && q[1] < e + h + 45.0,
                        "{kind} {} y {}",
                        p.name,
                        q[1]
                    );
                }
            }
        }
    }

    #[test]
    fn options_explain_what_doesnt_fit() {
        let mut m = base("mirror");
        m.width_mm = 600;
        m.height_mm = 800;
        m.options.insert("shape".into(), "round".into());
        let o = options(&m);
        let g = o.groups.iter().find(|g| g.key == "shape").expect("shape");
        assert_eq!(g.value, "rectangle");
        assert!(g.changed.contains("as wide as it is tall"), "{}", g.changed);
        m.height_mm = 600;
        assert_eq!(value(&options(&m).groups, "shape"), "round");

        let mut cab = base("mirrorCabinet");
        cab.width_mm = 1200;
        let o = options(&cab);
        let doors = o.groups.iter().find(|g| g.key == "doors").expect("doors");
        assert!(!doors.choices[0].available && doors.choices[0].reason.contains("650"));
        assert_eq!(doors.value, "3");
        assert_eq!(
            generate(&cab)
                .iter()
                .filter(|p| p.name.ends_with("-mirror"))
                .count(),
            3
        );

        let mut bath = base("bath");
        bath.options.insert("screen".into(), "hinged".into());
        assert!(generate(&bath).iter().any(|p| p.name == "bath-screen"));
        bath.style = "freestanding".into();
        assert!(!generate(&bath).iter().any(|p| p.name == "bath-screen"));
    }

    #[test]
    fn towel_rail_heating_changes_the_model() {
        let mut t = base("towelRail");
        let names = |c: &ProductConfig| generate(c).into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert!(names(&t).contains(&"valve0".to_string()));
        t.options.insert("heating".into(), "electric".into());
        let n = names(&t);
        assert!(n.contains(&"element-head".to_string()) && !n.contains(&"valve0".to_string()));
    }
}
