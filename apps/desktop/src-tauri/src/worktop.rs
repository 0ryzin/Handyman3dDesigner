//! Worktops: what the chosen worktop is (its thickness, depth, front edge and material, from the
//! worktop product when one was chosen) and how two lengths of it are joined in a corner
//! ("Smart Corner Join").
//!
//! A fitter joins worktops in one of three ways, depending on the worktop:
//!
//! * **Mitre**: both lengths cut at 45° (or along the diagonal from the inside corner to the
//!   outside corner when their depths differ). Used for square-edged laminate, compact laminate,
//!   quartz, granite and solid-surface worktops, where the pattern can be matched across the cut.
//! * **Mason's mitre**: one length runs to the wall; the other butts against its front, with a
//!   short 45° cut at the front so the rounded (bullnose or post-formed) edge turns the corner.
//!   The usual join for laminate worktops with a rounded front edge.
//! * **Butt joint**: one length runs to the wall and the other butts squarely against its front.
//!   The usual join for solid wood (joined with worktop bolts and biscuits), and the only honest
//!   one when the two lengths are different worktops.
//!
//! A worktop product can state its join (`worktopJoin`); otherwise it follows from the edge and
//! material as above.

use crate::products::{bx, Part, ProductConfig, Shape, WORKTOP_D, WORKTOP_T};

/// The finish key of a real worktop product (its pattern is drawn from the product's own
/// description of its finish): `worktop.p.` and the retailer and product code.
pub fn product_key(retailer: &str, code: &str) -> String {
    let slug = |t: &str| {
        t.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase()
    };
    format!("worktop.p.{}-{}", slug(retailer), slug(code))
}

/// Radius of the rounded top front edge of a post-formed worktop.
pub const POSTFORM_R: f64 = 12.0;
/// The short 45° cut at the front of a mason's mitre (from the slab's front line).
pub const MASONS_CUT: f64 = 28.0;

fn opt_num(c: &ProductConfig, k: &str) -> Option<f64> {
    c.options.get(k).and_then(|v| v.trim().parse::<f64>().ok())
}

/// Worktop thickness (mm): the worktop product's own, else the standard 38 mm.
pub fn thickness(c: &ProductConfig) -> f64 {
    opt_num(c, "worktopT").map_or(WORKTOP_T, |t| t.clamp(10.0, 60.0))
}

