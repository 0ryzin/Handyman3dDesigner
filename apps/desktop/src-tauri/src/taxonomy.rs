//! The room-first product organisation: each room has the categories shown when browsing it.
//! Products may also use a category of their own; these lists are what the screens suggest.

/// (id, label). Products are tagged with these ids. A product with no room suits every room.
pub const ROOMS: [(&str, &str); 6] = [
    ("kitchen", "Kitchen"),
    ("bathroom", "Bathroom"),
    ("bedroom", "Bedroom and storage"),
    ("utility", "Utility room"),
    ("flooring", "Flooring and walls"),
    ("general", "Doors and general"),
];

pub const CATEGORIES: [(&str, &[&str]); 6] = [
    (
        "kitchen",
        &[
            "Base cabinets",
            "Wall cabinets",
            "Tall cabinets",
            "Drawer units",
            "Sink units",
            "Worktops",
            "Cabinet doors and panels",
            "Handles",
            "Sinks and taps",
            "Hobs",
            "Ovens",
            "Fridges and freezers",
            "Splashbacks",
            "Other appliances",
        ],
    ),
    (
        "bathroom",
        &[
            "Toilets",
            "Basins",
            "Vanity units",
            "Baths",
            "Shower enclosures",
            "Shower trays",
            "Taps",
            "Bathroom cabinets",
            "Mirrors",
            "Towel rails and radiators",
            "Wall panels",
            "Tiles",
            "Accessories",
        ],
    ),
    (
        "bedroom",
        &[
            "Wardrobes",
            "Beds",
            "Chests of drawers",
            "Bedside tables",
            "Shelving and storage",
            "Handles and accessories",
        ],
    ),
    (
        "utility",
        &["Units and cabinets", "Sinks and taps", "Appliances", "Storage and shelving"],
    ),
    (
        "flooring",
        &[
            "Laminate",
            "Vinyl",
            "LVT",
            "Ceramic tiles",
            "Porcelain tiles",
            "Carpet",
            "Wood flooring",
            "Wall panels",
            "Panel trims",
            "Splashbacks",
            "Paint and finishes",
            "Underlay and accessories",
        ],
    ),
    (
        "general",
        &[
            "Internal doors",
            "Door handles and ironmongery",
            "Timber and sheet materials",
            "Lighting and electrical fittings",
            "Fixings and adhesives",
            "Tools",
        ],
    ),
];

/// Whether `category` is one of the app's categories for `room`.
pub fn is_category(room: &str, category: &str) -> bool {
    CATEGORIES.iter().any(|(r, cats)| *r == room && cats.contains(&category))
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
            let cats = CATEGORIES.iter().find(|(r, _)| r == room).map(|(_, c)| *c).unwrap_or(&[]);
            assert!(cat.is_empty() || cats.contains(cat), "{room}/{cat}");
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
        "worktop" if has("solid") || has("oak") || has("wood") || has("walnut") || has("beech") => "Solid wood",
        "worktop" if has("compact") => "Compact worktops",
        "worktop" => "Worktops",
        "toilet" => match style {
            "closeCoupled" => "Close-coupled",
            "backToWall" => "Back-to-wall",
            "wallHung" => "Wall-hung",
            _ => "",
        },
        "basin" => match style {
            "pedestal" => "Full pedestal",
            "semiPedestal" => "Semi-pedestal",
            "countertop" => "Countertop",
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
}
