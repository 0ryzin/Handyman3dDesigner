//! Smart Paint: how much of a real paint the room's painted walls and ceiling need, in which tins.
//!
//! Every wall (or part of a wall above a tiled band) and the ceiling whose finish is a real paint
//! product is measured: the wall's length × its painted height, less doors, windows and placed
//! wall panels; the ceiling is the floor area. The area × the number of coats ÷ the coverage the
//! retailer states for that paint (m² per litre per coat) gives the litres; the tins are the
//! cheapest mix of the sizes the same paint is sold in. Every assumption is written down.

use crate::design::RoomView;
use crate::shop::ShopItem;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PaintJob {
    /// The paint chosen (shop key of one of its tins).
    pub key: String,
    pub name: String,
    /// Where it goes, e.g. ["Wall A", "Wall B (above 1200 mm)", "Ceiling"].
    pub surfaces: Vec<String>,
    pub area_m2: f64,
    pub coats: u8,
    pub coverage_m2_per_l: f64,
    pub litres: f64,
    /// Tins to buy: (shop key, litres in the tin, how many, price each).
    pub tins: Vec<(String, f64, i64, i64)>,
    pub total_pence: i64,
    pub assumptions: Vec<String>,
}

fn opt<'a>(i: &'a ShopItem, k: &str) -> &'a str {
    i.spec.options.get(k).map(String::as_str).unwrap_or("")
}

pub fn paint_item(key: &str) -> Option<&'static ShopItem> {
    let k = key.strip_prefix("shop:")?;
    crate::shop::items().iter().find(|i| i.key == k && !opt(i, "coverageM2PerL").is_empty())
}

/// The tins one paint is sold in (the same family at the same retailer), smallest first.
fn sizes(p: &ShopItem) -> Vec<&'static ShopItem> {
    let mut out: Vec<&ShopItem> = crate::shop::items()
        .iter()
        .filter(|i| i.key == p.key || (!p.family.is_empty() && i.family == p.family && i.retailer == p.retailer))
        .filter(|i| !opt(i, "tinLitres").is_empty() && i.price_pence > 0)
        .collect();
    out.sort_by(|a, b| litres(a).total_cmp(&litres(b)));
    out
}

fn litres(i: &ShopItem) -> f64 {
    opt(i, "tinLitres").parse().unwrap_or(0.0)
}

/// The cheapest mix of tins holding at least `need` litres (then the fewest tins).
fn cheapest(tins: &[&ShopItem], need: f64) -> Vec<(usize, i64)> {
    let mut best: Option<(i64, i64, Vec<(usize, i64)>)> = None;
    let max = |i: usize| ((need / litres(tins[i]).max(0.1)).ceil() as i64 + 1).min(40);
    #[allow(clippy::too_many_arguments)]
    fn walk(tins: &[&ShopItem], i: usize, have: f64, cost: i64, count: i64, pick: &mut Vec<(usize, i64)>, need: f64, max: &dyn Fn(usize) -> i64, best: &mut Option<(i64, i64, Vec<(usize, i64)>)>) {
        if have >= need - 1e-9 {
            if best.as_ref().map_or(true, |b| (cost, count) < (b.0, b.1)) {
                *best = Some((cost, count, pick.clone()));
            }
            return;
        }
        if i >= tins.len() {
            return;
        }
        for n in 0..=max(i) {
            if n > 0 {
                pick.push((i, n));
            }
            walk(tins, i + 1, have + n as f64 * litres(tins[i]), cost + n * tins[i].price_pence, count + n, pick, need, max, best);
            if n > 0 {
                pick.pop();
            }
        }
    }
    walk(tins, 0, 0.0, 0, 0, &mut Vec::new(), need, &max, &mut best);
    best.map(|b| b.2).unwrap_or_default()
}

/// Painted area of each wall region in m² (length × height, less doors, windows and wall panels).
fn wall_area(room: &RoomView, w: &crate::design::WallView, y0: f64, y1: f64) -> (f64, bool, bool) {
    let mut a = w.length_mm * (y1 - y0).max(0.0);
    let mut openings = false;
    let mut panels = false;
    for o in room.openings.iter().filter(|o| o.spec.wall == w.index) {
        if let Some(s) = o.span {
            let (b0, b1) = ((o.spec.sill_mm as f64).max(y0), ((o.spec.sill_mm + o.spec.height_mm) as f64).min(y1));
            if b1 > b0 {
                a -= (s[1] - s[0]) * (b1 - b0);
                openings = true;
            }
        }
    }
    for p in room.panel_areas.iter().filter(|p| p.wall == w.index) {
        let (b0, b1) = (p.bottom_mm.max(y0), p.top_mm.min(y1));
        if b1 > b0 {
            a -= (p.to_mm - p.from_mm) * (b1 - b0);
            panels = true;
        }
    }
    (a.max(0.0) / 1e6, openings, panels)
}

