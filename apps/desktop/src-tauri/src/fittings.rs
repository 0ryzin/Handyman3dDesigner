//! Taps, wastes and small fittings shared by kitchen and bathroom products.
//!
//! These are generic fittings drawn to typical UK sizes (a monobloc basin mixer about 150 mm tall,
//! a swan-neck kitchen mixer about 330 mm tall with a 200 mm reach). They stand in for whatever tap
//! the customer chooses; they are not models of any particular manufacturer's tap.

use crate::products::{rbx, Part, Shape};

fn lathe(name: String, m: &str, x: f64, z: f64, profile: Vec<(f64, f64)>) -> Part {
    Part {
        name,
        material: m.into(),
        shape: Shape::Lathe {
            centre: [x, z],
            profile,
        },
    }
}

fn sweep(name: String, m: &str, path: Vec<[f64; 3]>, radius: f64) -> Part {
    Part {
        name,
        material: m.into(),
        shape: Shape::Sweep {
            path,
            radius,
            closed: false,
        },
    }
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
    vec![
        (0.0, y),
        (r, y),
        (r, y),
        (r, y + 3.0),
        (r - 1.0, y + 5.5),
        (body + 2.0, y + 8.0),
        (body, y + 9.0),
    ]
}

/// An aerator (outlet) pointing down at (x, z), its face at `y`.
fn aerator(out: &mut Vec<Part>, name: &str, m: &str, x: f64, y: f64, z: f64, r: f64) {
    out.push(lathe(
        format!("{name}-outlet"),
        m,
        x,
        z,
        vec![
            (r - 1.5, y),
            (r, y + 1.5),
            (r, y + 16.0),
            (r - 1.0, y + 22.0),
        ],
    ));
    out.push(lathe(
        format!("{name}-aerator"),
        "metal.black",
        x,
        z,
        vec![(0.0, y - 0.3), (r - 2.0, y - 0.3), (r - 2.0, y + 1.0)],
    ));
}

/// A single-lever monobloc basin mixer standing at (x, y) on a surface, `z` from the back, with
/// its spout reaching `reach` mm forward.
pub fn basin_mixer(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, reach: f64) {
    let m = "metal.chrome";
    let (r, h) = (19.0, 150.0);
    let mut body = escutcheon(26.0, r, y);
    body.extend([
        (r, y + h - 8.0),
        (r - 0.6, y + h - 3.0),
        (r - 3.0, y + h - 0.4),
        (0.0, y + h),
    ]);
    out.push(lathe(format!("{name}-body"), m, x, z, body));
    // A round spout from high on the body, curving down at its end to the outlet.
    let sy = y + h - 30.0;
    let mut path = vec![[x, sy, z], [x, sy, z + reach * 0.5]];
    path.extend(arc(
        x,
        sy - 14.0,
        z + reach - 14.0,
        14.0,
        std::f64::consts::FRAC_PI_2,
        0.0,
        6,
    ));
    out.push(sweep(format!("{name}-spout"), m, path, 9.0));
    aerator(out, name, m, x, sy - 36.0, z + reach, 9.5);
    // The lever on top: a short hub and a flat paddle reaching back.
    out.push(lathe(
        format!("{name}-hub"),
        m,
        x,
        z,
        vec![
            (r - 1.0, y + h - 1.0),
            (r - 2.0, y + h + 10.0),
            (r - 4.0, y + h + 13.0),
            (0.0, y + h + 13.5),
        ],
    ));
    out.push(rbx(
        &format!("{name}-lever"),
        m,
        [x - 6.5, y + h + 9.0, z - 78.0],
        [x + 6.5, y + h + 17.0, z + 6.0],
        3.5,
    ));
}

