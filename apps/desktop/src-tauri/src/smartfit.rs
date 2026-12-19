//! Smart Fit: how placed wall panels meet, and the real joining profiles and trims that go there.
//!
//! Smart Cut (in `materials`) works out the panels to buy and how to cut them. Smart Fit looks at
//! where those panels meet each other, the room's corners and the open air:
//!
//! * a **straight join** where two sheets meet on a flat wall (inside one area, or two areas side
//!   by side);
//! * an **internal corner** where panels on two walls meet in a corner that faces into the room,
//!   and an **external corner** where they meet round a corner that sticks out;
//! * an **exposed edge** where a run of panels stops on a wall, and an **exposed top** where it
//!   stops below the ceiling.
//!
//! Each kind of meeting is matched to a profile of the panel's own system (Splashwall laminate,
//! Splashwall composite, Aquadry, Multipanel, Aqua Wall…) in the catalogue, in the finish chosen
//! for the area, and counted in whole lengths. Nothing is added where the maker says none is
//! needed (tongue and groove or post-formed edges), and profiles a panel kit already contains are
//! taken off what is to be bought, so nothing is counted twice.

use crate::design::{PanelArea, RoomView};
use crate::shop::ShopItem;
use serde::Serialize;

/// Two edges closer than this (mm) meet.
const TOUCH: f64 = 5.0;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Join {
    /// "straight", "internalCorner", "externalCorner", "edge" or "top".
    pub kind: String,
    pub wall: usize,
    /// Where along the wall (mm from its start); for "top", where the run starts and ends.
    pub at_mm: f64,
    pub to_mm: f64,
    /// Height range for vertical joins, or the height of a top edge (both the same).
    pub bottom_mm: f64,
    pub top_mm: f64,
    /// Panel areas involved.
    pub areas: Vec<String>,
    /// The profile role it needs ("straightJoint", "internalCorner", "externalCorner", "endCap"),
    /// or empty when none is needed.
    pub role: String,
    /// The catalogue product chosen for it, if one fits.
    pub product: Option<String>,
    /// Why, in plain words.
    pub reason: String,
    /// What Smart Fit would pick by itself (the product shown may be the user's choice instead).
    pub suggested: Option<String>,
    /// Other profiles of the same panel system that do this job, for the user to choose from.
    pub alternatives: Vec<String>,
    /// Their names with length and price, for the list the user picks from.
    pub alternative_names: Vec<String>,
    /// True when the user chose the product (or chose to leave it out).
    pub overridden: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FitLine {
    pub key: String,
    pub name: String,
    pub retailer: String,
    pub code: String,
    pub role: String,
    /// Lengths needed for the joins, before any that come in panel kits.
    pub needed: i64,
    /// Lengths that come in the panel kits bought.
    pub in_kits: i64,
    /// Lengths to buy.
    pub to_buy: i64,
    pub length_mm: i64,
    pub unit_price_pence: i64,
    pub total_pence: i64,
    pub notes: Vec<String>,
}

pub fn item(key: &str) -> Option<&'static ShopItem> {
    let k = key.strip_prefix("shop:").unwrap_or(key);
    crate::shop::items().iter().find(|i| i.key == k)
}

fn opt<'a>(i: &'a ShopItem, k: &str) -> &'a str {
    i.spec.options.get(k).map(String::as_str).unwrap_or("")
}

/// How a panel product's sheets join edge to edge: "hJoint", "tongueGroove", "postformed" or
/// "unknown".
pub fn joint_of(i: &ShopItem) -> &str {
    match opt(i, "panelJoint") {
        "" => "unknown",
        j => j,
    }
}

/// The trim finishes a panel's system comes in, most common first.
pub fn finishes_for(panel_key: &str) -> Vec<String> {
    let Some(p) = item(panel_key) else { return Vec::new() };
    let system = opt(p, "trimSystem");
    if system.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for t in crate::shop::items().iter().filter(|t| t.spec.kind == "panelTrim" && opt(t, "trimSystem") == system) {
        let f = opt(t, "trimFinish").to_string();
        if !out.contains(&f) {
            out.push(f);
        }
    }
    let rank = |f: &str| ["White", "Chrome", "Polished Silver effect", "Satin Anodised Silver effect", "Satin Anodised", "Satin", "Bright Polished", "Matt Black", "Black", "Brushed Brass", "Hessian"].iter().position(|x| *x == f).unwrap_or(99);
    out.sort_by_key(|f| rank(f));
    out
}

