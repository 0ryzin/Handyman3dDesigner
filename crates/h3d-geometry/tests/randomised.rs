//! Property-style tests: many random rooms with random wall thicknesses and
//! random doors and windows. Every wall must stay a closed solid whose volume
//! equals the mitred wall minus exactly the openings that were accepted.

use h3d_geometry::*;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions, SolveStatus};
use h3d_units::{Length, Unit};

/// Small deterministic generator (xorshift64*), so failures are reproducible.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Whole millimetres in `lo..=hi`.
    fn mm(&mut self, lo: i64, hi: i64) -> Length {
        Length::from_mm(lo + (self.next() % (hi - lo + 1) as u64) as i64)
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.next() % items.len() as u64) as usize]
    }
}

fn random_shape(r: &mut Rng) -> BasicShape {
    let w = r.mm(1800, 7000);
    let d = r.mm(1800, 6000);
    let wi = w.round_mm();
    let di = d.round_mm();
    match r.next() % 6 {
        0 => BasicShape::Rectangle { width: w, depth: d },
        1 => BasicShape::Square { side: w },
        2 => BasicShape::ChamferedRectangle {
            width: w,
            depth: d,
            chamfer_along_back: r.mm(300, wi / 2),
            chamfer_along_side: r.mm(300, di / 2),
        },
        3 => BasicShape::LShape {
            width: w,
            depth: d,
            cut_width: r.mm(400, wi - 900),
            cut_depth: r.mm(400, di - 900),
        },
        4 => {
            let fw = r.mm(400, wi / 2);
            BasicShape::RectangleWithRecess {
                width: w,
                depth: d,
                feature_width: fw,
                feature_depth: r.mm(200, 1200),
                offset_from_left: r.mm(200, wi - fw.round_mm() - 200),
            }
        }
        _ => {
            let fw = r.mm(400, wi / 2);
            BasicShape::RectangleWithProjection {
                width: w,
                depth: d,
                feature_width: fw,
                feature_depth: r.mm(200, di / 3),
                offset_from_left: r.mm(200, wi - fw.round_mm() - 200),
            }
        }
    }
}