/// A swan-neck single-lever kitchen mixer standing at (x, y), spout reaching `reach` forward.
pub fn kitchen_mixer(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, reach: f64) {
    let m = "metal.chrome";
    let r = 23.0;
    let mut body = escutcheon(30.0, r, y);
    body.extend([
        (r, y + 160.0),
        (r - 1.0, y + 166.0),
        (13.0, y + 175.0),
        (12.0, y + 182.0),
    ]);
    out.push(lathe(format!("{name}-body"), m, x, z, body));
    // The neck: straight up, over in a half circle, and down to the outlet.
    let top = y + 330.0;
    let half = reach / 2.0;
    let mut path = vec![[x, y + 178.0, z], [x, top - half, z]];
    // From the back of the circle (angle π) over the top to the front (angle 0).
    path.extend(
        arc(x, top - half, z + half, half, std::f64::consts::PI, 0.0, 18)
            .into_iter()
            .skip(1),
    );
    path.push([x, top - half - 40.0, z + reach]);
    out.push(sweep(format!("{name}-neck"), m, path, 11.5));
    aerator(out, name, m, x, top - half - 62.0, z + reach, 12.0);
    // The side lever: a hub on the right of the body and a paddle angled slightly up.
    out.push(Part {
        name: format!("{name}-hub"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x + r - 3.0, y + 120.0, z],
            to: [x + r + 14.0, y + 120.0, z],
            radius: 11.0,
        },
    });
    out.push(sweep(
        format!("{name}-lever"),
        m,
        vec![
            [x + r + 12.0, y + 120.0, z],
            [x + r + 40.0, y + 126.0, z],
            [x + r + 70.0, y + 134.0, z],
        ],
        5.0,
    ));
}

/// Hot and cold lever pillar taps either side of `x`, `gap` apart.
pub fn pillar_taps(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, gap: f64) {
    let m = "metal.chrome";
    for (k, dx) in [("h", -gap / 2.0), ("c", gap / 2.0)] {
        let px = x + dx;
        let mut body = escutcheon(24.0, 15.0, y);
        body.extend([
            (14.0, y + 80.0),
            (16.0, y + 84.0),
            (16.0, y + 96.0),
            (14.0, y + 100.0),
            (0.0, y + 101.0),
        ]);
        out.push(lathe(format!("{name}-{k}-body"), m, px, z, body));
        let mut path = vec![[px, y + 66.0, z]];
        path.extend(
            arc(
                px,
                y + 46.0,
                z + 20.0,
                20.0,
                std::f64::consts::FRAC_PI_2,
                0.0,
                6,
            )
            .into_iter()
            .skip(1)
            .map(|p| [p[0], p[1], p[2] + 16.0]),
        );
        out.push(sweep(format!("{name}-{k}-spout"), m, path, 7.0));
        aerator(out, &format!("{name}-{k}"), m, px, y + 38.0, z + 56.0, 7.0);
        // Lever heads point outwards, as fitted.
        let dir = if dx < 0.0 { -1.0 } else { 1.0 };
        out.push(rbx(
            &format!("{name}-{k}-lever"),
            m,
            [px.min(px + dir * 62.0), y + 92.0, z - 6.0],
            [px.max(px + dir * 62.0), y + 99.0, z + 6.0],
            3.0,
        ));
    }
}

/// A chrome click-clack waste in a bowl's floor at (x, y, z): a domed cap in a flanged ring.
pub fn waste(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64, r: f64) {
    out.push(lathe(
        format!("{name}-ring"),
        "metal.chrome",
        x,
        z,
        vec![
            (r * 0.72, y + 0.4),
            (r, y + 0.4),
            (r, y + 1.5),
            (r * 0.9, y + 2.4),
            (r * 0.72, y + 2.4),
        ],
    ));
    out.push(lathe(
        format!("{name}-cap"),
        "metal.chrome",
        x,
        z,
        vec![
            (r * 0.68, y + 1.6),
            (r * 0.66, y + 4.0),
            (r * 0.45, y + 5.6),
            (0.0, y + 6.2),
        ],
    ));
}

/// An overflow outlet on a bowl's back wall: a small round chrome trim round a dark hole, facing +z.
pub fn overflow(out: &mut Vec<Part>, name: &str, x: f64, y: f64, z: f64) {
    out.push(Part {
        name: format!("{name}-overflow-trim"),
        material: "metal.chrome".into(),
        shape: Shape::Tube {
            from: [x, y, z - 1.0],
            to: [x, y, z + 1.6],
            radius: 13.0,
        },
    });
    out.push(Part {
        name: format!("{name}-overflow"),
        material: "shadow.gap".into(),
        shape: Shape::Tube {
            from: [x, y, z + 1.6],
            to: [x, y, z + 1.9],
            radius: 8.5,
        },
    });
}