/// The profile of `role` for the panel's system in `finish` (or the first finish that has one),
/// shortest length that covers `len` mm, else the longest.
fn profile(panel: &ShopItem, role: &str, finish: &str, len: f64) -> Option<&'static ShopItem> {
    let system = opt(panel, "trimSystem");
    if system.is_empty() {
        return None;
    }
    let all: Vec<&ShopItem> = crate::shop::items().iter().filter(|t| t.spec.kind == "panelTrim" && opt(t, "trimSystem") == system && opt(t, "trimRole") == role).collect();
    let pick = |list: Vec<&'static ShopItem>| -> Option<&'static ShopItem> {
        let mut l = list;
        l.sort_by_key(|t| t.depth_mm);
        l.iter().find(|t| t.depth_mm as f64 >= len - 1.0).copied().or_else(|| l.last().copied())
    };
    let same: Vec<&ShopItem> = all.iter().copied().filter(|t| finish.is_empty() || opt(t, "trimFinish") == finish).collect();
    if !same.is_empty() {
        return pick(same);
    }
    let first = finishes_for(&format!("shop:{}", panel.key)).into_iter().find(|f| all.iter().any(|t| opt(t, "trimFinish") == f))?;
    pick(all.into_iter().filter(|t| opt(t, "trimFinish") == first).collect())
}

/// Every profile of the panel's system that does `role`, in any finish or length.
fn alternatives(panel: &ShopItem, role: &str) -> Vec<String> {
    let system = opt(panel, "trimSystem");
    if system.is_empty() {
        return Vec::new();
    }
    crate::shop::items().iter().filter(|t| t.spec.kind == "panelTrim" && opt(t, "trimSystem") == system && opt(t, "trimRole") == role).map(|t| t.key.clone()).collect()
}

/// Whether the corner at the end of wall `i` (where wall i+1 starts) faces into the room.
fn corner_is_internal(room: &RoomView, i: usize) -> bool {
    let n = room.walls.len();
    let a = &room.walls[i];
    let b = &room.walls[(i + 1) % n];
    let db = [b.end[0] - b.start[0], b.end[1] - b.start[1]];
    // Turning towards the room (away from wall i's outside) makes a corner you stand inside.
    db[0] * -a.outward[0] + db[1] * -a.outward[1] > 0.0
}

fn overlap(a0: f64, a1: f64, b0: f64, b1: f64) -> (f64, f64) {
    (a0.max(b0), a1.min(b1))
}

