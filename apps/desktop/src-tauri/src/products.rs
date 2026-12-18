//! Generic, configurable products built from their real parts.
//!
//! A product is a [`ProductConfig`] (what it is and how it is set up: sizes, door style, colours,
//! doors, drawers, handles, shelves, plinth, worktop). [`generate`] turns it into parts — sides,
//! base, back, shelves, doors with shaker frames, drawer fronts, handles, plinth, worktop, appliance
//! fronts — each a box or a short cylinder in the product's own frame:
//!
//! * x runs along the width from the product's left side (0) to its right side (`width`),
//! * y is height above the floor,
//! * z runs from the back (0, against the wall) to the front.
//!
//! The same generator serves any retailer's product with compatible construction: a catalogue
//! product only supplies its real dimensions (and, later, a link to it).

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

thread_local! {
    /// A cut-out for a sink standing on this unit's worktop, set while its model is generated in a
    /// room (see `generate_with_cutout`).
    static CUTOUT: std::cell::Cell<Option<[f64; 4]>> = const { std::cell::Cell::new(None) };
}

/// A unit's model with a cut-out [x0, x1, z0, z1] in its worktop (for a sink standing on it).
pub fn generate_with_cutout(c: &ProductConfig, cut: Option<[f64; 4]>) -> Vec<Part> {
    CUTOUT.with(|k| k.set(cut));
    let parts = generate(c);
    CUTOUT.with(|k| k.set(None));
    parts
}

/// How finely curves and rounded edges are drawn: 1 = Standard, 2 = High, 3 = Final render only
/// (never used for the live design view, to keep it light on an ordinary laptop).
static DETAIL: AtomicU8 = AtomicU8::new(1);

/// Sets the drawing detail (from the app's Standard / High quality setting).
pub fn set_detail(level: u8) {
    DETAIL.store(level.clamp(1, 3), Ordering::Relaxed);
}

/// How many sides a round shape of radius `r` (mm) gets: enough that big circles (round mirrors,
/// rainfall heads) stay smooth, without wasting triangles on thin rails.
pub fn round_segments(r: f64) -> usize {
    if detail() >= 3 {
        ((r * 1.4) as usize).clamp(36, 160)
    } else if detail() >= 2 {
        ((r * 0.9) as usize).clamp(24, 96)
    } else {
        ((r * 0.5) as usize).clamp(14, 64)
    }
}

/// Current drawing detail (1, 2 or 3).
pub fn detail() -> u8 {
    DETAIL.load(Ordering::Relaxed)
}

/// Standard UK kitchen sizes (mm).
pub const PLINTH: f64 = 150.0;

/// Leg (plinth) height of a floor-standing kitchen unit: 150 mm unless it was levelled with its
/// neighbours (adjustable legs, as a fitter would set them), kept in `options["legMm"]`.
pub fn leg_h(c: &ProductConfig) -> f64 {
    c.options
        .get("legMm")
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v.clamp(50.0, 300.0))
        .unwrap_or(PLINTH)
}
pub const BASE_CARCASS_H: f64 = 720.0;
pub const BASE_DEPTH: f64 = 575.0;
pub const WORKTOP_T: f64 = 38.0;
pub const WORKTOP_D: f64 = 600.0;
pub const WALL_DEPTH: f64 = 320.0;
pub const WALL_H: f64 = 720.0;
pub const WALL_BOTTOM: f64 = 1450.0;
pub const TALL_CARCASS_H: f64 = 1970.0;
const PANEL: f64 = 18.0;
const BACK: f64 = 8.0;
pub(crate) const DOOR_T: f64 = 18.0;
const GAP: f64 = 3.0;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProductConfig {
    /// "baseCabinet", "wallCabinet", "tallCabinet", "drawerCabinet", "sinkCabinet", "ovenCabinet",
    /// "worktop", "hob", "fridge".
    pub kind: String,
    pub width_mm: i64,
    /// Overall height of the product (for base units: carcass + plinth, not the worktop).
    pub height_mm: i64,
    pub depth_mm: i64,
    /// "shaker" or "slab".
    #[serde(default = "shaker")]
    pub door_style: String,
    /// Finish key of the doors and drawer fronts (e.g. "front.sage").
    #[serde(default)]
    pub front: String,
    /// Finish key of the cabinet body.
    #[serde(default = "carcass_white")]
    pub carcass: String,
    #[serde(default)]
    pub doors: u32,
    #[serde(default)]
    pub drawers: u32,
    /// "bar", "knob", "cup" or "none".
    #[serde(default = "bar")]
    pub handle: String,
    /// Finish key of the handles.
    #[serde(default = "steel")]
    pub handle_finish: String,
    #[serde(default)]
    pub shelves: u32,
    #[serde(default)]
    pub plinth: bool,
    /// A worktop on top (base units).
    #[serde(default)]
    pub worktop: bool,
    #[serde(default)]
    pub worktop_finish: String,
    /// Height of the product's underside above the floor (wall units, hobs).
    #[serde(default)]
    pub elevation_mm: i64,
    /// Appliance finish (fridge body, oven, hob).
    #[serde(default)]
    pub appliance_finish: String,
    /// The catalogue product this represents, if any, with a copy of what identifies it, so the
    /// placed item still says what to buy even if the catalogue entry is later removed.
    #[serde(default)]
    pub source: Option<SourceRef>,
    /// "floor" or "wall" (vanity units, toilets, basins).
    #[serde(default)]
    pub mounting: String,
    /// Vanity unit basin: "inset" (the basin is the top), "countertop" (a bowl on a flat top) or "none".
    #[serde(default)]
    pub basin: String,
    /// Type within a kind: toilet "closeCoupled", "backToWall" or "wallHung"; basin "pedestal" or
    /// "wallHung"; bath "straight" or "freestanding"; shower tray "rectangle" or "quadrant";
    /// chest of drawers "twoColumns".
    #[serde(default)]
    pub style: String,
    /// Colour of ceramic or acrylic parts (e.g. "sanitary.white").
    #[serde(default)]
    pub sanitary: String,
    /// Tap shown on a basin, vanity or bath: "" or "none", "mixer" or "pillars".
    #[serde(default)]
    pub tap: String,
    /// The tap comes with the product (otherwise it's an extra, chosen separately).
    #[serde(default)]
    pub tap_included: bool,
    /// Where a shower tray's waste is: "centre", "end" or "corner".
    #[serde(default)]
    pub waste: String,
    /// Further choices offered by the product type (see `options`), e.g. a shower's enclosure.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub options: std::collections::BTreeMap<String, String>,
}

/// Which real product a placed item stands for.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SourceRef {
    pub catalogue_id: i64,
    pub name: String,
    pub retailer: String,
    pub code: String,
    pub url: String,
    pub image_url: String,
    /// The built-in product it came from, if any (so it can be added to My Catalogue later).
    pub shop_key: String,
}

/// Whether a catalogue product can be put in the room, and how.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Compatibility {
    /// "generated" (shown at its real size by the product generator), "needs-sizes" or "catalogue-only".
    pub status: String,
    /// Plain words for the user.
    pub message: String,
    /// The generator settings to start from (when it can be placed).
    pub config: Option<ProductConfig>,
    /// What was assumed, in plain words (e.g. "shown on 150 mm legs").
    pub notes: Vec<String>,
}

/// Which generator suits a catalogue product, from its category or (for older categories) its name.
fn kind_for(category: &str, name: &str) -> Option<&'static str> {
    let k = match category {
        "Base cabinets" => Some("baseCabinet"),
        "Wall cabinets" => Some("wallCabinet"),
        "Tall cabinets" => Some("tallCabinet"),
        "Drawer units" => Some("drawerCabinet"),
        "Sink units" => Some("sinkCabinet"),
        "Worktops" => Some("worktop"),
        "Hobs" => Some("hob"),
        "Ovens" => Some("ovenCabinet"),
        "Fridges and freezers" => Some("fridge"),
        "Vanity units" => Some("vanityUnit"),
        "Toilets" => Some("toilet"),
        "Basins" => Some("basin"),
        "Baths" => Some("bath"),
        "Shower trays" => Some("showerTray"),
        "Wardrobes" => Some("wardrobe"),
        "Chests of drawers" => Some("chestOfDrawers"),
        "Bedside tables" => Some("bedsideTable"),
        "Mirrors" => Some("mirror"),
        "Accessories" => Some("accessory"),
        "Bathroom cabinets" => {
            let n = name.to_lowercase();
            Some(if n.contains("mirror") {
                "mirrorCabinet"
            } else if n.contains("tall") || n.contains("tallboy") || n.contains("column") {
                "tallBathroomCabinet"
            } else {
                "bathroomWallCabinet"
            })
        }
        "Towel rails and radiators" => {
            let n = name.to_lowercase();
            Some(if n.contains("radiator") && !n.contains("towel") {
                "radiator"
            } else {
                "towelRail"
            })
        }
        _ => None,
    };
    if k.is_some() {
        return k;
    }
    // A current category that isn't one of the above can't be shown yet.
    if crate::taxonomy::CATEGORIES
        .iter()
        .any(|(_, cats)| cats.contains(&category))
    {
        return None;
    }
    // Older catalogue entries ("Kitchen cabinets", "Appliances") and uncategorised ones: by name.
    match crate::taxonomy::guess(name).map(|(_, c)| c) {
        Some(c) if c != category => kind_for(c, ""),
        _ => None,
    }
}

/// Nearest front colour for a retailer colour name, or empty (the user chooses).
fn front_for(colour: &str, name: &str) -> String {
    let t = format!("{colour} {name}").to_lowercase();
    let has = |w: &str| t.contains(w);
    if has("navy") || has("blue") {
        "front.navy"
    } else if has("sage") || has("green") {
        "front.sage"
    } else if has("graphite") || has("anthracite") || has("grey") || has("gray") || has("black") {
        "front.graphite"
    } else if has("cashmere") || has("cream") || has("ivory") || has("beige") || has("stone") {
        "front.cashmere"
    } else if has("oak") || has("walnut") || has("wood") {
        "front.oak"
    } else if has("white") && has("gloss") {
        "front.white-gloss"
    } else if has("white") {
        "front.white-matt"
    } else {
        ""
    }
    .into()
}

fn appliance_for(colour: &str, name: &str) -> String {
    let t = format!("{colour} {name}").to_lowercase();
    if t.contains("stainless") || t.contains("steel") || t.contains("silver") || t.contains("inox")
    {
        "appliance.steel"
    } else if t.contains("white") {
        "appliance.white"
    } else if t.contains("glass") {
        "appliance.black-glass"
    } else if t.contains("black") {
        "appliance.black"
    } else {
        ""
    }
    .into()
}

/// How a catalogue product can go in the room. Uses only the product's own details; anything
/// assumed is said in `notes`, and the user can change it before placing.
pub fn from_catalogue(p: &crate::catalogue::Product) -> Compatibility {
    if p.spec.as_ref().is_some_and(|s| s.kind == "surface") {
        return Compatibility {
            status: "surface".into(),
            message: "A floor or wall product: apply it from the Room tab (Floor, All walls or one wall).".into(),
            config: None,
            notes: Vec::new(),
        };
    }
    // Built-in appliances (integrated fridges, dishwashers, washing machines) sit inside a housing
    // cabinet behind a door: the cabinet is what goes in the room, the appliance goes on the quote.
    if p.spec.as_ref().is_some_and(|s| s.kind == "integrated") {
        return Compatibility {
            status: "catalogue-only".into(),
            message: "Built-in appliance: it fits inside a housing cabinet behind a door, so place the housing cabinet in the room. It's listed here for the quote.".into(),
            config: None,
            notes: Vec::new(),
        };
    }
    // Cooker hoods have no 3D model yet: say so plainly rather than draw something else.
    if p.spec.as_ref().is_some_and(|s| s.kind == "hood") {
        return Compatibility {
            status: "catalogue-only".into(),
            message:
                "Cooker hood: listed here for the quote. Cooker hoods aren't drawn in the room yet."
                    .into(),
            config: None,
            notes: Vec::new(),
        };
    }
    let spec = p.spec.as_ref().filter(|s| !s.kind.is_empty());
    let kind = match spec {
        Some(s) => match defaults().iter().find(|c| c.kind == s.kind) {
            Some(c) => Some(c.kind.clone()),
            None => None,
        },
        None => kind_for(&p.category, &p.name).map(String::from),
    };
    let Some(kind) = kind else {
        return Compatibility {
            status: "catalogue-only".into(),
            message: "Catalogue only for now: this kind of product can't be shown in the room yet."
                .into(),
            config: None,
            notes: Vec::new(),
        };
    };
    let kind = kind.as_str();
    let (w, mut h, mut d) = (p.width_mm, p.height_mm, p.depth_mm);
    // A kitchen sink: its "height" here is the bowl's depth, when the retailer gives it.
    let mut sink_notes = Vec::new();
    if kind == "sink" && w > 0 && d > 0 && h == 0 {
        let text = format!("{} {}", p.name, p.description).to_lowercase();
        let stated = regex::Regex::new(r"bowl (\d{2,3}) ?mm deep")
            .ok()
            .and_then(|r| r.captures(&text))
            .and_then(|m| m[1].parse::<i64>().ok());
        h = stated.unwrap_or(180);
        if stated.is_none() {
            sink_notes.push(
                "The bowl's depth isn't given, so it's drawn 180 mm deep (typical).".to_string(),
            );
        }
    }
    // Retailers often give mirrors and small accessories as width × height only. Their depth hardly
    // matters for planning, so a typical one is used and the person is told.
    let mut assumed_depth = None;
    if d == 0 && w > 0 && h > 0 {
        let typical = match kind {
            "mirror" => Some(25),
            "accessory" => Some(80),
            _ => None,
        };
        if let Some(t) = typical {
            d = t;
            assumed_depth = Some(t);
        }
    }
    let needs = if kind == "worktop" {
        w == 0 || d == 0
    } else {
        w == 0 || h == 0 || d == 0
    };
    if needs {
        let missing: Vec<&str> = [("width", w), ("height", h), ("depth", d)]
            .iter()
            .filter(|(_, v)| *v == 0)
            .map(|(n, _)| *n)
            .collect();
        return Compatibility {
            status: "needs-sizes".into(),
            message: format!(
                "Needs its {} before it can go in the room.",
                missing.join(" and ")
            ),
            config: None,
            notes: Vec::new(),
        };
    }
    let mut c = defaults()
        .into_iter()
        .find(|c| c.kind == kind)
        .expect("every kind has a default");
    let mut notes: Vec<String> = Vec::new();
    if let Some(t) = assumed_depth {
        notes.push(format!(
            "The retailer doesn't give a depth, so it's drawn {t} mm deep (typical)."
        ));
    }
    c.width_mm = w;
    c.depth_mm = d;
    let base_like = matches!(
        kind,
        "baseCabinet" | "drawerCabinet" | "sinkCabinet" | "ovenCabinet"
    );
    let with_worktop = spec.is_some_and(|s| s.includes_worktop);
    match kind {
        "worktop" => {
            c.height_mm = if h > 0 { h } else { WORKTOP_T as i64 };
            if h == 0 {
                notes.push("No thickness was given, so it's shown 38 mm thick.".into());
            }
            // The worktop's own thickness and depth, used when it is put on base units.
            c.options.insert("worktopT".into(), c.height_mm.to_string());
            c.options.insert("worktopD".into(), d.to_string());
            // Its own pattern and colour (drawn from the retailer's description of the finish).
            if spec.is_some_and(|s| s.surface.is_object()) {
                c.worktop_finish = crate::worktop::product_key(&p.retailer, &p.code);
            }
        }
        _ if with_worktop => {
            c.height_mm = h - WORKTOP_T as i64;
            notes.push(format!(
                "The {h} mm height includes the worktop that comes with it."
            ));
        }
        _ if base_like && (650..=800).contains(&h) => {
            c.height_mm = h + PLINTH as i64;
            notes.push(format!(
                "The retailer's height ({h} mm) is the cabinet itself, so it's shown standing on 150 mm legs."
            ));
        }
        // Howdens tall carcasses are 1942 or 2122 mm without their feet.
        "tallCabinet" if (1700..=2200).contains(&h) => {
            c.height_mm = h + PLINTH as i64;
            notes.push(format!(
                "The retailer's height ({h} mm) is the cabinet itself, so it's shown standing on 150 mm legs."
            ));
        }
        _ => c.height_mm = h,
    }
    if base_like && !with_worktop && (650..=900).contains(&h) {
        notes.push(
            "A worktop is shown on top so the room looks finished; it isn't part of this product."
                .into(),
        );
    } else if base_like && !with_worktop && h < 650 {
        // Low cabinets (e.g. under a Belfast sink or a half-height unit) aren't topped with a worktop.
        c.worktop = false;
        notes.push("Shown without a worktop: this is a lower cabinet.".into());
    }
    if let Some(s) = spec {
        // The product's own details.
        if !s.metal.is_empty() {
            // For appliances the finish is the appliance's own (e.g. stainless steel or black glass).
            if matches!(kind, "hob" | "fridge" | "ovenCabinet") {
                c.appliance_finish = s.metal.clone();
            } else {
                c.handle_finish = s.metal.clone();
            }
        }
        for (k, v) in &s.options {
            c.options.insert(k.clone(), v.clone());
        }
        if !s.mounting.is_empty() {
            c.mounting = s.mounting.clone();
        }
        if !s.basin.is_empty() {
            c.basin = s.basin.clone();
        }
        if !s.style.is_empty() {
            c.style = s.style.clone();
        }
        if !s.door_style.is_empty() {
            c.door_style = s.door_style.clone();
        }
        if !s.handle.is_empty() {
            c.handle = s.handle.clone();
        }
        if !s.sanitary.is_empty() {
            c.sanitary = s.sanitary.clone();
        }
        if s.doors > 0 || s.drawers > 0 {
            c.doors = s.doors;
            c.drawers = s.drawers;
        }
        if !s.front.is_empty() {
            // A worktop's "front" is its surface finish.
            if kind == "worktop" && s.front.starts_with("worktop.") {
                if !c.worktop_finish.starts_with("worktop.p.") {
                    c.worktop_finish = s.front.clone();
                }
            } else {
                c.front = s.front.clone();
            }
        }
        if s.tap == "included" {
            c.tap = "mixer".into();
            c.tap_included = true;
        }
        if !s.waste.is_empty() {
            c.waste = s.waste.clone();
        }
        if s.options.get("doors").is_some_and(|v| v == "separate") {
            notes.push("Sold without doors: it's drawn as the open cabinet. Its doors (and handles) are bought separately; add them to the basket too.".into());
        }
        if s.handle == "separate" {
            notes.push("Handles aren't included with this product, so none are drawn. Add the handles you choose to the basket.".into());
        }
        let words = |f: &str| match f {
            "doors" => "the number of doors",
            "drawers" => "the number of drawers",
            "handle" => "the handles",
            "mounting" => "whether it stands on the floor or hangs on the wall",
            "basin" => "the basin",
            _ => "",
        };
        let unsure: Vec<&str> = s
            .status
            .iter()
            .filter(|(_, v)| v.as_str() == "uncertain")
            .map(|(k, _)| words(k))
            .filter(|w| !w.is_empty())
            .collect();
        if !unsure.is_empty() {
            notes.push(format!(
                "The retailer's page didn't make {} clear, so check the picture and change it if needed.",
                unsure.join(" or ")
            ));
        }
    } else {
        let name = p.name.to_lowercase();
        if name.contains("shaker") {
            c.door_style = "shaker".into();
        } else if ["slab", "flat", "handleless", "gloss"]
            .iter()
            .any(|x| name.contains(x))
        {
            c.door_style = "slab".into();
        }
        if matches!(
            kind,
            "baseCabinet"
                | "wallCabinet"
                | "tallCabinet"
                | "sinkCabinet"
                | "vanityUnit"
                | "wardrobe"
        ) {
            c.doors = if w > 600 { 2 } else { 1 };
        }
        if kind == "baseCabinet" && name.contains("drawer") {
            c.drawers = 1;
        }
        if name.contains("wall hung") || name.contains("wall-hung") || name.contains("wall mounted")
        {
            c.mounting = "wall".into();
        }
        let front = front_for(&p.colour, &p.name);
        if matches!(kind, "fridge" | "hob") {
            c.appliance_finish = appliance_for(&p.colour, &p.name);
        } else if !matches!(kind, "toilet" | "basin" | "bath" | "showerTray") {
            if kind == "ovenCabinet" {
                let a = appliance_for(&p.colour, &p.name);
                if !a.is_empty() {
                    c.appliance_finish = a;
                }
            }
            c.front = front;
            if c.front.is_empty() {
                notes.push("Choose the colour that's closest to the real product.".into());
            }
        }
    }
    // Heights above the floor for things that hang on the wall.
    match kind {
        "vanityUnit" if c.mounting == "wall" => {
            c.elevation_mm = (crate::furniture::VANITY_TOP as i64 - c.height_mm).max(0);
            notes.push(
                "Hung so its top is about 850 mm above the floor; change it if needed.".into(),
            );
        }
        "vanityUnit" => c.elevation_mm = 0,
        "basin" if c.style == "wallHung" || c.style == "semiPedestal" => {
            c.elevation_mm = (850 - c.height_mm).max(0);
        }
        "basin" if c.style == "countertop" => c.elevation_mm = 720,
        "basin" => c.elevation_mm = 0,
        "toilet" if c.style == "wallHung" => {
            // Hung so the seat's top is about 430 mm above the floor.
            c.elevation_mm = (430 - c.height_mm).max(0);
        }
        "sinkCabinet" => {
            // Retailers' sink units are the cabinet only: the sink is a product of its own.
            c.options.insert("sink".into(), "none".into());
            notes.push("The cabinet only: add a sink (Sinks and taps) and place it on the worktop over it.".into());
        }
        "sink" => {
            // How it's fitted and what it has, only as the product's own name says.
            let n = p.name.to_lowercase();
            c.style = if n.contains("undermount") {
                "undermount"
            } else if n.contains("flush") {
                "flush"
            } else {
                if !n.contains("inset") {
                    notes.push("The product doesn't say how it's fitted, so it's shown as an inset sink; change it if needed.".into());
                }
                "inset"
            }
            .into();
            if n.contains("no drainer") {
                c.options.insert("drainerSides".into(), "none".into());
            } else if n.contains("reversible") {
                c.options.insert("drainerSides".into(), "both".into());
            }
            if n.contains("1.5 bowl") || n.contains("one and a half") {
                c.options.insert("bowlCount".into(), "1.5".into());
            } else if n.contains("double bowl") || n.contains("2 bowl") {
                c.options.insert("bowlCount".into(), "2".into());
            } else if n.contains("single bowl") {
                c.options.insert("bowlCount".into(), "1".into());
            }
            notes.append(&mut sink_notes);
            notes.push("Place it on a worktop: the worktop is cut out to suit it. The tap is a generic one; choose the real tap separately.".into());
        }
        _ => {}
    }
    c.source = Some(SourceRef {
        catalogue_id: p.id,
        name: p.name.clone(),
        retailer: p.retailer.clone(),
        code: p.code.clone(),
        url: p.product_url.clone(),
        image_url: p.image_url.clone(),
        shop_key: p.shop_key.clone(),
    });
    if let Err(e) = validate(&c) {
        return Compatibility {
            status: "needs-sizes".into(),
            message: format!("Its sizes need checking before it can go in the room: {e}"),
            config: None,
            notes,
        };
    }
    Compatibility {
        status: "generated".into(),
        message: "Can go in the room, shown at its real size.".into(),
        config: Some(c),
        notes,
    }
}

