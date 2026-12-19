//! Real taps from the catalogue, drawn on the sink, basin or bath they're chosen for.
//!
//! A tap is drawn from what the retailer states about it: its type (mixer, pull-out, boiling,
//! pillar pair, bridge, bath filler, bath shower mixer), its finish, its height and spout reach,
//! and what its name says about its shape (swan neck, right-angled, tall, side or top lever, dual
//! levers). The shapes are this app's own, sized to those facts; they are not the maker's CAD.
//! A tap is offered for a sink, basin or bath only where it fits (kitchen taps on sinks, basin taps
//! on basins with the right tap holes, bath taps on baths), with the reason when it doesn't.

use crate::products::{rbx, Part, ProductConfig, Shape};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq)]
pub struct TapSpec {
    pub key: String,
    pub name: String,
    /// mixer, pullOut, boiling, pillar, bridge, filler, showerMixer
    pub style: String,
    pub material: &'static str,
    /// Height above the surface it stands on (mm), from the retailer or typical for its type.
    pub height: f64,
    pub reach: f64,
    /// swan, angled or straight.
    pub spout: &'static str,
    /// side, top or dual.
    pub handles: &'static str,
    /// kitchen, basin or bath.
    pub room: &'static str,
    pub wall: bool,
}

/// The material a stated finish is drawn in.
pub fn finish_material(finish: &str) -> &'static str {
    let f = finish.to_lowercase();
    if f.contains("black") {
        "metal.black"
    } else if f.contains("patinated") || f.contains("bronze") {
        "metal.bronze"
    } else if f.contains("brass") || f.contains("gold") {
        "metal.brass"
    } else if f.contains("nickel") {
        "metal.nickel"
    } else if f.contains("stainless") || f.contains("steel") || f.contains("satin") || f.contains("brushed") {
        "metal.brushed-steel"
    } else if f.contains("white") {
        "appliance.white"
    } else {
        "metal.chrome"
    }
}

fn has(n: &str, w: &[&str]) -> bool {
    w.iter().any(|x| n.contains(x))
}

/// What a catalogue tap is, from its facts and name.
pub fn spec_of(i: &crate::shop::ShopItem) -> Option<TapSpec> {
    if i.spec.kind != "tap" {
        return None;
    }
    let n = i.name.to_lowercase();
    let o = &i.spec.options;
    let style = o.get("tapStyle").cloned().unwrap_or_else(|| "mixer".into());
    let room = if has(&n, &["bath"]) && !has(&n, &["bathroom"]) || matches!(style.as_str(), "filler" | "showerMixer") {
        "bath"
    } else if has(&n, &["kitchen", "sink"]) || matches!(style.as_str(), "pullOut" | "boiling" | "bridge") {
        "kitchen"
    } else {
        "basin"
    };
    let typical = match (room, style.as_str()) {
        ("kitchen", _) => 340.0,
        ("bath", _) => 110.0,
        _ if has(&n, &["tall"]) => 290.0,
        _ => 160.0,
    };
    let height = o.get("tapHeightMm").and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 40.0).unwrap_or(if i.height_mm > 40 { i.height_mm as f64 } else { typical });
    let reach = o.get("spoutReachMm").and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 40.0).unwrap_or(match room {
        "kitchen" => 210.0,
        "bath" => 140.0,
        _ if height > 250.0 => 150.0,
        _ => 115.0,
    });
    let spout = if has(&n, &["right angle", "right-angle", "l-shape", "square", "kubic", "angled"]) {
        "angled"
    } else if room == "kitchen" && (has(&n, &["swan", "pull down", "pull-down", "bridge", "boiling"]) || height > 300.0) {
        "swan"
    } else {
        "straight"
    };
    let handles = if has(&n, &["dual lever", "dual handle", "dual-lever", "two handle"]) || style == "bridge" {
        "dual"
    } else if has(&n, &["side lever", "side-lever", "single side"]) || (room == "kitchen" && !has(&n, &["top lever"])) {
        "side"
    } else {
        "top"
    };
    Some(TapSpec {
        key: i.key.clone(),
        name: i.name.clone(),
        style,
        material: finish_material(o.get("tapFinish").map(String::as_str).unwrap_or(&i.colour)),
        height: height.clamp(60.0, 600.0),
        reach: reach.clamp(60.0, 300.0),
        spout,
        handles,
        room,
        wall: has(&n, &["wall mounted", "wall-mounted", "wall mixer"]),
    })
}

