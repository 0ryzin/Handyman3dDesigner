//! The room-first product organisation: each room has the categories shown when browsing it.
//! Products may also use a category of their own; these lists are what the screens suggest.

/// (id, label). Products are tagged with these ids. A product with no room suits every room.
pub const ROOMS: [(&str, &str); 6] = [
    ("kitchen", "Kitchen"),
    ("bathroom", "Bathroom"),
    ("bedroom", "Bedroom"),
    ("utility", "Utility room"),
    ("flooring", "Flooring"),
    ("general", "General materials"),
];

pub const CATEGORIES: [(&str, &[&str]); 6] = [
    ("kitchen", &["Kitchen cabinets", "Cabinet doors and panels", "Worktops", "Sinks", "Taps", "Handles", "Appliances", "Storage and accessories"]),
    ("bathroom", &["Baths", "Showers", "Basins and vanity units", "Toilets", "Taps and mixers", "Bathroom furniture and storage", "Tiles and wall panels", "Accessories"]),
    ("bedroom", &["Wardrobes", "Beds", "Chests and drawers", "Bedside tables", "Shelving and storage", "Handles and accessories"]),
    ("utility", &["Units and cabinets", "Sinks and taps", "Appliances", "Storage and shelving", "Accessories"]),
    ("flooring", &["Laminate", "Vinyl and LVT", "Engineered wood", "Carpet", "Tiles", "Underlay and accessories"]),
    ("general", &["Doors and ironmongery", "Timber and sheet materials", "Paint and decorating", "Lighting and electrical fittings", "Fixings and adhesives", "Tools"]),
];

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
    ("basin tap", "bathroom", "Taps and mixers"),
    ("bath tap", "bathroom", "Taps and mixers"),
    ("shower", "bathroom", "Showers"),
    ("vanity", "bathroom", "Basins and vanity units"),
    ("basin", "bathroom", "Basins and vanity units"),
    ("toilet", "bathroom", "Toilets"),
    ("cistern", "bathroom", "Toilets"),
    (" wc ", "bathroom", "Toilets"),
    ("bath ", "bathroom", "Baths"),
    ("worktop", "kitchen", "Worktops"),
    ("kitchen tap", "kitchen", "Taps"),
    ("kitchen sink", "kitchen", "Sinks"),
    ("sink", "kitchen", "Sinks"),
    ("mixer tap", "kitchen", "Taps"),
    ("tap", "kitchen", "Taps"),
    ("handle", "kitchen", "Handles"),
    ("knob", "kitchen", "Handles"),
    ("cabinet door", "kitchen", "Cabinet doors and panels"),
    ("door", "kitchen", "Cabinet doors and panels"),
    ("end panel", "kitchen", "Cabinet doors and panels"),
    ("dishwasher", "kitchen", "Appliances"),
    ("oven", "kitchen", "Appliances"),
    ("hob", "kitchen", "Appliances"),
    ("extractor", "kitchen", "Appliances"),
    ("fridge", "kitchen", "Appliances"),
    ("freezer", "kitchen", "Appliances"),
    ("base unit", "kitchen", "Kitchen cabinets"),
    ("wall unit", "kitchen", "Kitchen cabinets"),
    ("tall unit", "kitchen", "Kitchen cabinets"),
    ("kitchen cabinet", "kitchen", "Kitchen cabinets"),
    ("wardrobe", "bedroom", "Wardrobes"),
    ("bedside", "bedroom", "Bedside tables"),
    ("chest of drawers", "bedroom", "Chests and drawers"),
    ("bed frame", "bedroom", "Beds"),
    ("laminate", "flooring", "Laminate"),
    ("vinyl", "flooring", "Vinyl and LVT"),
    ("lvt", "flooring", "Vinyl and LVT"),
    ("engineered", "flooring", "Engineered wood"),
    ("carpet", "flooring", "Carpet"),
    ("underlay", "flooring", "Underlay and accessories"),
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
        assert_eq!(guess("Basin tap, chrome"), Some(("bathroom", "Taps and mixers")));
        assert_eq!(guess("Chrome mixer tap"), Some(("kitchen", "Taps")));
        assert_eq!(guess("Plain white thing"), None);
        assert_eq!(guess("Recovered cover"), None, "no partial-word matches");
        assert_eq!(guess("Tall unit"), Some(("kitchen", "Kitchen cabinets")));
        assert_eq!(guess("Base units"), Some(("kitchen", "Kitchen cabinets")), "plurals match");
    }
}
