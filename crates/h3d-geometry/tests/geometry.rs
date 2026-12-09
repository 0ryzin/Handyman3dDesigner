//! Geometry tests: watertight wall solids with real opening cuts.

use h3d_geometry::*;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions, SolveStatus};
use h3d_units::{Length, Unit};

fn mm(v: i64) -> Length {
    Length::from_mm(v)
}

struct Job {
    p: Project,
    room: RoomId,
}

impl Job {
    fn new(shape: BasicShape) -> Job {
        let mut p = Project::new("job");
        let level = p.ground().id;
        let cmd = create_room(
            &mut p,
            level,
            &RoomSpec::new("Room", RoomType::Kitchen, shape),
        )
        .expect("create");
        let Command::AddRoom { room, .. } = &cmd else {
            unreachable!()
        };
        let id = room.id;
        cmd.apply(&mut p).expect("apply");
        Job { p, room: id }
    }

    fn wall(&self, i: usize) -> WallId {
        self.p.room(self.room).expect("room").walls[i]
    }

    fn add(&mut self, kind: OpeningKind, wall: usize, from: PositionFrom, dist: i64) -> OpeningId {
        let id = self.p.ids.opening();
        let room = self.p.room(self.room).expect("room");
        let label = h3d_openings::next_label(room, kind);
        let mut o = h3d_openings::new_opening(id, label, kind, self.wall(wall));
        o.position_from = from;
        o.distance = mm(dist);
        Command::SetOpening {
            room: self.room,
            opening: o,
        }
        .apply(&mut self.p)
        .expect("opening");
        id
    }

    fn opening(&self, id: OpeningId) -> Opening {
        self.p
            .room(self.room)
            .expect("room")
            .opening(id)
            .expect("o")
            .clone()
    }

    fn set(&mut self, o: Opening) {
        Command::SetOpening {
            room: self.room,
            opening: o,
        }
        .apply(&mut self.p)
        .expect("set");
    }

    fn build(&self) -> RoomGeometry {
        let room = self.p.room(self.room).expect("room");
        let s = solve_room(self.p.ground(), room, SolveOptions::default()).expect("solve");
        assert_eq!(s.status, SolveStatus::Defined);
        build_room(self.p.ground(), room, &s, Unit::Mm).expect("geometry")
    }
}

/// Every wall is a closed solid; returns the wall volumes (mm³).
fn assert_walls_closed(g: &RoomGeometry) -> Vec<f64> {
    g.walls
        .iter()
        .map(|f| {
            let solid = g.wall_solid(f.wall);
            if let Err(e) = check_closed(&solid) {
                panic!("wall {:?} not closed: {e}", f.wall);
            }
            let v = enclosed_volume(&solid);
            assert!(v > 0.0, "wall {:?} inside out", f.wall);
            v
        })
        .collect()
}

fn mitred_volume(len: f64, t: f64, h: f64, a: f64, b: f64) -> f64 {
    // Trapezoid in plan: interior edge len, exterior edge b − a.
    (len + (b - a)) / 2.0 * t * h
}

#[test]
fn plain_rectangle_walls_are_closed_mitred_solids() {
    let g = Job::new(BasicShape::Rectangle {
        width: mm(3600),
        depth: mm(2450),
    })
    .build();
    let vols = assert_walls_closed(&g);
    for (f, v) in g.walls.iter().zip(&vols) {
        assert!(
            (f.exterior_from + 100.0).abs() < 1e-6
                && (f.exterior_to - f.length - 100.0).abs() < 1e-6
        );
        let expect = mitred_volume(f.length, 100.0, 2400.0, f.exterior_from, f.exterior_to);
        assert!((v - expect).abs() < 1.0, "{v} vs {expect}");
    }
    let q = g.quantities;
    assert!((q.floor_area_m2 - 8.82).abs() < 1e-9);
    assert!((q.perimeter_m - 12.1).abs() < 1e-9);
    assert!((q.volume_m3 - 8.82 * 2.4).abs() < 1e-9);
    assert!((q.wall_area_gross_m2 - 12.1 * 2.4).abs() < 1e-9);
    assert_eq!((q.doors, q.windows), (0, 0));
    let floor = g
        .surfaces
        .iter()
        .find(|s| matches!(s.id, SurfaceId::Floor(_)))
        .expect("floor");
    assert!((floor.mesh.area() - 8.82e6).abs() < 1.0);
    assert_eq!(floor.material, "floor.oak-natural");
}