fn shaker() -> String {
    "shaker".into()
}
fn carcass_white() -> String {
    "carcass.white".into()
}
fn bar() -> String {
    "bar".into()
}
fn steel() -> String {
    "metal.brushed-steel".into()
}

/// One generated part.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub material: String,
    pub shape: Shape,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Axis-aligned box from `min` to `max` (product frame, mm).
    Box { min: [f64; 3], max: [f64; 3] },
    /// Upright cylinder: centre of its base, radius, height.
    Cylinder {
        base: [f64; 3],
        radius: f64,
        height: f64,
    },
    /// Upright prism: a plan outline (x, z) between heights `y0` and `y1`. The bottom outline is
    /// scaled by `taper` about its centre (1 = straight sides, below 1 = narrower at the bottom).
    Extrude {
        outline: Vec<[f64; 2]>,
        y0: f64,
        y1: f64,
        taper: f64,
    },
    /// A hollow seen from above (a basin bowl, bath tub or tray surface): the plan outline at the
    /// top edge `y_top`, sinking through `profile` rings of (depth below the top, scale of the
    /// outline about its centre) to a flat floor at the last ring. Faces point into the hollow.
    Recess {
        outline: Vec<[f64; 2]>,
        y_top: f64,
        profile: Vec<(f64, f64)>,
    },
    /// A flat-topped surround with an opening (a basin or bath rim): `outer` and `inner` plan
    /// outlines with the same number of points, from `y0` to `y1`.
    Rim {
        outer: Vec<[f64; 2]>,
        inner: Vec<[f64; 2]>,
        y0: f64,
        y1: f64,
    },
    /// A round tube bent along a path through 3D points (rings, curved bars, hoses), smooth at the
    /// bends; `closed` joins the end back to the start.
    Sweep {
        path: Vec<[f64; 3]>,
        radius: f64,
        closed: bool,
    },
    /// A thin wall following an open path in plan (curved glass, curved rails), `thickness` across.
    Panel {
        path: Vec<[f64; 2]>,
        thickness: f64,
        y0: f64,
        y1: f64,
    },
    /// A box with rounded edges and corners (doors, panels, worktops, handles).
    RoundedBox {
        min: [f64; 3],
        max: [f64; 3],
        radius: f64,
    },
    /// A round tube between two points (taps, rails, legs), with closed ends.
    Tube {
        from: [f64; 3],
        to: [f64; 3],
        radius: f64,
    },
    /// A turned shape (tap bodies, knobs, wastes, feet): the `profile` of (radius, height) points,
    /// bottom to top, spun round an upright axis at plan (`centre[0]`, `centre[1]`). Smooth along the
    /// profile; a point given twice makes a crisp edge there. Closed top and bottom where the
    /// profile doesn't reach the axis.
    Lathe {
        centre: [f64; 2],
        profile: Vec<(f64, f64)>,
    },
}

/// A box with rounded edges.
pub(crate) fn rbx(name: &str, material: &str, min: [f64; 3], max: [f64; 3], radius: f64) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::RoundedBox { min, max, radius },
    }
}

pub(crate) fn bx(name: &str, material: &str, min: [f64; 3], max: [f64; 3]) -> Part {
    Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Box { min, max },
    }
}

/// What a product is called in the library and in messages.
pub fn kind_name(kind: &str) -> &'static str {
    match kind {
        "baseCabinet" => "Base cabinet",
        "wallCabinet" => "Wall cabinet",
        "tallCabinet" => "Tall cabinet",
        "drawerCabinet" => "Drawer cabinet",
        "sinkCabinet" => "Sink cabinet",
        "ovenCabinet" => "Oven housing with built-in oven",
        "worktop" => "Worktop",
        "hob" => "Hob",
        "sink" => "Sink",
        "fridge" => "Fridge freezer",
        "vanityUnit" => "Vanity unit",
        "toilet" => "Toilet",
        "basin" => "Basin",
        "bath" => "Bath",
        "showerTray" => "Shower tray",
        "wardrobe" => "Wardrobe",
        "chestOfDrawers" => "Chest of drawers",
        "bedsideTable" => "Bedside table",
        "mirror" => "Mirror",
        "mirrorCabinet" => "Mirror cabinet",
        "bathroomWallCabinet" => "Bathroom wall cabinet",
        "tallBathroomCabinet" => "Tall bathroom cabinet",
        "towelRail" => "Heated towel rail",
        "radiator" => "Radiator",
        "accessory" => "Bathroom accessory",
        _ => "Product",
    }
}

/// Which height band a product occupies, for clash checks: base units and wall units may overlap
/// in plan; a hob sits on a worktop.
pub fn band(c: &ProductConfig) -> (f64, f64) {
    let bottom = c.elevation_mm.max(0) as f64;
    let top = bottom
        + c.height_mm as f64
        + if c.worktop && c.kind != "worktop" {
            crate::worktop::thickness(c)
        } else {
            0.0
        };
    (bottom, top)
}

/// Footprint depth including a worktop's overhang.
pub fn footprint_depth(c: &ProductConfig) -> f64 {
    let d = c.depth_mm as f64;
    if is_l_corner(c) {
        // An L-shaped corner unit fills a square in the corner, as deep as it is wide.
        return d.max(c.width_mm as f64);
    }
    if c.worktop && c.kind != "worktop" {
        d.max(WORKTOP_D)
    } else {
        d
    }
}

/// Plain-English check of a configuration.
pub fn validate(c: &ProductConfig) -> Result<(), String> {
    let name = kind_name(&c.kind);
    if name == "Product" {
        return Err("Please choose a product type.".into());
    }
    let (w, h, d) = (c.width_mm, c.height_mm, c.depth_mm);
    let range = |label: &str, v: i64, lo: i64, hi: i64| -> Result<(), String> {
        if v < lo || v > hi {
            Err(format!(
                "The {label} of a {} should be between {lo} mm and {hi} mm.",
                name.to_lowercase()
            ))
        } else {
            Ok(())
        }
    };
    match c.kind.as_str() {
        "worktop" => {
            range("length", w, 100, 4100)?;
            range("depth", d, 200, 1200)?;
            range("thickness", h, 12, 100)?;
        }
        "hob" => {
            range("width", w, 280, 1000)?;
            range("depth", d, 400, 600)?;
        }
        "sink" => {
            range("width", w, 300, 1300)?;
            range("depth", d, 350, 560)?;
            range("bowl depth", h, 100, 300)?;
        }
        "fridge" => {
            range("width", w, 450, 1000)?;
            range("height", h, 800, 2100)?;
            range("depth", d, 500, 800)?;
        }
        "vanityUnit" => {
            range("width", w, 300, 1800)?;
            range("height", h, 300, 1100)?;
            range("depth", d, 200, 650)?;
        }
        "toilet" => {
            // Slim traditional pans can be as narrow as about 260 mm (e.g. Wickes Oxford).
            range("width", w, 240, 700)?;
            range("height", h, 300, 1100)?;
            range("depth", d, 400, 900)?;
        }
        "basin" => {
            range("width", w, 300, 1300)?;
            range("height", h, 80, 1000)?;
            range("depth", d, 200, 650)?;
        }
        "bath" => {
            range("length", w, 1000, 2200)?;
            range("height", h, 350, 800)?;
            range("width", d, 550, 1200)?;
        }
        "showerTray" => {
            range("width", w, 600, 2000)?;
            range("height", h, 15, 200)?;
            range("depth", d, 600, 1200)?;
        }
        "mirror" => {
            // Full-length mirrors reach about 2 m.
            range("width", w, 200, 2000)?;
            range("height", h, 200, 2200)?;
            range("depth", d, 4, 80)?;
        }
        "mirrorCabinet" => {
            range("width", w, 300, 1500)?;
            range("height", h, 400, 1000)?;
            range("depth", d, 80, 250)?;
        }
        "bathroomWallCabinet" => {
            range("width", w, 250, 1200)?;
            range("height", h, 300, 1000)?;
            range("depth", d, 120, 400)?;
        }
        "tallBathroomCabinet" => {
            range("width", w, 250, 800)?;
            range("height", h, 1000, 2200)?;
            range("depth", d, 200, 450)?;
        }
        "towelRail" => {
            // Slim panel rails stand about 40 mm off the wall.
            range("width", w, 300, 1000)?;
            range("height", h, 400, 1900)?;
            range("depth", d, 40, 160)?;
        }
        "radiator" => {
            // Vertical designer radiators are tall and narrow (e.g. 295 × 1800 mm).
            range("width", w, 250, 3000)?;
            range("height", h, 200, 2000)?;
            range("depth", d, 50, 160)?;
        }
        "accessory" => {
            range("width", w, 100, 1200)?;
            range("height", h, 30, 400)?;
            range("depth", d, 40, 300)?;
        }
        "wardrobe" => {
            range("width", w, 300, 3000)?;
            range("height", h, 800, 2600)?;
            range("depth", d, 300, 800)?;
            if c.style == "sliding" {
                if c.doors < 2 {
                    return Err(
                        "Sliding wardrobes have at least two doors: one slides behind the other."
                            .into(),
                    );
                }
                if w < 900 {
                    return Err("Sliding doors need a wardrobe at least 900 mm wide (each door has to cover half of it). Choose hinged doors for a narrower one.".into());
                }
                if d < 450 {
                    return Err("A sliding wardrobe needs at least 450 mm depth: the two door tracks take about 60 mm in front of the hanging space.".into());
                }
            }
        }
        "chestOfDrawers" | "bedsideTable" => {
            range("width", w, 250, 2000)?;
            range("height", h, 250, 1600)?;
            range("depth", d, 250, 700)?;
        }
        // Blind corner units run up to about 1.3 m (IKEA METOD 128 cm).
        "baseCabinet" | "wallCabinet" if c.style.starts_with("corner") => {
            range("width", w, 150, 1300)?;
            range("height", h, 200, 2400)?;
            range("depth", d, 200, 700)?;
        }
        _ => {
            range("width", w, 150, 1200)?;
            range("height", h, 200, 2400)?;
            range("depth", d, 200, 700)?;
        }
    }
    // Two columns of drawers (a wide chest) can show eight; otherwise six.
    let most = if c.kind == "chestOfDrawers" && c.style == "grid" {
        8
    } else {
        6
    };
    if c.drawers > most {
        return Err(if most == 8 {
            "Up to eight drawers can be shown.".into()
        } else {
            "Up to six drawers can be shown (eight on a chest with two columns).".into()
        });
    }
    if c.kind == "wardrobe" {
        if c.doors > 4 {
            return Err("Wardrobes are shown with up to four doors.".into());
        }
    } else if c.doors > 2 {
        return Err("Cabinets have up to two doors.".into());
    }
    if c.shelves > 8 {
        return Err("Up to eight shelves can be shown.".into());
    }
    Ok(())
}

