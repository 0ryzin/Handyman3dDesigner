//! Kitchen finishing: the plinth, cornice, pelmet, end panels and fillers a kitchen's placed units
//! need, worked out from where the units stand, and the real products that match them.
//!
//! * **Plinth** runs along the front of base and tall units standing on legs, and round any end of
//!   a run that's left open.
//! * **Cornice** runs along the top of wall and tall units; **pelmet** under wall units; both turn
//!   round open ends.
//! * **End panels** cover a unit's side that isn't against a wall or another unit.
//! * **Fillers** close a gap of 5–150 mm between a unit and a wall.
//!
//! Lengths are rounded up to whole lengths as sold, allowing 5% for cuts. A product is offered only
//! from the same retailer as the units and matching their range or colour; when none does, the
//! need is listed with no product, never with a made-up one. Products already in the basket are
//! shown as such, so nothing is counted twice.

use crate::design::PlacedItem;
use serde::Serialize;

const BASE: [&str; 5] = ["baseCabinet", "drawerCabinet", "sinkCabinet", "ovenCabinet", "tallCabinet"];

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub price_pence: i64,
    /// How many to buy.
    pub quantity: i64,
    /// Why it matches (range, colour).
    pub why: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Need {
    /// plinth, cornice, pelmet, endPanel, filler
    pub role: String,
    pub label: String,
    /// What it's for, in plain words.
    pub detail: String,
    /// Total length (mm) for plinth/cornice/pelmet, else 0.
    pub length_mm: f64,
    /// Number of pieces for panels and fillers, else 0.
    pub count: i64,
    pub matches: Vec<Match>,
}

struct Fr {
    c: [f64; 2],
    a: [f64; 2],
    f: [f64; 2],
    w: f64,
    d: f64,
}

fn fr(it: &PlacedItem) -> Fr {
    let r = it.rotation_deg.to_radians();
    Fr { c: [it.x_mm, it.y_mm], a: [r.cos(), r.sin()], f: [r.sin(), -r.cos()], w: it.config.width_mm as f64, d: crate::products::footprint_depth(&it.config) }
}

impl Fr {
    fn plan(&self, x: f64, z: f64) -> [f64; 2] {
        let (u, v) = (x - self.w / 2.0, z - self.d / 2.0);
        [self.c[0] + self.a[0] * u + self.f[0] * v, self.c[1] + self.a[1] * u + self.f[1] * v]
    }
    fn contains(&self, p: [f64; 2], pad: f64) -> bool {
        let v = [p[0] - self.c[0], p[1] - self.c[1]];
        let u = v[0] * self.a[0] + v[1] * self.a[1];
        let z = v[0] * self.f[0] + v[1] * self.f[1];
        u.abs() <= self.w / 2.0 + pad && z.abs() <= self.d / 2.0 + pad
    }
}

fn level(it: &PlacedItem) -> Option<&'static str> {
    match it.config.kind.as_str() {
        "wallCabinet" => Some("wall"),
        "tallCabinet" => Some("tall"),
        k if BASE.contains(&k) => Some("base"),
        _ => None,
    }
}

/// Distance from a point to a wall's face along the run direction `a`, when the wall runs across it.
fn wall_gap(p: [f64; 2], a: [f64; 2], walls: &[crate::design::WallView]) -> Option<f64> {
    let mut best: Option<f64> = None;
    for w in walls {
        let dir = [w.end[0] - w.start[0], w.end[1] - w.start[1]];
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1.0);
        let dir = [dir[0] / len, dir[1] / len];
        // Only walls across the run (roughly at right angles to it).
        if (dir[0] * a[0] + dir[1] * a[1]).abs() > 0.3 {
            continue;
        }
        let n = w.outward;
        let dist = (p[0] - w.start[0]) * n[0] + (p[1] - w.start[1]) * n[1];
        // The wall's face is in front of the point when the point is inside the room (dist < 0).
        let along = (p[0] - w.start[0]) * dir[0] + (p[1] - w.start[1]) * dir[1];
        if along < -50.0 || along > len + 50.0 {
            continue;
        }
        // Only walls ahead of the point in the run's direction.
        if (w.start[0] - p[0]) * a[0] + (w.start[1] - p[1]) * a[1] < -5.0 {
            continue;
        }
        let g = -dist;
        if g > -5.0 && best.is_none_or(|b| g < b) {
            best = Some(g.max(0.0));
        }
    }
    best
}