/// Paint needed for every real paint used in the room.
pub fn jobs(room: &RoomView) -> Vec<PaintJob> {
    let ceiling = room.ceiling_mm as f64;
    let coats = if room.paint_coats == 0 { 2 } else { room.paint_coats };
    // (paint family key, surface label, m², took off openings, took off panels)
    let mut parts: Vec<(&'static ShopItem, String, f64, bool, bool)> = Vec::new();
    for w in &room.walls {
        let split = w.band.as_ref().map(|b| (b.height_mm as f64).min(ceiling)).unwrap_or(0.0);
        if let Some(b) = &w.band {
            if let Some(p) = paint_item(&b.key) {
                let (a, o, pn) = wall_area(room, w, 0.0, split);
                parts.push((p, format!("Wall {} (up to {} mm)", w.label, split as i64), a, o, pn));
            }
        }
        if let Some(p) = paint_item(&w.finish) {
            let (a, o, pn) = wall_area(room, w, split, ceiling);
            let label = if split > 0.0 { format!("Wall {} (above {} mm)", w.label, split as i64) } else { format!("Wall {}", w.label) };
            parts.push((p, label, a, o, pn));
        }
    }
    if let Some(p) = paint_item(&room.ceiling_finish) {
        parts.push((p, "Ceiling".into(), room.area_m2, false, false));
    }
    let mut out: Vec<PaintJob> = Vec::new();
    for (p, label, a, o, pn) in parts {
        let fam = if p.family.is_empty() { p.key.clone() } else { format!("{}|{}", p.retailer, p.family) };
        match out.iter_mut().find(|j| paint_item(&j.key).is_some_and(|q| (if q.family.is_empty() { q.key.clone() } else { format!("{}|{}", q.retailer, q.family) }) == fam)) {
            Some(j) => {
                j.surfaces.push(label);
                j.area_m2 += a;
                if o && !j.assumptions.iter().any(|x| x.starts_with("Doors")) {
                    j.assumptions.push("Doors and windows are taken off the wall area.".into());
                }
                if pn && !j.assumptions.iter().any(|x| x.starts_with("Wall panels")) {
                    j.assumptions.push("Wall panels placed on these walls are taken off (they aren't painted).".into());
                }
            }
            None => {
                let mut assumptions = Vec::new();
                if o {
                    assumptions.push("Doors and windows are taken off the wall area.".into());
                }
                if pn {
                    assumptions.push("Wall panels placed on these walls are taken off (they aren't painted).".into());
                }
                out.push(PaintJob {
                    key: format!("shop:{}", p.key),
                    name: p.name.clone(),
                    surfaces: vec![label],
                    area_m2: a,
                    coats,
                    coverage_m2_per_l: opt(p, "coverageM2PerL").parse().unwrap_or(0.0),
                    litres: 0.0,
                    tins: Vec::new(),
                    total_pence: 0,
                    assumptions,
                });
            }
        }
    }
    for j in &mut out {
        let Some(p) = paint_item(&j.key) else { continue };
        if j.coverage_m2_per_l <= 0.0 {
            j.assumptions.push("The retailer doesn't state this paint's coverage, so the litres can't be worked out.".into());
            continue;
        }
        j.litres = j.area_m2 * j.coats as f64 / j.coverage_m2_per_l;
        let tins = sizes(p);
        for (i, n) in cheapest(&tins, j.litres) {
            j.tins.push((tins[i].key.clone(), litres(tins[i]), n, tins[i].price_pence));
            j.total_pence += n * tins[i].price_pence;
        }
        j.assumptions.insert(0, format!(
            "{:.1} m² × {} coat{} ÷ {} m² per litre (the coverage {} states) = {:.1} litres.",
            j.area_m2,
            j.coats,
            if j.coats == 1 { "" } else { "s" },
            j.coverage_m2_per_l,
            p.retailer,
            j.litres
        ));
        j.assumptions.push("Coverage is for a smooth, sound surface: new plaster, strong colour changes and rough walls take more (a mist coat or an extra coat).".into());
        j.assumptions.push("Woodwork (skirting, doors, frames) isn't included: it needs gloss or satin.".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_walls_and_a_ceiling_in_two_coats() {
        let mut room = crate::design::tests_support::rect_room(4000.0, 3000.0, 2400);
        let paint = "shop:bq-paint-1643164"; // Dulux Easycare Washable & Tough Timeless, 5 L, 13 m²/L
        room.openings.clear();
        room.panel_areas.clear();
        for w in &mut room.walls {
            w.finish = paint.into();
            w.band = None;
        }
        room.paint_coats = 2;
        let js = jobs(&room);
        assert_eq!(js.len(), 1);
        let j = &js[0];
        // 14 m of wall × 2.4 m = 33.6 m², × 2 coats ÷ 13 = 5.17 L: two 5 L tins (no smaller size of this colour).
        assert!((j.area_m2 - 33.6).abs() < 0.01, "{}", j.area_m2);
        assert!((j.litres - 5.169).abs() < 0.01, "{}", j.litres);
        assert_eq!(j.tins.iter().map(|t| t.2).sum::<i64>(), 2);
        assert_eq!(j.total_pence, 2 * 4600);
        // The ceiling in Dulux Trade super matt: 12 m² × 2 ÷ 18 = 1.33 L, one 10 L tin.
        room.ceiling_finish = "shop:bq-paint-35965".into();
        let js = jobs(&room);
        let c = js.iter().find(|j| j.surfaces == vec!["Ceiling".to_string()]).expect("ceiling");
        assert_eq!(c.tins.len(), 1);
    }

    #[test]
    fn the_cheapest_mix_of_tin_sizes() {
        // Wickes Trade Vinyl Matt brilliant white: 5 L £30, 10 L £40. 12 L → one 10 L + one 5 L (£70),
        // not three 5 L (£90); 4 L → one 5 L.
        let p = crate::shop::items().iter().find(|i| i.key == "wk-paint-121794").expect("paint");
        let tins = sizes(p);
        assert_eq!(tins.len(), 2);
        let pick = cheapest(&tins, 12.0);
        let cost: i64 = pick.iter().map(|(i, n)| n * tins[*i].price_pence).sum();
        assert_eq!(cost, 7000);
        let pick = cheapest(&tins, 4.0);
        assert_eq!(pick.iter().map(|(i, n)| n * tins[*i].price_pence).sum::<i64>(), 3000);
    }
}