#[test]
fn random_rooms_with_random_openings_stay_watertight_and_exact() {
    let seed = std::env::var("H3D_RANDOM_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0x5EED_1234_ABCD_0001_u64);
    let mut r = Rng(seed);
    let kinds = [
        OpeningKind::SingleDoor,
        OpeningKind::DoubleDoor,
        OpeningKind::CasementWindow,
        OpeningKind::FixedWindow,
        OpeningKind::SquareOpening,
    ];
    let froms = [
        PositionFrom::LeftCorner,
        PositionFrom::RightCorner,
        PositionFrom::Centred,
    ];
    let mut total_openings = 0;
    let mut cut_openings = 0;
    let cases: usize = std::env::var("H3D_RANDOM_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150);
    for case in 0..cases {
        let shape = random_shape(&mut r);
        let mut p = Project::new("random");
        let level = p.ground().id;
        let mut spec = RoomSpec::new("R", RoomType::Other, shape.clone());
        spec.ceiling_height = r.mm(2100, 3200);
        spec.wall_thickness = r.mm(75, 350);
        let cmd = create_room(&mut p, level, &spec).expect("valid random shape");
        let Command::AddRoom { room, .. } = &cmd else {
            unreachable!()
        };
        let id = room.id;
        cmd.apply(&mut p).expect("apply");
        let walls = p.room(id).expect("room").walls.clone();
        // Unequal wall thicknesses exercise the mitre maths.
        for w in &walls {
            if r.next() % 3 == 0 {
                let t = r.mm(75, 350);
                Command::SetWallThickness {
                    level,
                    wall: *w,
                    thickness: t,
                }
                .apply(&mut p)
                .expect("thickness");
            }
        }
        for _ in 0..(r.next() % 5) {
            let kind = r.pick(&kinds);
            let wall = r.pick(&walls);
            let oid = p.ids.opening();
            let label = h3d_openings::next_label(p.room(id).expect("room"), kind);
            let mut o = h3d_openings::new_opening(oid, label, kind, wall);
            o.position_from = r.pick(&froms);
            o.distance = r.mm(0, 3000);
            o.width = r.mm(400, 1800);
            if kind.is_window() {
                o.sill_height = r.mm(300, 1200);
                o.height = r.mm(400, 1400);
            } else {
                o.height = r.mm(1900, 2200);
            }
            o.leaf_open_degrees = (r.next() % 120) as i32;
            Command::SetOpening {
                room: id,
                opening: o,
            }
            .apply(&mut p)
            .expect("opening");
            total_openings += 1;
        }

        let room = p.room(id).expect("room").clone();
        let s = solve_room(p.ground(), &room, SolveOptions::default()).expect("solve");
        assert_eq!(s.status, SolveStatus::Defined, "case {case}: {shape:?}");
        let g = match build_room(p.ground(), &room, &s, Unit::Mm) {
            Ok(g) => g,
            // A very short wall between two very thick walls is legitimately refused.
            Err(GeometryError::WallTooShort(_)) => continue,
            Err(e) => panic!("case {case}: {e}"),
        };
        let rejected: Vec<OpeningId> = g
            .opening_problems
            .iter()
            .filter(|p| {
                p.issues
                    .iter()
                    .any(|i| i.severity == h3d_openings::OpeningSeverity::Error)
            })
            .map(|p| p.opening)
            .collect();
        let h = room.ceiling_height.mm_f64();
        for f in &g.walls {
            let solid = g.wall_solid(f.wall);
            if let Err(e) = check_closed(&solid) {
                for w in &g.walls {
                    eprintln!(
                        "{:?} len {:.1} t {:.1} ext {:.1}..{:.1}",
                        w.wall, w.length, w.thickness, w.exterior_from, w.exterior_to
                    );
                }
                for o in &room.openings {
                    eprintln!(
                        "{} {:?} {:?} {:?} d {} w {} h {} sill {} rejected {}",
                        o.label,
                        o.kind,
                        o.wall,
                        o.position_from,
                        o.distance,
                        o.width,
                        o.height,
                        o.sill_height,
                        rejected.contains(&o.id)
                    );
                }
                panic!("case {case} wall {:?}: {e}\n{shape:?}", f.wall);
            }
            let mut expect = (f.length + f.exterior_to - f.exterior_from) / 2.0 * f.thickness * h;
            for o in room
                .openings
                .iter()
                .filter(|o| o.wall == f.wall && !rejected.contains(&o.id))
            {
                expect -= o.width.mm_f64() * o.height.mm_f64() * f.thickness;
            }
            let v = enclosed_volume(&solid);
            assert!(
                (v - expect).abs() < 1e-6 * expect.max(1.0) + 1.0,
                "case {case} wall {:?}: {v} vs {expect}",
                f.wall
            );
        }
        cut_openings += room.openings.len() - rejected.len();
        // Nothing would flicker in the 3D view.
        let meshes: Vec<&Mesh> = g.surfaces.iter().map(|s| &s.mesh).collect();
        let clashing: Vec<OpeningId> = g
            .swing_clashes
            .iter()
            .map(|c| c.opening)
            .chain(g.swing_clashes.iter().filter_map(|c| match c.target {
                ClashTarget::Opening(o) => Some(o),
                ClashTarget::Wall(_) => None,
            }))
            .collect();
        let reported =
            |id: &SurfaceId| matches!(id, SurfaceId::OpeningPart(o, _) if clashing.contains(o));
        // Overlaps between doors the user has been warned about are a design clash, not a rendering fault.
        let overlaps: Vec<_> = find_coplanar_overlaps(&meshes, 1.0)
            .into_iter()
            .filter(|o| !(reported(&g.surfaces[o.a].id) && reported(&g.surfaces[o.b].id)))
            .collect();
        assert!(
            overlaps.is_empty(),
            "case {case}: z-fighting {:?}",
            overlaps
                .iter()
                .map(|o| (&g.surfaces[o.a].id, &g.surfaces[o.b].id, o.area))
                .collect::<Vec<_>>()
        );
        // Floor area agrees with the solver.
        let floor = g
            .surfaces
            .iter()
            .find(|x| matches!(x.id, SurfaceId::Floor(_)))
            .expect("floor");
        assert!(
            (floor.mesh.area() - s.floor_area_mm2()).abs() < 1.0,
            "case {case}"
        );
    }
    // Make sure the test really exercised cuts, not just rejections.
    assert!(
        cut_openings > total_openings / 4,
        "{cut_openings} of {total_openings} cut"
    );
}