/// Worktop depth from the wall (mm): the worktop product's own (600, 616, 620…), else 600.
pub fn depth(c: &ProductConfig) -> f64 {
    opt_num(c, "worktopD").map_or(WORKTOP_D, |d| d.clamp(560.0, 700.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// Square edge (a laminate edging strip, or a solid worktop's own sawn edge).
    Square,
    /// A full half-round front edge.
    Bullnose,
    /// Laminate wrapped round a rounded top edge to a vertical front.
    Postformed,
}

/// The front edge of the worktop. Worktops chosen before edges were recorded keep the rounded edge
/// they were drawn with.
pub fn edge(c: &ProductConfig) -> Edge {
    match c.options.get("worktopEdge").map(String::as_str) {
        Some("square") => Edge::Square,
        Some("postformed") => Edge::Postformed,
        _ => Edge::Bullnose,
    }
}

/// The worktop's finish key.
pub fn finish(c: &ProductConfig) -> &str {
    if c.worktop_finish.is_empty() {
        "worktop.oak"
    } else {
        c.worktop_finish.as_str()
    }
}

/// What the worktop is made of: "laminate", "compactLaminate", "solidWood", "quartz", "granite"
/// or "solidSurface". From the worktop product when known, else from the finish.
pub fn material(c: &ProductConfig) -> String {
    if let Some(m) = c.options.get("worktopMaterial").filter(|m| !m.is_empty()) {
        return m.clone();
    }
    let f = finish(c);
    if f.contains("quartz") {
        "quartz".into()
    } else if f.contains("granite") {
        "granite".into()
    } else if f == "worktop.oak" || f.contains("solid") {
        "solidWood".into()
    } else {
        "laminate".into()
    }
}

/// Worktops strong enough to take an undermount or flush sink (cut and sealed).
pub fn takes_undermount(c: &ProductConfig) -> bool {
    matches!(
        material(c).as_str(),
        "solidWood" | "quartz" | "granite" | "solidSurface" | "compactLaminate"
    )
}

/// How far the flat slab reaches from the wall: the front edge part takes over in front of it.
pub fn slab_front(c: &ProductConfig) -> f64 {
    let (d, t) = (depth(c), thickness(c));
    match edge(c) {
        Edge::Square => d,
        Edge::Bullnose => d - t / 2.0,
        Edge::Postformed => d - POSTFORM_R,
    }
}

/// The front edge of a straight length from `x0` to `x1`, on a carcass whose top is at `top`.
pub fn edge_parts(c: &ProductConfig, x0: f64, x1: f64, top: f64) -> Vec<Part> {
    let (d, t, m) = (depth(c), thickness(c), finish(c));
    match edge(c) {
        Edge::Square => Vec::new(),
        Edge::Bullnose => vec![Part {
            name: "worktop-edge".into(),
            material: m.into(),
            shape: Shape::Tube {
                from: [x0, top + t / 2.0, d - t / 2.0],
                to: [x1, top + t / 2.0, d - t / 2.0],
                radius: t / 2.0,
            },
        }],
        Edge::Postformed => {
            let r = POSTFORM_R;
            vec![
                // The rounded top edge, then the straight front below it.
                Part {
                    name: "worktop-edge".into(),
                    material: m.into(),
                    shape: Shape::Tube {
                        from: [x0, top + t - r, d - r],
                        to: [x1, top + t - r, d - r],
                        radius: r,
                    },
                },
                bx(
                    "worktop-edge-face",
                    m,
                    [x0, top, d - r],
                    [x1, top + t - r, d],
                ),
            ]
        }
    }
}

/// Is this part one of the worktop's front-edge parts?
pub fn is_edge(p: &Part) -> bool {
    p.name.starts_with("worktop-edge")
}

/// The centre line (z from the wall) of a front-edge part.
pub fn edge_line(p: &Part) -> Option<f64> {
    match &p.shape {
        Shape::Tube { from, .. } => Some(from[2]),
        Shape::Box { min, max } | Shape::RoundedBox { min, max, .. } => {
            Some((min[2] + max[2]) / 2.0)
        }
        _ => None,
    }
}

/// A straight worktop over `[0, w]`, optionally with a hole [x0, x1, z0, z1] for a sink.
pub fn straight(out: &mut Vec<Part>, c: &ProductConfig, w: f64, top: f64, cut: Option<[f64; 4]>) {
    if !c.worktop {
        return;
    }
    let m = finish(c);
    // Square-cut ends so the worktops of units standing side by side meet without a groove and
    // read as one length.
    let (y0, y1, d) = (top, top + thickness(c), slab_front(c));
    match cut {
        None => out.push(bx("worktop", m, [0.0, y0, 0.0], [w, y1, d])),
        Some([x0, x1, z0, z1]) => {
            // The pieces round the hole (a hole reaching an end of the unit leaves no piece there).
            let (a, b) = (x0.max(0.0), x1.min(w));
            if a > 0.5 {
                out.push(bx("worktop", m, [0.0, y0, 0.0], [a, y1, d]));
            }
            if b < w - 0.5 {
                out.push(bx("worktop-r", m, [b, y0, 0.0], [w, y1, d]));
            }
            if z0 > 0.5 {
                out.push(bx("worktop-back", m, [a, y0, 0.0], [b, y1, z0]));
            }
            if z1 < d - 0.5 {
                out.push(bx("worktop-front", m, [a, y0, z1], [b, y1, d]));
            }
        }
    }
    out.extend(edge_parts(c, 0.0, w, top));
}

// ---------------------------------------------------------------------------------------------
// Corner joins

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join {
    Mitre,
    Masons,
    Butt,
}

impl Join {
    pub fn name(self) -> &'static str {
        match self {
            Join::Mitre => "mitred corner",
            Join::Masons => "mason's mitre",
            Join::Butt => "butt joint",
        }
    }
}

fn stated_join(c: &ProductConfig) -> Option<Join> {
    match c.options.get("worktopJoin").map(String::as_str) {
        Some("mitre") => Some(Join::Mitre),
        Some("masons") => Some(Join::Masons),
        Some("butt") => Some(Join::Butt),
        _ => None,
    }
}

/// How the worktop of `a` (running into the corner) and of `b` (butting against it) are joined,
/// and why, in plain words.
pub fn join_for(a: &ProductConfig, b: &ProductConfig) -> (Join, String) {
    if finish(a) != finish(b) || (thickness(a) - thickness(b)).abs() > 0.5 || edge(a) != edge(b) {
        return (Join::Butt, "the two lengths are different worktops, so they are butt-jointed (a joining strip covers the joint)".into());
    }
    if let Some(j) = stated_join(a).or_else(|| stated_join(b)) {
        // A mitre needs a square edge; a mason's mitre needs a rounded one.
        let fits = match j {
            Join::Mitre => edge(a) == Edge::Square,
            Join::Masons => edge(a) != Edge::Square,
            Join::Butt => true,
        };
        if fits {
            return (j, "as chosen for this worktop".into());
        }
    }
    let m = material(a);
    match (m.as_str(), edge(a)) {
        ("solidWood", _) => (
            Join::Butt,
            "solid wood worktops are butt-jointed with worktop bolts".into(),
        ),
        (_, Edge::Square) => (
            Join::Mitre,
            "square-edged worktops are mitred so the pattern turns the corner".into(),
        ),
        _ => (
            Join::Masons,
            "worktops with a rounded front edge are joined with a mason's mitre".into(),
        ),
    }
}

/// The part of a convex polygon on the same side of the line `p`→`q` as `keep`.
pub fn clip(poly: &[[f64; 2]], p: [f64; 2], q: [f64; 2], keep: [f64; 2]) -> Vec<[f64; 2]> {
    let side = |a: [f64; 2]| (q[0] - p[0]) * (a[1] - p[1]) - (q[1] - p[1]) * (a[0] - p[0]);
    let s = side(keep).signum();
    let inside = |a: [f64; 2]| side(a) * s >= -1e-9;
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ia, ib) = (inside(a), inside(b));
        if ia {
            out.push(a);
        }
        if ia != ib {
            let (sa, sb) = (side(a), side(b));
            let t = sa / (sa - sb);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    // Drop repeated points.
    out.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    if out.len() > 1
        && (out[0][0] - out[out.len() - 1][0]).abs() < 1e-6
        && (out[0][1] - out[out.len() - 1][1]).abs() < 1e-6
    {
        out.pop();
    }
    out
}

/// Plan area of a polygon (positive).
pub fn area(poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1])
        .sum::<f64>()
        .abs()
        / 2.0
}