/// Sensible starting configurations for the library (sizes are common UK sizes).
pub fn defaults() -> Vec<ProductConfig> {
    let base = |kind: &str, w: i64, doors: u32, drawers: u32, shelves: u32| ProductConfig {
        kind: kind.into(),
        width_mm: w,
        height_mm: (BASE_CARCASS_H + PLINTH) as i64,
        depth_mm: BASE_DEPTH as i64,
        door_style: shaker(),
        front: String::new(),
        carcass: carcass_white(),
        doors,
        drawers,
        handle: bar(),
        handle_finish: steel(),
        shelves,
        plinth: true,
        worktop: true,
        worktop_finish: "worktop.oak".into(),
        elevation_mm: 0,
        appliance_finish: String::new(),
        source: None,
        mounting: String::new(),
        basin: String::new(),
        style: String::new(),
        sanitary: String::new(),
        tap: String::new(),
        tap_included: false,
        waste: String::new(),
        options: Default::default(),
    };
    let mut wall = base("wallCabinet", 600, 2, 0, 1);
    wall.height_mm = WALL_H as i64;
    wall.depth_mm = WALL_DEPTH as i64;
    wall.plinth = false;
    wall.worktop = false;
    wall.elevation_mm = WALL_BOTTOM as i64;
    let mut tall = base("tallCabinet", 600, 2, 0, 4);
    tall.height_mm = (TALL_CARCASS_H + PLINTH) as i64;
    tall.worktop = false;
    let mut oven = base("ovenCabinet", 600, 0, 1, 0);
    oven.appliance_finish = "appliance.black-glass".into();
    let mut worktop = base("worktop", 1800, 0, 0, 0);
    worktop.height_mm = WORKTOP_T as i64;
    worktop.depth_mm = WORKTOP_D as i64;
    worktop.plinth = false;
    worktop.worktop = false;
    worktop.elevation_mm = (BASE_CARCASS_H + PLINTH) as i64;
    let mut hob = base("hob", 600, 0, 0, 0);
    hob.height_mm = 50;
    hob.depth_mm = 520;
    hob.plinth = false;
    hob.worktop = false;
    hob.elevation_mm = (BASE_CARCASS_H + PLINTH + WORKTOP_T) as i64;
    hob.appliance_finish = "appliance.black-glass".into();
    let mut sink = base("sink", 950, 0, 0, 0);
    sink.height_mm = 180;
    sink.depth_mm = 500;
    sink.plinth = false;
    sink.worktop = false;
    sink.worktop_finish = String::new();
    sink.style = "inset".into();
    sink.elevation_mm = (BASE_CARCASS_H + PLINTH + WORKTOP_T) as i64;
    let mut sink_unit = base("sinkCabinet", 1000, 2, 0, 0);
    sink_unit.options.insert("sink".into(), "none".into());
    let mut fridge = base("fridge", 600, 0, 0, 0);
    fridge.height_mm = 1850;
    fridge.depth_mm = 650;
    fridge.plinth = false;
    fridge.worktop = false;
    fridge.handle = "bar".into();
    fridge.appliance_finish = "appliance.steel".into();
    let plain = |kind: &str, w: i64, h: i64, d: i64| {
        let mut c = base(kind, w, 0, 0, 0);
        c.height_mm = h;
        c.depth_mm = d;
        c.plinth = false;
        c.worktop = false;
        c.worktop_finish = String::new();
        c
    };
    let mut vanity = plain("vanityUnit", 600, 820, 450);
    vanity.doors = 2;
    vanity.mounting = "floor".into();
    vanity.basin = "inset".into();
    vanity.door_style = "slab".into();
    vanity.sanitary = "sanitary.white".into();
    let mut wc = plain("toilet", 360, 800, 650);
    wc.style = "closeCoupled".into();
    wc.mounting = "floor".into();
    wc.sanitary = "sanitary.white".into();
    let mut basin = plain("basin", 550, 850, 450);
    basin.style = "pedestal".into();
    basin.sanitary = "sanitary.white".into();
    let mut bath = plain("bath", 1700, 550, 700);
    bath.style = "straight".into();
    bath.sanitary = "sanitary.white".into();
    let mut tray = plain("showerTray", 900, 40, 900);
    tray.style = "rectangle".into();
    tray.sanitary = "sanitary.white".into();
    tray.handle_finish = "metal.chrome".into();
    let mut mirror = plain("mirror", 600, 800, 30);
    mirror.elevation_mm = 1100;
    let mut mirror_cab = plain("mirrorCabinet", 600, 700, 150);
    mirror_cab.elevation_mm = 1150;
    mirror_cab.door_style = "slab".into();
    let mut bath_wall = plain("bathroomWallCabinet", 600, 700, 250);
    bath_wall.elevation_mm = 1250;
    bath_wall.doors = 2;
    bath_wall.shelves = 1;
    bath_wall.door_style = "slab".into();
    let mut bath_tall = plain("tallBathroomCabinet", 350, 1700, 300);
    bath_tall.doors = 1;
    bath_tall.shelves = 4;
    bath_tall.door_style = "slab".into();
    let mut towel = plain("towelRail", 500, 1200, 100);
    towel.elevation_mm = 150;
    let mut radiator = plain("radiator", 800, 600, 100);
    radiator.elevation_mm = 150;
    let mut accessory = plain("accessory", 600, 200, 120);
    accessory.elevation_mm = 1100;
    accessory.handle_finish = "metal.chrome".into();
    let mut wardrobe = plain("wardrobe", 1000, 2000, 580);
    wardrobe.doors = 2;
    wardrobe.door_style = "slab".into();
    let mut chest = plain("chestOfDrawers", 800, 800, 450);
    chest.drawers = 4;
    chest.door_style = "slab".into();
    let mut bedside = plain("bedsideTable", 450, 550, 400);
    bedside.drawers = 2;
    bedside.door_style = "slab".into();
    vec![
        base("baseCabinet", 600, 1, 0, 1),
        wall,
        tall,
        base("drawerCabinet", 600, 0, 3, 0),
        sink_unit,
        worktop,
        hob,
        sink,
        oven,
        fridge,
        vanity,
        wc,
        basin,
        bath,
        tray,
        wardrobe,
        chest,
        bedside,
        mirror,
        mirror_cab,
        bath_wall,
        bath_tall,
        towel,
        radiator,
        accessory,
    ]
}

/// A door or drawer front with its handle, filling `[x0, x1] × [y0, y1]` on the face at `z`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn front(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    name: &str,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z: f64,
    handle_at: HandleAt,
) {
    let mat = if c.front.is_empty() {
        "front.white-matt"
    } else {
        c.front.as_str()
    };
    let (x0, x1, y0, y1) = (
        x0 + GAP / 2.0,
        x1 - GAP / 2.0,
        y0 + GAP / 2.0,
        y1 - GAP / 2.0,
    );
    if x1 - x0 < 20.0 || y1 - y0 < 20.0 {
        return;
    }
    out.push(rbx(name, mat, [x0, y0, z], [x1, y1, z + DOOR_T], 2.5));
    // Shaker: a frame standing 6 mm proud round a recessed centre panel, its inner edge finished
    // with a small rounded moulding (as on painted shaker doors), outer edges eased.
    let rail = 70.0_f64.min((x1 - x0) / 4.0).min((y1 - y0) / 4.0);
    if c.door_style == "shaker" && rail > 25.0 {
        let zf = z + DOOR_T;
        let zb = zf + 6.0;
        out.push(rbx(
            &format!("{name}-stile-l"),
            mat,
            [x0, y0, zf - 1.0],
            [x0 + rail, y1, zb],
            2.5,
        ));
        out.push(rbx(
            &format!("{name}-stile-r"),
            mat,
            [x1 - rail, y0, zf - 1.0],
            [x1, y1, zb],
            2.5,
        ));
        out.push(rbx(
            &format!("{name}-rail-b"),
            mat,
            [x0 + rail - 1.0, y0, zf - 1.0],
            [x1 - rail + 1.0, y0 + rail, zb],
            2.5,
        ));
        out.push(rbx(
            &format!("{name}-rail-t"),
            mat,
            [x0 + rail - 1.0, y1 - rail, zf - 1.0],
            [x1 - rail + 1.0, y1, zb],
            2.5,
        ));
        let (ix0, ix1, iy0, iy1, mz) = (x0 + rail, x1 - rail, y0 + rail, y1 - rail, zf + 1.6);
        let bead = |a: [f64; 3], b: [f64; 3], k: &str| Part {
            name: format!("{name}-bead-{k}"),
            material: mat.into(),
            shape: Shape::Tube {
                from: a,
                to: b,
                radius: 2.2,
            },
        };
        out.push(bead([ix0 + 1.5, iy0, mz], [ix0 + 1.5, iy1, mz], "l"));
        out.push(bead([ix1 - 1.5, iy0, mz], [ix1 - 1.5, iy1, mz], "r"));
        out.push(bead([ix0, iy0 + 1.5, mz], [ix1, iy0 + 1.5, mz], "b"));
        out.push(bead([ix0, iy1 - 1.5, mz], [ix1, iy1 - 1.5, mz], "t"));
    }
    hinges(out, c, name, x0, x1, y0, y1, z, handle_at);
    let face = z + DOOR_T + if c.door_style == "shaker" { 6.0 } else { 0.0 };
    handle(out, c, name, x0, x1, y0, y1, face, handle_at);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum HandleAt {
    /// Upright, near the left edge (door hinged on the right).
    Left,
    /// Upright, near the right edge.
    Right,
    /// Across the top of a drawer front.
    Top,
    /// Upright near the right edge, low (wall units open from the bottom).
    LowRight,
    /// Upright near the left edge, low.
    LowLeft,
    /// In the middle of the front (knobs on small drawers).
    Centre,
}

/// Standard handle fixing centres (mm).
const CENTRES: [f64; 9] = [64.0, 96.0, 128.0, 160.0, 192.0, 224.0, 256.0, 320.0, 448.0];

fn nearest_centres(want: f64) -> f64 {
    CENTRES
        .iter()
        .copied()
        .min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()))
        .unwrap_or(160.0)
}

/// Handle length (fixing centres): the product's own when stated (`handleLength`); otherwise as
/// fitted on real units: a long one on full-height doors, about 40% of a drawer's width on drawers
/// (a wide pan drawer gets a long handle), a standard 128–160 mm one on ordinary doors.
pub(crate) fn handle_length(c: &ProductConfig, upright: bool, w: f64, h: f64) -> f64 {
    if let Some(v) = c
        .options
        .get("handleLength")
        .and_then(|v| v.parse::<f64>().ok())
    {
        return v.clamp(32.0, 1200.0);
    }
    if c.handle == "bow" {
        return 128.0;
    }
    if upright {
        if h > 1200.0 {
            320.0
        } else if h < 450.0 {
            128.0
        } else {
            160.0
        }
    } else {
        nearest_centres((w * 0.42).clamp(96.0, 448.0))
    }
}

#[allow(clippy::too_many_arguments)]
fn handle(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    name: &str,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    face: f64,
    at: HandleAt,
) {
    let mat = c.handle_finish.as_str();
    let (fw, fh) = (x1 - x0, y1 - y0);
    // Shaker doors carry the handle on the middle of the frame's stile (or the drawer's top rail).
    let rail = 70.0_f64.min(fw / 4.0).min(fh / 4.0);
    let shaker = c.door_style == "shaker" && rail > 25.0;
    let inset = if shaker { rail / 2.0 } else { 45.0 };
    let door = matches!(
        at,
        HandleAt::Left | HandleAt::Right | HandleAt::LowLeft | HandleAt::LowRight
    );
    let low = matches!(at, HandleAt::LowLeft | HandleAt::LowRight);
    let opens_left = matches!(at, HandleAt::Left | HandleAt::LowLeft);
    // Some ranges fit their door handles across the door (e.g. bow handles near the top corner).
    let across = door
        && (c
            .options
            .get("handleOrientation")
            .is_some_and(|o| o == "horizontal")
            || c.handle == "bow");
    let upright = door && !across;
    let len = handle_length(c, upright, fw, fh);
    // Base-unit doors carry their handle near the top. Full-height doors (wardrobes, tall
    // cabinets) carry it at hand height, about 1050 mm off the floor, as fitted on the real ones.
    let upright_y = if fh > 1200.0 {
        1050.0_f64.clamp(y0 + 150.0 + len / 2.0, y1 - 150.0 - len / 2.0)
    } else {
        y1 - 50.0 - len / 2.0
    };
    let (cx, cy) = match at {
        _ if across => {
            // Across the door, starting near its opening edge, near the top (or bottom on wall units).
            let x = if opens_left {
                x0 + 40.0 + len / 2.0 + 6.0
            } else {
                x1 - 40.0 - len / 2.0 - 6.0
            };
            (
                x.clamp(x0 + len / 2.0 + 10.0, x1 - len / 2.0 - 10.0),
                if low { y0 + 55.0 } else { y1 - 55.0 },
            )
        }
        HandleAt::Left => (x0 + inset, upright_y),
        HandleAt::Right => (x1 - inset, upright_y),
        HandleAt::LowRight => (x1 - inset, (y0 + 50.0 + len / 2.0).min(y1 - 60.0)),
        HandleAt::LowLeft => (x0 + inset, (y0 + 50.0 + len / 2.0).min(y1 - 60.0)),
        HandleAt::Top => (
            (x0 + x1) / 2.0,
            if shaker {
                y1 - rail / 2.0
            } else {
                y1 - 45.0_f64.min(fh / 2.0)
            },
        ),
        HandleAt::Centre => ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
    };
    match c.handle.as_str() {
        // A fixed panel: no handle and no grip.
        "separate" => {}
        "none" => {
            // Handleless fronts: a finger-grip shadow line along the opening edge.
            let (a, b) = if upright {
                let gx = if opens_left { x0 } else { x1 - 9.0 };
                ([gx, y0 + 2.0, face - 0.5], [gx + 9.0, y1 - 2.0, face + 0.4])
            } else {
                ([x0 + 2.0, y1 - 9.0, face - 0.5], [x1 - 2.0, y1, face + 0.4])
            };
            out.push(bx(&format!("{name}-grip"), "shadow.gap", a, b));
        }
        "jpull" => {
            // A J-pull: the door's own edge is shaped into a lip with a finger groove behind it,
            // along the top of base doors and drawers, the bottom of wall-unit doors.
            let fm = if c.front.is_empty() {
                "front.white-matt"
            } else {
                c.front.as_str()
            };
            let (g0, g1) = if low {
                (y0 + 22.0, y0 + 30.0)
            } else {
                (y1 - 30.0, y1 - 22.0)
            };
            out.push(bx(
                &format!("{name}-jpull-groove"),
                "shadow.gap",
                [x0 + 1.0, g0, face - 0.6],
                [x1 - 1.0, g1, face + 0.3],
            ));
            let (l0, l1) = if low {
                (y0 + 1.0, y0 + 22.0)
            } else {
                (y1 - 22.0, y1 - 1.0)
            };
            out.push(rbx(
                &format!("{name}-jpull-lip"),
                fm,
                [x0 + 0.5, l0, face - 1.0],
                [x1 - 0.5, l1, face + 3.0],
                1.5,
            ));
        }
        "knob" => {
            // A round knob on a short stem (two on a wide drawer).
            let xs: Vec<f64> = if !door && fw > 800.0 {
                vec![x0 + fw / 4.0, x1 - fw / 4.0]
            } else {
                vec![cx]
            };
            for (i, kx) in xs.iter().enumerate() {
                let suffix = if i == 0 {
                    String::new()
                } else {
                    format!("{i}")
                };
                out.push(Part {
                    name: format!("{name}-knob-stem{suffix}"),
                    material: mat.into(),
                    shape: Shape::Tube {
                        from: [*kx, cy, face],
                        to: [*kx, cy, face + 16.0],
                        radius: 6.0,
                    },
                });
                out.push(rbx(
                    &format!("{name}-knob{suffix}"),
                    mat,
                    [kx - 14.0, cy - 14.0, face + 14.0],
                    [kx + 14.0, cy + 14.0, face + 30.0],
                    8.0,
                ));
            }
        }
        "cup" => {
            let half = 48.0;
            out.push(rbx(
                &format!("{name}-cup"),
                mat,
                [
                    cx - if upright { 9.0 } else { half },
                    cy - if upright { half } else { 9.0 },
                    face,
                ],
                [
                    cx + if upright { 9.0 } else { half },
                    cy + if upright { half } else { 9.0 },
                    face + 16.0,
                ],
                6.0,
            ));
        }
        "bow" => {
            // A bow handle: a slim bar curving out from two fixings.
            let (a, b) = (
                [cx - len / 2.0, cy, face + 4.0],
                [cx + len / 2.0, cy, face + 4.0],
            );
            let mut path = vec![[a[0] - 8.0, cy, face + 3.0]];
            path.extend(bow(a, b, [0.0, 0.0, 1.0], 22.0, 16));
            path.push([b[0] + 8.0, cy, face + 3.0]);
            out.push(Part {
                name: format!("{name}-bow"),
                material: mat.into(),
                shape: Shape::Sweep {
                    path,
                    radius: 4.0,
                    closed: false,
                },
            });
        }
        _ => {
            // A bar (T-bar) on two posts.
            let len = len.min(if upright { fh - 40.0 } else { fw - 40.0 });
            if len < 40.0 {
                return;
            }
            let (a, b) = if upright {
                (
                    [cx, cy - len / 2.0, face + 28.0],
                    [cx, cy + len / 2.0, face + 28.0],
                )
            } else {
                (
                    [cx - len / 2.0, cy, face + 28.0],
                    [cx + len / 2.0, cy, face + 28.0],
                )
            };
            // A bar with rounded ends (a 12 mm T-bar), a little longer than its fixing centres.
            let over = (len * 0.12).clamp(12.0, 40.0);
            let (lo, hi) = (
                [
                    a[0].min(b[0]) - if upright { 6.0 } else { over },
                    a[1].min(b[1]) - if upright { over } else { 6.0 },
                    face + 22.0,
                ],
                [
                    a[0].max(b[0]) + if upright { 6.0 } else { over },
                    a[1].max(b[1]) + if upright { over } else { 6.0 },
                    face + 34.0,
                ],
            );
            out.push(rbx(&format!("{name}-bar"), mat, lo, hi, 5.9));
            let posts = if upright {
                [[cx, cy - len / 2.0], [cx, cy + len / 2.0]]
            } else {
                [[cx - len / 2.0, cy], [cx + len / 2.0, cy]]
            };
            for (i, p) in posts.iter().enumerate() {
                out.push(Part {
                    name: format!("{name}-post{i}"),
                    material: mat.into(),
                    shape: Shape::Tube {
                        from: [p[0], p[1], face],
                        to: [p[0], p[1], face + 24.0],
                        radius: 4.5,
                    },
                });
            }
        }
    }
}

