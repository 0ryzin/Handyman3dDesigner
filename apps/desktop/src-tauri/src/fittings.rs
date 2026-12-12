//! Taps, wastes and small fittings shared by kitchen and bathroom products.
//!
//! These are generic fittings drawn to typical UK sizes (a monobloc basin mixer about 150 mm tall,
//! a swan-neck kitchen mixer about 330 mm tall with a 200 mm reach). They stand in for whatever tap
//! the customer chooses; they are not models of any particular manufacturer's tap.

use crate::products::{rbx, Part, Shape};

fn lathe(name: String, m: &str, x: f64, z: f64, profile: Vec<(f64, f64)>) -> Part {
    Part { name, material: m.into(), shape: Shape::Lathe { centre: [x, z], profile } }
}

fn sweep(name: String, m: &str, path: Vec<[f64; 3]>, radius: f64) -> Part {
    Part { name, material: m.into(), shape: Shape::Sweep { path, radius, closed: false } }
}

/// Points along a quarter or half circle in the upright plane through `x`: centre (y, z), from
/// angle `a0` to `a1` (radians, 0 = towards +z, π/2 = up).
fn arc(x: f64, cy: f64, cz: f64, r: f64, a0: f64, a1: f64, steps: usize) -> Vec<[f64; 3]> {
    (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            [x, cy + r * a.sin(), cz + r * a.cos()]
        })
        .collect()
}

/// The round escutcheon a tap stands on: a 3 mm edge and a soft chamfer up to the body.
fn escutcheon(r: f64, body: f64, y: f64) -> Vec<(f64, f64)> {
    vec![(0.0, y), (r, y), (r, y), (r, y + 3.0), (r - 1.0, y + 5.5), (body + 2.0, y + 8.0), (body, y + 9.0)]
}

/// An aerator (outlet) pointing down at (x, z), its face at `y`.
fn aerator(out: &mut Vec<Part>, name: &str, m: &str, x: f64, y: f64, z: f64, r: f64) {
    out.push(lathe(format!("{name}-outlet"), m, x, z, vec![(r - 1.5, y), (r, y + 1.5), (r, y + 16.0), (r - 1.0, y + 22.0)]));
    out.push(lathe(format!("{name}-aerator"), "metal.black", x, z, vec![(0.0, y - 0.3), (r - 2.0, y - 0.3), (r - 2.0, y + 1.0)]));
}

/// A single-lever monobloc basin mixer standing at (x, y) on a surface, `z` from the back, with
/// its spout reaching `reach` mm forward.
pub fn basin_mixer(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, reach: f64) {
    let m = "metal.chrome";
    let (r, h) = (19.0, 150.0);
    let mut body = escutcheon(26.0, r, y);
    body.extend([(r, y + h - 8.0), (r - 0.6, y + h - 3.0), (r - 3.0, y + h - 0.4), (0.0, y + h)]);
    out.push(lathe(format!("{name}-body"), m, x, z, body));
    // A round spout from high on the body, curving down at its end to the outlet.
    let sy = y + h - 30.0;
    let mut path = vec![[x, sy, z], [x, sy, z + reach * 0.5]];
    path.extend(arc(x, sy - 14.0, z + reach - 14.0, 14.0, std::f64::consts::FRAC_PI_2, 0.0, 6));
    out.push(sweep(format!("{name}-spout"), m, path, 9.0));
    aerator(out, name, m, x, sy - 36.0, z + reach, 9.5);
    // The lever on top: a short hub and a flat paddle reaching back.
    out.push(lathe(format!("{name}-hub"), m, x, z, vec![(r - 1.0, y + h - 1.0), (r - 2.0, y + h + 10.0), (r - 4.0, y + h + 13.0), (0.0, y + h + 13.5)]));
    out.push(rbx(&format!("{name}-lever"), m, [x - 6.5, y + h + 9.0, z - 78.0], [x + 6.5, y + h + 17.0, z + 6.0], 3.5));
}

