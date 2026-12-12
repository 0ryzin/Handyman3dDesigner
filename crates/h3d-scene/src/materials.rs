//! Built-in material definitions for the finishes used in M1a.
//!
//! Colours are given as sRGB (as a decorator would describe them) and
//! converted to linear for rendering. Texture sets are not shipped in M1a:
//! `texture` stays `None` until licensed (CC0) textures are installed by the
//! asset script, and every renderer falls back to the base colour.

use crate::MaterialDef;

/// sRGB 0–255 → linear 0–1.
pub fn srgb_to_linear(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    })
}

struct Spec {
    key: &'static str,
    name: &'static str,
    srgb: [u8; 3],
    roughness: f32,
    metalness: f32,
    transmission: f32,
}

const LIBRARY: &[Spec] = &[
    Spec {
        key: "paint.warm-white",
        name: "Warm white emulsion",
        srgb: [243, 239, 230],
        roughness: 0.85,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "paint.ceiling-white",
        name: "Brilliant white ceiling paint",
        srgb: [248, 248, 246],
        roughness: 0.9,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "paint.sage-green",
        name: "Sage green emulsion",
        srgb: [86, 143, 114],
        roughness: 0.85,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "paint.navy",
        name: "Deep navy emulsion",
        srgb: [9, 15, 28],
        roughness: 0.85,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "plaster.unfinished",
        name: "Bare plaster",
        srgb: [214, 196, 178],
        roughness: 0.92,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "floor.oak-natural",
        name: "Natural oak flooring",
        srgb: [176, 132, 86],
        roughness: 0.55,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "floor.grey-vinyl",
        name: "Grey vinyl",
        srgb: [128, 128, 124],
        roughness: 0.6,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "tile.white-gloss",
        name: "White gloss tile",
        srgb: [245, 245, 243],
        roughness: 0.08,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "tile.grey-porcelain",
        name: "Grey porcelain tile",
        srgb: [150, 150, 148],
        roughness: 0.35,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "wood.white-painted",
        name: "White satin woodwork",
        srgb: [240, 240, 236],
        roughness: 0.4,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "wood.door-white",
        name: "White primed door",
        srgb: [242, 242, 238],
        roughness: 0.35,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "wood.window-board",
        name: "Window board",
        srgb: [238, 236, 230],
        roughness: 0.35,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "metal.brushed-steel",
        name: "Brushed steel",
        srgb: [200, 200, 205],
        roughness: 0.35,
        metalness: 1.0,
        transmission: 0.0,
    },
    Spec {
        key: "upvc.white",
        name: "White uPVC",
        srgb: [245, 245, 245],
        roughness: 0.3,
        metalness: 0.0,
        transmission: 0.0,
    },
    Spec {
        key: "glass.clear",
        name: "Clear glass",
        srgb: [255, 255, 255],
        roughness: 0.02,
        metalness: 0.0,
        transmission: 1.0,
    },
];

/// Looks up a material by finish key. Unknown keys return a neutral grey
/// with `missing = true` so the UI can flag it rather than fail.
pub fn material(key: &str) -> MaterialDef {
    match LIBRARY.iter().find(|s| s.key == key) {
        Some(s) => MaterialDef {
            key: s.key.into(),
            name: s.name.into(),
            base_color: srgb_to_linear(s.srgb),
            roughness: s.roughness,
            metalness: s.metalness,
            transmission: s.transmission,
            ior: if s.transmission > 0.0 { 1.5 } else { 1.45 },
            texture: None,
            texture_size_m: 1.0,
            missing: false,
        },
        None => MaterialDef {
            key: key.into(),
            name: format!("Unknown finish ({key})"),
            base_color: srgb_to_linear([128, 128, 128]),
            roughness: 0.8,
            metalness: 0.0,
            transmission: 0.0,
            ior: 1.45,
            texture: None,
            texture_size_m: 1.0,
            missing: true,
        },
    }
}

/// Keys of all built-in materials.
#[cfg(test)]
fn keys() -> impl Iterator<Item = &'static str> {
    LIBRARY.iter().map(|s| s.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_and_lookup() {
        assert_eq!(srgb_to_linear([0, 0, 0]), [0.0, 0.0, 0.0]);
        assert!((srgb_to_linear([255, 255, 255])[0] - 1.0).abs() < 1e-6);
        assert!((srgb_to_linear([128, 128, 128])[0] - 0.2158).abs() < 1e-3);
        let g = material("glass.clear");
        assert_eq!(g.transmission, 1.0);
        assert!(!g.missing);
        assert!(material("nope").missing);
        assert_eq!(keys().count(), LIBRARY.len());
    }
}
