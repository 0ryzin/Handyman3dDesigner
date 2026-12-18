//! Kitchen sinks as products of their own, placed on a worktop (the worktop under them gets a
//! cut-out, see `kitchen.rs`). Each mounting is built the way it is fitted:
//!
//! * **inset** (drop-in): a steel deck and rim resting on the worktop, overlapping its cut-out;
//! * **flush**: the same deck set into a rebate so it sits level with the worktop;
//! * **undermount**: bowls fixed under a solid worktop, whose polished cut edge shows round them;
//!   the tap stands on the worktop behind.
//!
//! The width and depth are the sink's own (from the product); the height is the bowl's depth.

use crate::furniture::rounded_rect;
use crate::options::{value, Builder, OptionGroup, ProductOptions};
use crate::products::{bx, rbx, Part, ProductConfig, Shape, WORKTOP_T};

fn ok() -> Option<String> {
    None
}
fn no(why: impl Into<String>) -> Option<String> {
    Some(why.into())
}

/// The sink's choices: drainer side, bowls and tap, limited to what the product allows (its facts
/// `drainerSides` and `bowlCount`, when the retailer states them) and to what its size allows.
pub fn options(c: &ProductConfig) -> ProductOptions {
    let mut b = Builder::new(c);
    let w = c.width_mm;
    let under = c.style == "undermount";
    let sides = c
        .options
        .get("drainerSides")
        .map(String::as_str)
        .unwrap_or("");
    let fixed_bowls = c.options.get("bowlCount").map(String::as_str).unwrap_or("");
    let side_ok = |s: &str| -> Option<String> {
        if under {
            return if s == "none" {
                ok()
            } else {
                no("An undermount sink has no steel drainer")
            };
        }
        match sides {
            "" => ok(),
            "both" if s == "none" => {
                no("This sink comes with a drainer (it can go on either side)")
            }
            "both" => ok(),
            "none" if s != "none" => no("This sink has no drainer"),
            "left" | "right" if s != sides => no(format!("This sink's drainer is on the {sides}")),
            _ => ok(),
        }
    };
    let drainer = b.group(
        "drainer",
        "Drainer",
        "Which side the drainer is on, as you face the sink.",
        "right",
        vec![
            ("right", "On the right", side_ok("right")),
            ("left", "On the left", side_ok("left")),
            ("none", "No drainer", side_ok("none")),
        ],
    );
    let zone = if drainer == "none" {
        w as f64
    } else {
        w as f64 - (w as f64 * 0.42).round()
    };
    let bowls_ok = |n: &str, need: f64| -> Option<String> {
        if !fixed_bowls.is_empty() && fixed_bowls != n {
            return no(format!(
                "This sink has {} bowl{}",
                fixed_bowls,
                if fixed_bowls == "1" { "" } else { "s" }
            ));
        }
        if zone < need {
            return no(format!(
                "There's only {} mm for bowls; this needs {} mm",
                zone.round(),
                need
            ));
        }
        ok()
    };
    b.group(
        "bowls",
        "Bowls",
        "",
        "1",
        vec![
            ("1", "One bowl", bowls_ok("1", 300.0)),
            ("1.5", "One and a half bowls", bowls_ok("1.5", 560.0)),
            ("2", "Two bowls", bowls_ok("2", 700.0)),
        ],
    );
    b.group(
        "tap",
        "Tap",
        "A kitchen tap is usually bought separately.",
        "mixer",
        vec![("mixer", "Swan-neck mixer", ok()), ("none", "No tap", ok())],
    );
    let g = &b.groups;
    let mounting = match c.style.as_str() {
        "undermount" => "Undermount",
        "flush" => "Flush-mounted",
        _ => "Inset",
    };
    let mut components = vec![format!(
        "{mounting} sink {} × {} mm, {}, {} mm deep bowl{}",
        c.width_mm,
        c.depth_mm,
        match value(g, "bowls").as_str() {
            "1.5" => "one and a half bowls",
            "2" => "two bowls",
            _ => "one bowl",
        },
        c.height_mm,
        match value(g, "drainer").as_str() {
            "left" => ", drainer on the left",
            "none" => ", no drainer",
            _ => ", drainer on the right",
        }
    )];
    if value(g, "tap") == "mixer" {
        components
            .push("Generic swan-neck mixer tap (not part of the sink; chosen separately)".into());
    }
    ProductOptions {
        groups: b.groups,
        components,
        walls: Vec::new(),
    }
}

/// Where the bowl (or bowls) lie across the sink's width: the drainer takes about 42% on its
/// side; with no drainer the bowls take the whole width.
pub fn bowl_zone(c: &ProductConfig) -> (f64, f64) {
    let w = c.width_mm as f64;
    let opts = options(c);
    let drainer = value(&opts.groups, "drainer");
    let dw = if drainer == "none" {
        0.0
    } else {
        (w * 0.42).round()
    };
    match drainer.as_str() {
        "left" => (dw, w),
        "none" => (0.0, w),
        _ => (0.0, w - dw),
    }
}

