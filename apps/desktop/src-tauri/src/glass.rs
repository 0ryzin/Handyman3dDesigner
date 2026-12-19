//! Real shower glass from the catalogue (enclosures, doors, walk-in panels, bath screens), chosen
//! on the shower tray or bath it goes on. The glass is drawn as the type the product is (sliding,
//! pivot, hinged, folding, quadrant, walk-in panel; fixed or hinged bath screen) at the tray's
//! size, and offered only where its stated width suits the tray (it goes in the basket with it).

use crate::products::ProductConfig;

fn has(n: &str, w: &[&str]) -> bool {
    w.iter().any(|x| n.contains(x))
}

/// The enclosure (tray) or screen (bath) type a glass product is, and whether it is frosted.
pub fn kind_of(i: &crate::shop::ShopItem) -> Option<(&'static str, bool)> {
    if i.spec.kind != "showerGlass" {
        return None;
    }
    let n = format!("{} {}", i.name, i.spec.options.get("glassType").cloned().unwrap_or_default()).to_lowercase();
    let frosted = has(&n, &["frosted", "obscure", "privacy"]);
    let k = if n.contains("bath screen") || n.contains("bath shower screen") {
        if has(&n, &["hinged", "fold", "pivot"]) { "bath:hinged" } else { "bath:fixed" }
    } else if n.contains("quadrant") {
        if n.contains("offset") { "offsetQuadrant" } else { "quadrant" }
    } else if has(&n, &["walk in", "walk-in", "wet room", "wetroom", "walkin"]) {
        "walkIn"
    } else if has(&n, &["corner entry"]) {
        "cornerEntry"
    } else if has(&n, &["bifold", "bi-fold", "folding", "fold"]) {
        "bifold"
    } else if has(&n, &["pivot"]) {
        "pivot"
    } else if has(&n, &["sliding", "slider"]) {
        "sliding"
    } else if has(&n, &["hinged"]) {
        "hinged"
    } else {
        return None;
    };
    Some((k, frosted))
}

/// The chosen glass (`glassKey`) as its type, if any.
pub fn chosen(c: &ProductConfig) -> Option<(&'static str, bool, String)> {
    let key = c.options.get("glassKey")?;
    let i = crate::shop::items().iter().find(|i| &i.key == key)?;
    kind_of(i).map(|(k, f)| (k, f, i.name.clone()))
}

/// Catalogue glass for this tray or bath: fitting first, the rest with why.
pub fn choices(holder: &ProductConfig) -> Vec<crate::taps::TapChoice> {
    let (w, d) = (holder.width_mm as f64, holder.depth_mm as f64);
    let mut v: Vec<crate::taps::TapChoice> = crate::shop::items()
        .iter()
        .filter_map(|i| kind_of(i).map(|k| (i, k.0)))
        .filter_map(|(i, k)| {
            let bath = k.starts_with("bath:");
            let gw = i.width_mm as f64;
            let note = match holder.kind.as_str() {
                "bath" if !bath => return None,
                "showerTray" if bath => return None,
                "bath" => String::new(),
                "showerTray" if k.contains("uadrant") => {
                    if (gw - w).abs() > 30.0 || (k == "quadrant" && (w - d).abs() > 30.0) {
                        format!("For a {gw:.0} mm quadrant tray; this tray is {w:.0} × {d:.0} mm.")
                    } else {
                        String::new()
                    }
                }
                "showerTray" if k == "walkIn" => {
                    if gw > w + 30.0 && gw > d + 30.0 { format!("{gw:.0} mm wide: wider than this tray.") } else { String::new() }
                }
                "showerTray" => {
                    if (gw - w).abs() > 40.0 && (gw - d).abs() > 40.0 { format!("Made for a {gw:.0} mm opening; this tray is {w:.0} × {d:.0} mm.") } else { String::new() }
                }
                _ => return None,
            };
            Some(crate::taps::TapChoice { key: i.key.clone(), name: i.name.clone(), retailer: i.retailer.clone(), price_pence: i.price_pence, ok: note.is_empty(), note })
        })
        .collect();
    v.sort_by(|a, b| b.ok.cmp(&a.ok).then(a.name.cmp(&b.name)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_is_recognised_and_offered_for_the_right_tray() {
        let all: Vec<_> = crate::shop::items().iter().filter(|i| i.spec.kind == "showerGlass").collect();
        let known = all.iter().filter(|i| kind_of(i).is_some()).count();
        assert!(known * 10 >= all.len() * 8, "{known} of {} recognised", all.len());
        let mut tray = crate::products::defaults().into_iter().find(|c| c.kind == "showerTray").expect("tray");
        tray.width_mm = 800;
        tray.depth_mm = 800;
        let list = choices(&tray);
        assert!(list.iter().all(|c| !c.name.to_lowercase().contains("bath screen")));
        assert!(list.iter().any(|c| c.ok && c.name.contains("800")), "an 800 quadrant fits an 800 tray");
    }
}
