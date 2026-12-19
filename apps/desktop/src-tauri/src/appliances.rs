//! Real built-in appliances from the catalogue, shown in the housing they are fitted to.
//!
//! An appliance is described from what the retailer states: its type (single, double or compact
//! oven, microwave, dishwasher, washing machine, fridge, freezer, fridge freezer…), its finish and
//! its size, and from its name (e.g. "70/30", "Slimline", "Built Under"). Ovens and microwaves are
//! drawn in their housing with their own front (control strip, door, window, handle, finish);
//! integrated dishwashers, washing machines and fridges sit behind a cabinet door, so what changes
//! in the room is the housing's door layout (one full door; a fridge freezer's two doors split as
//! the appliance is). The shapes are this app's own, sized to the facts; not the maker's CAD.
//! Appliances are offered for a housing only where they fit, with the reason when they don't.

use crate::products::{bx, rbx, Part, ProductConfig, Shape};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq)]
pub struct ApplianceSpec {
    pub key: String,
    pub name: String,
    /// oven, doubleOven, compactOven, microwave, warmingDrawer, coffee, dishwasher, washer,
    /// washerDryer, fridge, freezer, fridgeFreezer, wineCooler, other
    pub kind: &'static str,
    pub width: f64,
    pub height: f64,
    /// True when the height was typical for its type rather than stated.
    pub height_assumed: bool,
    pub material: &'static str,
    /// Fridge freezer split: share of the height that is fridge (top), e.g. 0.7 for 70/30.
    pub fridge_share: f64,
    /// Built under a worktop (in a base unit) rather than at eye level.
    pub built_under: bool,
    /// Touch controls (a flat display strip) rather than knobs.
    pub touch: bool,
}

fn has(n: &str, w: &[&str]) -> bool {
    w.iter().any(|x| n.contains(x))
}

/// What a catalogue appliance is, from its facts and name.
pub fn spec_of(i: &crate::shop::ShopItem) -> Option<ApplianceSpec> {
    if i.spec.kind != "integrated" {
        return None;
    }
    let n = i.name.to_lowercase();
    let kind: &'static str = if has(&n, &["washer dryer", "washer-dryer"]) {
        "washerDryer"
    } else if has(&n, &["washing machine"]) {
        "washer"
    } else if has(&n, &["dishwasher"]) {
        "dishwasher"
    } else if has(&n, &["fridge freezer", "fridge-freezer", "fridge/freezer", "50/50", "70/30", "60/40", "70:30", "50:50"]) {
        "fridgeFreezer"
    } else if has(&n, &["wine"]) {
        "wineCooler"
    } else if has(&n, &["freezer"]) {
        "freezer"
    } else if has(&n, &["fridge", "refrigerator"]) {
        "fridge"
    } else if has(&n, &["warming drawer", "warming"]) {
        "warmingDrawer"
    } else if has(&n, &["coffee"]) {
        "coffee"
    } else if has(&n, &["double oven"]) {
        "doubleOven"
    } else if has(&n, &["microwave"]) && !has(&n, &["oven w microwave", "oven with microwave", "combination", "combi", "compact"]) || (n.contains("microwave") && i.height_mm > 0 && i.height_mm < 420) {
        "microwave"
    } else if has(&n, &["compact", "combi", "combination", "45cm", "oven w microwave"]) || (i.height_mm >= 420 && i.height_mm <= 470) {
        "compactOven"
    } else if has(&n, &["oven"]) {
        "oven"
    } else {
        "other"
    };
    let typical_h = match kind {
        "oven" => 595.0,
        "doubleOven" => 888.0,
        "compactOven" => 455.0,
        "microwave" => 382.0,
        "warmingDrawer" => 140.0,
        "coffee" => 455.0,
        "dishwasher" | "washer" | "washerDryer" => 818.0,
        "fridge" | "freezer" if has(&n, &["under", "built under", "undercounter", "ice box"]) => 818.0,
        "fridge" | "freezer" | "fridgeFreezer" => 1772.0,
        "wineCooler" => 818.0,
        _ => 600.0,
    };
    let width = if i.width_mm > 0 { i.width_mm as f64 } else if has(&n, &["slimline", "45cm"]) && kind == "dishwasher" { 448.0 } else { 596.0 };
    let height_assumed = i.height_mm <= 0;
    let height = if height_assumed { typical_h } else { i.height_mm as f64 };
    let fridge_share = if has(&n, &["50/50", "50:50"]) {
        0.5
    } else if has(&n, &["60/40", "60:40"]) {
        0.6
    } else if has(&n, &["80/20", "80:20"]) {
        0.8
    } else {
        0.7
    };
    let colour = format!("{} {}", n, i.colour.to_lowercase());
    let material = if has(&colour, &["stainless", "steel", "inox"]) {
        "appliance.steel"
    } else if has(&colour, &["graphite", "anthracite", "grey"]) {
        "appliance.graphite"
    } else if has(&colour, &["white"]) && !has(&n, &["integrated"]) {
        "appliance.white"
    } else {
        "appliance.black-glass"
    };
    let brand_touch = has(&n, &["neff", "bosch", "siemens", "aeg", "samsung", "miele", "series 6", "series 8", "n 50", "n50", "n 70", "n70", "touch"]);
    Some(ApplianceSpec {
        key: i.key.clone(),
        name: i.name.clone(),
        kind,
        width,
        height,
        height_assumed,
        material,
        fridge_share,
        built_under: has(&n, &["built under", "built-under"]),
        touch: brand_touch,
    })
}

