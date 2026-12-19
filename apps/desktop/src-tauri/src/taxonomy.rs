//! The room-first product organisation: each room has the categories shown when browsing it.
//! Products may also use a category of their own; these lists are what the screens suggest.

/// (id, label). Products are tagged with these ids. A product with no room suits every room.
pub const ROOMS: [(&str, &str); 6] = [
    ("kitchen", "Kitchen"),
    ("bathroom", "Bathroom"),
    ("bedroom", "Bedroom and storage"),
    ("utility", "Utility room"),
    ("flooring", "Floors, walls and paint"),
    ("general", "Lighting, doors and general"),
];

/// The categories shown when browsing each room, in order (the same in the Shop, My Catalogue and
/// the designer). Products are shown under these (see `shown`), whatever older category they were
/// stored with.
pub const CATEGORIES: [(&str, &[&str]); 6] = [
    (
        "kitchen",
        &[
            "Base cabinets",
            "Wall cabinets",
            "Tall cabinets",
            "Corner cabinets",
            "Drawer cabinets",
            "Doors and handles",
            "Kitchen finishing",
            "Worktops",
            "Sinks and taps",
            "Appliances",
            "Splashbacks",
            "Accessories",
        ],
    ),
    (
        "bathroom",
        &[
            "Baths",
            "Shower baths",
            "Shower enclosures",
            "Shower trays",
            "Shower fittings",
            "Toilets",
            "Basins",
            "Bathroom furniture",
            "Mirrors",
            "Towel rails and radiators",
            "Wall panels",
            "Wall panel trims",
            "Tiles",
            "Taps",
            "Accessories",
        ],
    ),
    (
        "bedroom",
        &["Beds", "Mattresses", "Bedside tables", "Wardrobes", "Chests of drawers", "Storage", "Handles and accessories"],
    ),
    (
        "utility",
        &["Units and cabinets", "Sinks and taps", "Appliances", "Storage and shelving"],
    ),
    (
        "flooring",
        &[
            "Laminate",
            "LVT",
            "Vinyl",
            "Porcelain tiles",
            "Ceramic tiles",
            "Wood flooring",
            "Carpet",
            "Underlay and accessories",
            "Paint and finishes",
            "Splashbacks",
        ],
    ),
    (
        "general",
        &[
            "Lighting and electrical fittings",
            "Internal doors",
            "Door handles and ironmongery",
            "Timber and sheet materials",
            "Fixings and adhesives",
            "Tools",
        ],
    ),
];

/// Categories used before 0.3 (still accepted, and shown under their new place by `shown`).
const OLDER: [(&str, &[&str]); 4] = [
    ("kitchen", &["Drawer units", "Sink units", "Cabinet doors and panels", "Handles", "Hobs", "Ovens", "Fridges and freezers", "Other appliances"]),
    ("bathroom", &["Vanity units", "Bathroom cabinets"]),
    ("bedroom", &["Shelving and storage"]),
    ("flooring", &["Wall panels", "Panel trims"]),
];