/// The tap chosen for this sink, basin or bath (by its catalogue key), if any.
pub fn chosen(c: &ProductConfig) -> Option<TapSpec> {
    let key = c.options.get("tapKey")?;
    crate::shop::items().iter().find(|i| &i.key == key).and_then(spec_of)
}

/// Whether a tap can go on this product, and why not. Warnings (fits, but check) are Ok with text.
pub fn fits(t: &TapSpec, holder: &ProductConfig) -> Result<Option<String>, String> {
    let want = match holder.kind.as_str() {
        "sink" | "sinkCabinet" => "kitchen",
        "basin" | "vanityUnit" => "basin",
        "bath" => "bath",
        _ => return Err("Taps go on a sink, basin or bath.".into()),
    };
    if t.room != want {
        return Err(format!("This is a {} tap; it doesn't go on a {}.", t.room, if want == "kitchen" { "kitchen sink" } else { want }));
    }
    let two_holes = matches!(t.style.as_str(), "pillar" | "bridge");
    if want == "basin" {
        let holes = holder.options.get("tapHoles").map(String::as_str).unwrap_or("");
        match holes {
            "0" if !t.wall => return Err("This basin has no tap hole: it needs a wall-mounted tap.".into()),
            "1" if two_holes => return Err("This basin has one tap hole; pillar taps need two.".into()),
            "2" if !two_holes => return Err("This basin has two tap holes, for a pair of pillar taps (or a two-hole mixer).".into()),
            "3" => return Err("This basin has three tap holes: it needs a three-hole basin mixer.".into()),
            _ => {}
        }
        let bowl_on_top = holder.style == "countertop";
        if bowl_on_top && t.height < 250.0 && !t.wall {
            return Ok(Some("A bowl that stands on the counter usually needs a tall basin mixer (or a wall-mounted one); this tap may not reach over its rim.".into()));
        }
        if !bowl_on_top && t.height > 260.0 {
            return Ok(Some("This is a tall tap, made for bowls that stand on a counter; on this basin it will stand very high.".into()));
        }
    }
    if want == "kitchen" && two_holes {
        return Ok(Some("This tap needs two tap holes; check the sink has them (or the worktop can be drilled).".into()));
    }
    Ok(None)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TapChoice {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub price_pence: i64,
    pub ok: bool,
    /// Why it doesn't fit, or what to check when it does.
    pub note: String,
}

/// The catalogue taps for this sink, basin or bath: those that fit first, then the rest with why.
pub fn choices(holder: &ProductConfig) -> Vec<TapChoice> {
    let mut v: Vec<TapChoice> = crate::shop::items()
        .iter()
        .filter_map(|i| spec_of(i).map(|t| (i, t)))
        .filter_map(|(i, t)| {
            let r = fits(&t, holder);
            // Taps for another kind of fitting aren't listed at all.
            if let Err(e) = &r {
                if e.contains("doesn't go on") || e.starts_with("Taps go") {
                    return None;
                }
            }
            Some(TapChoice {
                key: i.key.clone(),
                name: i.name.clone(),
                retailer: i.retailer.clone(),
                price_pence: i.price_pence,
                ok: r.is_ok(),
                note: match r {
                    Ok(w) => w.unwrap_or_default(),
                    Err(e) => e,
                },
            })
        })
        .collect();
    v.sort_by(|a, b| b.ok.cmp(&a.ok).then(a.retailer.cmp(&b.retailer)).then(a.name.cmp(&b.name)));
    v
}

fn lathe(name: String, m: &str, x: f64, z: f64, profile: Vec<(f64, f64)>) -> Part {
    Part { name, material: m.into(), shape: Shape::Lathe { centre: [x, z], profile } }
}

fn sweep(name: String, m: &str, path: Vec<[f64; 3]>, radius: f64) -> Part {
    Part { name, material: m.into(), shape: Shape::Sweep { path, radius, closed: false } }
}

fn tube(name: String, m: &str, a: [f64; 3], b: [f64; 3], r: f64) -> Part {
    Part { name, material: m.into(), shape: Shape::Tube { from: a, to: b, radius: r } }
}

/// Points round an arc in the upright plane through `x`: centre (cy, cz), angle 0 = towards +z.
fn arc(x: f64, cy: f64, cz: f64, r: f64, a0: f64, a1: f64, steps: usize) -> Vec<[f64; 3]> {
    (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            [x, cy + r * a.sin(), cz + r * a.cos()]
        })
        .collect()
}