pub fn by_key(key: &str) -> Option<ApplianceSpec> {
    crate::shop::items().iter().find(|i| i.key == key).and_then(spec_of)
}

/// The appliance chosen for this housing (`applianceKey`), and a second one (`appliance2Key`,
/// e.g. a microwave above an oven).
pub fn chosen(c: &ProductConfig) -> (Option<ApplianceSpec>, Option<ApplianceSpec>) {
    (c.options.get("applianceKey").and_then(|k| by_key(k)), c.options.get("appliance2Key").and_then(|k| by_key(k)))
}

/// What the housing's slot takes: "main" or "second".
fn slot_kinds(holder: &ProductConfig, slot: &str) -> &'static [&'static str] {
    let layout = holder.options.get("ovens").map(String::as_str).unwrap_or("none");
    match (holder.kind.as_str(), slot) {
        ("ovenCabinet", "main") => &["oven", "doubleOven"],
        ("tallCabinet", "main") => match layout {
            "single" | "singleCompact" => &["oven"],
            "double" => &["doubleOven"],
            _ => &["fridge", "freezer", "fridgeFreezer"],
        },
        ("tallCabinet", "second") if layout == "singleCompact" => &["compactOven", "microwave", "coffee"],
        ("baseCabinet", "main") => &["dishwasher", "washer", "washerDryer", "fridge", "freezer", "wineCooler"],
        _ => &[],
    }
}