/// A swan-neck single-lever kitchen mixer standing at (x, y), spout reaching `reach` forward.
pub fn kitchen_mixer(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, reach: f64) {
    let m = "metal.chrome";
    let r = 23.0;
    let mut body = escutcheon(30.0, r, y);
    body.extend([(r, y + 160.0), (r - 1.0, y + 166.0), (13.0, y + 175.0), (12.0, y + 182.0)]);
    out.push(lathe(format!("{name}-body"), m, x, z, body));
    // The neck: straight up, over in a half circle, and down to the outlet.
    let top = y + 330.0;
    let half = reach / 2.0;
    let mut path = vec![[x, y + 178.0, z], [x, top - half, z]];
    // From the back of the circle (angle π) over the top to the front (angle 0).
    path.extend(arc(x, top - half, z + half, half, std::f64::consts::PI, 0.0, 18).into_iter().skip(1));
    path.push([x, top - half - 40.0, z + reach]);
    out.push(sweep(format!("{name}-neck"), m, path, 11.5));
    aerator(out, name, m, x, top - half - 62.0, z + reach, 12.0);
    // The side lever: a hub on the right of the body and a paddle angled slightly up.
    out.push(Part { name: format!("{name}-hub"), material: m.into(), shape: Shape::Tube { from: [x + r - 3.0, y + 120.0, z], to: [x + r + 14.0, y + 120.0, z], radius: 11.0 } });
    out.push(sweep(format!("{name}-lever"), m, vec![[x + r + 12.0, y + 120.0, z], [x + r + 40.0, y + 126.0, z], [x + r + 70.0, y + 134.0, z]], 5.0));
}

/// Hot and cold lever pillar taps either side of `x`, `gap` apart.
pub fn pillar_taps(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, gap: f64) {
    let m = "metal.chrome";
    for (k, dx) in [("h", -gap / 2.0), ("c", gap / 2.0)] {
        let px = x + dx;
        let mut body = escutcheon(24.0, 15.0, y);
        body.extend([(14.0, y + 80.0), (16.0, y + 84.0), (16.0, y + 96.0), (14.0, y + 100.0), (0.0, y + 101.0)]);
        out.push(lathe(format!("{name}-{k}-body"), m, px, z, body));
        let mut path = vec![[px, y + 66.0, z]];
        path.extend(arc(px, y + 46.0, z + 20.0, 20.0, std::f64::consts::FRAC_PI_2, 0.0, 6).into_iter().skip(1).map(|p| [p[0], p[1], p[2] + 16.0]));
        out.push(sweep(format!("{name}-{k}-spout"), m, path, 7.0));
        aerator(out, &format!("{name}-{k}"), m, px, y + 38.0, z + 56.0, 7.0);
        // Lever heads point outwards, as fitted.
        let dir = if dx < 0.0 { -1.0 } else { 1.0 };
        out.push(rbx(&format!("{name}-{k}-lever"), m, [px.min(px + dir * 62.0), y + 92.0, z - 6.0], [px.max(px + dir * 62.0), y + 99.0, z + 6.0], 3.0));
    }
}

/// A chrome click-clack waste in a bowl's floor at (x, y, z): a domed cap in a flanged ring.
pub fn waste(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, r: f64) {
    out.push(lathe(format!("{name}-ring"), "metal.chrome", x, z, vec![(r * 0.72, y + 0.4), (r, y + 0.4), (r, y + 1.5), (r * 0.9, y + 2.4), (r * 0.72, y + 2.4)]));
    out.push(lathe(format!("{name}-cap"), "metal.chrome", x, z, vec![(r * 0.68, y + 1.6), (r * 0.66, y + 4.0), (r * 0.45, y + 5.6), (0.0, y + 6.2)]));
}

/// An overflow outlet on a bowl's back wall: a small round chrome trim round a dark hole, facing +z.
pub fn overflow(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64) {
    out.push(Part { name: format!("{name}-overflow-trim"), material: "metal.chrome".into(), shape: Shape::Tube { from: [x, y, z - 1.0], to: [x, y, z + 1.6], radius: 13.0 } });
    out.push(Part { name: format!("{name}-overflow"), material: "shadow.gap".into(), shape: Shape::Tube { from: [x, y, z + 1.6], to: [x, y, z + 1.9], radius: 8.5 } });
}