#[test]
fn door_and_windows_are_cut_through_and_walls_stay_watertight() {
    let mut j = Job::new(BasicShape::Rectangle {
        width: mm(3600),
        depth: mm(2450),
    });
    let d = j.add(OpeningKind::SingleDoor, 0, PositionFrom::RightCorner, 300);
    j.add(
        OpeningKind::CasementWindow,
        0,
        PositionFrom::LeftCorner,
        400,
    );
    j.add(OpeningKind::FixedWindow, 2, PositionFrom::Centred, 0);
    j.add(OpeningKind::DoubleDoor, 1, PositionFrom::Centred, 0);
    let g = j.build();
    assert!(g.opening_problems.is_empty(), "{:?}", g.opening_problems);
    let vols = assert_walls_closed(&g);
    let base = |i: usize| {
        let f = &g.walls[i];
        mitred_volume(f.length, 100.0, 2400.0, f.exterior_from, f.exterior_to)
    };
    let door = 838.0 * 2040.0 * 100.0;
    let casement = 1200.0 * 1050.0 * 100.0;
    assert!((vols[0] - (base(0) - door - casement)).abs() < 1.0);
    assert!((vols[1] - (base(1) - 1500.0 * 2040.0 * 100.0)).abs() < 1.0);
    assert!((vols[2] - (base(2) - 600.0 * 1050.0 * 100.0)).abs() < 1.0);
    assert!((vols[3] - base(3)).abs() < 1.0);

    // Interior face area = wall minus openings.
    let a = g
        .surface(&SurfaceId::WallInterior(j.wall(0)))
        .expect("face")
        .mesh
        .area();
    assert!((a - (3600.0 * 2400.0 - 838.0 * 2040.0 - 1200.0 * 1050.0)).abs() < 1.0);

    // No wall under the door: the wall's bottom face loses exactly the door's footprint.
    let bottom = g
        .surface(&SurfaceId::WallBottom(j.wall(0)))
        .expect("bottom")
        .mesh
        .area();
    let f = &g.walls[0];
    let full = (f.length + f.exterior_to - f.exterior_from) / 2.0 * 100.0;
    assert!((bottom - (full - 838.0 * 100.0)).abs() < 1.0);

    // Door reveals: two jambs and a head, no sill.
    let rev = g
        .surface(&SurfaceId::Reveal(d))
        .expect("reveal")
        .mesh
        .area();
    assert!((rev - (2.0 * 2040.0 * 100.0 + 838.0 * 100.0)).abs() < 1.0);

    let q = g.quantities;
    assert_eq!((q.doors, q.windows), (2, 2));
    assert!((q.skirting_m - (12.1 - 0.838 - 1.5)).abs() < 1e-9);
    let openings = 0.838 * 2.04 + 1.2 * 1.05 + 0.6 * 1.05 + 1.5 * 2.04;
    assert!((q.openings_area_m2 - openings).abs() < 1e-9);
    assert!((q.wall_area_net_m2 - (12.1 * 2.4 - openings)).abs() < 1e-9);
}

#[test]
fn two_windows_with_different_heights_on_one_wall() {
    let mut j = Job::new(BasicShape::Rectangle {
        width: mm(5000),
        depth: mm(3000),
    });
    let w1 = j.add(OpeningKind::FixedWindow, 0, PositionFrom::RightCorner, 500);
    let w2 = j.add(OpeningKind::FixedWindow, 0, PositionFrom::RightCorner, 2500);
    let mut o = j.opening(w2);
    o.sill_height = mm(1200);
    o.height = mm(600);
    j.set(o);
    let mut o = j.opening(w1);
    o.sill_height = mm(300);
    o.height = mm(2100); // top at 2400 = ceiling: no head reveal, top face split
    j.set(o);
    let g = j.build();
    assert!(g.opening_problems.iter().all(|p| p
        .issues
        .iter()
        .all(|i| i.severity == h3d_openings::OpeningSeverity::Warning)));
    assert_walls_closed(&g);
}