/// Whether an appliance fits this housing's slot; Ok(Some(text)) when it fits but needs checking.
pub fn fits(a: &ApplianceSpec, holder: &ProductConfig, slot: &str) -> Result<Option<String>, String> {
    let kinds = slot_kinds(holder, slot);
    if kinds.is_empty() {
        return Err("This unit has no space for that appliance.".into());
    }
    if !kinds.contains(&a.kind) {
        return Err(format!("This space is for {}.", kinds.iter().map(|k| words(k)).collect::<Vec<_>>().join(" or ")));
    }
    let w = holder.width_mm as f64;
    // Built-in appliances are 2–6 mm narrower than the 600 (or 450) mm unit they go in.
    if a.width > w + 1.0 {
        return Err(format!("It's {} mm wide; this unit is {} mm.", a.width, w));
    }
    // Built-in appliances are made a little narrower than the unit they go in: ovens, dishwashers
    // and washing machines by a few millimetres, integrated fridges and freezers by up to about 60.
    let slack = if matches!(a.kind, "fridge" | "freezer" | "fridgeFreezer" | "wineCooler") { 70.0 } else { 30.0 };
    if w - a.width > slack {
        return Err(format!("It's {} mm wide, for a {} mm unit; this unit is {} mm.", a.width, if a.width < 500.0 { 450 } else { 600 }, w));
    }
    let body = holder.height_mm as f64 - crate::products::leg_h(holder);
    let space = match (holder.kind.as_str(), a.kind) {
        ("ovenCabinet", "doubleOven") => 720.0,
        ("ovenCabinet", _) => 600.0,
        ("tallCabinet", "oven") => 600.0,
        ("tallCabinet", "doubleOven") => 888.0,
        ("tallCabinet", "compactOven" | "microwave" | "coffee") => 455.0,
        ("tallCabinet", _) => body - 20.0,
        _ => body + crate::products::leg_h(holder) + 40.0,
    };
    if a.height > space + 2.0 {
        return Err(format!("It's {} mm tall; the space is {} mm.", a.height, space));
    }
    let mut note = Vec::new();
    if a.height_assumed {
        note.push(format!("The retailer doesn't state its height, so it's shown {} mm tall (typical); check before ordering.", a.height));
    }
    if a.kind == "microwave" && space - a.height > 30.0 {
        note.push("A microwave is shorter than the 455 mm space: it needs the maker's fitting frame (or a filler) round it.".into());
    }
    if a.kind == "doubleOven" && holder.kind == "ovenCabinet" && !a.built_under {
        return Err("This double oven is for a tall housing; a base unit takes a built-under double oven.".into());
    }
    Ok(if note.is_empty() { None } else { Some(note.join(" ")) })
}