/// Points along an arc in the upright plane through `z`: centre (x, y), from angle `a0` to `a1`
/// (radians, 0 = towards +x, π/2 = up).
fn arc_x(z: f64, cx: f64, cy: f64, r: f64, a0: f64, a1: f64, steps: usize) -> Vec<[f64; 3]> {
    (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            [cx + r * a.cos(), cy + r * a.sin(), z]
        })
        .collect()
}

/// A shower handset: a round head on a slim handle, the handle's foot at `foot`, leaning towards
/// `dir` (unit, in the x–z plane) as it rises, the face looking down and outwards.
pub fn handset(out: &mut Vec<Part>, name: &str, m: &str, foot: [f64; 3], dir: [f64; 2]) {
    let top = [
        foot[0] + dir[0] * 40.0,
        foot[1] + 200.0,
        foot[2] + dir[1] * 40.0,
    ];
    out.push(sweep(
        format!("{name}-handle"),
        m,
        vec![
            foot,
            [
                foot[0] + dir[0] * 10.0,
                foot[1] + 100.0,
                foot[2] + dir[1] * 10.0,
            ],
            top,
        ],
        13.0,
    ));
    // The head: a short drum tilted forward, with a dark spray face.
    let face = [top[0] + dir[0] * 34.0, top[1] + 8.0, top[2] + dir[1] * 34.0];
    out.push(Part {
        name: format!("{name}-head"),
        material: m.into(),
        shape: Shape::Tube {
            from: top,
            to: face,
            radius: 50.0,
        },
    });
    let f2 = [face[0] + dir[0] * 0.8, face[1], face[2] + dir[1] * 0.8];
    out.push(Part {
        name: format!("{name}-face"),
        material: "shadow.gap".into(),
        shape: Shape::Tube {
            from: face,
            to: f2,
            radius: 44.0,
        },
    });
}

/// A shower hose hanging in a loop from `a` to `b`, sagging `sag` mm below the lower end.
pub fn hose(out: &mut Vec<Part>, name: &str, m: &str, a: [f64; 3], b: [f64; 3], sag: f64) {
    let mid = [
        (a[0] + b[0]) / 2.0,
        a[1].min(b[1]) - sag,
        (a[2] + b[2]) / 2.0 + 40.0,
    ];
    let path: Vec<[f64; 3]> = (0..=20)
        .map(|i| {
            let t = i as f64 / 20.0;
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            [
                p * a[0] + q * mid[0] + r * b[0],
                p * a[1] + q * mid[1] + r * b[1],
                p * a[2] + q * mid[2] + r * b[2],
            ]
        })
        .collect();
    out.push(sweep(name.to_string(), m, path, 7.0));
}

/// An exposed thermostatic bar mixer on a wall (the wall at z = 0, the room towards +z), centred
/// at `x` and `y`: a 300 mm bar on two S-union legs with a temperature control at one end and a
/// flow control at the other, the outlet underneath (`top_outlet`: on top, for a rigid riser).
/// Returns the outlet's position.
pub fn thermostatic_bar(
    out: &mut Vec<Part>,
    name: &str,
    m: &str,
    x: f64,
    y: f64,
    top_outlet: bool,
) -> [f64; 3] {
    let z = 68.0;
    out.push(Part {
        name: format!("{name}-bar"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x - 150.0, y, z],
            to: [x + 150.0, y, z],
            radius: 25.0,
        },
    });
    for (i, sx) in [(-1.0_f64), 1.0].iter().enumerate() {
        // Controls: a knurled grip and a cap, wider than the bar.
        let x0 = x + sx * 150.0;
        let x1 = x + sx * 205.0;
        out.push(Part {
            name: format!("{name}-control{i}"),
            material: m.into(),
            shape: Shape::Tube {
                from: [x0, y, z],
                to: [x1, y, z],
                radius: 30.0,
            },
        });
        for k in 0..6 {
            let xx = x0 + sx * (6.0 + k as f64 * 8.0);
            out.push(Part {
                name: format!("{name}-control{i}-grip{k}"),
                material: "shadow.gap".into(),
                shape: Shape::Tube {
                    from: [xx, y, z],
                    to: [xx + sx * 1.2, y, z],
                    radius: 30.4,
                },
            });
        }
        out.push(Part {
            name: format!("{name}-control{i}-cap"),
            material: m.into(),
            shape: Shape::Tube {
                from: [x1, y, z],
                to: [x1 + sx * 4.0, y, z],
                radius: 26.0,
            },
        });
        // S-union leg and wall shroud, 150 mm centres from the middle.
        let lx = x + sx * 75.0;
        out.push(Part {
            name: format!("{name}-leg{i}"),
            material: m.into(),
            shape: Shape::Tube {
                from: [lx, y, 0.0],
                to: [lx, y, z],
                radius: 12.0,
            },
        });
        out.push(Part {
            name: format!("{name}-shroud{i}"),
            material: m.into(),
            shape: Shape::Tube {
                from: [lx, y, 0.0],
                to: [lx, y, 12.0],
                radius: 27.0,
            },
        });
    }
    // A hot-side marking on the temperature control.
    out.push(bx_red(
        name,
        [x - 205.0, y + 27.0, z - 2.0],
        [x - 198.0, y + 31.0, z + 2.0],
    ));
    let oy = if top_outlet { y + 25.0 } else { y - 25.0 };
    let o = [x, oy + if top_outlet { 14.0 } else { -14.0 }, z];
    out.push(Part {
        name: format!("{name}-outlet"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x, oy, z],
            to: o,
            radius: 11.0,
        },
    });
    o
}