/// A worktop slab part's plan outline and heights (boxes and prisms).
pub fn outline(p: &Part) -> Option<(Vec<[f64; 2]>, f64, f64)> {
    match &p.shape {
        Shape::Box { min, max } => Some((
            vec![
                [min[0], min[2]],
                [max[0], min[2]],
                [max[0], max[2]],
                [min[0], max[2]],
            ],
            min[1],
            max[1],
        )),
        Shape::Extrude {
            outline, y0, y1, ..
        } => Some((outline.clone(), *y0, *y1)),
        _ => None,
    }
}

/// A slab piece with this plan outline (none when nothing is left of it).
pub fn piece(name: &str, material: &str, outline: Vec<[f64; 2]>, y0: f64, y1: f64) -> Option<Part> {
    (outline.len() >= 3 && area(&outline) > 1.0).then(|| Part {
        name: name.into(),
        material: material.into(),
        shape: Shape::Extrude {
            outline,
            y0,
            y1,
            taper: 1.0,
        },
    })
}

/// The joint line on the worktop's surface along a path in plan, a hairline 1 mm wide.
pub fn seam(path: &[[f64; 2]], top: f64) -> Vec<Part> {
    let mut out = Vec::new();
    for (i, w) in path.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        if l < 1.0 {
            continue;
        }
        let n = [-(b[1] - a[1]) / l * 0.5, (b[0] - a[0]) / l * 0.5];
        let quad = vec![
            [a[0] + n[0], a[1] + n[1]],
            [b[0] + n[0], b[1] + n[1]],
            [b[0] - n[0], b[1] - n[1]],
            [a[0] - n[0], a[1] - n[1]],
        ];
        out.push(Part {
            name: if i == 0 {
                "worktop-joint".into()
            } else {
                format!("worktop-joint-{i}")
            },
            material: "shadow.gap".into(),
            shape: Shape::Extrude {
                outline: quad,
                y0: top,
                y1: top + 0.25,
                taper: 1.0,
            },
        });
    }
    out
}

