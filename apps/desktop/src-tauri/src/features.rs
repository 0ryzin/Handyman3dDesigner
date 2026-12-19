//! Product-specific features read from what the retailer says about a product (its name), so that
//! different toilets, basins and sinks are drawn differently: pan and cistern shape, seat, tap
//! holes, how a basin is fitted, what a sink is made of. A feature is only set when the product's
//! own name states it and the product's stored facts don't already say otherwise; anything not
//! stated is left at the plain default and nothing is invented.

use crate::products::ProductConfig;

fn has(n: &str, words: &[&str]) -> bool {
    words.iter().any(|w| n.contains(w))
}

fn set(c: &mut ProductConfig, k: &str, v: &str, said: &mut Vec<&'static str>, why: &'static str) {
    if !c.options.contains_key(k) {
        c.options.insert(k.into(), v.into());
        said.push(why);
    }
}

fn note(said: Vec<&'static str>, notes: &mut Vec<String>) {
    if !said.is_empty() {
        notes.push(format!("Drawn from the product's name: {}.", said.join(", ")));
    }
}

/// Toilet: pan shape, cistern, seat and flushing, from words such as "Square", "Round",
/// "Traditional", "Low Level", "Slim Seat", "Open Back", "Rimless".
pub fn toilet(c: &mut ProductConfig, name: &str, notes: &mut Vec<String>) {
    let n = name.to_lowercase();
    let mut said = Vec::new();
    if has(&n, &["square"]) {
        set(c, "shape", "square", &mut said, "square pan");
    } else if has(&n, &["round"]) {
        set(c, "shape", "round", &mut said, "round pan");
    } else if has(&n, &["d-shape", "d shape"]) {
        set(c, "shape", "d", &mut said, "D-shaped pan");
    }
    if has(&n, &["open back"]) {
        set(c, "pan", "open", &mut said, "open-back pan");
    } else if has(&n, &["fully back to wall", "comfort height close coupled", "closed back", "shrouded"]) {
        set(c, "pan", "shrouded", &mut said, "closed-back pan");
    }
    if c.style == "closeCoupled" {
        if has(&n, &["low level"]) {
            set(c, "cistern", "lowLevel", &mut said, "low-level cistern on a flush pipe");
        } else if has(&n, &["traditional", "victorian", "period"]) {
            set(c, "cistern", "traditional", &mut said, "traditional cistern with a lever");
        } else if c.options.get("shape").is_some_and(|s| s == "square") {
            set(c, "cistern", "square", &mut said, "square cistern");
        }
    }
    if has(&n, &["traditional", "victorian"]) {
        set(c, "look", "traditional", &mut said, "traditional pan");
    }
    if has(&n, &["slim seat", "slim san", "slim soft", "slim toilet seat", "thin seat"]) {
        set(c, "seat", "slim", &mut said, "slim seat");
    } else if has(&n, &["standard close", "standard seat"]) {
        set(c, "seat", "standard", &mut said, "standard seat");
    } else if has(&n, &["soft close", "soft-close"]) {
        set(c, "seat", "softClose", &mut said, "soft-close seat");
    }
    if has(&n, &["rimless", "vortex"]) {
        set(c, "rimless", "yes", &mut said, "rimless bowl");
    }
    if c.style == "wallHung" {
        notes.push("A wall-hung pan needs a concealed cistern frame and flush plate (sold separately); the flush plate is shown on the wall above it.".into());
    }
    note(said, notes);
}