fn bx_red(name: &str, a: [f64; 3], b: [f64; 3]) -> Part {
    crate::products::bx(&format!("{name}-hot-mark"), "appliance.hob-ring", a, b)
}

/// A rigid riser from a bar mixer's top outlet: a pipe up the wall to a wall bracket and an arm
/// out to an overhead head (`head_r` radius), with a sliding holder and handset on the pipe and a
/// hose from the mixer's diverter. Wall at z = 0.
pub fn rigid_riser(
    out: &mut Vec<Part>,
    name: &str,
    m: &str,
    outlet: [f64; 3],
    top_y: f64,
    head_r: f64,
    with_handset: bool,
) {
    let (x, z) = (outlet[0], outlet[2]);
    out.push(Part {
        name: format!("{name}-pipe"),
        material: m.into(),
        shape: Shape::Tube {
            from: outlet,
            to: [x, top_y, z],
            radius: 11.0,
        },
    });
    // Wall bracket near the top.
    let by = top_y - 260.0;
    out.push(Part {
        name: format!("{name}-bracket"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x, by, 0.0],
            to: [x, by, z],
            radius: 9.0,
        },
    });
    out.push(Part {
        name: format!("{name}-bracket-plate"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x, by, 0.0],
            to: [x, by, 8.0],
            radius: 24.0,
        },
    });
    out.push(lathe(
        format!("{name}-bracket-collar"),
        m,
        x,
        z,
        vec![
            (14.0, by - 18.0),
            (16.0, by - 16.0),
            (16.0, by + 16.0),
            (14.0, by + 18.0),
        ],
    ));
    // Elbow and arm forward to the head.
    let arm = 330.0_f64.max(head_r + 160.0);
    let mut elbow = vec![[x, top_y - 30.0, z]];
    elbow.extend((0..=6).map(|i| {
        let a = std::f64::consts::FRAC_PI_2 * i as f64 / 6.0;
        [x, top_y - 30.0 + 30.0 * a.sin(), z + 30.0 - 30.0 * a.cos()]
    }));
    out.push(sweep(format!("{name}-elbow"), m, elbow, 11.0));
    out.push(Part {
        name: format!("{name}-arm"),
        material: m.into(),
        shape: Shape::Tube {
            from: [x, top_y, z + 30.0],
            to: [x, top_y, z + arm],
            radius: 10.0,
        },
    });
    // The head: a slim disc with a domed back and a dark nozzle face, hanging under the arm's end.
    let hy = top_y - 12.0;
    out.push(lathe(
        format!("{name}-head"),
        m,
        x,
        z + arm,
        vec![
            (0.0, hy - 8.0),
            (head_r - 2.0, hy - 8.0),
            (head_r, hy - 6.0),
            (head_r, hy + 2.0),
            (head_r * 0.55, hy + 10.0),
            (18.0, hy + 13.0),
            (0.0, hy + 13.0),
        ],
    ));
    out.push(lathe(
        format!("{name}-head-face"),
        "shadow.gap",
        x,
        z + arm,
        vec![
            (0.0, hy - 8.6),
            (head_r - 8.0, hy - 8.6),
            (head_r - 8.0, hy - 8.0),
        ],
    ));
    if with_handset {
        // A sliding holder part-way up the riser, the handset resting in it, and the hose down to
        // the mixer's outlet.
        let hy2 = outlet[1] + 420.0;
        out.push(crate::products::rbx(
            &format!("{name}-holder"),
            m,
            [x - 20.0, hy2 - 25.0, z - 16.0],
            [x + 20.0, hy2 + 25.0, z + 30.0],
            8.0,
        ));
        handset(
            out,
            &format!("{name}-handset"),
            m,
            [x + 30.0, hy2 - 110.0, z + 45.0],
            [0.25, 0.97],
        );
        hose(
            out,
            &format!("{name}-hose"),
            m,
            [outlet[0] + 40.0, outlet[1] - 40.0, z],
            [x + 30.0, hy2 - 110.0, z + 45.0],
            180.0,
        );
        out.push(Part {
            name: format!("{name}-hose-outlet"),
            material: m.into(),
            shape: Shape::Tube {
                from: [outlet[0] + 40.0, outlet[1] - 20.0, z],
                to: [outlet[0] + 40.0, outlet[1] - 40.0, z],
                radius: 10.0,
            },
        });
    }
}

