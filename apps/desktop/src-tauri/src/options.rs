//! Reusable product options: a product type describes its choices, which of them suit the rest of
//! the configuration, and why a choice is not available, in plain words. The configurator shows
//! these groups for any product type that has them; the model generator reads the resolved values.

use crate::products::ProductConfig;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub value: String,
    pub label: String,
    pub available: bool,
    /// Why the choice can't be used with the rest of the configuration (empty when available).
    pub reason: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OptionGroup {
    pub key: String,
    pub label: String,
    pub help: String,
    /// The value in use: the person's choice when it suits, otherwise the sensible default.
    pub value: String,
    pub choices: Vec<Choice>,
    /// Set when the person's earlier choice no longer suits and a default was used instead.
    pub changed: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProductOptions {
    pub groups: Vec<OptionGroup>,
    /// What the configuration is made of, in plain words (generic parts, not retailer products).
    pub components: Vec<String>,
    /// Walls the product stands against, as plan lines [x0, z0, x1, z1] in mm (for the preview).
    pub walls: Vec<[f64; 4]>,
}

/// Keys in a product's options that describe how the real product is built (checked against its
/// photos): its front layout, base, cornice, basin or pan shape, and whether doors or handles come
/// with it. They aren't choices in the configurator.
pub const MODEL_DETAILS: &[&str] = &["fronts", "base", "top", "foot", "openBack", "shape", "pan", "doors", "body", "drawerH", "shelfY", "legMm", "sink", "drainerSides", "bowlCount", "wastes", "worktopEdge", "worktopMaterial", "worktopT", "worktopD", "worktopJoin", "handleOrientation", "handleLength", "blindDoorW", "blindPost", "blindFront", "cornerPost", "cornerHandles", "narrowMm", "cornerDoorW", "ovens", "panelJoint", "trimSystem", "panelsPerPack", "kitIncludes", "trimRole", "trimFinish", "trimLengthMm", "paintBrand", "paintRange", "paintColour", "paintColourCode", "paintFinish", "tinLitres", "coverageM2PerL", "lightShape", "lightStyle", "lightIp", "lightLumens", "lightColour", "bathroomZone", "modelNumber", "tapStyle", "tapFinish", "tapHeightMm", "spoutReachMm", "energyRating", "capacity", "applianceType", "builtIn", "drainMm", "glassType", "cistern", "look", "seat", "rimless", "tapHoles", "sinkMaterial"];

/// Builds option groups one after another, so later groups can depend on earlier answers.
pub struct Builder<'a> {
    config: &'a ProductConfig,
    pub groups: Vec<OptionGroup>,
}

impl<'a> Builder<'a> {
    pub fn new(config: &'a ProductConfig) -> Self {
        Self { config, groups: Vec::new() }
    }