/// Where a product is shown: (room, category, subcategory). Older categories are merged into the
/// plainer ones above (hobs, ovens and fridges under Appliances; vanity units and cabinets under
/// Bathroom furniture; wall panels with the bathroom), with the old name kept as the subcategory
/// where it helps.
pub fn shown(room: &str, category: &str, kind: &str, style: &str, mounting: &str, name: &str) -> (String, String, String) {
    let sub = subcategory(kind, style, mounting, name).to_string();
    let s = |r: &str, c: &str, sc: &str| (r.to_string(), c.to_string(), sc.to_string());
    match (room, category) {
        ("kitchen", "Base cabinets" | "Wall cabinets") if sub.starts_with("Corner") => s("kitchen", "Corner cabinets", &sub),
        ("kitchen", "Drawer units") => s("kitchen", "Drawer cabinets", &sub),
        ("kitchen", "Sink units") => s("kitchen", "Base cabinets", "Sink units"),
        ("kitchen", "Hobs" | "Ovens" | "Fridges and freezers" | "Other appliances") => {
            s("kitchen", "Appliances", if sub.is_empty() { category } else { &sub })
        }
        ("kitchen", "Cabinet doors and panels" | "Handles") => s("kitchen", "Doors and handles", category),
        ("bathroom", "Baths") if sub == "Shower baths" => s("bathroom", "Shower baths", ""),
        ("bathroom", "Vanity units") => s("bathroom", "Bathroom furniture", &if sub.is_empty() { "Vanity units".to_string() } else { format!("Vanity units, {}", sub.to_lowercase()) }),
        ("bathroom", "Bathroom cabinets") => s("bathroom", "Bathroom furniture", if sub.is_empty() { category } else { &sub }),
        ("bedroom", "Shelving and storage") => s("bedroom", "Storage", &sub),
        ("flooring", "Wall panels") => s("bathroom", "Wall panels", &sub),
        ("flooring", "Panel trims") => s("bathroom", "Wall panel trims", &sub),
        _ => s(room, category, &sub),
    }
}

/// Whether `category` is one of the app's categories for `room`.
pub fn is_category(room: &str, category: &str) -> bool {
    CATEGORIES.iter().chain(OLDER.iter()).any(|(r, cats)| *r == room && cats.contains(&category))
}

pub fn is_room(id: &str) -> bool {
    ROOMS.iter().any(|(r, _)| *r == id)
}

pub fn room_ids() -> Vec<&'static str> {
    ROOMS.iter().map(|(r, _)| *r).collect()
}

/// Words in a product name or breadcrumb that point to a room and category. Checked in order,
/// first match wins, so more specific phrases come first. These are guesses and are always
/// shown to the user for confirmation.
const KEYWORDS: &[(&str, &str, &str)] = &[
    ("basin tap", "bathroom", "Taps"),
    ("bath tap", "bathroom", "Taps"),
    ("shower tray", "bathroom", "Shower trays"),
    ("shower enclosure", "bathroom", "Shower enclosures"),
    ("shower", "bathroom", "Shower enclosures"),
    ("vanity", "bathroom", "Vanity units"),
    ("basin", "bathroom", "Basins"),
    ("toilet", "bathroom", "Toilets"),
    ("cistern", "bathroom", "Toilets"),
    (" wc ", "bathroom", "Toilets"),
    ("bath ", "bathroom", "Baths"),
    ("bathroom cabinet", "bathroom", "Bathroom cabinets"),
    ("mirror cabinet", "bathroom", "Bathroom cabinets"),
    ("mirror", "bathroom", "Mirrors"),
    ("towel rail", "bathroom", "Towel rails and radiators"),
    ("towel radiator", "bathroom", "Towel rails and radiators"),
    ("radiator", "bathroom", "Towel rails and radiators"),
    ("toilet roll holder", "bathroom", "Accessories"),
    ("towel ring", "bathroom", "Accessories"),
    ("robe hook", "bathroom", "Accessories"),
    ("worktop", "kitchen", "Worktops"),
    ("splashback", "kitchen", "Splashbacks"),
    ("kitchen tap", "kitchen", "Sinks and taps"),
    ("kitchen sink", "kitchen", "Sinks and taps"),
    ("sink unit", "kitchen", "Sink units"),
    ("sink base", "kitchen", "Sink units"),
    ("sink", "kitchen", "Sinks and taps"),
    ("mixer tap", "kitchen", "Sinks and taps"),
    ("tap", "kitchen", "Sinks and taps"),
    ("drawer unit", "kitchen", "Drawer units"),
    ("drawer base", "kitchen", "Drawer units"),
    ("pan drawer", "kitchen", "Drawer units"),
    ("base unit", "kitchen", "Base cabinets"),
    ("base cabinet", "kitchen", "Base cabinets"),
    ("wall unit", "kitchen", "Wall cabinets"),
    ("wall cabinet", "kitchen", "Wall cabinets"),
    ("tall unit", "kitchen", "Tall cabinets"),
    ("tall cabinet", "kitchen", "Tall cabinets"),
    ("larder", "kitchen", "Tall cabinets"),
    ("handle", "kitchen", "Handles"),
    ("knob", "kitchen", "Handles"),
    ("cabinet door", "kitchen", "Cabinet doors and panels"),
    ("drawer front", "kitchen", "Cabinet doors and panels"),
    ("end panel", "kitchen", "Cabinet doors and panels"),
    ("internal door", "general", "Internal doors"),
    ("door", "kitchen", "Cabinet doors and panels"),
    ("dishwasher", "kitchen", "Other appliances"),
    ("oven", "kitchen", "Ovens"),
    ("hob", "kitchen", "Hobs"),
    ("extractor", "kitchen", "Other appliances"),
    ("fridge", "kitchen", "Fridges and freezers"),
    ("freezer", "kitchen", "Fridges and freezers"),
    ("wardrobe", "bedroom", "Wardrobes"),
    ("bedside", "bedroom", "Bedside tables"),
    ("chest of drawers", "bedroom", "Chests of drawers"),
    ("bed frame", "bedroom", "Beds"),
    ("wall panel", "flooring", "Wall panels"),
    ("laminate", "flooring", "Laminate"),
    ("lvt", "flooring", "LVT"),
    ("luxury vinyl", "flooring", "LVT"),
    ("vinyl", "flooring", "Vinyl"),
    ("porcelain", "flooring", "Porcelain tiles"),
    ("ceramic", "flooring", "Ceramic tiles"),
    ("engineered", "flooring", "Wood flooring"),
    ("solid wood", "flooring", "Wood flooring"),
    ("carpet", "flooring", "Carpet"),
    ("underlay", "flooring", "Underlay and accessories"),
    ("paint", "flooring", "Paint and finishes"),
    ("flooring", "flooring", ""),
];