/// Basin: how it's fitted (semi-recessed, a vanity top with the bowl built in), its shape
/// and its tap holes, from words such as "Semi Recessed", "Corner", "Vanity Basin",
/// "2 Tap Hole", "Oblong".
pub fn basin(c: &mut ProductConfig, name: &str, notes: &mut Vec<String>) {
    let n = name.to_lowercase();
    let mut said = Vec::new();
    match basin_fitting(name) {
        Some("semiRecessed") if c.style != "semiRecessed" => {
            c.style = "semiRecessed".into();
            said.push("semi-recessed (sits part-way into a unit)");
        }
        Some("vanityTop") if c.style == "countertop" || c.style.is_empty() => {
            c.style = "vanityTop".into();
            said.push("a vanity top with the bowl built in");
        }
        _ => {}
    }
    if has(&n, &["oblong", "rectangular", "square", "rect "]) {
        set(c, "shape", "rect", &mut said, "rectangular");
    } else if has(&n, &["oval"]) {
        set(c, "shape", "oval", &mut said, "oval");
    } else if has(&n, &["round"]) {
        set(c, "shape", "round", &mut said, "round");
        if c.basin.is_empty() || c.basin == "rect" {
            c.basin = "round".into();
        }
    } else if has(&n, &["d-shape", "d shape"]) {
        set(c, "shape", "d", &mut said, "D-shaped");
    }
    let holes = if has(&n, &["3 tap hole", "three tap hole", "3th"]) {
        Some("3")
    } else if has(&n, &["2 tap hole", "two tap hole", "2th"]) {
        Some("2")
    } else if has(&n, &["1 tap hole", "one tap hole", "single tap", "1th"]) {
        Some("1")
    } else if has(&n, &["no tap hole", "0 tap hole", "0th"]) {
        Some("0")
    } else {
        None
    };
    if let Some(h) = holes {
        set(c, "tapHoles", h, &mut said, match h {
            "3" => "three tap holes",
            "2" => "two tap holes",
            "0" => "no tap hole",
            _ => "one tap hole",
        });
        // A two-hole basin takes a pair of pillar taps; a three-hole one a three-piece mixer.
        if c.tap == "mixer" {
            match h {
                "2" => c.tap = "pillars".into(),
                "3" => c.tap = "threeHole".into(),
                "0" => c.tap = "none".into(),
                _ => {}
            }
        }
    }
    if has(&n, &["traditional", "victorian"]) {
        set(c, "look", "traditional", &mut said, "traditional rolled rim");
    }
    note(said, notes);
}

/// What a kitchen sink is made of and its colour, from its stated material and colour (and name):
/// steel (brushed, or a coloured PVD finish), ceramic, or composite/granite/quartz/resin.
pub fn sink_material(c: &mut ProductConfig, name: &str, colour: &str, material: &str, notes: &mut Vec<String>) {
    if c.options.contains_key("sinkMaterial") {
        return;
    }
    let all = format!("{name} {colour} {material}").to_lowercase();
    let tone = |t: &str| -> &'static str {
        if t.contains("black") || t.contains("anthracite") || t.contains("carbon") {
            "black"
        } else if t.contains("graphite") || t.contains("grey") || t.contains("gray") || t.contains("stone") || t.contains("concrete") {
            "grey"
        } else if t.contains("beige") || t.contains("sand") || t.contains("cream") || t.contains("champagne") {
            "beige"
        } else {
            "white"
        }
    };
    let m = if has(&all, &["ceramic", "fireclay"]) {
        format!("ceramic-{}", tone(&all))
    } else if has(&all, &["composite", "granite", "quartz", "resin", "tectonite", "fragranite", "silgranit"]) {
        format!("composite-{}", tone(&all))
    } else if has(&all, &["stainless", "steel", "inox"]) {
        if all.contains("gold") || all.contains("brass") {
            "steel-gold".into()
        } else if all.contains("copper") {
            "steel-copper".into()
        } else if all.contains("graphite") || all.contains("gunmetal") || all.contains("black") {
            "steel-graphite".into()
        } else {
            "steel".into()
        }
    } else {
        return;
    };
    c.options.insert("sinkMaterial".into(), m.clone());
    notes.push(format!(
        "Drawn in {} as the product states.",
        match m.as_str() {
            "steel" => "brushed stainless steel",
            "steel-gold" => "gold-coloured steel",
            "steel-copper" => "copper-coloured steel",
            "steel-graphite" => "graphite-coloured steel",
            s if s.starts_with("ceramic") => "glazed ceramic",
            _ => "composite (granite or quartz) of its colour",
        }
    ));
}

/// How a basin is fitted when its name says so: "semiRecessed" (part-way into a unit's top) or
/// "vanityTop" (a ceramic top for a unit with the bowl built in: "Vanity Basin", and IKEA's
/// ORRSJÖN, RUTSJÖN, BACKSJÖN and TVÄLLEN wash-basins, which are tops for its vanity units).
pub fn basin_fitting(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    if has(&n, &["semi recessed", "semi-recessed"]) {
        Some("semiRecessed")
    } else if n.contains("vanity basin") || (has(&n, &["orrsjön", "rutsjön", "backsjön", "tvällen"]) && !n.contains("countertop")) {
        Some("vanityTop")
    } else {
        None
    }
}

