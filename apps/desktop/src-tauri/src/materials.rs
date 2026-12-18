//! Material quantities for the room's floor and wall products: individual planks, tiles and
//! panels laid out at their real sizes on each surface, the full and cut pieces, how many pieces
//! or packs to buy, the waste, and the cost. Pack sizes and prices are used only where the
//! retailer states them; otherwise the line says what is missing.

use crate::design::RoomView;
use serde::Serialize;

/// Saw cut width allowed between two pieces cut from one board or panel (mm).
pub const KERF_MM: f64 = 3.0;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Piece {
    /// Where it goes, e.g. "Wall A".
    pub place: String,
    pub w_mm: f64,
    pub h_mm: f64,
}

/// One board or panel bought, and what is cut from it (Smart Cut).
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub w_mm: f64,
    pub h_mm: f64,
    /// Pieces along the board's width, left to right: (start mm, width mm, where it goes).
    pub cuts: Vec<(f64, f64, String)>,
    /// Width left over at the end (mm).
    pub left_mm: f64,
    /// The offcut from this board is reused for another piece.
    pub reused: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MaterialLine {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub code: String,
    /// "floor", "panels" or "tiles".
    pub kind: String,
    /// Where it is used, e.g. ["Floor"] or ["Wall A (up to 1200 mm)", "Wall B"].
    pub surfaces: Vec<String>,
    pub area_m2: f64,
    /// Whole pieces laid without cutting, and pieces that must be cut.
    pub full_pieces: i64,
    pub cut_pieces: Vec<Piece>,
    /// Pieces (tiles, panels) to buy, after reusing offcuts where they fit.
    pub pieces_to_buy: i64,
    /// Packs to buy, when the retailer states the pack size.
    pub packs: Option<i64>,
    /// What goes in the basket: a number of "pack", "panel" or "tile".
    pub buy_qty: i64,
    pub buy_unit: String,
    /// Price per `buy_unit` (0 when not known) and the line's cost.
    pub unit_price_pence: i64,
    pub total_pence: i64,
    pub waste_m2: f64,
    /// Waste allowance added for planks and tiles (a fraction, e.g. 0.1).
    pub allowance: f64,
    pub notes: Vec<String>,
    /// Smart Cut plan for panels (empty for planks and tiles).
    pub boards: Vec<Board>,
}

/// Pack coverage stated in a product's name, e.g. "- 2.22m2" or "1.9m² Pack" (m²).
pub fn pack_m2(name: &str) -> Option<f64> {
    let n = name.replace('²', "2");
    let lower = n.to_lowercase();
    let i = lower.rfind("m2")?;
    let head = &lower[..i];
    let num: String = head.chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<Vec<_>>().into_iter().rev().collect();
    let v: f64 = num.trim_matches('.').parse().ok()?;
    (0.2..20.0).contains(&v).then_some(v)
}

/// Smart Cut for strips cut across panels of width `board_w`: whole-width pieces use a whole panel;
/// narrower pieces are packed into panels, the largest first, each into the first panel whose
/// offcut is still wide enough (allowing the saw cut). An offcut is used once and then shrinks,
/// so it can never be counted twice.
pub fn smart_cut(board_w: f64, board_h: f64, pieces: &[Piece]) -> Vec<Board> {
    let mut boards: Vec<Board> = Vec::new();
    let mut order: Vec<&Piece> = pieces.iter().collect();
    order.sort_by(|a, b| b.w_mm.partial_cmp(&a.w_mm).unwrap_or(std::cmp::Ordering::Equal));
    for p in order {
        let need = p.w_mm.min(board_w);
        let fits = |b: &Board| {
            let used = board_w - b.left_mm;
            let gap = if used > 0.0 { KERF_MM } else { 0.0 };
            b.left_mm >= need + gap - 1e-6
        };
        match boards.iter_mut().find(|b| fits(b)) {
            Some(b) => {
                let start = board_w - b.left_mm + KERF_MM;
                b.cuts.push((start, need, p.place.clone()));
                b.left_mm -= need + KERF_MM;
                b.reused = true;
            }
            None => boards.push(Board { w_mm: board_w, h_mm: board_h, cuts: vec![(0.0, need, p.place.clone())], left_mm: board_w - need, reused: false }),
        }
    }
    for b in &mut boards {
        b.left_mm = b.left_mm.max(0.0);
    }
    boards
}