/// Concealed hinges behind a door (cup in the door, arm and mounting plate on the cabinet side),
/// two on doors up to 1 m tall, three above, on the hinged edge. Not on drawers or fixed panels.
#[allow(clippy::too_many_arguments)]
fn hinges(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    name: &str,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z: f64,
    at: HandleAt,
) {
    if !name.contains("door") || c.handle == "separate" && name.contains("blank") {
        return;
    }
    // Hinged on the side away from the handle (wall units: handle low on the opening edge).
    let hx = match at {
        HandleAt::Left | HandleAt::LowLeft => x1 - 22.0,
        HandleAt::Right | HandleAt::LowRight => x0 + 22.0,
        _ => return,
    };
    let n = if y1 - y0 > 1000.0 { 3 } else { 2 };
    for i in 0..n {
        let y = y0 + 100.0 + (y1 - y0 - 200.0) * i as f64 / (n - 1) as f64;
        out.push(Part {
            name: format!("{name}-hinge{i}-cup"),
            material: "metal.brushed-steel".into(),
            shape: Shape::Tube {
                from: [hx, y, z - 0.5],
                to: [hx, y, z + 0.6],
                radius: 18.0,
            },
        });
        // The arm runs from the cup to the mounting plate just inside the cabinet's side, never past
        // the door's edge (where it would show).
        let (a, b) = if hx > (x0 + x1) / 2.0 {
            (hx - 4.0, x1 - 4.0)
        } else {
            (x0 + 4.0, hx + 4.0)
        };
        out.push(rbx(
            &format!("{name}-hinge{i}-arm"),
            "metal.brushed-steel",
            [a, y - 9.0, z - 12.0],
            [b, y + 9.0, z - 1.0],
            2.0,
        ));
    }
}

/// A blind corner unit ("cornerLeft"/"cornerRight": the blank part on that side, hidden by the
/// run of units on the other wall): a fixed blank panel across the hidden part, and one door on
/// the open part. Returns false when the cabinet isn't a corner unit.
#[allow(clippy::too_many_arguments)]
fn corner_fronts(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    w: f64,
    d: f64,
    y0: f64,
    y1: f64,
    fz: f64,
    low_handles: bool,
) -> bool {
    let left = match c.style.as_str() {
        "cornerLeft" => true,
        "cornerRight" => false,
        _ => return false,
    };
    // The hidden part is as deep as the other run, plus a 50 mm filler that shows between this door
    // and the other run's fronts, so doors and handles clear each other when opened.
    // A retailer's blind corner unit with its own layout: its door width and corner post (filler)
    // as supplied, and the hidden part either open (hidden by the other run, as Wickes' photos
    // show) or closed by the cabinet's own blind panel (IKEA METOD).
    if let Some(dw) = opt_mm(c, "blindDoorW") {
        let pw = opt_mm(c, "blindPost").unwrap_or(0.0);
        let dw = dw.min(w - pw - 50.0);
        let (d0, d1, p0, p1, b0, b1) = if left {
            (w - dw, w, w - dw - pw, w - dw, 0.0, w - dw - pw)
        } else {
            (0.0, dw, dw, dw + pw, dw + pw, w)
        };
        let at = match (left, low_handles) {
            (true, false) => HandleAt::Left,
            (true, true) => HandleAt::LowLeft,
            (false, false) => HandleAt::Right,
            (false, true) => HandleAt::LowRight,
        };
        front(out, c, "door0", d0, d1, y0, y1, fz, at);
        let fm = if c.front.is_empty() {
            "front.white-matt"
        } else {
            c.front.as_str()
        };
        if pw > 0.0 {
            // The corner post: a strip in line with the door, and its return towards the room
            // that the other run's door meets.
            out.push(rbx(
                "corner-post",
                fm,
                [p0 + GAP / 2.0, y0 + GAP / 2.0, fz],
                [p1 - GAP / 2.0, y1 - GAP / 2.0, fz + DOOR_T],
                1.5,
            ));
            let rx = if left {
                p0 + GAP / 2.0
            } else {
                p1 - GAP / 2.0 - DOOR_T
            };
            out.push(rbx(
                "corner-post-return",
                fm,
                [rx, y0 + GAP / 2.0, fz + DOOR_T],
                [rx + DOOR_T, y1 - GAP / 2.0, fz + DOOR_T + 50.0],
                1.5,
            ));
        }
        if c.options.get("blindFront").is_some_and(|v| v == "panel") {
            out.push(bx(
                "corner-blind-panel",
                c.carcass.as_str(),
                [b0 + 1.0, y0, fz - PANEL],
                [b1 - 1.0, y1, fz],
            ));
        }
        return true;
    }
    let blank = (d + 70.0).min(w - 300.0).max(0.0);
    let (b0, b1, d0, d1) = if left {
        (0.0, blank, blank, w)
    } else {
        (w - blank, w, 0.0, w - blank)
    };
    let mut flat = c.clone();
    flat.handle = "separate".into();
    front(
        out,
        &flat,
        "corner-blank",
        b0,
        b1,
        y0,
        y1,
        fz,
        HandleAt::Left,
    );
    let at = match (left, low_handles) {
        (true, false) => HandleAt::Left,
        (true, true) => HandleAt::LowLeft,
        (false, false) => HandleAt::Right,
        (false, true) => HandleAt::LowRight,
    };
    front(out, c, "door0", d0, d1, y0, y1, fz, at);
    true
}

/// A size option in millimetres (e.g. a product's door width), when the product states it.
pub(crate) fn opt_mm(c: &ProductConfig, k: &str) -> Option<f64> {
    c.options
        .get(k)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| *v >= 0.0)
}

/// Is this an L-shaped corner unit (a carcass along both walls of the corner)?
pub fn is_l_corner(c: &ProductConfig) -> bool {
    matches!(c.kind.as_str(), "wallCabinet" | "baseCabinet")
        && matches!(c.style.as_str(), "lCornerLeft" | "lCornerRight")
}

/// An L-shaped corner wall unit: a carcass `a` deep running along both walls of a corner (the
/// back wall and the side wall on the left for "lCornerLeft"), and two doors meeting at the inside
/// corner (a folding pair, as on real L-shaped corner wall units). Drawn for the left-hand
/// version; the right-hand one is its mirror image.
fn l_corner_wall(c: &ProductConfig, w: f64, a: f64, y0: f64, y1: f64) -> Vec<Part> {
    let mut out = Vec::new();
    let m = c.carcass.as_str();
    let s = w; // the square it fills: w along the back wall and w along the side wall
    let k = a - DOOR_T; // carcass depth behind the doors
    out.push(bx("back-a", m, [0.0, y0, 0.0], [s, y1, BACK]));
    out.push(bx("back-b", m, [0.0, y0, BACK], [BACK, y1, s]));
    out.push(rbx("end-a", m, [s - PANEL, y0, BACK], [s, y1, k], 1.0));
    out.push(rbx("end-b", m, [BACK, y0, s - PANEL], [k, y1, s], 1.0));
    for (nm, y) in [("base", y0), ("top", y1 - PANEL)] {
        out.push(bx(
            &format!("{nm}-a"),
            m,
            [BACK, y, BACK],
            [s - PANEL, y + PANEL, k],
        ));
        out.push(bx(
            &format!("{nm}-b"),
            m,
            [BACK, y, k],
            [k, y + PANEL, s - PANEL],
        ));
    }
    let mid = (y0 + y1) / 2.0;
    out.push(bx(
        "shelf-a",
        m,
        [BACK + 1.0, mid - PANEL / 2.0, BACK + 2.0],
        [s - PANEL - 1.0, mid + PANEL / 2.0, k - 20.0],
    ));
    out.push(bx(
        "shelf-b",
        m,
        [BACK + 2.0, mid - PANEL / 2.0, k - 20.0],
        [k - 20.0, mid + PANEL / 2.0, s - PANEL - 1.0],
    ));
    // Door A faces the room along the back wall, from the inside corner to the end; door B faces
    // along the side wall. They meet at the inside corner.
    let mut plain = c.clone();
    plain.handle = "separate".into();
    front(&mut out, c, "door-a", k, s, y0, y1, k, HandleAt::LowRight);
    let mut b = Vec::new();
    front(
        &mut b,
        &plain,
        "door-b",
        k + DOOR_T,
        s,
        y0,
        y1,
        0.0,
        HandleAt::LowLeft,
    );
    // Turn door B to face along the side wall (+x): its x becomes z, its z becomes x.
    for p in b.iter_mut() {
        if let Shape::RoundedBox { min, max, .. } | Shape::Box { min, max } = &mut p.shape {
            let (mn, mx) = (*min, *max);
            *min = [k + mn[2], mn[1], mn[0]];
            *max = [k + mx[2], mx[1], mx[0]];
        } else if let Shape::Tube { from, to, .. } = &mut p.shape {
            let (fa, ta) = (*from, *to);
            *from = [k + fa[2], fa[1], fa[0]];
            *to = [k + ta[2], ta[1], ta[0]];
        }
    }
    out.extend(b.into_iter().filter(|p| !p.name.contains("hinge")));
    if c.style == "lCornerRight" {
        crate::shower::mirror_all(&mut out, w);
    }
    out
}

/// An L-shaped corner base unit (a "corner base unit" with a folding pair of doors): a carcass
/// `a` deep along both walls of a corner, filling a `w` × `w` square, doors meeting at the inside
/// corner, a kickboard turning the corner, and its own L-shaped worktop: two lengths joined on a
/// straight cut along the back length's front line (grain along each length), with the rounded
/// front edge turning the inside corner. Drawn for the left-hand version (the side wall on the
/// left); the right-hand one is its mirror image.
fn l_corner_base(c: &ProductConfig, w: f64, a: f64, h: f64) -> Vec<Part> {
    let mut out = Vec::new();
    let m = c.carcass.as_str();
    let s = w;
    let k = a - DOOR_T;
    let y0 = if c.plinth { leg_h(c) } else { 0.0 };
    let y1 = h;
    out.push(bx("back-a", m, [0.0, y0, 0.0], [s, y1, BACK]));
    out.push(bx("back-b", m, [0.0, y0, BACK], [BACK, y1, s]));
    out.push(rbx("end-a", m, [s - PANEL, y0, BACK], [s, y1, k], 1.0));
    out.push(rbx("end-b", m, [BACK, y0, s - PANEL], [k, y1, s], 1.0));
    for (nm, y) in [("base", y0), ("top", y1 - PANEL)] {
        out.push(bx(
            &format!("{nm}-a"),
            m,
            [BACK, y, BACK],
            [s - PANEL, y + PANEL, k],
        ));
        out.push(bx(
            &format!("{nm}-b"),
            m,
            [BACK, y, k],
            [k, y + PANEL, s - PANEL],
        ));
    }
    let mid = (y0 + y1) / 2.0;
    out.push(bx(
        "shelf-a",
        m,
        [BACK + 1.0, mid - PANEL / 2.0, BACK + 2.0],
        [s - PANEL - 1.0, mid + PANEL / 2.0, k - 20.0],
    ));
    out.push(bx(
        "shelf-b",
        m,
        [BACK + 2.0, mid - PANEL / 2.0, k - 20.0],
        [k - 20.0, mid + PANEL / 2.0, s - PANEL - 1.0],
    ));
    // Doors: one along the back wall (with the handle, at the far end) and one along the side wall,
    // hinged together at the inside corner so they fold open as a pair.
    let mut plain = c.clone();
    plain.handle = "separate".into();
    // Retailer units with a corner post (Wickes, B&Q): an L-shaped post in the inside corner and a
    // door on each face hinged at its outer end, the handle(s) next to the post. Without a post
    // (IKEA METOD): a folding pair hinged together in the corner.
    // With the door width stated, the post fills the rest of each face (the carcass depth given
    // by retailers is behind the doors; our faces are measured from the door's back).
    let post = match opt_mm(c, "cornerDoorW") {
        Some(dw) => (s - k - dw).max(0.0),
        None => opt_mm(c, "cornerPost").unwrap_or(0.0),
    };
    let both = c.options.get("cornerHandles").is_some_and(|v| v == "both");
    let mut b = Vec::new();
    if post > 0.0 {
        front(
            &mut out,
            c,
            "door-a",
            k + post,
            s,
            y0,
            y1,
            k,
            HandleAt::Left,
        );
        front(
            &mut b,
            if both { c } else { &plain },
            "door-b",
            k + post,
            s,
            y0,
            y1,
            0.0,
            HandleAt::Left,
        );
        let fm = if c.front.is_empty() {
            "front.white-matt"
        } else {
            c.front.as_str()
        };
        out.push(rbx(
            "corner-post-a",
            fm,
            [k, y0 + GAP / 2.0, k],
            [k + post, y1 - GAP / 2.0, k + DOOR_T],
            1.5,
        ));
        out.push(rbx(
            "corner-post-b",
            fm,
            [k, y0 + GAP / 2.0, k + DOOR_T],
            [k + DOOR_T, y1 - GAP / 2.0, k + post],
            1.5,
        ));
    } else {
        front(&mut out, c, "door-a", k, s, y0, y1, k, HandleAt::Right);
        front(
            &mut b,
            &plain,
            "door-b",
            k + DOOR_T,
            s,
            y0,
            y1,
            0.0,
            HandleAt::Left,
        );
    }
    for p in b.iter_mut() {
        if let Shape::RoundedBox { min, max, .. } | Shape::Box { min, max } = &mut p.shape {
            let (mn, mx) = (*min, *max);
            *min = [k + mn[2], mn[1], mn[0]];
            *max = [k + mx[2], mx[1], mx[0]];
        } else if let Shape::Tube { from, to, .. } = &mut p.shape {
            let (fa, ta) = (*from, *to);
            *from = [k + fa[2], fa[1], fa[0]];
            *to = [k + ta[2], ta[1], ta[0]];
        }
    }
    // Turned doors keep their own hinges only where they hang on the carcass (with a post).
    out.extend(
        b.into_iter()
            .filter(|p| post > 0.0 || !p.name.contains("hinge")),
    );
    if post <= 0.0 {
        out.push(rbx(
            "door-fold-hinge",
            "metal.brushed-steel",
            [k - 2.0, y0 + 90.0, k - 2.0],
            [k + 4.0, y0 + 130.0, k + 4.0],
            1.5,
        ));
        out.push(rbx(
            "door-fold-hinge-2",
            "metal.brushed-steel",
            [k - 2.0, y1 - 130.0, k - 2.0],
            [k + 4.0, y1 - 90.0, k + 4.0],
            1.5,
        ));
    }
    if c.plinth {
        // Kickboard 50 mm back from the doors, along both fronts, meeting in the inside corner.
        let fm = if c.front.is_empty() {
            "front.white-matt"
        } else {
            c.front.as_str()
        };
        let pz = a - 66.0;
        out.push(rbx(
            "plinth",
            fm,
            [pz, 0.0, pz],
            [s, y0 - 2.0, pz + 16.0],
            1.5,
        ));
        out.push(rbx(
            "plinth-b",
            fm,
            [pz, 0.0, pz + 16.0],
            [pz + 16.0, y0 - 2.0, s],
            1.5,
        ));
        for (i, (x, z)) in [
            (60.0, 60.0),
            (s - 60.0, 60.0),
            (60.0, s - 60.0),
            (pz - 40.0, pz - 40.0),
        ]
        .iter()
        .enumerate()
        {
            out.push(Part {
                name: format!("leg{i}"),
                material: "metal.black".into(),
                shape: Shape::Lathe {
                    centre: [*x, *z],
                    profile: vec![
                        (0.0, 0.0),
                        (24.0, 0.0),
                        (24.0, 0.0),
                        (24.0, 4.0),
                        (15.0, 9.0),
                        (12.0, 10.0),
                        (12.0, y0 - 16.0),
                        (18.0, y0 - 14.0),
                        (20.0, y0 - 6.0),
                        (20.0, y0),
                        (0.0, y0),
                    ],
                },
            });
        }
    }
    if c.worktop {
        // Its own L-shaped worktop, joined in the corner as the worktop calls for (see `worktop`).
        crate::worktop::l_corner(&mut out, c, s, y1);
    }
    if c.style == "lCornerRight" {
        crate::shower::mirror_all(&mut out, w);
    }
    out
}

