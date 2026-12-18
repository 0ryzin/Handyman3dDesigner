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
pub const MODEL_DETAILS: &[&str] = &[
    "fronts",
    "base",
    "top",
    "foot",
    "openBack",
    "shape",
    "pan",
    "doors",
    "body",
    "drawerH",
    "shelfY",
    "legMm",
    "sink",
    "drainerSides",
    "bowlCount",
    "wastes",
    "worktopEdge",
    "worktopMaterial",
    "worktopT",
    "worktopD",
    "worktopJoin",
    "handleOrientation",
    "handleLength",
    "blindDoorW",
    "blindPost",
    "blindFront",
    "cornerPost",
    "cornerHandles",
    "narrowMm",
    "cornerDoorW",
];

/// Builds option groups one after another, so later groups can depend on earlier answers.
pub struct Builder<'a> {
    config: &'a ProductConfig,
    pub groups: Vec<OptionGroup>,
}

impl<'a> Builder<'a> {
    pub fn new(config: &'a ProductConfig) -> Self {
        Self {
            config,
            groups: Vec::new(),
        }
    }

    /// Adds a group. `choices` are (value, label, reason-if-unavailable). The first available
    /// choice that equals `preferred` is the default; otherwise the first available one.
    pub fn group(
        &mut self,
        key: &str,
        label: &str,
        help: &str,
        preferred: &str,
        choices: Vec<(&str, &str, Option<String>)>,
    ) -> String {
        let choices: Vec<Choice> = choices
            .into_iter()
            .map(|(v, l, why)| Choice {
                value: v.into(),
                label: l.into(),
                available: why.is_none(),
                reason: why.unwrap_or_default(),
            })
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
                let to = choices
                    .iter()
                    .find(|x| x.value == default)
                    .map(|x| x.label.clone())
                    .unwrap_or_default();
                changed = format!(
                    "{} isn't possible here ({}), so {} is used.",
                    c.label,
                    lower_first(&c.reason),
                    to
                );
                default
            }
            None => default,
        };
        self.groups.push(OptionGroup {
            key: key.into(),
            label: label.into(),
            help: help.into(),
            value: value.clone(),
            choices,
            changed,
        });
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
        "mirror" | "mirrorCabinet" | "towelRail" | "radiator" | "accessory" | "bath" => {
            crate::bathroom::options(c)
        }
        _ => ProductOptions::default(),
    }
}

/// The resolved value of one option (the person's choice when it suits, else the default).
pub fn value(groups: &[OptionGroup], key: &str) -> String {
    groups
        .iter()
        .find(|g| g.key == key)
        .map(|g| g.value.clone())
        .unwrap_or_default()
}