fn words(k: &str) -> &'static str {
    match k {
        "oven" => "a single oven",
        "doubleOven" => "a double oven",
        "compactOven" => "a compact oven",
        "microwave" => "a built-in microwave",
        "coffee" => "a coffee machine",
        "dishwasher" => "an integrated dishwasher",
        "washer" => "an integrated washing machine",
        "washerDryer" => "an integrated washer dryer",
        "fridge" => "an integrated fridge",
        "freezer" => "an integrated freezer",
        "fridgeFreezer" => "an integrated fridge freezer",
        "wineCooler" => "a wine cooler",
        _ => "an appliance",
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ApplianceChoice {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub price_pence: i64,
    pub ok: bool,
    pub note: String,
}

/// The catalogue appliances for a housing's slot: those that fit first, the rest with the reason.
/// Appliances of a kind the slot never takes aren't listed.
pub fn choices(holder: &ProductConfig, slot: &str) -> Vec<ApplianceChoice> {
    let kinds = slot_kinds(holder, slot);
    let mut v: Vec<ApplianceChoice> = crate::shop::items()
        .iter()
        .filter_map(|i| spec_of(i).map(|a| (i, a)))
        .filter(|(_, a)| kinds.contains(&a.kind))
        .map(|(i, a)| {
            let r = fits(&a, holder, slot);
            ApplianceChoice {
                key: i.key.clone(),
                name: i.name.clone(),
                retailer: i.retailer.clone(),
                price_pence: i.price_pence,
                ok: r.is_ok(),
                note: match r {
                    Ok(w) => w.unwrap_or_default(),
                    Err(e) => e,
                },
            }
        })
        .collect();
    v.sort_by(|a, b| b.ok.cmp(&a.ok).then(a.retailer.cmp(&b.retailer)).then(a.name.cmp(&b.name)));
    v
}

/// Integrated appliances that sit behind the housing's door (rather than showing their own front).
pub fn behind_door(a: &ApplianceSpec) -> bool {
    matches!(a.kind, "dishwasher" | "washer" | "washerDryer" | "fridge" | "freezer" | "fridgeFreezer" | "wineCooler")
}

/// An oven, microwave or similar filling a space from `bottom` to `top`, its front at `fz`: the
/// appliance's own front (finish, control strip with knobs or a touch display, door and window
/// shaped for its type). Without a chosen appliance, `generic` is the space's kind ("single",
/// "compact", "double") and a plain oven is drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw_oven(out: &mut Vec<Part>, name: &str, a: Option<&ApplianceSpec>, fallback_mat: &str, w: f64, bottom: f64, top: f64, fz: f64, generic: &str) {
    const GAP: f64 = 2.0;
    let kind = a.map(|a| a.kind).unwrap_or(match generic {
        "double" => "doubleOven",
        "compact" => "compactOven",
        _ => "oven",
    });
    let m = a.map(|a| a.material).unwrap_or(fallback_mat);
    let steel = "metal.brushed-steel";
    let touch = a.is_some_and(|a| a.touch);
    // The appliance sits centred in its space; a shorter one (a microwave in a 455 mm space)
    // leaves a black trim frame above and below.
    let ah = a.map(|a| a.height).unwrap_or(top - bottom).min(top - bottom);
    let (b, t) = {
        let mid = (bottom + top) / 2.0;
        (mid - ah / 2.0, mid + ah / 2.0)
    };
    if t - b < top - bottom - 10.0 {
        out.push(bx(&format!("{name}-frame-top"), "metal.black", [GAP, t, fz], [w - GAP, top, fz + 18.0]));
        out.push(bx(&format!("{name}-frame-bottom"), "metal.black", [GAP, bottom, fz], [w - GAP, b, fz + 18.0]));
    }
    let t = t - 2.0;
    if kind == "microwave" {
        // Side-hinged door with a window on the left, controls in a panel on the right.
        let split = w * 0.72;
        out.push(rbx(&format!("{name}-door"), m, [GAP, b + 2.0, fz], [split, t, fz + 22.0], 3.0));
        out.push(bx(&format!("{name}-window"), "appliance.oven-glass", [40.0, b + 50.0, fz + 22.0], [split - 50.0, t - 50.0, fz + 23.0]));
        out.push(rbx(&format!("{name}-panel"), m, [split + 2.0, b + 2.0, fz], [w - GAP, t, fz + 22.0], 3.0));
        if touch {
            out.push(bx(&format!("{name}-display"), "appliance.display", [split + 30.0, t - 70.0, fz + 22.0], [w - 30.0, t - 40.0, fz + 22.6]));
        } else {
            let cx = (split + w) / 2.0;
            for (i, cy) in [t - 90.0, b + (t - b) * 0.38].iter().enumerate() {
                out.push(Part { name: format!("{name}-knob{i}"), material: steel.into(), shape: Shape::Tube { from: [cx, *cy, fz + 22.0], to: [cx, *cy, fz + 38.0], radius: 20.0 } });
            }
        }
        out.push(bx(&format!("{name}-handle"), steel, [split - 30.0, b + 50.0, fz + 22.0], [split - 18.0, t - 50.0, fz + 40.0]));
        return;
    }
    if kind == "warmingDrawer" {
        out.push(rbx(&format!("{name}-drawer"), m, [GAP, b + 2.0, fz], [w - GAP, t, fz + 22.0], 3.0));
        out.push(bx(&format!("{name}-handle"), steel, [80.0, t - 40.0, fz + 40.0], [w - 80.0, t - 28.0, fz + 52.0]));
        return;
    }
    // Ovens: a control strip across the top, then one door (two for a double oven).
    let strip = if kind == "compactOven" { 80.0 } else { 90.0 };
    out.push(rbx(&format!("{name}-controls"), m, [GAP, t - strip, fz], [w - GAP, t, fz + 22.0], 3.0));
    if touch {
        // A flat display in the middle of a glass strip, with two flush rotary controls.
        out.push(bx(&format!("{name}-display"), "appliance.display", [w / 2.0 - 70.0, t - strip / 2.0 - 12.0, fz + 22.0], [w / 2.0 + 70.0, t - strip / 2.0 + 12.0, fz + 22.6]));
        for (i, x) in [w / 2.0 - 160.0, w / 2.0 + 160.0].iter().enumerate() {
            out.push(Part { name: format!("{name}-knob{i}"), material: steel.into(), shape: Shape::Tube { from: [*x, t - strip / 2.0, fz + 22.0], to: [*x, t - strip / 2.0, fz + 30.0], radius: 17.0 } });
        }
    } else {
        for i in 0..4 {
            let x = w / 2.0 - 120.0 + i as f64 * 80.0;
            let cy = t - strip / 2.0;
            out.push(Part { name: format!("{name}-knob{i}"), material: steel.into(), shape: Shape::Tube { from: [x, cy, fz + 22.0], to: [x, cy, fz + 38.0], radius: 14.0 } });
            out.push(bx(&format!("{name}-knob{i}-mark"), "shadow.gap", [x - 1.2, cy + 4.0, fz + 38.0], [x + 1.2, cy + 11.0, fz + 38.6]));
        }
    }
    let mut door = |n: &str, d0: f64, d1: f64| {
        out.push(rbx(&format!("{name}-{n}"), m, [GAP, d0, fz], [w - GAP, d1, fz + 24.0], 4.0));
        out.push(bx(&format!("{name}-{n}-window"), "appliance.oven-glass", [70.0, d0 + 60.0, fz + 24.0], [w - 70.0, d1 - 100.0, fz + 25.0]));
        out.push(bx(&format!("{name}-{n}-handle"), steel, [80.0, d1 - 60.0, fz + 46.0], [w - 80.0, d1 - 46.0, fz + 58.0]));
        for (i, x) in [80.0, w - 80.0].iter().enumerate() {
            out.push(bx(&format!("{name}-{n}-handle-post{i}"), steel, [x - 6.0, d1 - 58.0, fz + 24.0], [x + 6.0, d1 - 48.0, fz + 46.0]));
        }
    };
    let below = t - strip - 2.0;
    if kind == "doubleOven" {
        let split = below - (below - b - 2.0) * 0.38;
        door("top-door", split + 2.0, below);
        door("door", b + 2.0, split - 2.0);
    } else {
        door("door", b + 2.0, below);
    }
}