/// Carcass: sides, base, top, back and shelves of a cabinet whose body spans `[y0, y1]`.
pub(crate) fn carcass(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    w: f64,
    d: f64,
    y0: f64,
    y1: f64,
    shelves: u32,
) {
    let m = c.carcass.as_str();
    out.push(rbx("side-left", m, [0.0, y0, 0.0], [PANEL, y1, d], 1.0));
    out.push(rbx("side-right", m, [w - PANEL, y0, 0.0], [w, y1, d], 1.0));
    out.push(bx("base", m, [PANEL, y0, BACK], [w - PANEL, y0 + PANEL, d]));
    if c.kind == "sinkCabinet" && c.worktop {
        // A sink unit has no full top panel (the bowl drops through), just rails front and back.
        out.push(bx(
            "top-rail-back",
            m,
            [PANEL, y1 - PANEL, BACK],
            [w - PANEL, y1, BACK + 80.0],
        ));
        // The front rail stands on its edge behind the doors, so a bowl can come forward over it.
        out.push(bx(
            "top-rail-front",
            m,
            [PANEL, y1 - 100.0, d - PANEL],
            [w - PANEL, y1, d],
        ));
    } else {
        out.push(bx("top", m, [PANEL, y1 - PANEL, BACK], [w - PANEL, y1, d]));
    }
    out.push(bx("back", m, [PANEL, y0, 0.0], [w - PANEL, y1, BACK]));
    let inner = y1 - y0 - 2.0 * PANEL;
    for i in 0..shelves {
        let y = y0 + PANEL + inner * (i + 1) as f64 / (shelves + 1) as f64;
        out.push(bx(
            &format!("shelf{i}"),
            m,
            [PANEL + 1.0, y - PANEL / 2.0, BACK + 2.0],
            [w - PANEL - 1.0, y + PANEL / 2.0, d - 30.0],
        ));
    }
}

fn plinth(out: &mut Vec<Part>, c: &ProductConfig, w: f64, d: f64) {
    if !c.plinth {
        return;
    }
    let m = if c.front.is_empty() {
        "front.white-matt"
    } else {
        c.front.as_str()
    };
    // Kickboard set back 50 mm from the front; legs behind it.
    let leg = leg_h(c);
    out.push(rbx(
        "plinth",
        m,
        [0.0, 0.0, d - 66.0],
        [w, leg - 2.0, d - 50.0],
        1.5,
    ));
    for (i, (x, z)) in [
        (60.0, 60.0),
        (w - 60.0, 60.0),
        (60.0, d - 110.0),
        (w - 60.0, d - 110.0),
    ]
    .iter()
    .enumerate()
    {
        // An adjustable cabinet leg: a wide foot, a threaded column and the socket clipped to the
        // carcass base.
        out.push(Part {
            name: format!("leg{i}"),
            material: "metal.black".into(),
            shape: Shape::Lathe {
                centre: [*x, *z],
                profile: vec![
                    (0.0, 0.0),
                    (24.0, 0.0),
                    (24.0, 0.0),
                    (24.0, 4.0),
                    (15.0, 9.0),
                    (12.0, 10.0),
                    (12.0, leg - 16.0),
                    (18.0, leg - 14.0),
                    (20.0, leg - 6.0),
                    (20.0, leg),
                    (0.0, leg),
                ],
            },
        });
    }
}

fn worktop(out: &mut Vec<Part>, c: &ProductConfig, w: f64, top: f64) {
    worktop_with_cutout(out, c, w, top, None);
}

/// The worktop, optionally with a rectangular cut-out [x0, x1, z0, z1] (for a sink).
fn worktop_with_cutout(
    out: &mut Vec<Part>,
    c: &ProductConfig,
    w: f64,
    top: f64,
    cut: Option<[f64; 4]>,
) {
    crate::worktop::straight(out, c, w, top, cut);
}

/// Builds the parts of a product.
pub fn generate(c: &ProductConfig) -> Vec<Part> {
    let mut parts = generate_parts(c);
    // A cabinet sold without doors (B&Q GoodHome Caraway carcasses, Howdens cabinets): its doors,
    // drawer fronts and handles are bought separately, so only the open carcass is drawn, standing
    // on its legs (the plinth is a separate product too).
    if c.options.get("doors").is_some_and(|v| v == "separate") {
        let fronts = |n: &str| {
            n.starts_with("door")
                || n.starts_with("drawer")
                || n.starts_with("front")
                || n.starts_with("oven")
                || n.starts_with("corner-post")
                || n.starts_with("plinth")
        };
        parts.retain(|p| !fronts(&p.name));
    }
    parts
}

fn generate_parts(c: &ProductConfig) -> Vec<Part> {
    if let Some(parts) = crate::furniture::generate(c) {
        return parts;
    }
    let w = c.width_mm as f64;
    let h = c.height_mm as f64;
    let d = c.depth_mm as f64;
    let e = c.elevation_mm.max(0) as f64;
    let mut out = Vec::new();
    let fronts_z = d;
    match c.kind.as_str() {
        "baseCabinet" if is_l_corner(c) => {
            out = l_corner_base(c, w, d.min(w - 250.0), h);
        }
        "sink" => {
            out = crate::sink::sink(c);
        }
        "baseCabinet" | "drawerCabinet" | "sinkCabinet" | "ovenCabinet" | "tallCabinet" => {
            let y0 = if c.plinth { leg_h(c) } else { 0.0 };
            let y1 = h;
            let shelves = if c.kind == "baseCabinet" || c.kind == "tallCabinet" {
                c.shelves
            } else {
                0
            };
            carcass(&mut out, c, w, d - DOOR_T, y0, y1, shelves);
            plinth(&mut out, c, w, d);
            let fz = fronts_z - DOOR_T;
            let mut y = y1;
            // Drawers from the top down (an oven housing has one drawer under the oven).
            let drawers = if c.kind == "drawerCabinet" {
                c.drawers.max(1)
            } else {
                c.drawers
            };
            if c.kind == "ovenCabinet" {
                // Built-in single oven: control strip, glass door with a bar handle, drawer below.
                let a = if c.appliance_finish.is_empty() {
                    "appliance.black-glass"
                } else {
                    c.appliance_finish.as_str()
                };
                let oven_top = y1 - 10.0;
                let oven_bottom = oven_top - 596.0;
                out.push(rbx(
                    "oven-controls",
                    a,
                    [GAP, oven_top - 90.0, fz],
                    [w - GAP, oven_top, fz + 22.0],
                    3.0,
                ));
                out.push(rbx(
                    "oven-door",
                    a,
                    [GAP, oven_bottom, fz],
                    [w - GAP, oven_top - 92.0, fz + 24.0],
                    4.0,
                ));
                out.push(bx(
                    "oven-window",
                    "appliance.oven-glass",
                    [70.0, oven_bottom + 90.0, fz + 24.0],
                    [w - 70.0, oven_top - 190.0, fz + 25.0],
                ));
                out.push(bx(
                    "oven-handle",
                    "metal.brushed-steel",
                    [80.0, oven_top - 140.0, fz + 46.0],
                    [w - 80.0, oven_top - 124.0, fz + 58.0],
                ));
                for (i, x) in [80.0, w - 80.0].iter().enumerate() {
                    out.push(bx(
                        &format!("oven-handle-post{i}"),
                        "metal.brushed-steel",
                        [x - 6.0, oven_top - 138.0, fz + 24.0],
                        [x + 6.0, oven_top - 126.0, fz + 46.0],
                    ));
                }
                for i in 0..4 {
                    let x = w / 2.0 - 120.0 + i as f64 * 80.0;
                    // Round control knobs standing off the control strip, each with a pointer.
                    let cy = oven_top - 46.0;
                    out.push(Part {
                        name: format!("oven-knob{i}"),
                        material: "metal.brushed-steel".into(),
                        shape: Shape::Tube {
                            from: [x, cy, fz + 22.0],
                            to: [x, cy, fz + 40.0],
                            radius: 15.0,
                        },
                    });
                    out.push(bx(
                        &format!("oven-knob{i}-mark"),
                        "shadow.gap",
                        [x - 1.2, cy + 4.0, fz + 40.0],
                        [x + 1.2, cy + 13.0, fz + 40.6],
                    ));
                }
                if oven_bottom - y0 > 80.0 {
                    front(
                        &mut out,
                        c,
                        "drawer0",
                        0.0,
                        w,
                        y0,
                        oven_bottom - 2.0,
                        fz,
                        HandleAt::Top,
                    );
                }
            } else {
                let body = y1 - y0;
                if drawers > 0 {
                    // A drawer cabinet shares its height; a cabinet with doors has one shallow drawer on top.
                    let total = if c.kind == "drawerCabinet" || c.doors == 0 {
                        body
                    } else {
                        150.0 * drawers as f64
                    };
                    // The top drawer is shallower than the rest.
                    let weights: Vec<f64> = (0..drawers)
                        .map(|i| if i == 0 && drawers > 1 { 0.7 } else { 1.0 })
                        .collect();
                    let sum: f64 = weights.iter().sum();
                    for (i, wt) in weights.iter().enumerate() {
                        let dh = total * wt / sum;
                        front(
                            &mut out,
                            c,
                            &format!("drawer{i}"),
                            0.0,
                            w,
                            y - dh,
                            y,
                            fz,
                            HandleAt::Top,
                        );
                        y -= dh;
                    }
                }
                let doors = if c.kind == "sinkCabinet" {
                    c.doors.max(1)
                } else {
                    c.doors
                };
                if c.kind == "baseCabinet" && corner_fronts(&mut out, c, w, d, y0, y, fz, false) {
                    // A blind corner unit: drawn above.
                } else if doors > 0 && y - y0 > 60.0 {
                    let tall = c.kind == "tallCabinet" && y - y0 > 1400.0;
                    // Tall cabinets get an upper and lower door on each side.
                    let splits: Vec<(f64, f64)> = if tall {
                        let mid = y0 + (y - y0) * 0.38;
                        vec![(y0, mid), (mid, y)]
                    } else {
                        vec![(y0, y)]
                    };
                    for (k, (a, b)) in splits.iter().enumerate() {
                        if doors == 1 {
                            front(
                                &mut out,
                                c,
                                &format!("door{k}"),
                                0.0,
                                w,
                                *a,
                                *b,
                                fz,
                                HandleAt::Left,
                            );
                        } else {
                            front(
                                &mut out,
                                c,
                                &format!("door{k}-l"),
                                0.0,
                                w / 2.0,
                                *a,
                                *b,
                                fz,
                                HandleAt::Right,
                            );
                            front(
                                &mut out,
                                c,
                                &format!("door{k}-r"),
                                w / 2.0,
                                w,
                                *a,
                                *b,
                                fz,
                                HandleAt::Left,
                            );
                        }
                    }
                }
            }
            // A sink unit made before sinks became products of their own draws its built-in inset
            // sink; new ones ("sink" = "none") leave the worktop for a sink placed on it.
            let sink = c.kind == "sinkCabinet"
                && c.worktop
                && c.options.get("sink").map_or(true, |v| v != "none");
            // An inset sink: a bowl (and a drainer on wider units) set into a cut-out in the worktop.
            let bw = (w - 200.0).clamp(300.0, 800.0);
            let sx0 = (w - bw) / 2.0;
            // Front to back the sink stays inside the cabinet (behind its front rail), even when the
            // cabinet is shallower than the worktop.
            let (sz0, sz1) = (90.0, 520.0_f64.min(d - 85.0).max(330.0));
            if c.kind != "tallCabinet" {
                worktop_with_cutout(
                    &mut out,
                    c,
                    w,
                    y1,
                    if sink {
                        Some([sx0 + 6.0, sx0 + bw - 6.0, sz0 + 6.0, sz1 - 6.0])
                    } else {
                        CUTOUT.with(|k| k.get())
                    },
                );
            }
            if sink {
                let top = y1 + crate::worktop::thickness(c);
                let steel = "metal.brushed-steel";
                // Rim round the cut-out.
                out.push(bx(
                    "sink-rim-back",
                    steel,
                    [sx0, top, sz0],
                    [sx0 + bw, top + 2.0, sz0 + 18.0],
                ));
                out.push(bx(
                    "sink-rim-front",
                    steel,
                    [sx0, top, sz1 - 18.0],
                    [sx0 + bw, top + 2.0, sz1],
                ));
                out.push(bx(
                    "sink-rim-l",
                    steel,
                    [sx0, top, sz0 + 18.0],
                    [sx0 + 18.0, top + 2.0, sz1 - 18.0],
                ));
                out.push(bx(
                    "sink-rim-r",
                    steel,
                    [sx0 + bw - 18.0, top, sz0 + 18.0],
                    [sx0 + bw, top + 2.0, sz1 - 18.0],
                ));
                // Bowl on the left, drainer on the right when there's room for both.
                let drainer = bw >= 700.0;
                let bowl_w = if drainer { bw * 0.55 } else { bw - 36.0 };
                let bx0 = sx0 + 18.0;
                let bowl =
                    crate::furniture::rounded_rect(bx0, sz0 + 18.0, bx0 + bowl_w, sz1 - 18.0, 30.0);
                out.push(Part {
                    name: "sink-bowl".into(),
                    material: "sink.bowl".into(),
                    shape: Shape::Recess {
                        outline: bowl,
                        y_top: top + 0.5,
                        profile: vec![(20.0, 0.99), (170.0, 0.96), (190.0, 0.9)],
                    },
                });
                let cx = bx0 + bowl_w / 2.0;
                crate::fittings::waste(
                    &mut out,
                    "sink-waste",
                    cx,
                    top - 189.6,
                    (sz0 + sz1) / 2.0,
                    45.0,
                );
                if drainer {
                    let dx0 = bx0 + bowl_w + 12.0;
                    out.push(bx(
                        "sink-drainer",
                        steel,
                        [dx0, top, sz0 + 18.0],
                        [sx0 + bw - 18.0, top + 1.0, sz1 - 18.0],
                    ));
                    for i in 0..6 {
                        let z = sz0 + 60.0 + i as f64 * ((sz1 - sz0 - 120.0) / 5.0);
                        out.push(bx(
                            &format!("sink-drainer-groove{i}"),
                            "shadow.gap",
                            [dx0 + 30.0, top + 1.0, z - 2.0],
                            [sx0 + bw - 50.0, top + 1.3, z + 2.0],
                        ));
                    }
                } else {
                    out.push(bx(
                        "sink-gap",
                        steel,
                        [bx0 + bowl_w, top, sz0 + 18.0],
                        [sx0 + bw - 18.0, top + 1.0, sz1 - 18.0],
                    ));
                }
                // A swan-neck mixer tap behind the bowl.
                let tz = sz0 - 35.0;
                crate::fittings::kitchen_mixer(&mut out, "tap", cx, top, tz, 205.0);
            }
        }
        "wallCabinet" if is_l_corner(c) => {
            out = l_corner_wall(c, w, d.min(w - 150.0), e, e + h);
        }
        "wallCabinet" => {
            let (y0, y1) = (e, e + h);
            carcass(&mut out, c, w, d - DOOR_T, y0, y1, c.shelves);
            let fz = d - DOOR_T;
            let doors = c.doors.max(1);
            if corner_fronts(&mut out, c, w, d, y0, y1, fz, true) {
                // A blind corner wall unit: drawn above.
            } else if doors == 1 {
                front(&mut out, c, "door0", 0.0, w, y0, y1, fz, HandleAt::LowLeft);
            } else {
                front(
                    &mut out,
                    c,
                    "door0-l",
                    0.0,
                    w / 2.0,
                    y0,
                    y1,
                    fz,
                    HandleAt::LowRight,
                );
                front(
                    &mut out,
                    c,
                    "door0-r",
                    w / 2.0,
                    w,
                    y0,
                    y1,
                    fz,
                    HandleAt::LowLeft,
                );
            }
        }
        "worktop" => {
            let m = if c.worktop_finish.is_empty() {
                "worktop.oak"
            } else {
                c.worktop_finish.as_str()
            };
            out.push(rbx("worktop", m, [0.0, e, 0.0], [w, e + h, d], 3.0));
        }
        "hob" => {
            let a = if c.appliance_finish.is_empty() {
                "appliance.black-glass"
            } else {
                c.appliance_finish.as_str()
            };
            if c.style == "gas" {
                // Gas: a steel top with four burners under cast-iron pan supports.
                out.push(rbx("hob-top", a, [0.0, e, 0.0], [w, e + 8.0, d], 3.0));
                let spots = [
                    (w * 0.27, d * 0.3, 32.0),
                    (w * 0.73, d * 0.3, 42.0),
                    (w * 0.27, d * 0.72, 42.0),
                    (w * 0.73, d * 0.72, 26.0),
                ];
                for (i, (x, z, r)) in spots.iter().enumerate() {
                    out.push(Part {
                        name: format!("burner{i}"),
                        material: "metal.black".into(),
                        shape: Shape::Cylinder {
                            base: [*x, e + 8.0, *z],
                            radius: *r,
                            height: 10.0,
                        },
                    });
                    out.push(Part {
                        name: format!("burner{i}-cap"),
                        material: "metal.black".into(),
                        shape: Shape::Cylinder {
                            base: [*x, e + 18.0, *z],
                            radius: r * 0.7,
                            height: 5.0,
                        },
                    });
                }
                for (i, (z0, z1)) in [(15.0, d * 0.5 - 4.0), (d * 0.5 + 4.0, d - 15.0)]
                    .into_iter()
                    .enumerate()
                {
                    for (k, (x0, x1)) in [(15.0, w * 0.5 - 4.0), (w * 0.5 + 4.0, w - 15.0)]
                        .into_iter()
                        .enumerate()
                    {
                        let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
                        let y = e + 8.0;
                        out.push(bx(
                            &format!("support{i}{k}-a"),
                            "metal.black",
                            [x0, y, cz - 4.0],
                            [x1, y + 28.0, cz + 4.0],
                        ));
                        out.push(bx(
                            &format!("support{i}{k}-b"),
                            "metal.black",
                            [cx - 4.0, y, z0],
                            [cx + 4.0, y + 28.0, z1],
                        ));
                        for (j, (px, pz)) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)]
                            .into_iter()
                            .enumerate()
                        {
                            out.push(bx(
                                &format!("support{i}{k}-post{j}"),
                                "metal.black",
                                [px.min(x1 - 8.0).max(x0), y, pz.min(z1 - 8.0).max(z0)],
                                [
                                    px.min(x1 - 8.0).max(x0) + 8.0,
                                    y + 28.0,
                                    pz.min(z1 - 8.0).max(z0) + 8.0,
                                ],
                            ));
                        }
                    }
                }
                for (i, x) in [w * 0.2, w * 0.4, w * 0.6, w * 0.8].into_iter().enumerate() {
                    out.push(Part {
                        name: format!("knob{i}"),
                        material: "metal.black".into(),
                        shape: Shape::Cylinder {
                            base: [x, e + 8.0, d - 22.0],
                            radius: 14.0,
                            height: 16.0,
                        },
                    });
                }
                return out;
            }
            out.push(bx("hob-glass", a, [0.0, e, 0.0], [w, e + 6.0, d]));
            // Four zones (five with a large centre zone, two on a narrow hob), drawn as slightly raised rings.
            let zones: Vec<(f64, f64, f64)> = if c.style == "five" {
                vec![
                    (w * 0.18, d * 0.3, 80.0),
                    (w * 0.18, d * 0.72, 80.0),
                    (w * 0.5, d * 0.5, 130.0),
                    (w * 0.82, d * 0.3, 80.0),
                    (w * 0.82, d * 0.72, 80.0),
                ]
            } else if w < 450.0 {
                vec![(w / 2.0, d * 0.3, 85.0), (w / 2.0, d * 0.72, 100.0)]
            } else {
                vec![
                    (w * 0.28, d * 0.3, 85.0),
                    (w * 0.72, d * 0.3, 100.0),
                    (w * 0.28, d * 0.72, 100.0),
                    (w * 0.72, d * 0.72, 85.0),
                ]
            };
            for (i, (x, z, r)) in zones.iter().enumerate() {
                out.push(Part {
                    name: format!("zone{i}"),
                    material: "appliance.hob-ring".into(),
                    shape: Shape::Cylinder {
                        base: [*x, e + 6.0, *z],
                        radius: *r,
                        height: 0.8,
                    },
                });
            }
        }
        "fridge" => {
            let a = if c.appliance_finish.is_empty() {
                "appliance.steel"
            } else {
                c.appliance_finish.as_str()
            };
            out.push(rbx("body", a, [0.0, 0.0, 0.0], [w, h, d - 40.0], 12.0));
            let split = h * 0.42;
            out.push(rbx(
                "freezer-door",
                a,
                [2.0, 10.0, d - 42.0],
                [w - 2.0, split - 3.0, d],
                8.0,
            ));
            out.push(rbx(
                "fridge-door",
                a,
                [2.0, split + 3.0, d - 42.0],
                [w - 2.0, h - 2.0, d],
                8.0,
            ));
            let hx = w - 50.0;
            out.push(bx(
                "fridge-handle",
                "metal.brushed-steel",
                [hx - 8.0, split + 60.0, d + 22.0],
                [hx + 8.0, split + 460.0, d + 34.0],
            ));
            out.push(bx(
                "freezer-handle",
                "metal.brushed-steel",
                [hx - 8.0, split - 360.0, d + 22.0],
                [hx + 8.0, split - 60.0, d + 34.0],
            ));
            for (i, (y0, y1)) in [(split + 80.0, split + 440.0), (split - 340.0, split - 80.0)]
                .iter()
                .enumerate()
            {
                for (j, y) in [y0 + 10.0, y1 - 10.0].iter().enumerate() {
                    out.push(bx(
                        &format!("handle-post{i}{j}"),
                        "metal.brushed-steel",
                        [hx - 6.0, y - 6.0, d],
                        [hx + 6.0, y + 6.0, d + 22.0],
                    ));
                }
            }
        }
        _ => {}
    }
    out
}