#[test]
fn l_shape_with_reflex_corner_and_angled_wall() {
    let g = Job::new(BasicShape::LShape {
        width: mm(5000),
        depth: mm(4000),
        cut_width: mm(2000),
        cut_depth: mm(1500),
    })
    .build();
    assert_walls_closed(&g);
    // At the reflex corner (corner 4, start of wall D) the outside face is shorter.
    let f = &g.walls[3];
    assert!(
        (f.exterior_from - 100.0).abs() < 1e-6,
        "{}",
        f.exterior_from
    );

    let mut j = Job::new(BasicShape::ChamferedRectangle {
        width: mm(4000),
        depth: mm(3000),
        chamfer_along_back: mm(900),
        chamfer_along_side: mm(900),
    });
    j.add(OpeningKind::SingleDoor, 2, PositionFrom::Centred, 0);
    let g = j.build();
    assert!(g.opening_problems.is_empty(), "{:?}", g.opening_problems);
    assert_walls_closed(&g);
}

#[test]
fn every_basic_shape_builds_closed_walls() {
    let shapes = [
        BasicShape::Square { side: mm(2500) },
        BasicShape::RectangleWithRecess {
            width: mm(4000),
            depth: mm(3500),
            feature_width: mm(1200),
            feature_depth: mm(600),
            offset_from_left: mm(400),
        },
        BasicShape::RectangleWithProjection {
            width: mm(4200),
            depth: mm(3800),
            feature_width: mm(1400),
            feature_depth: mm(350),
            offset_from_left: mm(1400),
        },
    ];
    for s in shapes {
        let g = Job::new(s).build();
        assert_walls_closed(&g);
        let floor = g
            .surfaces
            .iter()
            .find(|x| matches!(x.id, SurfaceId::Floor(_)))
            .expect("floor");
        assert!((floor.mesh.area() / 1e6 - g.quantities.floor_area_m2).abs() < 1e-6);
    }
}

#[test]
fn openings_that_dont_fit_are_reported_and_not_cut() {
    let mut j = Job::new(BasicShape::Rectangle {
        width: mm(3000),
        depth: mm(2000),
    });
    let bad = j.add(OpeningKind::DoubleDoor, 1, PositionFrom::RightCorner, 1000);
    let g = j.build();
    assert_eq!(g.opening_problems.len(), 1);
    assert_eq!(g.opening_problems[0].opening, bad);
    assert!(g.opening_problems[0].issues[0].message.contains("D1"));
    assert!(g.surface(&SurfaceId::Reveal(bad)).is_none());
    assert_walls_closed(&g);
}

#[test]
fn door_parts_are_placed_in_the_room() {
    let mut j = Job::new(BasicShape::Rectangle {
        width: mm(3600),
        depth: mm(2450),
    });
    let d = j.add(OpeningKind::SingleDoor, 0, PositionFrom::RightCorner, 300);
    let mut o = j.opening(d);
    o.leaf_open_degrees = 90;
    j.set(o);
    let g = j.build();
    let leaf = g
        .surface(&SurfaceId::OpeningPart(d, "leaf".into()))
        .expect("leaf");
    let (lo, hi) = leaf.mesh.bounds().expect("bounds");
    // Wall A runs along +x at y = 0; the room is at y > 0. Hinged left (high x), open 90° inward.
    assert!(lo[1] >= -1e-6 && hi[1] > 600.0, "{lo:?} {hi:?}");
    assert!(lo[0] > 300.0 && hi[0] < 1138.0, "{lo:?} {hi:?}");
    assert!((lo[2] - 8.0).abs() < 1e-6);
    // Every part is a closed box.
    for s in g
        .surfaces
        .iter()
        .filter(|s| matches!(s.id, SurfaceId::OpeningPart(..)))
    {
        check_closed(&[&s.mesh]).unwrap_or_else(|e| panic!("{:?}: {e}", s.id));
        assert!(enclosed_volume(&[&s.mesh]) > 0.0, "{:?}", s.id);
    }
}

#[test]
fn uvs_are_real_world_metres() {
    let g = Job::new(BasicShape::Rectangle {
        width: mm(3600),
        depth: mm(2450),
    })
    .build();
    let face = &g
        .surfaces
        .iter()
        .find(|s| matches!(s.id, SurfaceId::WallInterior(_)))
        .expect("f")
        .mesh;
    let max_u = face.uvs.iter().map(|uv| uv[0]).fold(0.0, f64::max);
    let max_v = face.uvs.iter().map(|uv| uv[1]).fold(0.0, f64::max);
    assert!((max_u - 3.6).abs() < 1e-9 && (max_v - 2.4).abs() < 1e-9);
    // Interior faces point into the room.
    let n = face.normals[0];
    assert!((n[1] - 1.0).abs() < 1e-9, "{n:?}");
}