/// The worktop of an L-shaped corner unit (frame: the back length along x from the side wall at
/// x = 0, the side length along z), `s` along each wall, on a carcass whose top is at `top`.
pub fn l_corner(out: &mut Vec<Part>, c: &ProductConfig, s: f64, top: f64) {
    let m = finish(c);
    let (t, f) = (thickness(c), slab_front(c));
    let (y0, y1) = (top, top + t);
    // Inside corner of the slabs (f, f); outside corner at the walls (0, 0).
    let (join, _) = join_for(c, c);
    let (a, b, joint): (Vec<Vec<[f64; 2]>>, Vec<[f64; 2]>, Vec<[f64; 2]>) = match join {
        Join::Mitre => (
            vec![vec![[0.0, 0.0], [s, 0.0], [s, f], [f, f]]],
            vec![[0.0, 0.0], [f, f], [f, s], [0.0, s]],
            vec![[f, f], [0.0, 0.0]],
        ),
        Join::Masons => {
            let p = MASONS_CUT;
            (
                vec![
                    vec![[0.0, 0.0], [s, 0.0], [s, f - p], [0.0, f - p]],
                    vec![[f - p, f - p], [s, f - p], [s, f], [f, f]],
                ],
                vec![[0.0, f - p], [f - p, f - p], [f, f], [f, s], [0.0, s]],
                vec![[0.0, f - p], [f - p, f - p], [f, f]],
            )
        }
        Join::Butt => (
            vec![vec![[0.0, 0.0], [s, 0.0], [s, f], [0.0, f]]],
            vec![[0.0, f], [f, f], [f, s], [0.0, s]],
            vec![[0.0, f], [f, f]],
        ),
    };
    for (i, o) in a.into_iter().enumerate() {
        out.extend(piece(
            if i == 0 { "worktop" } else { "worktop-front" },
            m,
            o,
            y0,
            y1,
        ));
    }
    out.extend(piece("worktop-b", m, b, y0, y1));
    // Front edges: along the back length from the end to the inside corner, and down the side
    // length; they meet in a mitre at the corner.
    for p in edge_parts(c, 0.0, s, top) {
        let z = edge_line(&p).unwrap_or(f);
        let mut p = p;
        let start = z;
        if let Shape::Tube { from, .. } = &mut p.shape {
            from[0] = start;
        } else if let Shape::Box { min, .. } = &mut p.shape {
            min[0] = start;
        }
        out.push(p.clone());
        // The same part turned to run along the side length.
        let mut q = p;
        q.name = format!("{}-b", q.name);
        match &mut q.shape {
            Shape::Tube { from, to, .. } => {
                let (fa, ta) = (*from, *to);
                *from = [fa[2], fa[1], fa[0]];
                *to = [ta[2], ta[1], s];
            }
            Shape::Box { min, max } => {
                let (mn, mx) = (*min, *max);
                *min = [mn[2], mn[1], mn[0]];
                *max = [mx[2], mx[1], s];
            }
            _ => {}
        }
        out.push(q);
    }
    out.extend(seam(&joint, y1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::products::defaults;

    fn base() -> ProductConfig {
        defaults()
            .into_iter()
            .find(|c| c.kind == "baseCabinet")
            .expect("base")
    }

    #[test]
    fn the_join_follows_the_worktop() {
        let mut c = base();
        // The default solid oak: butt joint.
        assert_eq!(join_for(&c, &c).0, Join::Butt);
        // Square-edged laminate: mitre. Post-formed laminate: mason's mitre.
        c.worktop_finish = "worktop.p.test".into();
        c.options
            .insert("worktopMaterial".into(), "laminate".into());
        c.options.insert("worktopEdge".into(), "square".into());
        assert_eq!(join_for(&c, &c).0, Join::Mitre);
        c.options.insert("worktopEdge".into(), "postformed".into());
        assert_eq!(join_for(&c, &c).0, Join::Masons);
        // Two different worktops: butt joint, whatever was chosen.
        let mut d = c.clone();
        d.worktop_finish = "worktop.p.other".into();
        d.options.insert("worktopJoin".into(), "mitre".into());
        assert_eq!(join_for(&c, &d).0, Join::Butt);
        // A mitre can't be chosen for a rounded edge (it would leave a step in the profile).
        c.options.insert("worktopJoin".into(), "mitre".into());
        assert_eq!(join_for(&c, &c).0, Join::Masons);
    }

    #[test]
    fn clipping_keeps_the_chosen_side() {
        let sq = vec![[0.0, 0.0], [600.0, 0.0], [600.0, 600.0], [0.0, 600.0]];
        let half = clip(&sq, [0.0, 0.0], [600.0, 600.0], [600.0, 0.0]);
        assert!((area(&half) - 180_000.0).abs() < 1e-6);
        assert_eq!(
            clip(&sq, [-10.0, 0.0], [-10.0, 600.0], [300.0, 300.0]).len(),
            4
        );
    }

    #[test]
    fn an_l_corner_worktop_covers_its_square_once() {
        for (edge, mat) in [
            ("square", "laminate"),
            ("postformed", "laminate"),
            ("square", "solidWood"),
        ] {
            let mut c = base();
            c.worktop_finish = "worktop.p.test".into();
            c.options.insert("worktopEdge".into(), edge.into());
            c.options.insert("worktopMaterial".into(), mat.into());
            let mut out = Vec::new();
            l_corner(&mut out, &c, 1000.0, 870.0);
            let slabs: Vec<Vec<[f64; 2]>> = out
                .iter()
                .filter(|p| {
                    p.name.starts_with("worktop") && !is_edge(p) && !p.name.contains("joint")
                })
                .filter_map(|p| outline(p).map(|o| o.0))
                .collect();
            let f = slab_front(&c);
            // The L of slab: two lengths `f` deep, overlapping in the f × f corner square.
            let want = 2.0 * 1000.0 * f - f * f;
            let got: f64 = slabs.iter().map(|s| area(s)).sum();
            assert!(
                (got - want).abs() < 1.0,
                "{edge}/{mat}: slab area {got} (want {want})"
            );
            assert!(out.iter().any(|p| p.name == "worktop-joint"));
        }
    }
}