/// Every meeting of placed panels with each other, corners and open edges.
pub fn joins(room: &RoomView) -> Vec<Join> {
    let ceiling = room.ceiling_mm as f64;
    let n = room.walls.len();
    let mut out: Vec<Join> = Vec::new();
    let areas = &room.panel_areas;
    let finish_of = |a: &PanelArea| a.trim_finish.clone();
    let mut push = |kind: &str, a: &PanelArea, at: f64, to: f64, y0: f64, y1: f64, others: &[&PanelArea], role_for: &dyn Fn(&ShopItem) -> (String, String)| {
        let Some(p) = item(&a.key) else { return };
        let (role, mut reason) = role_for(p);
        let suggested = if role.is_empty() {
            None
        } else {
            let len = if kind == "top" { to - at } else { y1 - y0 };
            let found = profile(p, &role, &finish_of(a), len.min(2400.0)).map(|t| t.key.clone());
            if found.is_none() && !role.is_empty() {
                reason.push_str(" No matching profile for this panel is in the catalogue, so add one by hand.");
            }
            found
        };
        let alternatives = if role.is_empty() { Vec::new() } else { alternatives(p, &role) };
        let alternative_names = alternatives
            .iter()
            .filter_map(|k| item(k))
            .map(|t| format!("{} ({} mm{})", t.name, t.depth_mm, if t.price_pence > 0 { format!(", £{:.2}", t.price_pence as f64 / 100.0) } else { String::new() }))
            .collect();
        // The user's own choice for this kind of profile on this area wins over the suggestion.
        let (product, overridden) = match a.fit_choices.get(&role).map(String::as_str) {
            Some("none") if !role.is_empty() => {
                reason.push_str(" You chose to leave this profile out.");
                (None, true)
            }
            Some(k) if !role.is_empty() && alternatives.iter().any(|x| x == k) => {
                reason.push_str(" You chose this profile instead of Smart Fit's suggestion.");
                (Some(k.to_string()), true)
            }
            _ => (suggested.clone(), false),
        };
        let mut ids = vec![a.id.clone()];
        ids.extend(others.iter().map(|o| o.id.clone()));
        out.push(Join { kind: kind.into(), wall: a.wall, at_mm: at, to_mm: to, bottom_mm: y0, top_mm: y1, areas: ids, role, product, reason, suggested, alternatives, alternative_names, overridden });
    };
    for a in areas {
        let Some(p) = item(&a.key) else { continue };
        let w = &room.walls[a.wall];
        let (pw, _, _) = crate::panels::sheet(p);
        let joint = joint_of(p).to_string();
        let straight_role = |_: &ShopItem| -> (String, String) {
            match joint.as_str() {
                "hJoint" => ("straightJoint".into(), "Two square-edged panels meet: they are joined with a straight (H) joint profile.".into()),
                "tongueGroove" => (String::new(), "The panels join by their tongue and groove: no profile is needed.".into()),
                "postformed" => (String::new(), "The panels have post-formed edges that join without trims (as the retailer says).".into()),
                _ => (String::new(), "The retailer doesn't say how these panels join: check the maker's fitting guide.".into()),
            }
        };
        // Joins between sheets inside the area.
        let mut u = a.from_mm + pw;
        while u < a.to_mm - TOUCH {
            push("straight", a, u, u, a.bottom_mm, a.top_mm, &[], &straight_role);
            u += pw;
        }
        // The two ends of the area.
        for (end, at) in [(0, a.from_mm), (1, a.to_mm)] {
            // Another area on the same wall meeting this end (counted once, from its left end).
            let beside: Vec<&PanelArea> = areas
                .iter()
                .filter(|b| b.id != a.id && b.wall == a.wall && (if end == 0 { (b.to_mm - at).abs() < TOUCH } else { (b.from_mm - at).abs() < TOUCH }))
                .filter(|b| overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm).1 - overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm).0 > 10.0)
                .collect();
            if let Some(b) = beside.first() {
                if end == 1 {
                    let (y0, y1) = overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm);
                    let same_system = item(&b.key).is_some_and(|bp| opt(bp, "trimSystem") == opt(p, "trimSystem") && joint_of(bp) == joint);
                    if same_system {
                        push("straight", a, at, at, y0, y1, &[*b], &straight_role);
                    } else {
                        let r = |_: &ShopItem| ("endCap".to_string(), "Two different panels meet: each edge is finished with its own end cap.".to_string());
                        push("edge", a, at, at, y0, y1, &[*b], &r);
                        push("edge", b, at, at, y0, y1, &[a], &r);
                    }
                }
                continue;
            }
            // In a corner: the area reaches the wall's start or end.
            let at_start = end == 0 && at < TOUCH;
            let at_end = end == 1 && at > w.length_mm - TOUCH;
            if at_start || at_end {
                let (other_wall, corner_i) = if at_start { ((a.wall + n - 1) % n, (a.wall + n - 1) % n) } else { ((a.wall + 1) % n, a.wall) };
                let other_len = room.walls[other_wall].length_mm;
                let partner: Vec<&PanelArea> = areas
                    .iter()
                    .filter(|b| b.wall == other_wall && (if at_start { b.to_mm > other_len - TOUCH } else { b.from_mm < TOUCH }))
                    .filter(|b| overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm).1 > overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm).0 + 10.0)
                    .collect();
                let internal = corner_is_internal(room, corner_i);
                if let Some(b) = partner.first() {
                    // Counted once: from the area whose wall comes first round the room.
                    if at_end {
                        let (y0, y1) = overlap(a.bottom_mm, a.top_mm, b.bottom_mm, b.top_mm);
                        let (kind, role, why) = if internal {
                            ("internalCorner", "internalCorner", "Panels on two walls meet in an inside corner.")
                        } else {
                            ("externalCorner", "externalCorner", "Panels on two walls meet round a corner that sticks out.")
                        };
                        let r = |_: &ShopItem| (if joint == "postformed" && internal { String::new() } else { role.to_string() }, why.to_string());
                        push(kind, a, at, at, y0, y1, &[*b], &r);
                    }
                    continue;
                }
                if internal {
                    // Against a bare wall in an inside corner: the edge is tucked into the corner.
                    let r = |_: &ShopItem| ("endCap".to_string(), "The panels stop in a corner against an unpanelled wall: the edge is finished with an end cap (or sealed, as the maker's guide allows).".to_string());
                    push("edge", a, at, at, a.bottom_mm, a.top_mm, &[], &r);
                } else {
                    let r = |_: &ShopItem| ("externalCorner".to_string(), "The panels end on a corner that sticks out: an external corner profile covers the edge.".to_string());
                    push("edge", a, at, at, a.bottom_mm, a.top_mm, &[], &r);
                }
                continue;
            }
            let r = |pp: &ShopItem| (if joint_of(pp) == "postformed" { String::new() } else { "endCap".to_string() }, "The panels stop part-way along the wall: the open edge is finished with an end cap.".to_string());
            push("edge", a, at, at, a.bottom_mm, a.top_mm, &[], &r);
        }
        // The top, where the panels stop below the ceiling.
        if a.top_mm < ceiling - TOUCH {
            let r = |pp: &ShopItem| (if joint_of(pp) == "postformed" { String::new() } else { "endCap".to_string() }, "The panels stop below the ceiling: the top edge is finished with an end cap.".to_string());
            push("top", a, a.from_mm, a.to_mm, a.top_mm, a.top_mm, &[], &r);
        }
    }
    out
}