/// Named colours for product materials (sRGB hex, roughness, metalness). Finish keys from the
/// room's finish library are used for textured fronts and worktops in 3D; these are the base values.
pub fn material(key: &str) -> (&'static str, [u8; 3], f32, f32) {
    match key {
        "front.white-matt" => ("White matt", [0xF1, 0xF0, 0xEC], 0.6, 0.0),
        "front.white-gloss" => ("White gloss", [0xF6, 0xF6, 0xF4], 0.12, 0.0),
        "front.cashmere" => ("Cashmere", [0xD8, 0xCD, 0xBC], 0.55, 0.0),
        "front.sage" => ("Sage green", [0x8E, 0x9F, 0x87], 0.55, 0.0),
        "front.navy" => ("Navy", [0x2B, 0x3A, 0x55], 0.5, 0.0),
        "front.graphite" => ("Graphite", [0x4A, 0x4D, 0x52], 0.5, 0.0),
        "front.oak" => ("Oak effect", [0xB8, 0x8F, 0x62], 0.55, 0.0),
        "carcass.white" => ("White carcass", [0xF2, 0xF2, 0xEF], 0.6, 0.0),
        "carcass.oak" => ("Oak carcass", [0xB8, 0x8F, 0x62], 0.6, 0.0),
        "worktop.oak" => ("Solid oak", [0xB0, 0x83, 0x54], 0.5, 0.0),
        "worktop.white-quartz" => ("White quartz", [0xEE, 0xEC, 0xE8], 0.2, 0.0),
        "worktop.black-granite" => ("Black granite", [0x2A, 0x2A, 0x2C], 0.25, 0.0),
        "worktop.grey-concrete" => ("Concrete effect", [0x9B, 0x99, 0x95], 0.7, 0.0),
        "metal.brushed-steel" => ("Brushed steel", [0xB4, 0xB7, 0xBA], 0.35, 0.9),
        "metal.chrome" => ("Chrome", [0xDA, 0xDD, 0xE0], 0.1, 1.0),
        "metal.black" => ("Black metal", [0x1E, 0x1E, 0x1E], 0.4, 0.6),
        "metal.brass" => ("Brushed brass", [0xB0, 0x8D, 0x57], 0.35, 0.9),
        "appliance.black-glass" => ("Black glass", [0x16, 0x17, 0x19], 0.08, 0.0),
        "appliance.oven-glass" => ("Oven glass", [0x08, 0x09, 0x0A], 0.05, 0.0),
        "appliance.steel" => ("Stainless steel", [0xC6, 0xC8, 0xCA], 0.3, 0.8),
        "appliance.white" => ("White", [0xF4, 0xF4, 0xF2], 0.3, 0.0),
        "appliance.black" => ("Black", [0x22, 0x23, 0x25], 0.3, 0.1),
        "appliance.hob-ring" => ("Hob zone", [0x3A, 0x3B, 0x3E], 0.3, 0.0),
        "sink.bowl" => ("Sink bowl", [0x8E, 0x92, 0x96], 0.3, 0.8),
        "shadow.gap" => ("Shadow", [0x2A, 0x2C, 0x30], 0.9, 0.0),
        "trim.white" => ("White trim", [0xF0, 0xF0, 0xEE], 0.35, 0.0),
        "sanitary.white" => ("White ceramic", [0xF7, 0xF7, 0xF5], 0.15, 0.0),
        "sanitary.ivory" => ("Ivory ceramic", [0xF0, 0xEA, 0xD9], 0.15, 0.0),
        "sanitary.matt-black" => ("Matt black", [0x26, 0x26, 0x28], 0.55, 0.0),
        "sanitary.matt-grey" => ("Matt grey", [0x8C, 0x8D, 0x8E], 0.55, 0.0),
        "sanitary.seat" => ("Toilet seat", [0xF3, 0xF3, 0xF1], 0.3, 0.0),
        "sanitary.bowl" => ("Basin bowl", [0xDF, 0xE1, 0xE2], 0.12, 0.0),
        "front.grey-gloss" => ("Grey gloss", [0x9A, 0x9C, 0x9E], 0.15, 0.0),
        "front.walnut" => ("Walnut effect", [0x6F, 0x4E, 0x37], 0.55, 0.0),
        "front.black" => ("Black", [0x24, 0x25, 0x27], 0.5, 0.0),
        "front.dust-grey" => ("Dust grey", [0xA9, 0xA8, 0xA3], 0.6, 0.0),
        "front.off-white" => ("Off-white", [0xEE, 0xEA, 0xE0], 0.6, 0.0),
        "front.grey-beige" => ("Grey-beige", [0xB4, 0xAC, 0x9F], 0.6, 0.0),
        "front.black-brown" => ("Black-brown", [0x3A, 0x31, 0x2C], 0.55, 0.0),
        "glass.mirror" => ("Mirror", [0xD9, 0xDF, 0xE2], 0.02, 1.0),
        "light.led" => ("LED light", [0xFF, 0xF8, 0xEA], 0.3, 0.0),
        "metal.anthracite" => ("Anthracite", [0x3B, 0x3E, 0x42], 0.45, 0.5),
        "context.wall" => ("Wall", [0xEC, 0xEA, 0xE5], 0.9, 0.0),
        "glass.clear" => ("Clear glass", [0xE4, 0xEE, 0xEE], 0.03, 0.0),
        "glass.frosted" => ("Frosted glass", [0xF0, 0xF4, 0xF4], 0.5, 0.0),
        "glass.tinted" => ("Tinted glass", [0x6E, 0x77, 0x7C], 0.05, 0.0),
        _ => ("Unknown finish", [0xC8, 0xC8, 0xC8], 0.6, 0.0),
    }
}