#[derive(Default)]
struct Tally {
    plinth: f64,
    cornice: f64,
    pelmet: f64,
    ends: Vec<(&'static str, f64, f64)>,
    fillers: Vec<f64>,
}

fn tally(items: &[PlacedItem], walls: &[crate::design::WallView]) -> Tally {
    let mut t = Tally::default();
    let units: Vec<(&PlacedItem, Fr, &'static str)> = items.iter().filter_map(|it| level(it).map(|l| (it, fr(it), l))).collect();
    for (i, (it, f, lv)) in units.iter().enumerate() {
        let c = &it.config;
        let on_floor = *lv != "wall";
        let high = *lv != "base";
        if on_floor && c.plinth {
            t.plinth += f.w;
        }
        if high {
            t.cornice += f.w;
        }
        if *lv == "wall" {
            t.pelmet += f.w;
        }
        for (side, x, dir) in [("left", -25.0, -1.0), ("right", f.w + 25.0, 1.0)] {
            let _ = side;
            let probe = f.plan(x, f.d / 2.0);
            let covered = units.iter().enumerate().any(|(j, (_, g, l2))| {
                j != i && g.contains(probe, 5.0) && (if *lv == "wall" { *l2 != "base" } else { *l2 != "wall" })
            });
            if covered {
                continue;
            }
            let side_pt = f.plan(if dir < 0.0 { 0.0 } else { f.w }, f.d / 2.0);
            let a = [f.a[0] * dir, f.a[1] * dir];
            match wall_gap(side_pt, a, walls) {
                Some(g) if g <= 5.0 => {}
                Some(g) if g < 150.0 => t.fillers.push(g),
                _ => {
                    t.ends.push((*lv, c.height_mm as f64, c.depth_mm as f64));
                    let ret = (c.depth_mm as f64 - 20.0).max(0.0);
                    if on_floor && c.plinth {
                        t.plinth += ret;
                    }
                    if high {
                        t.cornice += ret;
                    }
                    if *lv == "wall" {
                        t.pelmet += ret;
                    }
                }
            }
        }
    }
    t
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(String::from).collect()
}

/// The units' retailer and the words that describe their range and colour.
fn style_of(items: &[PlacedItem]) -> Option<(String, Vec<String>)> {
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    let mut w: Vec<String> = Vec::new();
    for it in items.iter().filter(|it| level(it).is_some()) {
        if let Some(s) = &it.config.source {
            *by.entry(s.retailer.clone()).or_default() += 1;
            let colour = crate::shop::items().iter().find(|i| i.key == s.shop_key).map(|i| i.colour.clone()).unwrap_or_default();
            w.extend(words(&format!("{} {}", s.name, colour)));
        }
    }
    let r = by.into_iter().max_by_key(|x| x.1)?.0;
    Some((r, w))
}

fn matches(role: &str, retailer: &str, unit_words: &[String], need_mm: f64, count: i64, for_level: Option<&str>) -> Vec<Match> {
    const SKIP: [&str; 14] = ["kitchen", "wickes", "goodhome", "unit", "cabinet", "base", "wall", "tall", "with", "door", "doors", "standard", "slab", "the"];
    let mut v: Vec<(i64, Match)> = Vec::new();
    for i in crate::shop::items().iter().filter(|i| i.spec.kind == "kitchenTrim" && i.retailer == retailer) {
        let o = &i.spec.options;
        let r = o.get("trimRole").map(String::as_str).unwrap_or("");
        let fits_role = match role {
            "plinth" => r == "plinth",
            "cornice" => r == "cornice" || r == "corniceAndPelmet",
            "pelmet" => r == "pelmet" || r == "corniceAndPelmet",
            "endPanel" => r == "endPanel" && for_level.is_none_or(|l| o.get("panelFor").is_none_or(|p| p == l)),
            "filler" => r == "filler",
            _ => false,
        };
        if !fits_role {
            continue;
        }
        let range = o.get("range").cloned().unwrap_or_default().to_lowercase();
        // A range can be shared ("Orlando/Madison").
        let in_range = range.split('/').any(|r| !r.is_empty() && unit_words.iter().any(|w| w == r));
        // The colour's own words (not finish words like "gloss" or "matt") must all be in the
        // units' description, so "grey" doesn't match "dark grey" and "white gloss" doesn't match
        // "grey gloss". A product of the same range with no colour of its own also matches.
        const FINISH: [&str; 10] = ["gloss", "matt", "high", "effect", "shaker", "smooth", "square", "edge", "straight", "satin"];
        let core: Vec<String> = words(&i.colour).into_iter().filter(|w| !SKIP.contains(&w.as_str()) && !FINISH.contains(&w.as_str())).collect();
        let colour_hits = core.iter().filter(|w| unit_words.contains(w)).count();
        let full_colour = !core.is_empty() && colour_hits == core.len();
        if !full_colour && !(in_range && core.is_empty()) {
            continue;
        }
        let len = o.get("trimLengthMm").and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
        let pack = o.get("packOf").and_then(|x| x.parse::<i64>().ok()).unwrap_or(1).max(1);
        let quantity = if need_mm > 0.0 {
            if len <= 0.0 {
                continue;
            }
            ((need_mm * 1.05) / len).ceil() as i64
        } else {
            (count + pack - 1) / pack
        };
        let score = (in_range as i64) * 10 + (full_colour as i64) * 5 + colour_hits as i64;
        let why = match (in_range, full_colour) {
            (true, true) => format!("{} range, {}", o.get("range").cloned().unwrap_or_default(), i.colour.to_lowercase()),
            (true, false) => format!("{} range; check the colour", o.get("range").cloned().unwrap_or_default()),
            _ => format!("{}: same colour, different range (check it suits)", i.colour.to_lowercase()),
        };
        v.push((score, Match { key: i.key.clone(), name: i.name.clone(), retailer: i.retailer.clone(), price_pence: i.price_pence, quantity, why }));
    }
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.price_pence.cmp(&b.1.price_pence)));
    v.into_iter().map(|x| x.1).take(4).collect()
}