fn base(out: &mut Vec<Part>, name: &str, m: &str, x: f64, y: f64, z: f64, r: f64, h: f64) {
    out.push(lathe(
        format!("{name}-body"),
        m,
        x,
        z,
        vec![(0.0, y), (r + 6.0, y), (r + 6.0, y + 3.0), (r + 4.0, y + 6.0), (r, y + 9.0), (r, y + h - 4.0), (r - 2.0, y + h), (0.0, y + h)],
    ));
}

fn outlet(out: &mut Vec<Part>, name: &str, m: &str, x: f64, y: f64, z: f64, r: f64) {
    out.push(lathe(format!("{name}-outlet"), m, x, z, vec![(r - 1.0, y), (r, y + 1.5), (r, y + 14.0), (r - 1.0, y + 20.0)]));
    out.push(lathe(format!("{name}-aerator"), "metal.black", x, z, vec![(0.0, y - 0.3), (r - 2.0, y - 0.3), (r - 2.0, y + 1.0)]));
}

fn levers(out: &mut Vec<Part>, name: &str, m: &str, t: &TapSpec, x: f64, y: f64, z: f64, r: f64, body_h: f64) {
    match t.handles {
        "dual" => {
            for (k, dx) in [("h", -1.0), ("c", 1.0)] {
                out.push(tube(format!("{name}-{k}-hub"), m, [x + dx * (r - 2.0), y + body_h * 0.55, z], [x + dx * (r + 16.0), y + body_h * 0.55, z], 9.0));
                out.push(rbx(&format!("{name}-{k}-lever"), m, [x + dx * (r + 12.0) - 5.0, y + body_h * 0.55, z - 5.0], [x + dx * (r + 12.0) + 5.0, y + body_h * 0.55 + 55.0, z + 5.0], 3.0));
            }
        }
        "side" => {
            out.push(tube(format!("{name}-hub"), m, [x + r - 3.0, y + body_h * 0.7, z], [x + r + 14.0, y + body_h * 0.7, z], 10.0));
            out.push(sweep(format!("{name}-lever"), m, vec![[x + r + 12.0, y + body_h * 0.7, z], [x + r + 40.0, y + body_h * 0.7 + 6.0, z], [x + r + 66.0, y + body_h * 0.7 + 14.0, z]], 5.0));
        }
        _ => {
            out.push(lathe(format!("{name}-hub"), m, x, z, vec![(r - 1.0, y + body_h - 1.0), (r - 2.0, y + body_h + 10.0), (r - 4.0, y + body_h + 13.0), (0.0, y + body_h + 13.5)]));
            out.push(rbx(&format!("{name}-lever"), m, [x - 6.5, y + body_h + 8.0, z - 75.0], [x + 6.5, y + body_h + 16.0, z + 6.0], 3.5));
        }
    }
}