    /// Adds a group. `choices` are (value, label, reason-if-unavailable). The first available
    /// choice that equals `preferred` is the default; otherwise the first available one.
    pub fn group(&mut self, key: &str, label: &str, help: &str, preferred: &str, choices: Vec<(&str, &str, Option<String>)>) -> String {
        let choices: Vec<Choice> = choices
            .into_iter()
            .map(|(v, l, why)| Choice { value: v.into(), label: l.into(), available: why.is_none(), reason: why.unwrap_or_default() })
            .collect();
        let default = choices
            .iter()
            .find(|c| c.available && c.value == preferred)
            .or_else(|| choices.iter().find(|c| c.available))
            .map(|c| c.value.clone())
            .unwrap_or_default();
        let chosen = self.config.options.get(key).cloned().unwrap_or_default();
        let mut changed = String::new();
        let value = match choices.iter().find(|c| c.value == chosen) {
            Some(c) if c.available => chosen.clone(),
            Some(c) => {
                let to = choices.iter().find(|x| x.value == default).map(|x| x.label.clone()).unwrap_or_default();
                changed = format!("{} isn't possible here ({}), so {} is used.", c.label, lower_first(&c.reason), to);
                default
            }
            None => default,
        };
        self.groups.push(OptionGroup { key: key.into(), label: label.into(), help: help.into(), value: value.clone(), choices, changed });
        value
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// The options a configuration offers (empty for product types without any).
pub fn for_config(c: &ProductConfig) -> ProductOptions {
    match c.kind.as_str() {
        "showerTray" => crate::shower::options(c),
        "sink" => crate::sink::options(c),
        "mirror" | "mirrorCabinet" | "towelRail" | "radiator" | "accessory" | "bath" => crate::bathroom::options(c),
        "tallCabinet" => tall_options(c),
        "bed" => bed_options(c),
        "shelving" => shelving_options(c),
        _ => ProductOptions::default(),
    }
}

fn bed_options(c: &ProductConfig) -> ProductOptions {
    let mut b = Builder::new(c);
    b.group(
        "bedding",
        "Bedding",
        "Shown made up for the customer's pictures; it isn't part of the bed's price.",
        "fabric.white",
        vec![
            ("fabric.white", "White bedding", None),
            ("fabric.grey", "Grey bedding", None),
            ("fabric.beige", "Beige bedding", None),
            ("fabric.sage", "Sage bedding", None),
            ("fabric.navy", "Navy bedding", None),
            ("none", "No bedding (mattress only)", None),
        ],
    );
    if c.style == "upholstered" {
        b.group(
            "fabric",
            "Upholstery",
            "The fabric of the headboard and frame.",
            "fabric.grey",
            vec![("fabric.grey", "Grey", None), ("fabric.beige", "Beige", None), ("fabric.sage", "Sage", None), ("fabric.navy", "Navy", None)],
        );
    }
    ProductOptions { groups: b.groups, ..Default::default() }
}

fn shelving_options(c: &ProductConfig) -> ProductOptions {
    let mut b = Builder::new(c);
    let most = ((c.height_mm as f64 - 80.0) / 200.0).floor().clamp(1.0, 12.0) as usize;
    let choices: Vec<(String, String)> = (1..=most).map(|n| (n.to_string(), format!("{n} shelf{}", if n == 1 { "" } else { "s" }))).collect();
    let default = (((c.height_mm as f64 - 80.0) / 380.0).floor().max(2.0) as usize - 1).min(most).to_string();
    b.group("shelves", "Shelves", "Shelves between the base and the top, evenly spaced.", &default, choices.iter().map(|(v, l)| (v.as_str(), l.as_str(), None)).collect());
    b.group("back", "Back", "A back panel, or open at the back.", "panel", vec![("panel", "Back panel", None), ("open", "Open back", None)]);
    ProductOptions { groups: b.groups, ..Default::default() }
}

/// Height inside a tall unit (above its plinth) each built-in oven layout needs: the oven space
/// itself plus at least a door's worth above and below.
pub fn oven_layout_needs(layout: &str) -> f64 {
    match layout {
        "single" => 600.0 + 2.0 * 300.0,
        "singleCompact" => 600.0 + 455.0 + 2.0 * 250.0,
        "double" => 888.0 + 2.0 * 300.0,
        _ => 0.0,
    }
}

/// A tall unit can be a larder (doors only) or a housing for built-in ovens at eye level.
fn tall_options(c: &ProductConfig) -> ProductOptions {
    let mut b = Builder::new(c);
    let body = c.height_mm as f64 - crate::products::leg_h(c);
    let fits = |l: &str| -> Option<String> {
        if c.width_mm < 560 {
            Some("built-in ovens need a 600 mm wide housing".into())
        } else if body < oven_layout_needs(l) {
            Some(format!("this unit is too short for it (needs {} mm above the plinth)", oven_layout_needs(l)))
        } else {
            None
        }
    };
    let chosen = b.group(
        "ovens",
        "Built-in ovens",
        "A space for ovens at eye level (doors above and below), or doors only for a larder.",
        "none",
        vec![
            ("none", "Doors only (larder or storage)", None),
            ("single", "Single oven at eye level", fits("single")),
            ("singleCompact", "Single oven with a compact oven or microwave above", fits("singleCompact")),
            ("double", "Built-in double oven", fits("double")),
        ],
    );
    let components = match chosen.as_str() {
        "single" => vec!["Tall housing with a 600 mm oven space".to_string(), "Built-in single oven (shown as a generic oven)".to_string()],
        "singleCompact" => vec!["Tall housing with spaces for a single oven and a 455 mm compact oven".to_string(), "Built-in ovens (shown as generic ovens)".to_string()],
        "double" => vec!["Tall housing with an 888 mm double-oven space".to_string(), "Built-in double oven (shown as a generic oven)".to_string()],
        _ => Vec::new(),
    };
    ProductOptions { groups: b.groups, components, ..Default::default() }
}

/// The resolved value of one option (the person's choice when it suits, else the default).
pub fn value(groups: &[OptionGroup], key: &str) -> String {
    groups.iter().find(|g| g.key == key).map(|g| g.value.clone()).unwrap_or_default()
}
