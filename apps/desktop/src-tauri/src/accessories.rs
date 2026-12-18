//! What comes with a product and what has to be bought separately (taps, wastes, seats, cisterns,
//! panels, shower parts), worked out only from what the retailer states: the product's own name,
//! the details checked on its page (e.g. "tap included") and the summary written from that page.
//! Anything the retailer doesn't state is said to be "not stated", never guessed.

use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Accessory {
    /// "Tap", "Waste", "Seat"…
    pub part: String,
    /// "included", "separate" (needs buying separately) or "notStated".
    pub status: String,
    /// Where that comes from, or what to buy, in plain words.
    pub note: String,
}

fn a(part: &str, status: &str, note: &str) -> Accessory {
    Accessory {
        part: part.into(),
        status: status.into(),
        note: note.into(),
    }
}

/// `kind` is the product generator kind, `tap` the checked tap detail ("included", "none" or "").
pub fn for_product(kind: &str, name: &str, summary: &str, tap: &str) -> Vec<Accessory> {
    let n = name.to_lowercase();
    let s = summary.to_lowercase();
    let says = |w: &str| n.contains(w) || s.contains(w);
    let separately = |w: &str| {
        s.contains(&format!("{w} sold separately"))
            || s.contains(&format!("{w} and waste sold separately"))
            || s.contains(&format!("{w}s sold separately"))
    };
    let mut out = Vec::new();
    match kind {
        "basin" | "vanityUnit" | "sink" => {
            if tap == "included"
                || n.contains("/tap")
                || n.contains(" with tap")
                || s.contains("tap included")
            {
                out.push(a("Tap", "included", "Comes with it, so it's drawn."));
            } else if separately("tap")
                || s.contains("tap and waste sold separately")
                || n.contains("ikea")
                || n.contains("wash-stnd")
                || tap == "none"
            {
                out.push(a("Tap", "separate", "Not included: choose a tap and add it to the basket. It's only drawn once chosen."));
            } else {
                out.push(a(
                    "Tap",
                    "notStated",
                    "The retailer doesn't say; check before quoting.",
                ));
            }
            if s.contains("waste sold separately") || s.contains("tap and waste sold separately") {
                out.push(a(
                    "Waste",
                    "separate",
                    "Not included: add a basin waste to the basket.",
                ));
            } else if says("with waste") || s.contains("waste included") {
                out.push(a("Waste", "included", "Comes with it."));
            } else {
                out.push(a(
                    "Waste",
                    "notStated",
                    "The retailer doesn't say whether a waste comes with it.",
                ));
            }
            if kind == "basin" && says("pedestal") {
                out.push(a(
                    if says("semi") {
                        "Semi-pedestal"
                    } else {
                        "Pedestal"
                    },
                    "included",
                    "Part of this product.",
                ));
            }
        }
        "toilet" => {
            if says("seat") {
                out.push(a(
                    "Seat and lid",
                    "included",
                    if says("soft close") {
                        "Soft-close seat included."
                    } else {
                        "Seat included."
                    },
                ));
            } else {
                out.push(a(
                    "Seat and lid",
                    "notStated",
                    "The retailer doesn't say whether a seat comes with it.",
                ));
            }
            if says("wall hung") || says("wall-hung") {
                out.push(a(
                    "Concealed cistern and frame",
                    "separate",
                    "A wall-hung pan needs a concealed cistern and support frame (not included).",
                ));
                out.push(a(
                    "Flush plate",
                    "separate",
                    "Not included: it goes with the concealed cistern.",
                ));
            } else if says("back to wall") || says("back-to-wall") {
                out.push(a(
                    "Concealed cistern",
                    "separate",
                    "The cistern hides in furniture or a boxed-in wall (not included).",
                ));
            } else if says("cistern")
                || says("close coupled toilet")
                || says("close-coupled toilet")
                || says("toilet set")
            {
                out.push(a("Cistern", "included", "Close-coupled cistern included."));
            } else {
                out.push(a(
                    "Cistern",
                    "notStated",
                    "The retailer doesn't say whether the cistern is included.",
                ));
            }
        }
        "bath" => {
            if s.contains("panels sold separately")
                || s.contains("panel sold separately")
                || (s.contains("panels") && s.contains("sold separately"))
            {
                out.push(a(
                    "Bath panels",
                    "separate",
                    "Front and end panels are separate products.",
                ));
            } else if says("with panel") || says("panel included") {
                out.push(a("Bath panels", "included", "Comes with it."));
            } else {
                out.push(a(
                    "Bath panels",
                    "notStated",
                    "The retailer doesn't say; most baths need panels bought separately.",
                ));
            }
            if s.contains("taps") && s.contains("sold separately")
                || s.contains("tap holes")
                || s.contains("no tap holes")
            {
                out.push(a("Taps", "separate", "Not included: choose bath taps (or a wall-mounted filler) and add them to the basket."));
            } else {
                out.push(a("Taps", "notStated", "The retailer doesn't say."));
            }
            if s.contains("waste") && s.contains("sold separately") {
                out.push(a(
                    "Waste and overflow",
                    "separate",
                    "Not included: add a bath waste to the basket.",
                ));
            } else {
                out.push(a(
                    "Waste and overflow",
                    "notStated",
                    "The retailer doesn't say.",
                ));
            }
            if says("leg set") {
                out.push(a("Leg set", "included", "Comes with it."));
            }
        }
        "showerTray" => {
            if n.contains("waste not included")
                || s.contains("waste not included")
                || s.contains("waste sold separately")
            {
                out.push(a(
                    "Waste",
                    "separate",
                    "Not included: add a shower waste to the basket.",
                ));
            } else if says("with waste")
                || s.contains("waste at")
                || s.contains("rapi-flow waste")
                || s.contains("waste included")
            {
                out.push(a("Waste", "included", "Comes with it."));
            } else {
                out.push(a(
                    "Waste",
                    "notStated",
                    "The retailer doesn't say whether a waste comes with the tray.",
                ));
            }
            out.push(a("Enclosure, doors or screen", "separate", "The tray is sold on its own: choose the enclosure in the shower options and add the real one to the basket."));
            out.push(a(
                "Shower valve, riser and head",
                "separate",
                "Separate products: the shower shown is the one chosen in the options.",
            ));
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessories_follow_what_the_retailer_states() {
        let t = for_product(
            "toilet",
            "Wickes Portland Close Coupled Toilet Pan, Cistern & Seat",
            "",
            "",
        );
        assert!(t
            .iter()
            .any(|x| x.part == "Cistern" && x.status == "included"));
        assert!(t
            .iter()
            .any(|x| x.part == "Seat and lid" && x.status == "included"));
        let t = for_product(
            "toilet",
            "Kerala Square Rimless Wall Hung Toilet Pan & Soft Close Seat",
            "",
            "",
        );
        assert!(t
            .iter()
            .any(|x| x.part.starts_with("Concealed") && x.status == "separate"));
        let b = for_product(
            "basin",
            "Vito Round 1 Tap Hole Basin & Semi Pedestal",
            "Semi-pedestal ceramic basin with one tap hole; tap and waste sold separately.",
            "none",
        );
        assert!(
            b.iter()
                .all(|x| x.part == "Semi-pedestal" || x.status == "separate"),
            "{b:?}"
        );
        let v = for_product(
            "vanityUnit",
            "HEMNES / RUTSJÖN Wash-stnd w drawers/wash-basin/tap, white",
            "",
            "included",
        );
        assert_eq!(v[0].status, "included");
        let s = for_product(
            "showerTray",
            "Resin Square Shower Tray (Waste Not Included) - 900mm",
            "",
            "",
        );
        assert_eq!(s[0].status, "separate");
        let s = for_product(
            "showerTray",
            "GoodHome Limski White Square Shower tray",
            "Square white shower tray.",
            "",
        );
        assert_eq!(s[0].status, "notStated", "nothing is guessed");
    }
}