/// Draws the tap standing at (x, y) on its surface, `z` from the back, spout towards +z.
pub fn draw(out: &mut Vec<Part>, t: &TapSpec, x: f64, y: f64, z: f64) {
    let m = t.material;
    let name = "tap";
    match t.style.as_str() {
        _ if t.room == "bath" => {
            // Bath taps stand across the bath's end, spouts along the bath (as the bath draws them).
            let kind = match t.style.as_str() {
                "pillar" => "pillars",
                "showerMixer" => "showerMixer",
                _ => "mixer",
            };
            crate::fittings::bath_taps(out, name, m, x, y, z, kind);
        }
        "pillar" => {
            let gap = if t.room == "bath" { 180.0 } else { 160.0 };
            for (k, dx) in [("h", -gap / 2.0), ("c", gap / 2.0)] {
                let px = x + dx;
                base(out, &format!("{name}-{k}"), m, px, y, z, 15.0, t.height.min(140.0) * 0.6);
                let sy = y + t.height.min(140.0) * 0.5;
                let mut path = vec![[px, sy, z], [px, sy, z + 20.0]];
                path.extend(arc(px, sy - 18.0, z + 38.0, 18.0, std::f64::consts::FRAC_PI_2, 0.0, 5).into_iter().skip(1));
                out.push(sweep(format!("{name}-{k}-spout"), m, path, 7.0));
                outlet(out, &format!("{name}-{k}"), m, px, sy - 38.0, z + 56.0, 7.0);
                let hy = y + t.height.min(140.0) * 0.6;
                out.push(rbx(&format!("{name}-{k}-cross-a"), m, [px - 26.0, hy, z - 5.0], [px + 26.0, hy + 8.0, z + 5.0], 3.0));
                out.push(rbx(&format!("{name}-{k}-cross-b"), m, [px - 5.0, hy, z - 26.0], [px + 5.0, hy + 8.0, z + 26.0], 3.0));
            }
        }
        _ => {
            let kitchen = t.room == "kitchen";
            let r = if kitchen { 23.0 } else { 18.0 };
            let body_h = match t.spout {
                "swan" => (t.height * 0.42).clamp(110.0, 190.0),
                _ => (t.height - 30.0).max(60.0),
            };
            if t.style == "bridge" {
                // Two valve pillars joined by a bridge, the spout rising from its middle.
                for (k, dx) in [("h", -1.0), ("c", 1.0)] {
                    base(out, &format!("{name}-{k}"), m, x + dx * 100.0, y, z, 19.0, 90.0);
                    out.push(rbx(&format!("{name}-{k}-lever"), m, [x + dx * 100.0 - 5.0, y + 88.0, z - 5.0], [x + dx * 100.0 + 5.0, y + 140.0, z + 5.0], 3.0));
                }
                out.push(tube(format!("{name}-bridge"), m, [x - 100.0, y + 60.0, z], [x + 100.0, y + 60.0, z], 13.0));
                out.push(tube(format!("{name}-riser"), m, [x, y + 60.0, z], [x, y + body_h, z], 14.0));
            } else {
                base(out, name, m, x, y, z, r, body_h);
                levers(out, name, m, t, x, y, z, r, body_h);
            }
            let top = y + t.height;
            let sr = if kitchen { 11.0 } else { 9.0 };
            let end;
            match t.spout {
                "swan" => {
                    let half = (t.reach / 2.0).min(t.height - body_h - 20.0).max(40.0);
                    let mut path = vec![[x, y + body_h - 4.0, z], [x, top - half, z]];
                    path.extend(arc(x, top - half, z + half, half, std::f64::consts::PI, 0.0, 18).into_iter().skip(1));
                    path.push([x, top - half - 40.0, z + 2.0 * half]);
                    out.push(sweep(format!("{name}-neck"), m, path, sr));
                    end = [x, top - half - 40.0, z + 2.0 * half];
                }
                "angled" => {
                    // A column up to the top, then straight out at a right angle.
                    out.push(tube(format!("{name}-column"), m, [x, y + body_h - 4.0, z], [x, top, z], sr + 1.0));
                    out.push(rbx(&format!("{name}-arm"), m, [x - sr, top - 2.0 * sr, z - sr], [x + sr, top, z + t.reach + sr], 3.0));
                    end = [x, top - 2.0 * sr, z + t.reach];
                }
                _ => {
                    // A spout from high on the body, curving down at its end.
                    let sy = y + body_h - 28.0;
                    let mut path = vec![[x, sy, z], [x, sy, z + t.reach * 0.55]];
                    path.extend(arc(x, sy - 14.0, z + t.reach - 14.0, 14.0, std::f64::consts::FRAC_PI_2, 0.0, 6));
                    out.push(sweep(format!("{name}-spout"), m, path, sr - 1.5));
                    end = [x, sy - 14.0 - 14.0, z + t.reach];
                }
            }
            if t.style == "pullOut" {
                // The spray head: a thicker grip at the end of the spout.
                out.push(tube(format!("{name}-spray"), m, [end[0], end[1] + 60.0, end[2]], [end[0], end[1], end[2]], sr + 5.0));
                out.push(lathe(format!("{name}-spray-face"), "metal.black", end[0], end[2], vec![(0.0, end[1] - 0.5), (sr + 3.0, end[1] - 0.5), (sr + 3.0, end[1] + 0.5)]));
            } else {
                outlet(out, name, m, end[0], end[1] - 20.0, end[2], sr + 1.0);
            }
            if t.style == "boiling" {
                // The safety handle of a boiling-water tap, on the other side from the lever.
                out.push(tube(format!("{name}-boil-hub"), m, [x - r + 3.0, y + body_h * 0.7, z], [x - r - 14.0, y + body_h * 0.7, z], 10.0));
                out.push(lathe(format!("{name}-boil-knob"), m, x - r - 22.0, z, vec![(0.0, y + body_h * 0.7 - 14.0), (12.0, y + body_h * 0.7 - 14.0), (12.0, y + body_h * 0.7 + 14.0), (0.0, y + body_h * 0.7 + 14.0)]));
            }
        }
    }
}