/// Mesh of one part in the product frame (mm): positions, normals, UVs in metres, indices.
pub fn part_mesh(p: &Part) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<[f64; 2]>, Vec<u32>) {
    let mut pos = Vec::new();
    let mut nor = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    match &p.shape {
        Shape::Box { min, max } => {
            let (a, b) = (*min, *max);
            // Six faces: normal, and the two in-face axes for UVs.
            let faces: [([f64; 3], [[f64; 3]; 4]); 6] = [
                (
                    [1.0, 0.0, 0.0],
                    [
                        [b[0], a[1], b[2]],
                        [b[0], a[1], a[2]],
                        [b[0], b[1], a[2]],
                        [b[0], b[1], b[2]],
                    ],
                ),
                (
                    [-1.0, 0.0, 0.0],
                    [
                        [a[0], a[1], a[2]],
                        [a[0], a[1], b[2]],
                        [a[0], b[1], b[2]],
                        [a[0], b[1], a[2]],
                    ],
                ),
                (
                    [0.0, 1.0, 0.0],
                    [
                        [a[0], b[1], b[2]],
                        [b[0], b[1], b[2]],
                        [b[0], b[1], a[2]],
                        [a[0], b[1], a[2]],
                    ],
                ),
                (
                    [0.0, -1.0, 0.0],
                    [
                        [a[0], a[1], a[2]],
                        [b[0], a[1], a[2]],
                        [b[0], a[1], b[2]],
                        [a[0], a[1], b[2]],
                    ],
                ),
                (
                    [0.0, 0.0, 1.0],
                    [
                        [a[0], a[1], b[2]],
                        [b[0], a[1], b[2]],
                        [b[0], b[1], b[2]],
                        [a[0], b[1], b[2]],
                    ],
                ),
                (
                    [0.0, 0.0, -1.0],
                    [
                        [b[0], a[1], a[2]],
                        [a[0], a[1], a[2]],
                        [a[0], b[1], a[2]],
                        [b[0], b[1], a[2]],
                    ],
                ),
            ];
            for (n, q) in faces {
                let base = pos.len() as u32;
                for v in q {
                    pos.push(v);
                    nor.push(n);
                    // Project onto the face's plane: metres of real surface.
                    let (s, t) = if n[0] != 0.0 {
                        (v[2], v[1])
                    } else if n[1] != 0.0 {
                        (v[0], v[2])
                    } else {
                        (v[0], v[1])
                    };
                    uv.push([s / 1000.0, t / 1000.0]);
                }
                idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
        Shape::Cylinder {
            base,
            radius,
            height,
        } => {
            let n = round_segments(*radius).max(match detail() {
                3 => 72,
                2 => 48,
                _ => 28,
            });
            let [cx, cy, cz] = *base;
            // Side.
            for i in 0..=n {
                let a = i as f64 / n as f64 * std::f64::consts::TAU;
                let (s, c) = a.sin_cos();
                for y in [cy, cy + height] {
                    pos.push([cx + c * radius, y, cz + s * radius]);
                    nor.push([c, 0.0, s]);
                    uv.push([a * radius / 1000.0, (y - cy) / 1000.0]);
                }
            }
            for i in 0..n as u32 {
                let k = i * 2;
                idx.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
            }
            // Top cap.
            let centre = pos.len() as u32;
            pos.push([cx, cy + height, cz]);
            nor.push([0.0, 1.0, 0.0]);
            uv.push([0.0, 0.0]);
            for i in 0..=n {
                let a = i as f64 / n as f64 * std::f64::consts::TAU;
                let (s, c) = a.sin_cos();
                pos.push([cx + c * radius, cy + height, cz + s * radius]);
                nor.push([0.0, 1.0, 0.0]);
                uv.push([c * radius / 1000.0, s * radius / 1000.0]);
            }
            for i in 0..n as u32 {
                idx.extend([centre, centre + 2 + i, centre + 1 + i]);
            }
        }
        Shape::Extrude {
            outline,
            y0,
            y1,
            taper,
        } => {
            extrude_mesh(
                outline, *y0, *y1, *taper, &mut pos, &mut nor, &mut uv, &mut idx,
            );
        }
        Shape::Recess {
            outline,
            y_top,
            profile,
        } => {
            recess_mesh(
                outline, *y_top, profile, &mut pos, &mut nor, &mut uv, &mut idx,
            );
        }
        Shape::Rim {
            outer,
            inner,
            y0,
            y1,
        } => {
            rim_mesh(
                outer, inner, *y0, *y1, &mut pos, &mut nor, &mut uv, &mut idx,
            );
        }
        Shape::Sweep {
            path,
            radius,
            closed,
        } => {
            sweep_mesh(
                path, *radius, *closed, &mut pos, &mut nor, &mut uv, &mut idx,
            );
        }
        Shape::Panel {
            path,
            thickness,
            y0,
            y1,
        } => {
            panel_mesh(
                path, *thickness, *y0, *y1, &mut pos, &mut nor, &mut uv, &mut idx,
            );
        }
        Shape::RoundedBox { min, max, radius } => {
            rounded_box_mesh(*min, *max, *radius, &mut pos, &mut nor, &mut uv, &mut idx);
        }
        Shape::Tube { from, to, radius } => {
            tube_mesh(*from, *to, *radius, &mut pos, &mut nor, &mut uv, &mut idx);
        }
        Shape::Lathe { centre, profile } => {
            lathe_mesh(*centre, profile, &mut pos, &mut nor, &mut uv, &mut idx);
        }
    }
    (pos, nor, uv, idx)
}

fn lathe_mesh(
    centre: [f64; 2],
    profile: &[(f64, f64)],
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let m = profile.len();
    if m < 2 {
        return;
    }
    let rmax = profile.iter().map(|p| p.0).fold(0.0_f64, f64::max);
    let n = round_segments(rmax).max(match detail() {
        3 => 64,
        2 => 40,
        _ => 24,
    });
    // Normal of the profile at each point (in the radius-height plane), from the segments either
    // side; a repeated point takes only the segment on its own side, which leaves a crisp edge.
    let seg = |i: usize| -> Option<(f64, f64)> {
        let (a, b) = (profile[i], profile[i + 1]);
        let (dr, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dr * dr + dy * dy).sqrt();
        (l > 1e-9).then(|| (dy / l, -dr / l))
    };
    let mut start = 0u32;
    let mut length = 0.0;
    for i in 0..m {
        let prev = if i > 0 { seg(i - 1) } else { None };
        let next = if i + 1 < m { seg(i) } else { None };
        // (A repeated point's zero-length segment gives None, so each copy takes its own side.)
        let (nr, ny) = match (prev, next) {
            (Some(p), Some(q)) => {
                let (r, y) = (p.0 + q.0, p.1 + q.1);
                let l = (r * r + y * y).sqrt().max(1e-9);
                (r / l, y / l)
            }
            (Some(p), None) => p,
            (None, Some(q)) => q,
            (None, None) => (1.0, 0.0),
        };
        if i > 0 {
            let (a, b) = (profile[i - 1], profile[i]);
            length += ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        }
        let base = pos.len() as u32;
        if i == 0 {
            start = base;
        }
        let (r, y) = profile[i];
        for k in 0..=n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let (sn, cs) = a.sin_cos();
            pos.push([centre[0] + cs * r, y, centre[1] + sn * r]);
            nor.push([cs * nr, ny, sn * nr]);
            uv.push([a * rmax / 1000.0, length / 1000.0]);
        }
    }
    let ring = (n + 1) as u32;
    for i in 0..(m - 1) as u32 {
        for k in 0..n as u32 {
            let a = start + i * ring + k;
            let b = a + ring;
            idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    // Caps where the profile stops short of the axis.
    for (i, up) in [(0usize, -1.0), (m - 1, 1.0)] {
        let (r, y) = profile[i];
        if r <= 1e-6 {
            continue;
        }
        let c = pos.len() as u32;
        pos.push([centre[0], y, centre[1]]);
        nor.push([0.0, up, 0.0]);
        uv.push([0.0, 0.0]);
        for k in 0..=n {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let (sn, cs) = a.sin_cos();
            pos.push([centre[0] + cs * r, y, centre[1] + sn * r]);
            nor.push([0.0, up, 0.0]);
            uv.push([cs * r / 1000.0, sn * r / 1000.0]);
        }
        for k in 0..n as u32 {
            if up > 0.0 {
                idx.extend([c, c + 2 + k, c + 1 + k]);
            } else {
                idx.extend([c, c + 1 + k, c + 2 + k]);
            }
        }
    }
}

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if l < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}

/// A flat-shaded quad or triangle facing `outward` (winding fixed so it faces that way).
fn face(
    points: &[V3],
    outward: V3,
    uvs: &[[f64; 2]],
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let mut n = norm(cross(sub(points[1], points[0]), sub(points[2], points[0])));
    let flip = n[0] * outward[0] + n[1] * outward[1] + n[2] * outward[2] < 0.0;
    if flip {
        n = [-n[0], -n[1], -n[2]];
    }
    let base = pos.len() as u32;
    for (p, t) in points.iter().zip(uvs) {
        pos.push(*p);
        nor.push(n);
        uv.push(*t);
    }
    for k in 1..points.len() as u32 - 1 {
        if flip {
            idx.extend([base, base + k + 1, base + k]);
        } else {
            idx.extend([base, base + k, base + k + 1]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn extrude_mesh(
    outline: &[[f64; 2]],
    y0: f64,
    y1: f64,
    taper: f64,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = outline.len();
    if n < 3 || y1 <= y0 {
        return;
    }
    let cx = outline.iter().map(|p| p[0]).sum::<f64>() / n as f64;
    let cz = outline.iter().map(|p| p[1]).sum::<f64>() / n as f64;
    let top: Vec<V3> = outline.iter().map(|p| [p[0], y1, p[1]]).collect();
    let bot: Vec<V3> = outline
        .iter()
        .map(|p| [cx + (p[0] - cx) * taper, y0, cz + (p[1] - cz) * taper])
        .collect();
    smooth_wall(&bot, &top, true, pos, nor, uv, idx);
    // Caps as fans from the centre (outlines here are star-shaped about their centre).
    for (ring, y, up) in [(&top, y1, 1.0), (&bot, y0, -1.0)] {
        let c = [if up > 0.0 { cx } else { cx }, y, cz];
        for i in 0..n {
            let j = (i + 1) % n;
            let pts = [c, ring[i], ring[j]];
            let t: Vec<[f64; 2]> = pts.iter().map(|p| [p[0] / 1000.0, p[2] / 1000.0]).collect();
            face(&pts, [0.0, up, 0.0], &t, pos, nor, uv, idx);
        }
    }
}

/// Side walls between a lower ring `a` and an upper ring `b` (same point count), shaded smoothly
/// round gentle curves and with a crisp edge at sharp corners. `outward` picks which way the
/// faces point (away from the rings' centre, or towards it for hollows).
fn smooth_wall(
    a: &[V3],
    b: &[V3],
    outward: bool,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = a.len();
    if n < 3 || b.len() != n {
        return;
    }
    let sign = if outward { 1.0 } else { -1.0 };
    let cx = b.iter().map(|p| p[0]).sum::<f64>() / n as f64;
    let cz = b.iter().map(|p| p[2]).sum::<f64>() / n as f64;
    // Plan normal of each edge (i → i+1), pointing the chosen way.
    let edge_n: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            let (dx, dz) = (b[j][0] - b[i][0], b[j][2] - b[i][2]);
            let l = (dx * dx + dz * dz).sqrt().max(1e-9);
            let mut nn = [dz / l, -dx / l];
            let mid = [
                (b[i][0] + b[j][0]) / 2.0 - cx,
                (b[i][2] + b[j][2]) / 2.0 - cz,
            ];
            if (nn[0] * mid[0] + nn[1] * mid[1]) * sign < 0.0 {
                nn = [-nn[0], -nn[1]];
            }
            nn
        })
        .collect();
    let mut run = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        let len = ((b[j][0] - b[i][0]).powi(2) + (b[j][2] - b[i][2]).powi(2)).sqrt();
        if len < 1e-6 {
            continue;
        }
        let q = [a[i], a[j], b[j], b[i]];
        // Flat normal of this quad (gives the slope of tapered walls).
        let mut fl = norm(cross(sub(q[1], q[0]), sub(q[3], q[0])));
        let e = edge_n[i];
        if fl[0] * e[0] + fl[2] * e[1] < 0.0 {
            fl = [-fl[0], -fl[1], -fl[2]];
        }
        let horiz = (fl[0] * fl[0] + fl[2] * fl[2]).sqrt();
        let end_normal = |k: usize, other: usize| -> V3 {
            let o = edge_n[other];
            let dot = e[0] * o[0] + e[1] * o[1];
            let d = if dot > 0.7 {
                norm([e[0] + o[0], 0.0, e[1] + o[1]])
            } else {
                [e[0], 0.0, e[1]]
            };
            let _ = k;
            norm([d[0] * horiz, fl[1], d[2] * horiz])
        };
        let ni = end_normal(i, (i + n - 1) % n);
        let nj = end_normal(j, j);
        let base = pos.len() as u32;
        let (s0, s1) = (run / 1000.0, (run + len) / 1000.0);
        run += len;
        for (p, nn, t) in [
            (q[0], ni, [s0, q[0][1] / 1000.0]),
            (q[1], nj, [s1, q[1][1] / 1000.0]),
            (q[2], nj, [s1, q[2][1] / 1000.0]),
            (q[3], ni, [s0, q[3][1] / 1000.0]),
        ] {
            pos.push(p);
            nor.push(nn);
            uv.push(t);
        }
        // Wind so the face points along its normal.
        let geo = cross(sub(q[1], q[0]), sub(q[3], q[0]));
        if geo[0] * fl[0] + geo[1] * fl[1] + geo[2] * fl[2] >= 0.0 {
            idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            idx.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }
}

/// A tube along a 3D path, with rings kept square to the path by carrying a frame along it.
#[allow(clippy::too_many_arguments)]
fn sweep_mesh(
    path: &[V3],
    r: f64,
    closed: bool,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = path.len();
    if n < 2 || r <= 0.0 {
        return;
    }
    let seg = round_segments(r);
    let at = |i: isize| -> V3 {
        let k = if closed {
            i.rem_euclid(n as isize) as usize
        } else {
            i.clamp(0, n as isize - 1) as usize
        };
        path[k]
    };
    let tangent = |i: usize| -> V3 {
        let (a, b) = (at(i as isize - 1), at(i as isize + 1));
        norm(sub(b, a))
    };
    // First frame, then parallel transport (project the previous side vector onto each new plane).
    let t0 = tangent(0);
    let helper = if t0[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let mut side = norm(cross(t0, helper));
    let rings = if closed { n + 1 } else { n };
    let base = pos.len() as u32;
    let mut run = 0.0;
    for k in 0..rings {
        let i = k % n;
        let t = tangent(i);
        let d = side[0] * t[0] + side[1] * t[1] + side[2] * t[2];
        side = norm([side[0] - t[0] * d, side[1] - t[1] * d, side[2] - t[2] * d]);
        let up = cross(t, side);
        if k > 0 {
            let p = at(k as isize - 1);
            let q = at(k as isize);
            run += (sub(q, p)[0].powi(2) + sub(q, p)[1].powi(2) + sub(q, p)[2].powi(2)).sqrt();
        }
        let c = path[i];
        for s in 0..=seg {
            let a = s as f64 / seg as f64 * std::f64::consts::TAU;
            let (sa, ca) = a.sin_cos();
            let dir = [
                side[0] * ca + up[0] * sa,
                side[1] * ca + up[1] * sa,
                side[2] * ca + up[2] * sa,
            ];
            pos.push([c[0] + dir[0] * r, c[1] + dir[1] * r, c[2] + dir[2] * r]);
            nor.push(dir);
            uv.push([a * r / 1000.0, run / 1000.0]);
        }
    }
    let stride = seg as u32 + 1;
    for k in 0..rings as u32 - 1 {
        for s in 0..seg as u32 {
            let a = base + k * stride + s;
            let (b, c, d) = (a + 1, a + stride + 1, a + stride);
            let (pa, pb, pd) = (pos[a as usize], pos[b as usize], pos[d as usize]);
            let g = cross(sub(pb, pa), sub(pd, pa));
            let want = nor[a as usize];
            if g[0] * want[0] + g[1] * want[1] + g[2] * want[2] >= 0.0 {
                idx.extend([a, b, c, a, c, d]);
            } else {
                idx.extend([a, c, b, a, d, c]);
            }
        }
    }
    if !closed {
        for (k, sign) in [(0usize, -1.0), (rings - 1, 1.0)] {
            let t = tangent(k);
            let outward = [t[0] * sign, t[1] * sign, t[2] * sign];
            let ring: Vec<V3> = (0..seg)
                .map(|s| pos[base as usize + k * stride as usize + s])
                .collect();
            let c = path[k];
            for s in 0..seg {
                face(
                    &[c, ring[s], ring[(s + 1) % seg]],
                    outward,
                    &[[0.0, 0.0]; 3],
                    pos,
                    nor,
                    uv,
                    idx,
                );
            }
        }
    }
}

/// Points along a smooth bow from `a` to `b`, pushed out by `bulge` (mm) along `dir` at the middle.
pub fn bow(a: V3, b: V3, dir: V3, bulge: f64, steps: usize) -> Vec<V3> {
    (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            let k = (std::f64::consts::PI * t).sin() * bulge;
            [
                a[0] + (b[0] - a[0]) * t + dir[0] * k,
                a[1] + (b[1] - a[1]) * t + dir[1] * k,
                a[2] + (b[2] - a[2]) * t + dir[2] * k,
            ]
        })
        .collect()
}

/// A thin wall along an open path: two smooth faces, a top, a bottom and two square ends.
#[allow(clippy::too_many_arguments)]
fn panel_mesh(
    path: &[[f64; 2]],
    th: f64,
    y0: f64,
    y1: f64,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = path.len();
    if n < 2 {
        return;
    }
    // Plan normal at each point (average of the neighbouring segments).
    let seg_n = |i: usize| -> [f64; 2] {
        let (a, b) = (path[i], path[i + 1]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dz * dz).sqrt().max(1e-9);
        [dz / l, -dx / l]
    };
    let normals: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let a = if i > 0 { seg_n(i - 1) } else { seg_n(0) };
            let b = if i < n - 1 { seg_n(i) } else { seg_n(n - 2) };
            let (x, z) = (a[0] + b[0], a[1] + b[1]);
            let l = (x * x + z * z).sqrt().max(1e-9);
            [x / l, z / l]
        })
        .collect();
    let h = th / 2.0;
    let outer: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            [
                path[i][0] + normals[i][0] * h,
                path[i][1] + normals[i][1] * h,
            ]
        })
        .collect();
    let inner: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            [
                path[i][0] - normals[i][0] * h,
                path[i][1] - normals[i][1] * h,
            ]
        })
        .collect();
    let mut run = vec![0.0; n];
    for i in 1..n {
        run[i] = run[i - 1]
            + ((path[i][0] - path[i - 1][0]).powi(2) + (path[i][1] - path[i - 1][1]).powi(2))
                .sqrt();
    }
    // The two broad faces, smoothly shaded.
    for (side, pts, sign) in [(0, &outer, 1.0), (1, &inner, -1.0)] {
        let base = pos.len() as u32;
        for i in 0..n {
            let nn = [normals[i][0] * sign, 0.0, normals[i][1] * sign];
            for y in [y0, y1] {
                pos.push([pts[i][0], y, pts[i][1]]);
                nor.push(nn);
                uv.push([run[i] / 1000.0, y / 1000.0]);
            }
        }
        for i in 0..n as u32 - 1 {
            let (a, b, c, d) = (
                base + 2 * i,
                base + 2 * i + 2,
                base + 2 * i + 3,
                base + 2 * i + 1,
            );
            let pa = pos[a as usize];
            let g = cross(sub(pos[b as usize], pa), sub(pos[d as usize], pa));
            let want = nor[a as usize];
            if g[0] * want[0] + g[2] * want[2] >= 0.0 {
                idx.extend([a, b, c, a, c, d]);
            } else {
                idx.extend([a, c, b, a, d, c]);
            }
        }
        let _ = side;
    }
    // Top and bottom strips, and the two ends.
    for i in 0..n - 1 {
        for (y, up) in [(y1, 1.0), (y0, -1.0)] {
            let q = [
                [outer[i][0], y, outer[i][1]],
                [outer[i + 1][0], y, outer[i + 1][1]],
                [inner[i + 1][0], y, inner[i + 1][1]],
                [inner[i][0], y, inner[i][1]],
            ];
            let t = |p: V3| [p[0] / 1000.0, p[2] / 1000.0];
            face(
                &q,
                [0.0, up, 0.0],
                &[t(q[0]), t(q[1]), t(q[2]), t(q[3])],
                pos,
                nor,
                uv,
                idx,
            );
        }
    }
    for (i, dir) in [(0usize, -1.0), (n - 1, 1.0)] {
        let s = if i == 0 { seg_n(0) } else { seg_n(n - 2) };
        let along = [-s[1] * dir, 0.0, s[0] * dir];
        let q = [
            [outer[i][0], y0, outer[i][1]],
            [inner[i][0], y0, inner[i][1]],
            [inner[i][0], y1, inner[i][1]],
            [outer[i][0], y1, outer[i][1]],
        ];
        face(
            &q,
            along,
            &[[0.0, 0.0], [0.01, 0.0], [0.01, 0.1], [0.0, 0.1]],
            pos,
            nor,
            uv,
            idx,
        );
    }
}

