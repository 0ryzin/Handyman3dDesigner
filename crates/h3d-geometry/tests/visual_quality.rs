//! Rendering-quality guards: nothing that would flicker (z-fighting).

use h3d_geometry::*;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions};
use h3d_units::{Length, Unit};

#[test]
fn no_z_fighting_in_a_room_with_every_opening_kind() {
    let mm = Length::from_mm;
    let mut p = Project::new("q");
    let level = p.ground().id;
    let shape = BasicShape::LShape {
        width: mm(6000),
        depth: mm(4500),
        cut_width: mm(2000),
        cut_depth: mm(1500),
    };
    let cmd = create_room(
        &mut p,
        level,
        &RoomSpec::new("R", RoomType::LivingRoom, shape),
    )
    .expect("create");
    let Command::AddRoom { room, .. } = &cmd else {
        unreachable!()
    };
    let id = room.id;
    cmd.apply(&mut p).expect("apply");
    let walls = p.room(id).expect("room").walls.clone();
    let plan = [
        (OpeningKind::SingleDoor, 0, 300, 0),
        (OpeningKind::SingleDoor, 0, 2000, 90),
        (OpeningKind::CasementWindow, 0, 3600, 0),
        (OpeningKind::DoubleDoor, 4, 500, 0),
        (OpeningKind::FixedWindow, 5, 600, 0),
        (OpeningKind::SquareOpening, 5, 2200, 0),
    ];
    for (kind, w, d, open) in plan {
        let oid = p.ids.opening();
        let label = h3d_openings::next_label(p.room(id).expect("room"), kind);
        let mut o = h3d_openings::new_opening(oid, label, kind, walls[w]);
        o.position_from = PositionFrom::RightCorner;
        o.distance = mm(d);
        o.leaf_open_degrees = open;
        Command::SetOpening {
            room: id,
            opening: o,
        }
        .apply(&mut p)
        .expect("opening");
    }
    let room = p.room(id).expect("room").clone();
    let s = solve_room(p.ground(), &room, SolveOptions::default()).expect("solve");
    let g = build_room(p.ground(), &room, &s, Unit::Mm).expect("geometry");
    assert!(
        g.opening_problems.iter().all(|x| x
            .issues
            .iter()
            .all(|i| i.severity == h3d_openings::OpeningSeverity::Warning)),
        "{:?}",
        g.opening_problems
    );
    let meshes: Vec<&Mesh> = g.surfaces.iter().map(|s| &s.mesh).collect();
    let overlaps = find_coplanar_overlaps(&meshes, 1.0);
    let described: Vec<String> = overlaps
        .iter()
        .map(|o| {
            format!(
                "{:?} / {:?}: {:.0} mm²",
                g.surfaces[o.a].id, g.surfaces[o.b].id, o.area
            )
        })
        .collect();
    assert!(
        overlaps.is_empty(),
        "surfaces that would flicker:\n{}",
        described.join("\n")
    );
}

fn door_room(doors: &[(i64, HingeSide, i32)]) -> (Project, RoomId, Vec<OpeningId>, Vec<WallId>) {
    let mm = Length::from_mm;
    let mut p = Project::new("q");
    let level = p.ground().id;
    let shape = BasicShape::Rectangle {
        width: mm(3600),
        depth: mm(3000),
    };
    let cmd =
        create_room(&mut p, level, &RoomSpec::new("R", RoomType::Hallway, shape)).expect("create");
    let Command::AddRoom { room, .. } = &cmd else {
        unreachable!()
    };
    let id = room.id;
    cmd.apply(&mut p).expect("apply");
    let walls = p.room(id).expect("room").walls.clone();
    let mut ids = Vec::new();
    for &(d, hinge, angle) in doors {
        let oid = p.ids.opening();
        let label = h3d_openings::next_label(p.room(id).expect("room"), OpeningKind::SingleDoor);
        let mut o = h3d_openings::new_opening(oid, label, OpeningKind::SingleDoor, walls[0]);
        o.position_from = PositionFrom::RightCorner;
        o.distance = mm(d);
        o.hinge = hinge;
        o.leaf_open_degrees = angle;
        Command::SetOpening {
            room: id,
            opening: o,
        }
        .apply(&mut p)
        .expect("opening");
        ids.push(oid);
    }
    (p, id, ids, walls)
}

fn geometry(p: &Project, id: RoomId) -> RoomGeometry {
    let room = p.room(id).expect("room");
    let s = solve_room(p.ground(), room, SolveOptions::default()).expect("solve");
    build_room(p.ground(), room, &s, Unit::Mm).expect("geometry")
}

#[test]
fn doors_that_would_hit_each_other_are_reported() {
    // D1 hinged on its left, D2 on its right: at 120° the leaves swing into each other.
    let (p, id, ids, _) = door_room(&[(300, HingeSide::Left, 120), (1300, HingeSide::Right, 120)]);
    let g = geometry(&p, id);
    assert!(
        g.swing_clashes.contains(&SwingClash {
            opening: ids[0],
            target: ClashTarget::Opening(ids[1])
        }),
        "{:?}",
        g.swing_clashes
    );
    let msg = &g
        .opening_problems
        .iter()
        .find(|x| x.opening == ids[0])
        .expect("problem")
        .issues
        .last()
        .expect("issue")
        .message;
    assert!(msg.contains("D1 would hit D2 when open at 120°"), "{msg}");
    // Closed (the default), nothing clashes.
    let (p, id, _, _) = door_room(&[(300, HingeSide::Left, 0), (1300, HingeSide::Right, 0)]);
    assert!(geometry(&p, id).swing_clashes.is_empty());
    // At 90° the leaves are parallel and clear each other.
    let (p, id, _, _) = door_room(&[(300, HingeSide::Left, 90), (1300, HingeSide::Right, 90)]);
    assert!(geometry(&p, id).swing_clashes.is_empty());
}

#[test]
fn door_swinging_into_the_next_wall_is_reported() {
    let (p, id, ids, walls) = door_room(&[(100, HingeSide::Right, 120)]);
    let g = geometry(&p, id);
    assert_eq!(
        g.swing_clashes,
        vec![SwingClash {
            opening: ids[0],
            target: ClashTarget::Wall(walls[3])
        }]
    );
    let (p, id, _, _) = door_room(&[(100, HingeSide::Right, 90)]);
    assert!(geometry(&p, id).swing_clashes.is_empty());
}

#[test]
fn close_neighbours_have_architraves_meeting_halfway() {
    // 60 mm of wall between two doors: each architrave is trimmed to 30 mm.
    let (p, id, ids, _) = door_room(&[(300, HingeSide::Left, 0), (1198, HingeSide::Right, 0)]);
    let g = geometry(&p, id);
    let right_edge = g
        .surface(&SurfaceId::OpeningPart(ids[0], "architrave-left".into()))
        .expect("a")
        .mesh
        .bounds()
        .expect("b")
        .1[0];
    let left_edge = g
        .surface(&SurfaceId::OpeningPart(ids[1], "architrave-right".into()))
        .expect("b")
        .mesh
        .bounds()
        .expect("b")
        .0[0];
    assert!(
        (right_edge - 1168.0).abs() < 1e-6 && (left_edge - 1168.0).abs() < 1e-6,
        "{right_edge} {left_edge}"
    );
    let meshes: Vec<&Mesh> = g.surfaces.iter().map(|s| &s.mesh).collect();
    assert!(find_coplanar_overlaps(&meshes, 1.0).is_empty());
}