/// A catalogue shower kit as one of the shower types a tray or bath can show: "mixerBar"
/// (thermostatic bar mixer on a slide rail), "rigidRiser" (riser rail with an overhead head and a
/// handset) or "electric", with its finish.
pub fn shower_kit(key: &str) -> Option<(&'static str, &'static str, String)> {
    let i = crate::shop::items().iter().find(|i| i.key == key && i.spec.kind == "showerKit")?;
    let n = i.name.to_lowercase();
    let kind = if n.contains("electric") {
        "electric"
    } else if has(&n, &["riser", "head/handshower", "overhead", "rain"]) {
        "rigidRiser"
    } else {
        "mixerBar"
    };
    let fin = i.spec.options.get("tapFinish").cloned().unwrap_or_default();
    Some((kind, if fin.is_empty() { "metal.chrome" } else { finish_material(&fin) }, i.name.clone()))
}

/// Catalogue shower kits for a shower tray or a bath (for a bath, only those that can go over it).
pub fn shower_choices(holder: &ProductConfig) -> Vec<TapChoice> {
    let mut v: Vec<TapChoice> = crate::shop::items()
        .iter()
        .filter(|i| i.spec.kind == "showerKit")
        .filter_map(|i| {
            let (kind, _, _) = shower_kit(&i.key)?;
            let (ok, note) = match holder.kind.as_str() {
                "showerTray" => (true, String::new()),
                "bath" if kind == "electric" => (false, "An electric shower over a bath isn't shown here; choose a mixer shower.".to_string()),
                "bath" => (true, String::new()),
                _ => return None,
            };
            Some(TapChoice { key: i.key.clone(), name: i.name.clone(), retailer: i.retailer.clone(), price_pence: i.price_pence, ok, note })
        })
        .collect();
    v.sort_by(|a, b| b.ok.cmp(&a.ok).then(a.name.cmp(&b.name)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalogue_tap_has_a_shape_and_differs_by_its_facts() {
        let taps: Vec<TapSpec> = crate::shop::items().iter().filter_map(spec_of).collect();
        assert!(taps.len() >= 100, "{} taps", taps.len());
        for t in &taps {
            let mut out = Vec::new();
            draw(&mut out, t, 0.0, 900.0, 0.0);
            assert!(out.len() >= 3, "{} drew {} parts", t.name, out.len());
            assert!(out.iter().all(|p| p.material == t.material || p.material == "metal.black" || p.material.starts_with("appliance") || p.material.starts_with("glass")), "{}", t.name);
        }
        let black = taps.iter().find(|t| t.name.to_lowercase().contains("black")).expect("a black tap");
        assert_eq!(black.material, "metal.black");
        assert!(taps.iter().any(|t| t.style == "pullOut") && taps.iter().any(|t| t.spout == "angled") && taps.iter().any(|t| t.spout == "swan"));
    }

    #[test]
    fn taps_are_offered_only_where_they_fit() {
        let mut basin = crate::products::defaults().into_iter().find(|c| c.kind == "basin").expect("basin");
        basin.options.insert("tapHoles".into(), "1".into());
        let kitchen = crate::shop::items().iter().filter_map(spec_of).find(|t| t.room == "kitchen").expect("kitchen tap");
        assert!(fits(&kitchen, &basin).is_err());
        let pillars = crate::shop::items().iter().filter_map(spec_of).find(|t| t.style == "pillar" && t.room == "basin");
        if let Some(p) = pillars {
            assert!(fits(&p, &basin).is_err(), "one tap hole can't take pillar taps");
        }
        let mono = crate::shop::items().iter().filter_map(spec_of).find(|t| t.room == "basin" && t.style == "mixer" && t.height < 250.0).expect("basin mixer");
        assert_eq!(fits(&mono, &basin), Ok(None));
        let list = choices(&basin);
        assert!(list.iter().all(|c| !c.name.to_lowercase().contains("kitchen")));
        assert!(list.first().is_some_and(|c| c.ok));
    }
}