/// A box with every edge and corner rounded to `r` (the classic "rounded cube": a subdivided box
/// whose points are pulled onto spheres at the corners and cylinders along the edges).
fn rounded_box_mesh(
    min: V3,
    max: V3,
    r: f64,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    let r = r
        .min(size[0] / 2.0)
        .min(size[1] / 2.0)
        .min(size[2] / 2.0)
        .max(0.0);
    let seg = match detail() {
        3 => 6,
        2 => 4,
        _ => 2,
    };
    // Coordinates along one axis: the two ends plus `seg` steps across each rounded band.
    let axis = |k: usize| -> Vec<f64> {
        let (a, b) = (min[k], max[k]);
        let mut v = Vec::new();
        for s in 0..=seg {
            v.push(a + r * s as f64 / seg as f64);
        }
        for s in 0..=seg {
            let x = b - r + r * s as f64 / seg as f64;
            if (x - v[v.len() - 1]).abs() > 1e-9 {
                v.push(x);
            }
        }
        v
    };
    let ax = [axis(0), axis(1), axis(2)];
    let inner_min = [min[0] + r, min[1] + r, min[2] + r];
    let inner_max = [max[0] - r, max[1] - r, max[2] - r];
    // Six faces: fixed axis, fixed value, the two running axes (ordered so faces point out).
    let faces: [(usize, f64, usize, usize, f64); 6] = [
        (0, max[0], 2, 1, 1.0),
        (0, min[0], 1, 2, -1.0),
        (1, max[1], 0, 2, 1.0),
        (1, min[1], 2, 0, -1.0),
        (2, max[2], 1, 0, 1.0),
        (2, min[2], 0, 1, -1.0),
    ];
    for (fix, val, u_ax, v_ax, dir) in faces {
        let us = &ax[u_ax];
        let vs = &ax[v_ax];
        let base = pos.len() as u32;
        for &vv in vs {
            for &uu in us {
                let mut p = [0.0; 3];
                p[fix] = val;
                p[u_ax] = uu;
                p[v_ax] = vv;
                let q = [
                    p[0].clamp(inner_min[0], inner_max[0]),
                    p[1].clamp(inner_min[1], inner_max[1]),
                    p[2].clamp(inner_min[2], inner_max[2]),
                ];
                let d = sub(p, q);
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let mut fnorm = [0.0; 3];
                fnorm[fix] = dir;
                let nn = if len < 1e-9 {
                    fnorm
                } else {
                    [d[0] / len, d[1] / len, d[2] / len]
                };
                let fp = if r > 0.0 && len > 1e-9 {
                    [q[0] + nn[0] * r, q[1] + nn[1] * r, q[2] + nn[2] * r]
                } else {
                    p
                };
                pos.push(fp);
                nor.push(nn);
                // Metres of surface, projected on the face's plane.
                uv.push([fp[u_ax] / 1000.0, fp[v_ax] / 1000.0]);
            }
        }
        let nu = us.len() as u32;
        let nv = vs.len() as u32;
        for j in 0..nv - 1 {
            for i in 0..nu - 1 {
                let k = base + j * nu + i;
                let (a, b, c, d) = (k, k + 1, k + nu + 1, k + nu);
                // Check winding against the face direction.
                let pa = pos[a as usize];
                let g = cross(sub(pos[b as usize], pa), sub(pos[d as usize], pa));
                if g[fix] * dir >= 0.0 {
                    idx.extend([a, b, c, a, c, d]);
                } else {
                    idx.extend([a, c, b, a, d, c]);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rim_mesh(
    outer: &[[f64; 2]],
    inner: &[[f64; 2]],
    y0: f64,
    y1: f64,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = outer.len();
    if n < 3 || inner.len() != n || y1 <= y0 {
        return;
    }
    let cx = outer.iter().map(|p| p[0]).sum::<f64>() / n as f64;
    let cz = outer.iter().map(|p| p[1]).sum::<f64>() / n as f64;
    let t = |p: V3| [p[0] / 1000.0, p[2] / 1000.0];
    for i in 0..n {
        let j = (i + 1) % n;
        let (o0, o1) = (
            [outer[i][0], y1, outer[i][1]],
            [outer[j][0], y1, outer[j][1]],
        );
        let (i0, i1) = (
            [inner[i][0], y1, inner[i][1]],
            [inner[j][0], y1, inner[j][1]],
        );
        face(
            &[o0, o1, i1, i0],
            [0.0, 1.0, 0.0],
            &[t(o0), t(o1), t(i1), t(i0)],
            pos,
            nor,
            uv,
            idx,
        );
        let (b0, b1) = (
            [outer[i][0], y0, outer[i][1]],
            [outer[j][0], y0, outer[j][1]],
        );
        let c = [cx, y0, cz];
        face(
            &[c, b0, b1],
            [0.0, -1.0, 0.0],
            &[t(c), t(b0), t(b1)],
            pos,
            nor,
            uv,
            idx,
        );
    }
    let lo: Vec<V3> = outer.iter().map(|p| [p[0], y0, p[1]]).collect();
    let hi: Vec<V3> = outer.iter().map(|p| [p[0], y1, p[1]]).collect();
    smooth_wall(&lo, &hi, true, pos, nor, uv, idx);
}

#[allow(clippy::too_many_arguments)]
fn recess_mesh(
    outline: &[[f64; 2]],
    y_top: f64,
    profile: &[(f64, f64)],
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let n = outline.len();
    if n < 3 || profile.is_empty() {
        return;
    }
    let cx = outline.iter().map(|p| p[0]).sum::<f64>() / n as f64;
    let cz = outline.iter().map(|p| p[1]).sum::<f64>() / n as f64;
    let ring = |depth: f64, scale: f64| -> Vec<V3> {
        outline
            .iter()
            .map(|p| {
                [
                    cx + (p[0] - cx) * scale,
                    y_top - depth,
                    cz + (p[1] - cz) * scale,
                ]
            })
            .collect()
    };
    let mut rings = vec![ring(0.0, 1.0)];
    for (d, sc) in profile {
        rings.push(ring(*d, *sc));
    }
    for k in 0..rings.len() - 1 {
        // Ring k is above ring k + 1; walls face into the hollow.
        smooth_wall(&rings[k + 1], &rings[k], false, pos, nor, uv, idx);
    }
    let floor = rings.last().expect("rings");
    let c = [cx, floor[0][1], cz];
    for i in 0..n {
        let j = (i + 1) % n;
        let pts = [c, floor[i], floor[j]];
        let t: Vec<[f64; 2]> = pts.iter().map(|p| [p[0] / 1000.0, p[2] / 1000.0]).collect();
        face(&pts, [0.0, 1.0, 0.0], &t, pos, nor, uv, idx);
    }
}

#[allow(clippy::too_many_arguments)]
fn tube_mesh(
    from: V3,
    to: V3,
    r: f64,
    pos: &mut Vec<V3>,
    nor: &mut Vec<V3>,
    uv: &mut Vec<[f64; 2]>,
    idx: &mut Vec<u32>,
) {
    let axis = sub(to, from);
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-6 || r <= 0.0 {
        return;
    }
    let ax = norm(axis);
    let helper = if ax[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = norm(cross(ax, helper));
    let v = cross(ax, u);
    let seg = round_segments(r);
    let base = pos.len() as u32;
    for i in 0..=seg {
        let a = i as f64 / seg as f64 * std::f64::consts::TAU;
        let (sa, ca) = a.sin_cos();
        let d = [
            u[0] * ca + v[0] * sa,
            u[1] * ca + v[1] * sa,
            u[2] * ca + v[2] * sa,
        ];
        for (p, t) in [(from, 0.0), (to, len)] {
            pos.push([p[0] + d[0] * r, p[1] + d[1] * r, p[2] + d[2] * r]);
            nor.push(d);
            uv.push([a * r / 1000.0, t / 1000.0]);
        }
    }
    for i in 0..seg as u32 {
        let k = base + i * 2;
        // Winding chosen so faces point outwards (checked by the mesh tests).
        let (p0, p1, p2) = (pos[k as usize], pos[k as usize + 2], pos[k as usize + 1]);
        let n = cross(sub(p1, p0), sub(p2, p0));
        let out = nor[k as usize];
        if n[0] * out[0] + n[1] * out[1] + n[2] * out[2] >= 0.0 {
            idx.extend([k, k + 2, k + 1, k + 1, k + 2, k + 3]);
        } else {
            idx.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    // End caps.
    for (p, outward) in [(from, [-ax[0], -ax[1], -ax[2]]), (to, ax)] {
        let ring: Vec<V3> = (0..seg)
            .map(|i| {
                let a = i as f64 / seg as f64 * std::f64::consts::TAU;
                let (sa, ca) = a.sin_cos();
                [
                    p[0] + (u[0] * ca + v[0] * sa) * r,
                    p[1] + (u[1] * ca + v[1] * sa) * r,
                    p[2] + (u[2] * ca + v[2] * sa) * r,
                ]
            })
            .collect();
        for i in 0..seg {
            let j = (i + 1) % seg;
            face(
                &[p, ring[i], ring[j]],
                outward,
                &[[0.0, 0.0], [0.0, 0.0], [0.0, 0.0]],
                pos,
                nor,
                uv,
                idx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(c: &ProductConfig) -> Vec<String> {
        generate(c).into_iter().map(|p| p.name).collect()
    }

    #[test]
    fn every_default_product_is_valid_and_built_from_parts() {
        for c in defaults() {
            validate(&c).unwrap_or_else(|e| panic!("{}: {e}", c.kind));
            let parts = generate(&c);
            // A worktop is one slab; a plain mirror is its glass and a backing.
            let least = match c.kind.as_str() {
                "worktop" => 1,
                "mirror" => 2,
                _ => 3,
            };
            assert!(
                parts.len() >= least,
                "{} has only {} parts",
                c.kind,
                parts.len()
            );
            for p in &parts {
                if let Shape::Box { min, max } = p.shape {
                    for k in 0..3 {
                        assert!(max[k] > min[k], "{} {} is inside out", c.kind, p.name);
                    }
                }
            }
        }
    }

    #[test]
    fn a_base_cabinet_has_a_carcass_door_handle_plinth_and_worktop() {
        let c = defaults()
            .into_iter()
            .find(|c| c.kind == "baseCabinet")
            .expect("base");
        let n = names(&c);
        for want in [
            "side-left",
            "side-right",
            "base",
            "back",
            "shelf0",
            "door0",
            "door0-bar",
            "plinth",
            "worktop",
        ] {
            assert!(n.iter().any(|x| x == want), "missing {want}: {n:?}");
        }
        // Shaker doors have a frame; slab doors don't.
        assert!(n.iter().any(|x| x == "door0-stile-l"));
        let mut slab = c.clone();
        slab.door_style = "slab".into();
        slab.handle = "knob".into();
        let n = names(&slab);
        assert!(!n.iter().any(|x| x.contains("stile")));
        assert!(n.iter().any(|x| x == "door0-knob"));
    }

    #[test]
    fn drawers_doors_and_shelves_follow_the_settings() {
        let mut c = defaults()
            .into_iter()
            .find(|c| c.kind == "drawerCabinet")
            .expect("drawers");
        c.drawers = 4;
        assert_eq!(
            names(&c)
                .iter()
                .filter(|x| x.starts_with("drawer") && !x.contains('-'))
                .count(),
            4
        );
        let mut b = defaults()
            .into_iter()
            .find(|c| c.kind == "baseCabinet")
            .expect("base");
        b.doors = 2;
        b.shelves = 2;
        b.drawers = 1;
        let n = names(&b);
        assert!(n.contains(&"door0-l".to_string()) && n.contains(&"door0-r".to_string()));
        assert!(n.contains(&"shelf1".to_string()));
        assert!(n.contains(&"drawer0".to_string()));
    }

    #[test]
    fn l_shaped_corner_wall_units_fill_their_corner_square_with_two_doors() {
        let mut c = defaults()
            .into_iter()
            .find(|c| c.kind == "wallCabinet")
            .expect("wall");
        c.width_mm = 600;
        for style in ["lCornerLeft", "lCornerRight"] {
            c.style = style.into();
            assert_eq!(footprint_depth(&c), 600.0);
            let parts = generate(&c);
            let doors: Vec<_> = parts
                .iter()
                .filter(|p| p.name == "door-a" || p.name == "door-b")
                .collect();
            assert_eq!(doors.len(), 2, "{style}: two doors meeting in the corner");
            for p in &parts {
                let (mesh, _, _, _) = part_mesh(p);
                for v in mesh {
                    assert!(
                        v[0] > -1.0 && v[0] < 601.0 && v[2] > -1.0 && v[2] < 641.0,
                        "{style}: {} at {:?} outside the corner square",
                        p.name,
                        v
                    );
                }
            }
            // Only one handle, on the door along the back wall.
            assert_eq!(parts.iter().filter(|p| p.name.ends_with("-bar")).count(), 1);
        }
        // The right-hand one is the left-hand one mirrored: its side-wall door faces the other way,
        // one carcass depth in from the right-hand wall.
        c.style = "lCornerRight".into();
        let b = generate(&c)
            .into_iter()
            .find(|p| p.name == "door-b")
            .expect("door b");
        let Shape::RoundedBox { min, max, .. } = b.shape else {
            panic!("door")
        };
        assert!(min[0] > 250.0 && max[0] < 300.0, "{min:?} {max:?}");
    }

    #[test]
    fn heights_and_bands_match_uk_kitchens() {
        let base = defaults()
            .into_iter()
            .find(|c| c.kind == "baseCabinet")
            .expect("base");
        assert_eq!(band(&base), (0.0, PLINTH + BASE_CARCASS_H + WORKTOP_T));
        assert_eq!(footprint_depth(&base), WORKTOP_D);
        let wall = defaults()
            .into_iter()
            .find(|c| c.kind == "wallCabinet")
            .expect("wall");
        assert_eq!(band(&wall), (WALL_BOTTOM, WALL_BOTTOM + WALL_H));
    }

    #[test]
    fn silly_sizes_are_refused_in_plain_english() {
        let mut c = defaults().remove(0);
        c.width_mm = 5000;
        let e = validate(&c).expect_err("too wide");
        assert!(e.contains("width of a base cabinet"), "{e}");
    }

    #[test]
    fn meshes_have_matching_attributes() {
        for c in defaults() {
            for p in generate(&c) {
                let (pos, nor, uv, idx) = part_mesh(&p);
                assert_eq!(pos.len(), nor.len());
                assert_eq!(pos.len(), uv.len());
                assert!(idx.iter().all(|&i| (i as usize) < pos.len()));
            }
        }
    }

    /// Owner-supplied reference values for real products (2026-12-10). Used only as test data;
    /// they are not put in anyone's catalogue.
    fn owner_example(
        name: &str,
        category: &str,
        colour: &str,
        w: i64,
        h: i64,
        d: i64,
    ) -> crate::catalogue::Product {
        let c = crate::catalogue::test_conn();
        let mut input = crate::catalogue::sample_input("B&Q", "OWNER-EXAMPLE");
        input.name = name.into();
        input.category = category.into();
        input.colour = colour.into();
        input.width_mm = w;
        input.height_mm = h;
        input.depth_mm = d;
        crate::catalogue::save_product(&c, &input, "manual").expect("save")
    }

    #[test]
    fn owner_examples_become_generator_settings_at_their_real_sizes() {
        // BQ-01 JD Greta sink base unit, 1000 x 825 x 463, white.
        let p = owner_example(
            "JD Greta Kitchen Base Sink Unit 1000mm Cabinet with Doors",
            "",
            "White",
            1000,
            825,
            463,
        );
        let k = from_catalogue(&p);
        assert_eq!(k.status, "generated", "{}", k.message);
        let c = k.config.expect("config");
        assert_eq!(
            (c.kind.as_str(), c.width_mm, c.height_mm, c.depth_mm),
            ("sinkCabinet", 1000, 825, 463)
        );
        assert_eq!((c.front.as_str(), c.doors), ("front.white-matt", 2));
        assert_eq!(
            c.source.as_ref().map(|s| s.code.as_str()),
            Some("OWNER-EXAMPLE")
        );
        // BQ-02 Kitchen Kit shaker base unit, 1000 x 870 x 570, Ultra Matt Cashmere.
        let k = from_catalogue(&owner_example(
            "Kitchen Kit Base Unit 1000mm W Shaker Cabinet Door Ultra Matt Cashmere",
            "",
            "Ultra Matt Cashmere",
            1000,
            870,
            570,
        ));
        let c = k.config.expect("config");
        assert_eq!(
            (
                c.kind.as_str(),
                c.height_mm,
                c.door_style.as_str(),
                c.front.as_str()
            ),
            ("baseCabinet", 870, "shaker", "front.cashmere")
        );
        // HD-01 Howdens ready-assembled base cabinet: 720 high is the carcass, shown on legs.
        let k = from_catalogue(&owner_example(
            "White 720mm x 1000mm x 575mm Ready Assembled Base Cabinet",
            "Base cabinets",
            "White",
            1000,
            720,
            575,
        ));
        let c = k.config.expect("config");
        assert_eq!(c.height_mm, 720 + PLINTH as i64);
        assert!(k.notes.iter().any(|n| n.contains("150 mm legs")));
        // IK-01 KNOXHULT base cabinet with doors and drawer, 1200 x 910 x 610.
        let k = from_catalogue(&owner_example(
            "KNOXHULT base cabinet with doors and drawer",
            "Base cabinets",
            "White",
            1200,
            910,
            610,
        ));
        let c = k.config.expect("config");
        assert_eq!(
            (c.width_mm, c.height_mm, c.drawers, c.doors),
            (1200, 910, 1, 2)
        );
    }

    #[test]
    fn products_without_sizes_or_of_other_kinds_say_so() {
        let k = from_catalogue(&owner_example(
            "Natural Oak Base Cabinet",
            "Base cabinets",
            "",
            1000,
            0,
            575,
        ));
        assert_eq!(k.status, "needs-sizes");
        assert!(k.config.is_none());
        let k = from_catalogue(&owner_example(
            "Chrome basin mixer tap",
            "Taps",
            "",
            50,
            150,
            120,
        ));
        assert_eq!(k.status, "catalogue-only");
    }

    #[test]
    fn retailer_corner_units_have_their_own_door_layout() {
        let base = || {
            defaults()
                .into_iter()
                .find(|c| c.kind == "baseCabinet")
                .expect("base")
        };
        let width = |parts: &[Part], name: &str| -> f64 {
            match parts
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("{name}"))
                .shape
            {
                Shape::RoundedBox { min, max, .. } | Shape::Box { min, max } => (max[0] - min[0])
                    .max(max[2] - min[2])
                    .min(if max[0] - min[0] > 30.0 {
                        max[0] - min[0]
                    } else {
                        max[2] - min[2]
                    }),
                _ => 0.0,
            }
        };
        // IKEA METOD 128 x 68: a 60 cm door, the blind part closed by the frame.
        let mut ik = base();
        (ik.width_mm, ik.depth_mm, ik.height_mm) = (1275, 620, 880);
        ik.style = "cornerLeft".into();
        for (k, v) in [
            ("blindDoorW", "600"),
            ("blindPost", "0"),
            ("blindFront", "panel"),
        ] {
            ik.options.insert(k.into(), v.into());
        }
        let p = generate(&ik);
        assert!((width(&p, "door0") - (600.0 - GAP)).abs() < 0.5);
        assert!(p.iter().any(|q| q.name == "corner-blind-panel"));
        assert!(!p.iter().any(|q| q.name == "corner-blank"));
        // Wickes 1000 mm blind corner: door, post, open blind part.
        let mut wk = base();
        wk.width_mm = 1000;
        wk.style = "cornerRight".into();
        for (k, v) in [
            ("blindDoorW", "500"),
            ("blindPost", "50"),
            ("blindFront", "open"),
        ] {
            wk.options.insert(k.into(), v.into());
        }
        let p = generate(&wk);
        assert!((width(&p, "door0") - (500.0 - GAP)).abs() < 0.5);
        assert!(
            p.iter().any(|q| q.name == "corner-post")
                && !p.iter().any(|q| q.name == "corner-blind-panel")
        );
        // Wickes 925 mm L-shaped unit: two 300 mm doors and a 55 mm post on each face.
        let mut l = base();
        (l.width_mm, l.depth_mm) = (925, 570);
        l.style = "lCornerRight".into();
        l.options.insert("cornerPost".into(), "55".into());
        l.options.insert("cornerDoorW".into(), "300".into());
        let p = generate(&l);
        assert!(
            (width(&p, "door-a") - (300.0 - GAP)).abs() < 1.0,
            "{}",
            width(&p, "door-a")
        );
        assert!(
            p.iter().any(|q| q.name == "corner-post-a")
                && p.iter().any(|q| q.name == "corner-post-b")
        );
        // Sold without doors (B&Q Caraway): the open carcass, no posts.
        l.options.insert("doors".into(), "separate".into());
        assert!(!generate(&l)
            .iter()
            .any(|q| q.name.starts_with("corner-post") || q.name.starts_with("door")));
    }
}