/// What the kitchen's placed units need to be finished, with matching products.
pub fn needs(items: &[PlacedItem], walls: &[crate::design::WallView]) -> Vec<Need> {
    if !items.iter().any(|it| level(it).is_some()) {
        return Vec::new();
    }
    let t = tally(items, walls);
    let (retailer, uw) = style_of(items).unwrap_or_default();
    let mut out = Vec::new();
    let m = |mm: f64| format!("{:.1} m", mm / 1000.0);
    if t.plinth > 0.0 {
        out.push(Need {
            role: "plinth".into(),
            label: "Plinth".into(),
            detail: format!("{} along the fronts of units on legs (and round open ends)", m(t.plinth)),
            length_mm: t.plinth,
            count: 0,
            matches: matches("plinth", &retailer, &uw, t.plinth, 0, None),
        });
    }
    if t.cornice > 0.0 {
        out.push(Need {
            role: "cornice".into(),
            label: "Cornice".into(),
            detail: format!("{} along the tops of wall and tall units (optional; for a finished top edge)", m(t.cornice)),
            length_mm: t.cornice,
            count: 0,
            matches: matches("cornice", &retailer, &uw, t.cornice, 0, None),
        });
    }
    if t.pelmet > 0.0 {
        out.push(Need {
            role: "pelmet".into(),
            label: "Pelmet".into(),
            detail: format!("{} under the wall units (optional; hides under-cabinet lights)", m(t.pelmet)),
            length_mm: t.pelmet,
            count: 0,
            matches: matches("pelmet", &retailer, &uw, t.pelmet, 0, None),
        });
    }
    for lv in ["base", "wall", "tall"] {
        let n = t.ends.iter().filter(|e| e.0 == lv).count() as i64;
        if n > 0 {
            out.push(Need {
                role: "endPanel".into(),
                label: format!("End panels ({} units)", lv),
                detail: format!("{n} open side{} of {lv} units, not against a wall or another unit", if n == 1 { "" } else { "s" }),
                length_mm: 0.0,
                count: n,
                matches: matches("endPanel", &retailer, &uw, 0.0, n, Some(lv)),
            });
        }
    }
    if !t.fillers.is_empty() {
        let gaps: Vec<String> = t.fillers.iter().map(|g| format!("{} mm", g.round())).collect();
        out.push(Need {
            role: "filler".into(),
            label: "Fillers".into(),
            detail: format!("Gaps between units and a wall: {} (cut from a filler panel)", gaps.join(", ")),
            length_mm: 0.0,
            count: t.fillers.len() as i64,
            matches: matches("filler", &retailer, &uw, 0.0, t.fillers.len() as i64, None),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::defaults;

    fn unit(kind: &str, x: f64, src: Option<&crate::shop::ShopItem>) -> PlacedItem {
        let mut c = defaults().into_iter().find(|c| c.kind == kind).expect("kind");
        c.width_mm = 600;
        if let Some(i) = src {
            c.source = Some(crate::products::SourceRef { catalogue_id: 0, name: i.name.clone(), retailer: i.retailer.clone(), code: i.code.clone(), url: i.url.clone(), image_url: String::new(), shop_key: i.key.clone() });
        }
        // Back against the wall at y = 0 (front towards −y), centred at x.
        PlacedItem { id: String::new(), config: c.clone(), x_mm: x, y_mm: -(crate::products::footprint_depth(&c)) / 2.0, rotation_deg: 0.0 }
    }

    #[test]
    fn a_free_standing_run_needs_plinth_and_two_end_panels_matched_to_its_range() {
        let madison = crate::shop::items().iter().find(|i| i.name.contains("Madison Grey Base Unit")).expect("a Wickes Madison grey base unit");
        let items = vec![unit("baseCabinet", 300.0, Some(madison)), unit("baseCabinet", 900.0, Some(madison))];
        let n = needs(&items, &[]);
        let plinth = n.iter().find(|x| x.role == "plinth").expect("plinth");
        assert!(plinth.length_mm >= 1200.0 && plinth.length_mm < 2400.0, "{}", plinth.length_mm);
        let best = plinth.matches.first().expect("a matching plinth");
        assert!(best.name.contains("Madison") && best.name.contains("Grey"), "{}", best.name);
        assert_eq!(best.quantity, 1);
        let ends = n.iter().find(|x| x.role == "endPanel").expect("end panels");
        assert_eq!(ends.count, 2, "both ends of the run are open");
    }

    #[test]
    fn units_between_walls_need_no_end_panels_and_small_gaps_get_fillers() {
        use crate::design::WallView;
        let wall = |sx: f64, ex: f64, out: [f64; 2]| WallView { start: [sx, 0.0], end: [ex, -1000.0], outward: out, ..WallView::default() };
        // Walls at x = 0 (outside towards −x) and x = 1250 (outside towards +x).
        let walls = vec![wall(0.0, 0.0, [-1.0, 0.0]), wall(1250.0, 1250.0, [1.0, 0.0])];
        let items = vec![unit("baseCabinet", 300.0, None), unit("baseCabinet", 900.0, None)];
        let n = needs(&items, &walls);
        assert!(n.iter().all(|x| x.role != "endPanel"), "{n:?}");
        let f = n.iter().find(|x| x.role == "filler").expect("filler");
        assert_eq!(f.count, 1);
        assert!(f.matches.is_empty(), "no retailer: nothing is offered");
    }
}