/// What the joins need, product by product: lengths needed, those in the panel kits, to buy.
pub fn lines(room: &RoomView, kits_bought: &[(String, i64)]) -> Vec<FitLine> {
    let js = joins(room);
    let mut out: Vec<FitLine> = Vec::new();
    for j in &js {
        let Some(key) = &j.product else { continue };
        let Some(t) = item(key) else { continue };
        let len = (t.depth_mm as f64).max(1.0);
        // A vertical join takes whole lengths (profiles aren't joined mid-height); a top run is
        // made up of lengths end to end.
        let span = if j.kind == "top" { j.to_mm - j.at_mm } else { j.top_mm - j.bottom_mm };
        let pieces = (span / len - 1e-6).ceil().max(1.0) as i64;
        match out.iter_mut().find(|l| l.key == t.key) {
            Some(l) => l.needed += pieces,
            None => out.push(FitLine {
                key: t.key.clone(),
                name: t.name.clone(),
                retailer: t.retailer.clone(),
                code: t.code.clone(),
                role: j.role.clone(),
                needed: pieces,
                in_kits: 0,
                to_buy: 0,
                length_mm: t.depth_mm,
                unit_price_pence: t.price_pence,
                total_pence: 0,
                notes: Vec::new(),
            }),
        }
    }
    // Profiles that come in the panel kits bought: taken off what is to be bought, role by role.
    let mut free: Vec<(String, i64)> = Vec::new();
    for (key, kits) in kits_bought {
        let Some(p) = item(key) else { continue };
        for part in opt(p, "kitIncludes").split(',').filter(|s| !s.is_empty()) {
            let mut it = part.split(':');
            let (role, n) = (it.next().unwrap_or(""), it.next().and_then(|n| n.parse::<i64>().ok()).unwrap_or(0));
            match free.iter_mut().find(|f| f.0 == role) {
                Some(f) => f.1 += n * kits,
                None => free.push((role.to_string(), n * kits)),
            }
        }
    }
    for l in &mut out {
        if let Some(f) = free.iter_mut().find(|f| f.0 == l.role) {
            let used = f.1.min(l.needed);
            l.in_kits = used;
            f.1 -= used;
            if used > 0 {
                l.notes.push(format!("{used} come{} in the panel kit{}.", if used == 1 { "s" } else { "" }, if used == 1 { "" } else { "s" }));
            }
        }
        l.to_buy = l.needed - l.in_kits;
        l.total_pence = l.to_buy * l.unit_price_pence;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::PanelArea;

    fn area(id: &str, wall: usize, key: &str, from: f64, to: f64, top: f64) -> PanelArea {
        PanelArea { id: id.into(), wall, key: format!("shop:{key}"), from_mm: from, to_mm: to, bottom_mm: 0.0, top_mm: top, trim_finish: String::new(), fit_choices: Default::default() }
    }

    #[test]
    fn a_two_wall_shower_gets_one_inside_corner_and_two_end_caps() {
        let mut room = crate::design::tests_support::rect_room(1700.0, 900.0, 2400);
        // Splashwall 2-sided composite kit on the back wall's last 900 mm and the end wall.
        let n = room.walls.len();
        let back = 0;
        let side = 1 % n;
        let lb = room.walls[back].length_mm;
        room.panel_areas = vec![area("W1", back, "bq-splashwall-tile-2side-white", lb - 900.0, lb, 2400.0), area("W2", side, "bq-splashwall-tile-2side-white", 0.0, 900.0, 2400.0)];
        let js = joins(&room);
        let corners: Vec<&Join> = js.iter().filter(|j| j.kind == "internalCorner").collect();
        assert_eq!(corners.len(), 1, "{js:#?}");
        assert!(corners[0].product.as_deref().is_some_and(|k| k.starts_with("bq-trim-")));
        assert_eq!(js.iter().filter(|j| j.kind == "edge").count(), 2, "{js:#?}");
        assert!(!js.iter().any(|j| j.kind == "top"), "full height: no top trim");
        // The kit's own corner and end caps cover all of them: nothing extra to buy.
        let ls = lines(&room, &[("shop:bq-splashwall-tile-2side-white".into(), 1)]);
        assert!(ls.iter().all(|l| l.to_buy == 0), "{ls:#?}");
    }

    #[test]
    fn tongue_and_groove_panels_need_no_joining_strips_but_square_edged_ones_do() {
        let mut room = crate::design::tests_support::rect_room(3000.0, 2000.0, 2400);
        room.panel_areas = vec![area("W1", 0, "wk-panel-288958", 600.0, 1800.0, 2000.0)];
        let js = joins(&room);
        let straight: Vec<&Join> = js.iter().filter(|j| j.kind == "straight").collect();
        assert_eq!(straight.len(), 1);
        assert!(straight[0].role.is_empty() && straight[0].product.is_none());
        // Two open ends and a top edge, each with a Multipanel end cap.
        assert_eq!(js.iter().filter(|j| j.role == "endCap" && j.product.is_some()).count(), 3, "{js:#?}");
        room.panel_areas = vec![area("W1", 0, "bq-splashwall-white-concrete", 600.0, 3000.0, 2400.0)];
        let js = joins(&room);
        assert!(js.iter().any(|j| j.kind == "straight" && j.role == "straightJoint" && j.product.is_some()));
        // Laminate panels in white: the white end caps and joints are chosen.
        let ls = lines(&room, &[]);
        assert!(ls.iter().all(|l| l.to_buy > 0 && l.unit_price_pence > 0));
    }

    #[test]
    fn the_user_can_leave_out_or_swap_a_suggested_profile() {
        let mut room = crate::design::tests_support::rect_room(1700.0, 900.0, 2400);
        let lb = room.walls[0].length_mm;
        room.panel_areas = vec![area("W1", 0, "bq-splashwall-tile-2side-white", lb - 900.0, lb, 2400.0), area("W2", 1, "bq-splashwall-tile-2side-white", 0.0, 900.0, 2400.0)];
        let before = lines(&room, &[]);
        let corner = joins(&room).into_iter().find(|j| j.kind == "internalCorner").expect("a corner");
        assert!(!corner.overridden && corner.product.is_some() && corner.product == corner.suggested);
        // Leave the inside corner profile out: it is no longer bought.
        room.panel_areas[0].fit_choices.insert("internalCorner".into(), "none".into());
        let j = joins(&room).into_iter().find(|j| j.kind == "internalCorner").expect("a corner");
        assert!(j.overridden && j.product.is_none() && j.reason.contains("leave"));
        let after = lines(&room, &[]);
        assert!(after.iter().all(|l| l.role != "internalCorner"));
        assert!(before.iter().any(|l| l.role == "internalCorner"));
        // Swap it for another of the same system: that one is bought instead.
        if let Some(other) = corner.alternatives.iter().find(|k| Some(*k) != corner.suggested.as_ref()) {
            room.panel_areas[0].fit_choices.insert("internalCorner".into(), other.clone());
            assert!(lines(&room, &[]).iter().any(|l| &l.key == other));
        }
        // A choice that isn't a profile of this system is ignored.
        room.panel_areas[0].fit_choices.insert("internalCorner".into(), "wk-something-else".into());
        assert_eq!(joins(&room).into_iter().find(|j| j.kind == "internalCorner").expect("a corner").product, corner.suggested);
    }
}