/// The material keys for a sink's deck and bowl.
pub fn sink_materials(c: &ProductConfig) -> (&'static str, &'static str) {
    match c.options.get("sinkMaterial").map(String::as_str).unwrap_or("steel") {
        "steel-gold" => ("metal.gold-steel", "metal.gold-steel"),
        "steel-copper" => ("metal.copper-steel", "metal.copper-steel"),
        "steel-graphite" => ("metal.graphite-steel", "metal.graphite-steel"),
        "ceramic-black" => ("sink.ceramic-black", "sink.ceramic-black"),
        "ceramic-grey" => ("sink.ceramic-grey", "sink.ceramic-grey"),
        s if s.starts_with("ceramic") => ("sanitary.white", "sanitary.bowl"),
        "composite-black" => ("sink.composite-black", "sink.composite-black"),
        "composite-grey" => ("sink.composite-grey", "sink.composite-grey"),
        "composite-beige" => ("sink.composite-beige", "sink.composite-beige"),
        "composite-white" => ("sink.composite-white", "sink.composite-white"),
        _ => ("metal.brushed-steel", "sink.bowl"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::defaults;

    fn cfg(kind: &str, style: &str) -> ProductConfig {
        let mut c = defaults().into_iter().find(|c| c.kind == kind).expect("kind");
        c.style = style.into();
        c
    }

    #[test]
    fn toilets_differ_by_what_their_names_say() {
        let mut notes = Vec::new();
        let mut a = cfg("toilet", "closeCoupled");
        toilet(&mut a, "Bayswater Fitzroy Traditional Low Level Comfort Height Toilet Pan, Cistern & Seat", &mut notes);
        assert_eq!(a.options.get("cistern").map(String::as_str), Some("lowLevel"));
        let mut b = cfg("toilet", "closeCoupled");
        toilet(&mut b, "GoodHome Teesta White Rimless Square Toilet set with Soft close seat", &mut notes);
        assert_eq!(b.options.get("shape").map(String::as_str), Some("square"));
        assert_eq!(b.options.get("cistern").map(String::as_str), Some("square"));
        assert_eq!(b.options.get("seat").map(String::as_str), Some("softClose"));
        let mut s = cfg("toilet", "closeCoupled");
        s.options.insert("shape".into(), "round".into());
        toilet(&mut s, "Something Square", &mut notes);
        assert_eq!(s.options.get("shape").map(String::as_str), Some("round"), "a stored fact wins over the name");
    }

    #[test]
    fn basins_get_their_fitting_and_tap_holes() {
        let mut notes = Vec::new();
        let mut a = cfg("basin", "wallHung");
        a.tap = "mixer".into();
        basin(&mut a, "Wickes Newport 1 Tap Hole Semi Recessed Ceramic Basin - 550mm", &mut notes);
        assert_eq!((a.style.as_str(), a.options.get("tapHoles").map(String::as_str)), ("semiRecessed", Some("1")));
        let mut b = cfg("basin", "pedestal");
        b.tap = "mixer".into();
        basin(&mut b, "Wickes Portland 2 Tap Hole Ceramic Bathroom Basin with Full Pedestal", &mut notes);
        assert_eq!(b.tap, "pillars");
        let mut v = cfg("basin", "countertop");
        v.width_mm = 823;
        v.height_mm = 64;
        basin(&mut v, "ORRSJÖN Wash-basin with water trap, white", &mut notes);
        assert_eq!(v.style, "vanityTop");
        let mut k = cfg("basin", "countertop");
        k.width_mm = 400;
        basin(&mut k, "VÄSTERSJÖN Countertop wash-basin w water trap, white", &mut notes);
        assert_eq!(k.style, "countertop");
    }

    #[test]
    fn sinks_are_drawn_in_their_material() {
        let mut notes = Vec::new();
        let mut a = cfg("sink", "inset");
        sink_material(&mut a, "KILSVIKEN Inset sink, 1 bowl, black quartz composite", "", "", &mut notes);
        assert_eq!(sink_materials(&a).0, "sink.composite-black");
        let mut b = cfg("sink", "inset");
        sink_material(&mut b, "Rangemaster Prism Gold Stainless steel 1 Bowl Kitchen sink", "", "Stainless steel", &mut notes);
        assert_eq!(sink_materials(&b).0, "metal.gold-steel");
        let mut c = cfg("sink", "inset");
        sink_material(&mut c, "Keddington 1.5 Bowl Reversible Inset Ceramic White Kitchen Sink", "White", "Ceramic", &mut notes);
        assert_eq!(sink_materials(&c).0, "sanitary.white");
    }
}