/// The bowls across the bowl zone [x0, x1]: one, a main bowl and a half bowl (on the drainer
/// side), or two equal bowls, 30 mm apart.
fn bowls(groups: &[OptionGroup], x0: f64, x1: f64, drainer_left: bool) -> Vec<(f64, f64, bool)> {
    let len = x1 - x0;
    match value(groups, "bowls").as_str() {
        "1.5" => {
            let main = (len - 30.0) * 0.64;
            if drainer_left {
                vec![(x0, x1 - main - 30.0, true), (x1 - main, x1, false)]
            } else {
                vec![(x0, x0 + main, false), (x0 + main + 30.0, x1, true)]
            }
        }
        "2" => {
            let each = (len - 30.0) / 2.0;
            vec![(x0, x0 + each, false), (x1 - each, x1, false)]
        }
        _ => vec![(x0, x1, false)],
    }
}

pub fn sink(c: &ProductConfig) -> Vec<Part> {
    let opts = options(c);
    let g = &opts.groups;
    let (w, d) = (c.width_mm as f64, c.depth_mm as f64);
    let e = c.elevation_mm as f64;
    let depth = (c.height_mm as f64).clamp(100.0, 300.0);
    let steel = "metal.brushed-steel";
    let under = c.style == "undermount";
    let flush = c.style == "flush";
    let mut out = Vec::new();
    let (z0, x0, x1) = (0.0, 0.0, w);
    let drainer = value(g, "drainer");
    let (bz0, bz1) = bowl_zone(c);
    // The deck: top of the steel round the bowls. Inset decks rest on the worktop; flush decks
    // are let into a rebate, level with it; undermount sinks have none (the worktop is the deck).
    let top = if flush { e + 0.3 } else { e + 3.0 };
    let rim = 25.0;
    let (zb0, zb1) = if under {
        (z0 + 8.0, d - 8.0)
    } else {
        (70.0_f64.min(d * 0.16), d - rim)
    };
    let (bx0, bx1) = if under {
        (bz0 + 8.0, bz1 - 8.0)
    } else {
        ((bz0 + rim).max(x0 + rim), (bz1 - rim).min(x1 - rim))
    };
    let list = bowls(g, bx0, bx1, drainer == "left");
    let bowl_top = if under { e - WORKTOP_T + 0.5 } else { top };
    for (i, (a, b, half)) in list.iter().enumerate() {
        let dep = if *half { depth * 0.72 } else { depth };
        let outline = rounded_rect(*a, zb0, *b, zb1, if under { 18.0 } else { 9.0 });
        out.push(Part {
            name: format!("sink-bowl{i}"),
            material: "sink.bowl".into(),
            shape: Shape::Recess {
                outline,
                y_top: bowl_top,
                profile: vec![
                    (8.0, 0.997),
                    (dep * 0.5, 0.99),
                    (dep - 14.0, 0.982),
                    (dep, 0.965),
                ],
            },
        });
        let (cx, cz) = ((a + b) / 2.0, (zb0 + zb1) / 2.0 + 10.0);
        crate::fittings::waste(
            &mut out,
            &format!("sink-waste{i}"),
            cx,
            bowl_top - dep + 0.4,
            cz,
            if *half { 36.0 } else { 44.0 },
        );
        if i == 0 || !*half {
            crate::fittings::overflow(
                &mut out,
                &format!("sink{i}"),
                cx,
                bowl_top - 35.0,
                zb0 + 3.0,
            );
        }
    }
    if under {
        // A flange under the worktop, out of sight but closing the gap round the bowls.
        out.push(bx(
            "sink-flange",
            steel,
            [bx0 - 12.0, e - WORKTOP_T - 1.5, zb0 - 12.0],
            [bx1 + 12.0, e - WORKTOP_T, zb1 + 12.0],
        ));
    } else {
        // Deck pieces round the bowl openings (square-cut, with a soft outer edge).
        let y0 = if flush { e - 3.0 } else { e };
        let mut deck: Vec<(String, [f64; 3], [f64; 3])> = vec![
            ("sink-deck-back".into(), [x0, y0, z0], [x1, top, zb0]),
            ("sink-deck-front".into(), [x0, y0, zb1], [x1, top, d]),
        ];
        let mut x = x0;
        for (i, (a, b, _)) in list.iter().enumerate() {
            deck.push((format!("sink-deck-{i}"), [x, y0, zb0], [*a, top, zb1]));
            x = *b;
        }
        deck.push(("sink-deck-end".into(), [x, y0, zb0], [x1, top, zb1]));
        for (n, a, b) in deck {
            if b[0] - a[0] > 0.5 && b[2] - a[2] > 0.5 {
                out.push(rbx(&n, steel, a, b, 1.2));
            }
        }
        // The drainer: pressed ribs running towards the bowl, on its side of the deck.
        if drainer != "none" {
            let (da, db) = if drainer == "left" {
                (x0 + rim + 20.0, bz0 - 20.0)
            } else {
                (bz1 + 20.0, x1 - rim - 20.0)
            };
            let n = 7;
            for k in 0..n {
                let z = zb0 + 25.0 + (zb1 - zb0 - 50.0) * k as f64 / (n - 1) as f64;
                out.push(bx(
                    &format!("sink-drainer-groove{k}"),
                    "shadow.gap",
                    [da, top, z - 2.5],
                    [db, top + 0.25, z + 2.5],
                ));
            }
        }
    }
    if value(g, "tap") == "mixer" {
        let (a, b, _) = list.first().copied().unwrap_or((bx0, bx1, false));
        let main = list
            .iter()
            .find(|(_, _, h)| !h)
            .copied()
            .unwrap_or((a, b, false));
        let cx = (main.0 + main.1) / 2.0;
        // On the deck behind the bowl; an undermount sink's tap stands on the worktop behind it.
        let (ty, tz) = if under { (e, -40.0) } else { (top, zb0 / 2.0) };
        crate::fittings::kitchen_mixer(
            &mut out,
            "tap",
            cx,
            ty,
            tz,
            205.0_f64.min(zb1 - tz - 60.0).max(150.0),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::defaults;

    fn sink_cfg(style: &str) -> ProductConfig {
        let mut c = defaults()
            .into_iter()
            .find(|c| c.kind == "sink")
            .expect("sink");
        c.style = style.into();
        c
    }

    #[test]
    fn each_mounting_is_built_its_own_way() {
        let inset = sink(&sink_cfg("inset"));
        let flush = sink(&sink_cfg("flush"));
        let under = sink(&sink_cfg("undermount"));
        let top = |parts: &[Part]| {
            parts
                .iter()
                .filter(|p| p.name.starts_with("sink-deck"))
                .filter_map(|p| {
                    if let Shape::RoundedBox { max, .. } = p.shape {
                        Some(max[1])
                    } else {
                        None
                    }
                })
                .fold(f64::MIN, f64::max)
        };
        let e = sink_cfg("inset").elevation_mm as f64;
        assert!(top(&inset) > e + 2.0, "an inset deck stands on the worktop");
        assert!(
            (top(&flush) - e).abs() < 1.0,
            "a flush deck is level with it"
        );
        assert!(
            !under.iter().any(|p| p.name.starts_with("sink-deck")),
            "an undermount sink has no deck"
        );
        let bowl_top = |parts: &[Part]| {
            parts
                .iter()
                .find_map(|p| {
                    if let Shape::Recess { y_top, .. } = p.shape {
                        Some(y_top)
                    } else {
                        None
                    }
                })
                .unwrap()
        };
        assert!(
            bowl_top(&under) < e - 30.0,
            "undermount bowls hang under the worktop"
        );
    }

    #[test]
    fn product_facts_limit_the_choices() {
        let mut c = sink_cfg("inset");
        c.options.insert("drainerSides".into(), "both".into());
        c.options.insert("drainer".into(), "none".into());
        let o = options(&c);
        assert_ne!(
            value(&o.groups, "drainer"),
            "none",
            "a reversible-drainer sink always has its drainer"
        );
        c.options.insert("drainerSides".into(), "none".into());
        assert_eq!(value(&options(&c).groups, "drainer"), "none");
        let mut u = sink_cfg("undermount");
        u.options.insert("drainer".into(), "left".into());
        assert_eq!(value(&options(&u).groups, "drainer"), "none");
        c.options.insert("bowlCount".into(), "1".into());
        c.options.insert("bowls".into(), "2".into());
        assert_eq!(value(&options(&c).groups, "bowls"), "1");
        // The drainer side moves the bowls.
        let mut l = sink_cfg("inset");
        l.width_mm = 1160;
        l.options.insert("drainer".into(), "left".into());
        assert!(bowl_zone(&l).0 > 100.0 && bowl_zone(&sink_cfg("inset")).0 < 1.0);
        assert_eq!(
            sink(&l)
                .iter()
                .filter(|p| p.name.starts_with("sink-bowl"))
                .count(),
            1
        );
        l.options.insert("bowls".into(), "1.5".into());
        assert_eq!(
            sink(&l)
                .iter()
                .filter(|p| p.name.starts_with("sink-bowl"))
                .count(),
            2
        );
    }
}