/// A cooker hood's type and finish from its name: chimney, angled (glass), canopy (built into a
/// wall cabinet or chimney breast), visor or island. Hung with its bottom 650 mm above a worktop
/// (about 1560 mm from the floor), the usual minimum over an electric hob.
pub fn hood_style(c: &mut ProductConfig, name: &str, notes: &mut Vec<String>) {
    let n = name.to_lowercase();
    c.mounting = "wall".into();
    c.style = if has(&n, &["angled", "angle", "inclined", "slanted"]) {
        "angled"
    } else if has(&n, &["canopy", "integrated", "built-in", "built in", "telescopic", "pull out"]) {
        "canopy"
    } else if has(&n, &["visor"]) {
        "visor"
    } else if has(&n, &["island"]) {
        "island"
    } else {
        "chimney"
    }
    .into();
    c.appliance_finish = if has(&n, &["black"]) {
        "appliance.black"
    } else if has(&n, &["white"]) {
        "appliance.white"
    } else if has(&n, &["graphite", "anthracite"]) {
        "appliance.graphite"
    } else {
        "appliance.steel"
    }
    .into();
    c.elevation_mm = 1560;
    // A chimney's sections slide into each other: it is shown cut to a 2.4 m ceiling.
    if c.height_mm > 840 && matches!(c.style.as_str(), "chimney" | "island") {
        notes.push(format!("Its chimney extends to {} mm; it is shown shortened to reach a 2.4 m ceiling.", c.height_mm));
        c.height_mm = 840;
    }
    notes.push("Hung with its bottom 650 mm above the worktop (about 1560 mm from the floor), the usual minimum over an electric hob; gas hobs often need more. Check the maker's instructions.".into());
    if c.style == "island" {
        notes.push("An island hood hangs from the ceiling over an island; here it is shown against the wall.".into());
    }
    if c.style == "canopy" {
        notes.push("A canopy hood is built into a wall cabinet or chimney breast; only its underside and front strip show.".into());
    }
}