struct Region {
    place: String,
    len: f64,
    y0: f64,
    y1: f64,
    /// Openings on this wall overlapping the region: (x0, x1, y0, y1).
    holes: Vec<[f64; 4]>,
}

fn overlap(a0: f64, a1: f64, b0: f64, b1: f64) -> f64 {
    (a1.min(b1) - a0.max(b0)).max(0.0)
}

fn point_in(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

/// The room's materials, one line per product.
pub fn for_room(room: &RoomView) -> Vec<MaterialLine> {
    let shop_key = |k: &str| k.strip_prefix("shop:").map(str::to_string);
    let ceiling = room.ceiling_mm as f64;
    // Wall regions per product key.
    let mut walls: Vec<(String, Region)> = Vec::new();
    for w in &room.walls {
        let holes: Vec<[f64; 4]> = room
            .openings
            .iter()
            .filter(|o| o.spec.wall == w.index)
            .filter_map(|o| o.span.map(|s| [s[0], s[1], o.spec.sill_mm as f64, (o.spec.sill_mm + o.spec.height_mm) as f64]))
            .collect();
        let band = w.band.as_ref().map(|b| (b.key.clone(), (b.height_mm as f64).min(ceiling)));
        let split = band.as_ref().map(|b| b.1).unwrap_or(0.0);
        if let Some((key, h)) = &band {
            if let Some(k) = shop_key(key) {
                walls.push((k, Region { place: format!("Wall {} (up to {} mm)", w.label, *h as i64), len: w.length_mm, y0: 0.0, y1: *h, holes: holes.clone() }));
            }
        }
        // Panels placed on part of the wall (holes measured from the area's own start).
        for a in room.panel_areas.iter().filter(|a| a.wall == w.index) {
            if let Some(k) = shop_key(&a.key) {
                let shifted: Vec<[f64; 4]> = holes.iter().map(|h| [h[0] - a.from_mm, h[1] - a.from_mm, h[2], h[3]]).collect();
                let place = format!("Wall {} ({}–{} mm along, {}–{} mm high)", w.label, a.from_mm.round(), a.to_mm.round(), a.bottom_mm.round(), a.top_mm.round());
                walls.push((k, Region { place, len: a.to_mm - a.from_mm, y0: a.bottom_mm, y1: a.top_mm, holes: shifted }));
            }
        }
        if let Some(k) = shop_key(&w.finish) {
            let place = if split > 0.0 { format!("Wall {} (above {} mm)", w.label, split as i64) } else { format!("Wall {}", w.label) };
            walls.push((k, Region { place, len: w.length_mm, y0: split, y1: ceiling, holes }));
        }
    }
    let mut out = Vec::new();
    // Floor.
    if let Some(k) = shop_key(&room.floor_finish) {
        if let Some(item) = crate::shop::items().iter().find(|i| i.key == k) {
            out.push(floor_line(item, room));
        }
    }
    // Walls, grouped by product.
    let mut keys: Vec<String> = walls.iter().map(|(k, _)| k.clone()).collect();
    keys.dedup();
    let mut seen = std::collections::BTreeSet::new();
    for k in keys {
        if !seen.insert(k.clone()) {
            continue;
        }
        let Some(item) = crate::shop::items().iter().find(|i| i.key == k) else { continue };
        // Paints are measured by Smart Paint (below), not laid out like tiles or panels.
        if crate::smartpaint::paint_item(&format!("shop:{k}")).is_some() {
            continue;
        }
        let regions: Vec<&Region> = walls.iter().filter(|(kk, _)| *kk == k).map(|(_, r)| r).collect();
        out.push(wall_line(item, &regions));
    }
    // Smart Paint: the paint for painted walls and the ceiling, in the cheapest mix of tins.
    for j in crate::smartpaint::jobs(room) {
        for (key, litres, n, price) in &j.tins {
            let Some(t) = crate::shop::items().iter().find(|i| &i.key == key) else { continue };
            let mut l = base_line(t, "paint");
            l.surfaces = j.surfaces.clone();
            l.area_m2 = j.area_m2;
            l.pieces_to_buy = *n;
            l.buy_qty = *n;
            l.buy_unit = format!("{litres} L tin");
            l.unit_price_pence = *price;
            l.total_pence = n * price;
            l.notes = j.assumptions.clone();
            out.push(l);
        }
        if j.tins.is_empty() {
            if let Some(t) = crate::smartpaint::paint_item(&j.key) {
                let mut l = base_line(t, "paint");
                l.surfaces = j.surfaces.clone();
                l.area_m2 = j.area_m2;
                l.notes = j.assumptions.clone();
                out.push(l);
            }
        }
    }
    // The room's real ceiling lights.
    if let Some(cl) = &room.ceiling_light {
        if let Some(t) = crate::shop::items().iter().find(|i| format!("shop:{}", i.key) == cl.key) {
            let mut l = base_line(t, "lights");
            l.surfaces = vec!["Ceiling".into()];
            l.pieces_to_buy = cl.count as i64;
            l.buy_qty = cl.count as i64;
            l.buy_unit = "light".into();
            l.unit_price_pence = t.price_pence;
            l.total_pence = t.price_pence * cl.count as i64;
            l.notes = vec![format!("{} spread evenly over the ceiling. Fitting and any new wiring are labour, not included here.", if cl.count == 1 { "One light".to_string() } else { format!("{} lights", cl.count) })];
            if !cl.bathroom_ok {
                l.notes.push("Not rated for bathrooms (no IP44 rating given).".into());
            }
            out.push(l);
        }
    }
    // Smart Fit: the joining profiles and trims the placed panels need, less those in the kits.
    let kits: Vec<(String, i64)> = out.iter().filter(|l| l.buy_unit == "kit").map(|l| (format!("shop:{}", l.key), l.buy_qty)).collect();
    for f in crate::smartfit::lines(room, &kits) {
        let Some(t) = crate::shop::items().iter().find(|i| i.key == f.key) else { continue };
        let mut l = base_line(t, "trims");
        l.surfaces = vec!["Smart Fit".into()];
        l.pieces_to_buy = f.to_buy;
        l.buy_qty = f.to_buy;
        l.buy_unit = "length".into();
        l.full_pieces = f.needed;
        l.total_pence = f.total_pence;
        l.notes = f.notes.clone();
        l.notes.insert(0, format!("{} needed, {} mm each.", f.needed, f.length_mm));
        out.push(l);
    }
    out
}

fn base_line(item: &crate::shop::ShopItem, kind: &str) -> MaterialLine {
    MaterialLine {
        key: item.key.clone(),
        name: item.name.clone(),
        retailer: item.retailer.clone(),
        code: item.code.clone(),
        kind: kind.into(),
        surfaces: Vec::new(),
        area_m2: 0.0,
        full_pieces: 0,
        cut_pieces: Vec::new(),
        pieces_to_buy: 0,
        packs: None,
        buy_qty: 0,
        buy_unit: String::new(),
        unit_price_pence: item.price_pence,
        total_pence: 0,
        waste_m2: 0.0,
        allowance: 0.0,
        notes: Vec::new(),
        boards: Vec::new(),
    }
}

fn surface_num(item: &crate::shop::ShopItem, k: &str) -> f64 {
    item.spec.surface.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

fn floor_line(item: &crate::shop::ShopItem, room: &RoomView) -> MaterialLine {
    let mut l = base_line(item, "floor");
    l.surfaces.push("Floor".into());
    l.area_m2 = room.area_m2;
    let pattern = item.spec.surface.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let (pw, pl) = match pattern {
        "planks" | "herringbone" => (surface_num(item, "plankW"), surface_num(item, "plankL")),
        "tiles" => (surface_num(item, "w"), surface_num(item, "h")),
        _ => (0.0, 0.0),
    };
    let joint = if pattern == "tiles" { surface_num(item, "joint") } else { 0.0 };
    l.allowance = if pattern == "herringbone" { 0.15 } else { 0.10 };
    // Pieces at their real size across the floor (from the room's first corner): whole ones and
    // the ones cut at the walls.
    if pw > 0.0 && pl > 0.0 && room.corners.len() >= 3 {
        let (sw, sl) = (pw + joint, pl + joint);
        let xs: Vec<f64> = room.corners.iter().map(|c| c[0]).collect();
        let ys: Vec<f64> = room.corners.iter().map(|c| c[1]).collect();
        let (x0, x1) = (xs.iter().cloned().fold(f64::INFINITY, f64::min), xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (y0, y1) = (ys.iter().cloned().fold(f64::INFINITY, f64::min), ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (mut full, mut cut) = (0i64, 0i64);
        let mut row = 0;
        let mut y = y0;
        while y < y1 - 0.5 {
            // Planks are staggered by a third of their length from row to row.
            let shift = if pattern == "planks" { -(sl / 3.0) * (row % 3) as f64 } else { 0.0 };
            let mut x = x0 + shift;
            while x < x1 - 0.5 {
                // Corners pulled in by half a millimetre, so a piece lying along a wall counts as inside.
                let pts = [[x + 0.5, y + 0.5], [x + pl - 0.5, y + 0.5], [x + 0.5, y + pw - 0.5], [x + pl - 0.5, y + pw - 0.5]];
                let ins = pts.iter().filter(|q| point_in(&room.corners, q[0], q[1])).count();
                let centre_in = point_in(&room.corners, x + pl / 2.0, y + pw / 2.0);
                if ins == 4 {
                    full += 1;
                } else if ins > 0 || centre_in {
                    cut += 1;
                }
                x += sl;
            }
            y += sw;
            row += 1;
        }
        l.full_pieces = full;
        l.cut_pieces = (0..cut).map(|_| Piece { place: "Floor edge".into(), w_mm: 0.0, h_mm: 0.0 }).collect();
        l.pieces_to_buy = full + cut;
    }
    let need_m2 = l.area_m2 * (1.0 + l.allowance);
    match pack_m2(&item.name) {
        Some(p) => {
            let packs = (need_m2 / p - 1e-9).ceil().max(1.0) as i64;
            l.packs = Some(packs);
            l.buy_qty = packs;
            l.buy_unit = "pack".into();
            l.waste_m2 = packs as f64 * p - l.area_m2;
            l.notes.push(format!(
                "{:.2} m² of floor + {:.0}% for cutting = {:.2} m²; packs of {p} m² (from the product name) → {packs} packs.",
                l.area_m2,
                l.allowance * 100.0,
                need_m2
            ));
        }
        None => {
            l.buy_qty = l.pieces_to_buy.max(0);
            l.buy_unit = if pattern == "tiles" { "tile".into() } else { "piece".into() };
            l.notes.push("The retailer doesn't state how much a pack covers, so packs can't be worked out: the count is in pieces.".into());
        }
    }
    finish_cost(&mut l, item);
    l
}

fn wall_line(item: &crate::shop::ShopItem, regions: &[&Region]) -> MaterialLine {
    let pattern = item.spec.surface.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let panel = item.category == "Wall panels";
    let mut l = base_line(item, if panel { "panels" } else { "tiles" });
    for r in regions {
        l.surfaces.push(r.place.clone());
        let holes: f64 = r.holes.iter().map(|h| overlap(0.0, r.len, h[0], h[1]) * overlap(r.y0, r.y1, h[2], h[3])).sum();
        l.area_m2 += ((r.len * (r.y1 - r.y0)) - holes).max(0.0) / 1e6;
    }
    if panel {
        // Panels stand upright, side by side from the wall's start; the last one is cut to width.
        let (pw, ph) = {
            let (a, b) = (item.width_mm as f64, item.height_mm.max(item.depth_mm) as f64);
            if a > 0.0 && b > 0.0 { (a.min(b), a.max(b)) } else { (1000.0, 2400.0) }
        };
        let mut pieces = Vec::new();
        for r in regions {
            let h = r.y1 - r.y0;
            let n = (r.len / pw + 1e-9).floor().max(0.0) as i64;
            let rem = r.len - n as f64 * pw;
            l.full_pieces += n;
            for _ in 0..n {
                pieces.push(Piece { place: r.place.clone(), w_mm: pw, h_mm: h.min(ph) });
            }
            if rem > 2.0 {
                let p = Piece { place: r.place.clone(), w_mm: rem.round(), h_mm: h.min(ph) };
                l.cut_pieces.push(p.clone());
                pieces.push(p);
            }
            if h > ph + 2.0 {
                l.notes.push(format!("{} is {:.0} mm high but the panels are {ph:.0} mm: a joint or trim strip is needed above them.", r.place, h));
            }
            if !r.holes.is_empty() {
                l.notes.push(format!("{}: panels are cut around its door or window.", r.place));
            }
        }
        l.boards = smart_cut(pw, ph, &pieces);
        l.pieces_to_buy = l.boards.len() as i64;
        let reused = l.boards.iter().filter(|b| b.reused).count();
        l.waste_m2 = l.boards.iter().map(|b| b.left_mm * b.h_mm).sum::<f64>() / 1e6;
        if reused > 0 {
            l.notes.push(format!("Smart Cut: {reused} offcut{} reused for other walls, so {} panel{} instead of {}.", if reused == 1 { " is" } else { "s are" }, l.pieces_to_buy, if l.pieces_to_buy == 1 { "" } else { "s" }, pieces.len()));
        }
        // Panels sold in packs or kits (the number in each is recorded from the retailer's page).
        // "Aquadry 1 panel … kit" is one panel; other kits without a stated count are said so.
        let lower = item.name.to_lowercase();
        let one_panel = lower.contains("1 panel ") || lower.contains("single panel");
        let per_pack: i64 = item.spec.options.get("panelsPerPack").and_then(|n| n.parse().ok()).unwrap_or(0);
        if per_pack > 1 {
            let packs = (l.pieces_to_buy + per_pack - 1) / per_pack;
            l.packs = Some(packs);
            l.buy_qty = packs;
            l.buy_unit = if lower.contains("kit") { "kit".into() } else { "pack".into() };
            let spare = packs * per_pack - l.pieces_to_buy;
            let unit = if packs == 1 { l.buy_unit.clone() } else { format!("{}s", l.buy_unit) };
            let spare_txt = if spare > 0 { format!(", {spare} panel{} spare", if spare == 1 { "" } else { "s" }) } else { String::new() };
            l.notes.push(format!("Sold in {}s of {per_pack} panels: {} needed → {packs} {unit}{spare_txt}.", l.buy_unit, l.pieces_to_buy));
        } else if lower.contains("kit") && !one_panel {
            l.buy_qty = l.pieces_to_buy;
            l.buy_unit = "panel".into();
            l.unit_price_pence = 0;
            l.notes.push("This is sold as a kit; the retailer's name doesn't say how many panels are in it, so check the kit's contents. The count here is in panels, with no price.".into());
        } else {
            l.buy_qty = l.pieces_to_buy;
            l.buy_unit = "panel".into();
        }
    } else {
        // Tiles from the wall's start and the floor (or band) up, with their joints; the last
        // column and the top row are cut. Tiles inside a door or window aren't needed.
        let (tw, th) = (surface_num(item, "w").max(1.0), surface_num(item, "h").max(1.0));
        let j = surface_num(item, "joint");
        l.allowance = 0.10;
        for r in regions {
            let mut y = r.y0;
            while y < r.y1 - 0.5 {
                let mut x = 0.0;
                let ty = (r.y1 - y).min(th);
                while x < r.len - 0.5 {
                    let tx = (r.len - x).min(tw);
                    let in_hole = r.holes.iter().any(|h| x >= h[0] && x + tx <= h[1] && y >= h[2] && y + ty <= h[3]);
                    let part_hole = r.holes.iter().any(|h| overlap(x, x + tx, h[0], h[1]) > 0.0 && overlap(y, y + ty, h[2], h[3]) > 0.0);
                    if !in_hole {
                        if tx < tw - 0.5 || ty < th - 0.5 || part_hole {
                            l.cut_pieces.push(Piece { place: r.place.clone(), w_mm: tx.round(), h_mm: ty.round() });
                        } else {
                            l.full_pieces += 1;
                        }
                    }
                    x += tw + j;
                }
                y += th + j;
            }
        }
        let laid = l.full_pieces + l.cut_pieces.len() as i64;
        l.pieces_to_buy = ((laid as f64) * (1.0 + l.allowance)).ceil() as i64;
        l.waste_m2 = (l.pieces_to_buy as f64 * tw * th / 1e6 - l.area_m2).max(0.0);
        l.buy_qty = l.pieces_to_buy;
        l.buy_unit = "tile".into();
        l.notes.push(format!("{laid} tiles laid ({} whole, {} cut; each cut tile uses a whole tile) + {:.0}% spare for breakages and cuts.", l.full_pieces, l.cut_pieces.len(), l.allowance * 100.0));
        // A tile's price may be per tile or per m²: the shipped data doesn't say which.
        l.unit_price_pence = 0;
        l.notes.push("The retailer's pack size and whether the price is per tile or per m² aren't recorded, so no cost is worked out: enter the price in the basket.".into());
    }
    let _ = pattern;
    finish_cost(&mut l, item);
    l
}

fn finish_cost(l: &mut MaterialLine, item: &crate::shop::ShopItem) {
    if l.unit_price_pence > 0 {
        l.total_pence = l.unit_price_pence * l.buy_qty;
        let checked = item.spec.status.get("price").is_some_and(|v| v == "verified");
        if !checked {
            l.notes.push(format!("The price was seen on {} and isn't confirmed.", item.checked_on));
        }
    } else if l.notes.iter().all(|n| !n.contains("no cost")) && l.notes.iter().all(|n| !n.contains("no price")) {
        l.notes.push("No price is recorded for it: enter one in the basket.".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(w: f64) -> Piece {
        Piece { place: "x".into(), w_mm: w, h_mm: 2400.0 }
    }

    #[test]
    fn pack_sizes_come_from_the_name() {
        assert_eq!(pack_m2("Wickes Hayfield Grey Oak 8mm Laminate Flooring - 2.22m2"), Some(2.22));
        assert_eq!(pack_m2("GoodHome Albury Oak effect Laminate Flooring, 2.47m²"), Some(2.47));
        assert_eq!(pack_m2("Rigid Core Flooring with Integrated Underlay 1.9m² Pack"), Some(1.9));
        assert_eq!(pack_m2("Porcelain Wall & Floor Tile - 600 x 600mm"), None);
    }

    #[test]
    fn smart_cut_reuses_offcuts_once_and_never_twice() {
        // Two 450 mm strips come out of one 1000 mm panel (450 + 3 + 450 = 903).
        let b = smart_cut(1000.0, 2400.0, &[p(450.0), p(450.0)]);
        assert_eq!(b.len(), 1);
        // Three would need 1356 mm: two panels.
        let b = smart_cut(1000.0, 2400.0, &[p(450.0), p(450.0), p(450.0)]);
        assert_eq!(b.len(), 2);
        // The brief's walls: 4000 → 4 full; 3450 → 3 full + 450. A second 3450 wall's 450 shares it.
        let mut pieces: Vec<Piece> = (0..7).map(|_| p(1000.0)).collect();
        pieces.push(p(450.0));
        pieces.push(p(450.0));
        let b = smart_cut(1000.0, 2400.0, &pieces);
        assert_eq!(b.len(), 8);
        // No board is cut beyond its width, and every piece is cut exactly once.
        let total: usize = b.iter().map(|x| x.cuts.len()).sum();
        assert_eq!(total, pieces.len());
        for x in &b {
            let used: f64 = x.cuts.iter().map(|c| c.1).sum::<f64>() + KERF_MM * (x.cuts.len() as f64 - 1.0);
            assert!(used <= x.w_mm + 1e-6, "{used}");
            let last = x.cuts.last().expect("cut");
            assert!(last.0 + last.1 <= x.w_mm + 1e-6);
        }
        // 999 mm doesn't fit beside 2 mm plus the saw cut.
        let b = smart_cut(1000.0, 2400.0, &[p(999.0), p(2.0)]);
        assert_eq!(b.len(), 2);
    }
}
