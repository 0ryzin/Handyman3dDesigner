//! Real ceiling lights: which product, how many, and where each goes on the ceiling.
//!
//! The lights are spread evenly over the room (in rows across its longer side), each kept
//! inside the room's outline. Sizes, shape and finish are the retailer's own figures.

use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CeilingLightView {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub code: String,
    /// Across (round) or along each side (square), mm; 0 when the retailer doesn't give it.
    pub width_mm: i64,
    /// How far it hangs below the ceiling, mm.
    pub height_mm: i64,
    pub shape: String,
    pub style: String,
    pub colour: String,
    pub price_pence: i64,
    pub count: u8,
    /// Where each light goes (plan mm).
    pub positions: Vec<[f64; 2]>,
    /// IP44 or better, so it may go in a bathroom (zone 2 and outside the zones).
    pub bathroom_ok: bool,
}

fn inside(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// Spreads `n` lights over the room: the grid (columns × rows) whose spacing is closest to even
/// in both directions, cells inside the outline only.
pub fn positions(n: u8, corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    if corners.len() < 3 || n == 0 {
        return Vec::new();
    }
    let xs = corners.iter().map(|c| c[0]);
    let ys = corners.iter().map(|c| c[1]);
    let (x0, x1) = (xs.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max));
    let (y0, y1) = (ys.clone().fold(f64::MAX, f64::min), ys.fold(f64::MIN, f64::max));
    let (w, d) = (x1 - x0, y1 - y0);
    let n = n as usize;
    let mut best: Option<(f64, Vec<[f64; 2]>)> = None;
    for cols in 1..=n {
        for rows in 1..=n {
            let cells: Vec<[f64; 2]> = (0..rows)
                .flat_map(|j| (0..cols).map(move |i| [x0 + (i as f64 + 0.5) * w / cols as f64, y0 + (j as f64 + 0.5) * d / rows as f64]))
                .filter(|p| inside(*p, corners))
                .collect();
            if cells.len() < n {
                continue;
            }
            // Prefer exactly n cells and square-ish spacing.
            let spare = (cells.len() - n) as f64;
            let ratio = (w / cols as f64) / (d / rows as f64);
            let score = spare * 10.0 + ratio.max(1.0 / ratio);
            if best.as_ref().is_none_or(|b| score < b.0) {
                best = Some((score, cells.into_iter().take(n).collect()));
            }
        }
    }
    best.map(|b| b.1).unwrap_or_default()
}

pub fn view(key: &str, count: u8, corners: &[[f64; 2]]) -> Option<CeilingLightView> {
    let k = key.strip_prefix("shop:").unwrap_or(key);
    let i = crate::shop::items().iter().find(|i| i.key == k && i.spec.kind == "ceilingLight")?;
    let opt = |k: &str| i.spec.options.get(k).cloned().unwrap_or_default();
    Some(CeilingLightView {
        key: format!("shop:{}", i.key),
        name: i.name.clone(),
        retailer: i.retailer.clone(),
        code: i.code.clone(),
        width_mm: i.width_mm,
        height_mm: i.height_mm,
        shape: opt("lightShape"),
        style: opt("lightStyle"),
        colour: i.colour.clone(),
        price_pence: i.price_pence,
        count,
        positions: positions(count, corners),
        bathroom_ok: matches!(opt("lightIp").as_str(), "IP44" | "IP54" | "IP65" | "IP66" | "IP67"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_are_spread_evenly_inside_the_room() {
        let rect = [[0.0, 0.0], [4000.0, 0.0], [4000.0, 3000.0], [0.0, 3000.0]];
        assert_eq!(positions(1, &rect), vec![[2000.0, 1500.0]]);
        let two = positions(2, &rect);
        assert_eq!(two, vec![[1000.0, 1500.0], [3000.0, 1500.0]]);
        // An L-shaped room: no light lands in the missing corner.
        let l = [[0.0, 0.0], [4000.0, 0.0], [4000.0, 1500.0], [2000.0, 1500.0], [2000.0, 3000.0], [0.0, 3000.0]];
        for p in positions(3, &l) {
            assert!(inside(p, &l), "{p:?}");
        }
    }

    #[test]
    fn a_real_light_and_its_bathroom_rating() {
        let rect = [[0.0, 0.0], [3000.0, 0.0], [3000.0, 2000.0], [0.0, 2000.0]];
        let v = view("shop:bq-light-5059340048154", 1, &rect).expect("Wapta");
        assert_eq!((v.width_mm, v.height_mm, v.price_pence), (283, 60, 3800));
        assert!(v.bathroom_ok);
        let v = view("shop:bq-light-5059340226156", 1, &rect).expect("Braxton");
        assert!(!v.bathroom_ok);
        assert!(view("shop:not-a-light", 1, &rect).is_none());
    }
}