/// A (room, category) suggestion from a product name and its breadcrumb text, or nothing.
pub fn guess(text: &str) -> Option<(&'static str, &'static str)> {
    // Whole words only (so "cover" is not "oven"), with a plural accepted.
    let words: Vec<String> = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect();
    let t = format!(" {} ", words.join(" "));
    KEYWORDS
        .iter()
        .find(|(k, _, _)| {
            let k = k.trim();
            t.contains(&format!(" {k} ")) || t.contains(&format!(" {k}s ")) || t.contains(&format!(" {k}es "))
        })
        .map(|(_, r, c)| (*r, *c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_list_belongs_to_a_room() {
        for (room, cats) in CATEGORIES {
            assert!(is_room(room), "{room}");
            assert!(!cats.is_empty());
        }
        assert_eq!(CATEGORIES.len(), ROOMS.len());
    }

    #[test]
    fn keyword_guesses_use_known_rooms_and_categories() {
        for (_, room, cat) in KEYWORDS {
            assert!(is_room(room), "{room}");
            // Older category names are still accepted (and shown in the plain ones).
            assert!(cat.is_empty() || is_category(room, cat), "{room}/{cat}");
        }
        assert_eq!(guess("Oak effect worktop 3m"), Some(("kitchen", "Worktops")));
        assert_eq!(guess("Basin tap, chrome"), Some(("bathroom", "Taps")));
        assert_eq!(guess("Chrome mixer tap"), Some(("kitchen", "Sinks and taps")));
        assert_eq!(guess("Plain white thing"), None);
        assert_eq!(guess("Recovered cover"), None, "no partial-word matches");
        assert_eq!(guess("Tall unit"), Some(("kitchen", "Tall cabinets")));
        assert_eq!(guess("Base units"), Some(("kitchen", "Base cabinets")), "plurals match");
        assert_eq!(guess("Wickes Ohio Sage Wall Unit 600mm"), Some(("kitchen", "Wall cabinets")));
        // A unit sold "with doors" is still a unit, not a door.
        assert_eq!(
            guess("Kitchen Kit Base Unit 1000mm W Shaker Cabinet Door Ultra Matt Cashmere"),
            Some(("kitchen", "Base cabinets"))
        );
    }
}

/// The subcategory a product is listed under within its category (the same everywhere: Shop, My
/// Catalogue and the designer), worked out from what kind of product it is and how it is built or
/// fitted, or from words in its name where that is the only clue. Empty when the category isn't split.
pub fn subcategory(kind: &str, style: &str, mounting: &str, name: &str) -> &'static str {
    let n = name.to_lowercase();
    let has = |w: &str| n.contains(w);
    match kind {
        "baseCabinet" if style.to_lowercase().contains("corner") => "Corner units",
        "baseCabinet" => "Door units",
        "ovenCabinet" => "Under-oven housings",
        "wallCabinet" if has("corner") => "Corner wall units",
        "wallCabinet" if has("glass") || has("glazed") => "Glazed wall units",
        "wallCabinet" => "Wall units",
        "tallCabinet" if has("oven") || has("housing") || has("appliance") => "Oven and appliance housings",
        "tallCabinet" if has("larder") => "Larders",
        "tallCabinet" => "Tall units",
        "hob" if style == "gas" || has("gas") => "Gas hobs",
        "hob" if has("induction") => "Induction hobs",
        "hob" if has("ceramic") => "Ceramic hobs",
        "hob" => "Electric hobs",
        "hood" => "Cooker hoods",
        "integrated" | "fridge" | "oven" | "appliance" => {
            if has("fridge freezer") || has("fridge-freezer") || has("fridgefreezer") {
                "Fridge freezers"
            } else if has("freezer") {
                "Freezers"
            } else if has("fridge") || has("refrigerator") {
                "Fridges"
            } else if has("dishwasher") {
                "Dishwashers"
            } else if has("washer dryer") || has("washing machine") {
                "Washing machines"
            } else if has("microwave") {
                "Microwaves"
            } else if has("double oven") {
                "Double ovens"
            } else if has("oven") {
                "Single ovens"
            } else {
                ""
            }
        }
        "worktop" if has("laminate") => "Laminate worktops",
        "worktop" if has("quartz") || has("granite") || has("stone") => "Stone and quartz",
        "kitchenTrim" if has("plinth") => "Plinths",
        "kitchenTrim" if has("cornice") || has("pelmet") || has("deco strip") || has("moulding") => "Cornice and pelmet",
        "kitchenTrim" if has("filler") || has("blanking") => "Fillers",
        "kitchenTrim" => "End and cover panels",
        "worktop" if has("solid") || has("oak") || has("wood") || has("walnut") || has("beech") => "Solid wood",
        "worktop" if has("compact") => "Compact worktops",
        "worktop" => "Worktops",
        "toilet" => match style {
            "closeCoupled" => "Close-coupled",
            "backToWall" => "Back-to-wall",
            "wallHung" => "Wall-hung",
            _ => "",
        },
        "basin" => match crate::features::basin_fitting(name).unwrap_or(style) {
            "pedestal" => "Full pedestal",
            "semiPedestal" => "Semi-pedestal",
            "countertop" => "Countertop",
            "semiRecessed" => "Semi-recessed",
            "vanityTop" => "Vanity tops (basin built in)",
            _ if mounting == "wall" => "Wall-hung",
            _ => "",
        },
        "vanityUnit" => match mounting {
            "wall" => "Wall-hung",
            "floor" => "Floor-standing",
            _ => "",
        },
        "bath" => match style {
            "freestanding" => "Freestanding",
            s if s.starts_with("showerBath") || s.starts_with("pShaped") || s.starts_with("lShaped") => "Shower baths",
            "corner" => "Corner baths",
            _ => "Straight baths",
        },
        "showerTray" => match style {
            "quadrant" => "Quadrant",
            "offsetQuadrant" => "Offset quadrant",
            "square" => "Square",
            _ => "Rectangular",
        },
        "towelRail" => "Heated towel rails",
        "radiator" => "Radiators",
        "mirrorCabinet" => "Mirror cabinets",
        "bathroomWallCabinet" => "Wall cabinets",
        "tallBathroomCabinet" => "Tall cabinets",
        "mirror" if has("led") || has("illuminated") || has("light") => "Illuminated mirrors",
        "mirror" => "Mirrors",
        "wardrobe" if style == "sliding" || has("sliding") => "Sliding door",
        "wardrobe" => "Hinged door",
        "panelTrim" if has("internal corner") || has("inner corner") || has("type a ") => "Internal corners",
        "panelTrim" if has("external corner") || has("outer corner") || has("type b ") => "External corners",
        "panelTrim" if has("end cap") || has("end trim") || has("panel profile") => "End caps",
        "panelTrim" if has("joint") || has("h-section") => "Straight joints",
        "panelTrim" => "Other profiles",
        "tap" if has("pull") || has("spray") => "Pull-out and spray taps",
        "tap" if has("kitchen") => "Kitchen mixer taps",
        "tap" if has("tall") || has("xl") => "Tall basin mixers",
        "tap" => "Basin mixers",
        "showerKit" => "Shower kits",
        "showerGlass" if has("bath screen") => "Bath screens",
        "showerGlass" if has("side panel") => "Side panels",
        "showerGlass" if has("door") && has("only") => "Shower doors",
        "showerGlass" => "Enclosures",
        "ceilingLight" if has("bathroom") || has("ip44") => "Bathroom ceiling lights",
        "ceilingLight" => "Ceiling lights",
        _ => "",
    }
}

#[cfg(test)]
mod subcategory_tests {
    use super::subcategory;

    #[test]
    fn products_fall_into_plain_subcategories() {
        assert_eq!(subcategory("baseCabinet", "lCornerRight", "", "Ohio corner unit"), "Corner units");
        assert_eq!(subcategory("tallCabinet", "", "", "Tall oven housing 600"), "Oven and appliance housings");
        assert_eq!(subcategory("integrated", "", "", "Integrated fridge freezer 70/30"), "Fridge freezers");
        assert_eq!(subcategory("vanityUnit", "", "wall", "Vanity"), "Wall-hung");
        assert_eq!(subcategory("bath", "pShapedLeft", "", "P-shaped shower bath"), "Shower baths");
        assert_eq!(subcategory("chestOfDrawers", "", "", "MALM"), "");
    }

    #[test]
    fn older_categories_are_shown_in_the_plain_ones() {
        use super::{is_category, shown, CATEGORIES};
        let cat = |r: &str, c: &str, k: &str, st: &str, n: &str| shown(r, c, k, st, "", n);
        assert_eq!(cat("kitchen", "Hobs", "hob", "", "Induction hob").1, "Appliances");
        assert_eq!(cat("kitchen", "Base cabinets", "baseCabinet", "lCornerRight", "Corner unit").1, "Corner cabinets");
        assert_eq!(cat("bathroom", "Baths", "bath", "pShapedLeft", "P-shaped shower bath").1, "Shower baths");
        assert_eq!(cat("bathroom", "Vanity units", "vanityUnit", "", "Vanity").1, "Bathroom furniture");
        let panel = cat("flooring", "Wall panels", "surface", "", "Shower panel");
        assert_eq!((panel.0.as_str(), panel.1.as_str()), ("bathroom", "Wall panels"));
        // Everything shown is in the room's list, so nothing is hidden from browsing.
        for i in crate::shop::items() {
            let (r, c, _) = shown(&i.room, &i.category, &i.spec.kind, &i.spec.style, &i.spec.mounting, &i.name);
            assert!(CATEGORIES.iter().any(|(rr, cs)| *rr == r && cs.contains(&c.as_str())), "{}: {r} / {c}", i.key);
            assert!(is_category(&i.room, &i.category));
        }
    }
}