/// A cooker hood in its own frame (back against the wall at z = 0, bottom at the elevation).
pub fn hood(c: &ProductConfig) -> Vec<Part> {
    let (w, h, d) = (c.width_mm as f64, c.height_mm as f64, c.depth_mm as f64);
    let y0 = c.elevation_mm.max(0) as f64;
    let m = if c.appliance_finish.is_empty() { "appliance.steel" } else { c.appliance_finish.as_str() };
    let mut out = Vec::new();
    let grille = |out: &mut Vec<Part>, x0: f64, x1: f64, z0: f64, z1: f64, y: f64| {
        // Grease filters on the underside: a dark panel with a few lines across.
        out.push(bx("hood-filter", "metal.anthracite", [x0, y - 0.6, z0], [x1, y, z1]));
        let n = ((x1 - x0) / 60.0).floor() as usize;
        for i in 1..n {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            out.push(bx(&format!("hood-filter-line{i}"), "shadow.gap", [x - 1.0, y - 0.9, z0 + 10.0], [x + 1.0, y - 0.6, z1 - 10.0]));
        }
        // Two lights.
        for (i, x) in [x0 + 70.0, x1 - 70.0].iter().enumerate() {
            out.push(Part { name: format!("hood-light{i}"), material: "light.led".into(), shape: Shape::Cylinder { base: [*x, y - 1.2, z1 - 40.0], radius: 22.0, height: 0.6 } });
        }
    };
    match c.style.as_str() {
        "angled" => {
            // A sloping glass front from near the wall at the top to its full depth at the bottom,
            // on a slim body against the wall.
            let body_d = 120.0_f64.min(d * 0.35);
            out.push(rbx("hood-body", m, [20.0, y0 + h * 0.55, 0.0], [w - 20.0, y0 + h, body_d], 3.0));
            let t = 8.0;
            let corners = [
                [0.0, y0, d - t],
                [w, y0, d - t],
                [0.0, y0 + h * 0.75, body_d - t],
                [w, y0 + h * 0.75, body_d - t],
                [0.0, y0, d],
                [w, y0, d],
                [0.0, y0 + h * 0.75, body_d],
                [w, y0 + h * 0.75, body_d],
            ];
            out.push(Part { name: "hood-glass".into(), material: "appliance.black-glass".into(), shape: Shape::Hexa { corners } });
            out.push(rbx("hood-base", m, [0.0, y0, body_d * 0.5], [w, y0 + 40.0, d - 10.0], 2.0));
            grille(&mut out, 30.0, w - 30.0, body_d * 0.6, d - 30.0, y0);
        }
        "canopy" => {
            // Only the underside and a front strip show below the cabinet it's built into.
            out.push(rbx("hood-canopy", m, [0.0, y0, 0.0], [w, y0 + h.min(60.0), d], 2.0));
            out.push(rbx("hood-front-strip", m, [0.0, y0, d - 30.0], [w, y0 + h.min(60.0), d + 4.0], 2.0));
            grille(&mut out, 25.0, w - 25.0, 30.0, d - 40.0, y0);
        }
        "visor" => {
            out.push(rbx("hood-body", m, [0.0, y0 + 30.0, 0.0], [w, y0 + h.max(120.0), d * 0.7], 3.0));
            out.push(rbx("hood-visor", "appliance.black-glass", [0.0, y0, d * 0.4], [w, y0 + 30.0, d], 3.0));
            grille(&mut out, 25.0, w - 25.0, 20.0, d * 0.65, y0 + 30.0);
        }
        _ => {
            // Chimney: a shallow canopy, sloping up to a chimney that runs up the wall.
            let base_h = 55.0_f64.min(h * 0.2);
            out.push(rbx("hood-canopy", m, [0.0, y0, 0.0], [w, y0 + base_h, d], 2.0));
            let (cw, cd) = (260.0_f64.min(w * 0.5), 240.0_f64.min(d * 0.6));
            let slope_top = y0 + base_h + (h * 0.22).clamp(60.0, 200.0);
            let cx = w / 2.0;
            let corners = [
                [0.0, y0 + base_h, 0.0],
                [w, y0 + base_h, 0.0],
                [cx - cw / 2.0, slope_top, 0.0],
                [cx + cw / 2.0, slope_top, 0.0],
                [0.0, y0 + base_h, d],
                [w, y0 + base_h, d],
                [cx - cw / 2.0, slope_top, cd],
                [cx + cw / 2.0, slope_top, cd],
            ];
            out.push(Part { name: "hood-slope".into(), material: m.into(), shape: Shape::Hexa { corners } });
            if y0 + h > slope_top + 20.0 {
                out.push(bx("hood-chimney", m, [cx - cw / 2.0, slope_top, 0.0], [cx + cw / 2.0, y0 + h, cd]));
            }
            // Push-button controls on the canopy's front edge.
            for i in 0..4 {
                let x = cx - 60.0 + i as f64 * 40.0;
                out.push(bx(&format!("hood-button{i}"), "metal.black", [x - 12.0, y0 + base_h * 0.3, d], [x + 12.0, y0 + base_h * 0.7, d + 3.0]));
            }
            grille(&mut out, 30.0, w - 30.0, 30.0, d - 30.0, y0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appliances_are_recognised_and_offered_only_where_they_fit() {
        let all: Vec<ApplianceSpec> = crate::shop::items().iter().filter_map(spec_of).collect();
        assert!(all.len() >= 100, "{}", all.len());
        let other = all.iter().filter(|a| a.kind == "other").count();
        assert!(other * 10 < all.len(), "{other} appliances not recognised");
        let oven_unit = crate::products::defaults().into_iter().find(|c| c.kind == "ovenCabinet").expect("oven unit");
        let list = choices(&oven_unit, "main");
        assert!(list.iter().any(|c| c.ok), "some oven fits a 600 mm oven housing");
        assert!(list.iter().all(|c| !c.name.to_lowercase().contains("dishwasher")));
        let mut base = crate::products::defaults().into_iter().find(|c| c.kind == "baseCabinet").expect("base");
        base.width_mm = 600;
        let dw = choices(&base, "main");
        assert!(dw.iter().any(|c| c.ok && c.name.to_lowercase().contains("dishwasher")));
        let slim = all.iter().find(|a| a.kind == "dishwasher" && a.width < 470.0).expect("a slimline dishwasher");
        assert!(fits(slim, &base, "main").is_err(), "a 450 dishwasher doesn't fill a 600 unit");
        base.width_mm = 450;
        assert!(fits(slim, &base, "main").is_ok());
    }

    #[test]
    fn catalogue_hoods_are_drawn_by_type() {
        let mut seen = std::collections::BTreeSet::new();
        for i in crate::shop::items().iter().filter(|i| i.spec.kind == "hood") {
            let c0 = crate::catalogue::test_conn();
            let p = crate::shop::add_to_catalogue(&c0, &i.key).expect("add");
            let fit = crate::products::from_catalogue(&p);
            if let Some(c) = fit.config {
                let parts = crate::products::generate(&c);
                assert!(parts.len() >= 3, "{}", i.name);
                seen.insert(c.style.clone());
            } else {
                assert_eq!(fit.status, "needs-sizes", "{}: {}", i.name, fit.message);
            }
        }
        assert!(seen.contains("chimney") && seen.len() >= 2, "{seen:?}");
    }

    #[test]
    fn a_chosen_oven_changes_what_is_drawn() {
        let a = crate::shop::items().iter().filter_map(spec_of).find(|a| a.kind == "microwave").expect("microwave");
        let mut plain = Vec::new();
        draw_oven(&mut plain, "o", None, "appliance.black-glass", 600.0, 1000.0, 1455.0, 560.0, "compact");
        let mut mw = Vec::new();
        draw_oven(&mut mw, "o", Some(&a), "appliance.black-glass", 600.0, 1000.0, 1455.0, 560.0, "compact");
        assert!(mw.iter().any(|p| p.name == "o-panel") && !plain.iter().any(|p| p.name == "o-panel"));
    }
}