/// Deck-mounted bath taps on a bath's rim at the tap end: the deck at `y`, the taps centred
/// across the bath at `z`, the tap end towards -x so spouts reach +x over the tub.
/// `kind`: "filler" (two-handle bath filler), "showerMixer" (bath shower mixer: a filler with a
/// diverter, a handset in a deck cradle and a hose) or "pillars" (a pair of ¾" pillar taps).
pub fn bath_taps(out: &mut Vec<Part>, name: &str, m: &str, x: f64, y: f64, z: f64, kind: &str) {
    let gap = 180.0; // standard bath tap-hole centres
    match kind {
        "pillars" => {
            for (k, dz) in [("h", -gap / 2.0), ("c", gap / 2.0)] {
                let pz = z + dz;
                let mut body = escutcheon(30.0, 20.0, y);
                body.extend([
                    (20.0, y + 70.0),
                    (22.0, y + 74.0),
                    (22.0, y + 92.0),
                    (19.0, y + 97.0),
                    (0.0, y + 98.0),
                ]);
                out.push(lathe(format!("{name}-{k}-body"), m, x, pz, body));
                let mut path = vec![[x, y + 58.0, pz]];
                path.extend(
                    arc_x(
                        pz,
                        x + 26.0,
                        y + 58.0,
                        26.0,
                        std::f64::consts::PI,
                        std::f64::consts::FRAC_PI_2,
                        6,
                    )
                    .into_iter()
                    .skip(1),
                );
                path.push([x + 74.0, y + 84.0, pz]);
                path.extend(
                    arc_x(
                        pz,
                        x + 74.0,
                        y + 66.0,
                        18.0,
                        std::f64::consts::FRAC_PI_2,
                        0.0,
                        5,
                    )
                    .into_iter()
                    .skip(1),
                );
                out.push(sweep(format!("{name}-{k}-spout"), m, path, 10.0));
                aerator(out, &format!("{name}-{k}"), m, x + 92.0, y + 44.0, pz, 10.0);
                // Cross-head handle with a hot or cold index.
                out.push(crate::products::rbx(
                    &format!("{name}-{k}-cross-a"),
                    m,
                    [x - 32.0, y + 96.0, pz - 6.0],
                    [x + 32.0, y + 106.0, pz + 6.0],
                    4.0,
                ));
                out.push(crate::products::rbx(
                    &format!("{name}-{k}-cross-b"),
                    m,
                    [x - 6.0, y + 96.0, pz - 32.0],
                    [x + 6.0, y + 106.0, pz + 32.0],
                    4.0,
                ));
                out.push(lathe(
                    format!("{name}-{k}-index"),
                    if k == "h" {
                        "appliance.hob-ring"
                    } else {
                        "glass.tinted"
                    },
                    x,
                    pz,
                    vec![
                        (0.0, y + 106.0),
                        (9.0, y + 106.0),
                        (9.0, y + 108.0),
                        (0.0, y + 108.0),
                    ],
                ));
            }
        }
        _ => {
            // Two valve pillars joined by a bridge, with a spout from the middle of the bridge.
            for (k, dz) in [("h", -gap / 2.0), ("c", gap / 2.0)] {
                let pz = z + dz;
                let mut body = escutcheon(30.0, 21.0, y);
                body.extend([(21.0, y + 62.0), (0.0, y + 62.5)]);
                out.push(lathe(format!("{name}-{k}-pillar"), m, x, pz, body));
                // Lever handle on top, pointing outwards.
                out.push(lathe(
                    format!("{name}-{k}-hub"),
                    m,
                    x,
                    pz,
                    vec![
                        (20.0, y + 62.0),
                        (18.0, y + 84.0),
                        (14.0, y + 90.0),
                        (0.0, y + 91.0),
                    ],
                ));
                let dir = if dz < 0.0 { -1.0 } else { 1.0 };
                out.push(crate::products::rbx(
                    &format!("{name}-{k}-lever"),
                    m,
                    [x - 7.0, y + 80.0, pz.min(pz + dir * 70.0)],
                    [x + 7.0, y + 88.0, pz.max(pz + dir * 70.0)],
                    3.5,
                ));
            }
            out.push(Part {
                name: format!("{name}-bridge"),
                material: m.into(),
                shape: Shape::Tube {
                    from: [x, y + 46.0, z - gap / 2.0],
                    to: [x, y + 46.0, z + gap / 2.0],
                    radius: 15.0,
                },
            });
            // The spout: out from the bridge and down over the tub.
            let mut path = vec![[x, y + 46.0, z], [x + 60.0, y + 50.0, z]];
            path.extend(
                arc_x(
                    z,
                    x + 120.0,
                    y + 30.0,
                    22.0,
                    std::f64::consts::FRAC_PI_2,
                    0.0,
                    5,
                )
                .into_iter()
                .map(|p| [p[0] - 22.0, p[1], p[2]]),
            );
            out.push(sweep(format!("{name}-spout"), m, path, 14.0));
            aerator(out, name, m, x + 120.0, y + 8.0 - 22.0, z, 13.0);
            if kind == "showerMixer" {
                // Diverter knob on top of the bridge, the handset in a cradle on the deck behind
                // the taps, and its hose dropping from the body.
                out.push(lathe(
                    format!("{name}-diverter"),
                    m,
                    x,
                    z,
                    vec![
                        (10.0, y + 60.0),
                        (10.0, y + 74.0),
                        (14.0, y + 76.0),
                        (14.0, y + 86.0),
                        (0.0, y + 87.0),
                    ],
                ));
                let cz = z - gap / 2.0 - 70.0;
                out.push(lathe(
                    format!("{name}-cradle"),
                    m,
                    x,
                    cz,
                    vec![
                        (0.0, y),
                        (26.0, y),
                        (26.0, y + 3.0),
                        (20.0, y + 12.0),
                        (22.0, y + 40.0),
                        (16.0, y + 42.0),
                        (0.0, y + 42.0),
                    ],
                ));
                handset(
                    out,
                    &format!("{name}-handset"),
                    m,
                    [x, y + 40.0, cz],
                    [0.7, 0.0],
                );
                hose(
                    out,
                    &format!("{name}-hose"),
                    m,
                    [x - 10.0, y - 5.0, z - 20.0],
                    [x, y + 40.0, cz],
                    120.0,
                );
            }
        }
    }
}

/// A round overhead shower head hanging face-down with its centre at `c` (the face at c[1] - 8):
/// a slim disc with a domed back and a dark nozzle face.
pub fn overhead_head(out: &mut Vec<Part>, name: &str, m: &str, c: [f64; 3], r: f64) {
    let hy = c[1];
    out.push(lathe(
        name.to_string(),
        m,
        c[0],
        c[2],
        vec![
            (0.0, hy - 8.0),
            (r - 2.0, hy - 8.0),
            (r, hy - 6.0),
            (r, hy + 2.0),
            (r * 0.55, hy + 10.0),
            (18.0, hy + 13.0),
            (0.0, hy + 13.0),
        ],
    ));
    out.push(lathe(
        format!("{name}-face"),
        "shadow.gap",
        c[0],
        c[2],
        vec![(0.0, hy - 8.6), (r - 8.0, hy - 8.6), (r - 8.0, hy - 8.0)],
    ));
}
