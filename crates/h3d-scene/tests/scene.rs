//! Scene building and encoding.

use h3d_geometry::build_room;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions};
use h3d_scene::*;
use h3d_units::{Length, Unit};

fn kitchen() -> (Room, h3d_geometry::RoomGeometry) {
    let mut p = Project::new("job");
    let level = p.ground().id;
    let shape = BasicShape::Rectangle {
        width: Length::from_mm(3600),
        depth: Length::from_mm(2450),
    };
    let cmd = create_room(
        &mut p,
        level,
        &RoomSpec::new("Kitchen", RoomType::Kitchen, shape),
    )
    .expect("create");
    let Command::AddRoom { room, .. } = &cmd else {
        unreachable!()
    };
    let id = room.id;
    cmd.apply(&mut p).expect("apply");
    let walls = p.room(id).expect("room").walls.clone();
    for (kind, wall) in [
        (OpeningKind::SingleDoor, walls[0]),
        (OpeningKind::CasementWindow, walls[2]),
    ] {
        let oid = p.ids.opening();
        let label = h3d_openings::next_label(p.room(id).expect("room"), kind);
        let o = h3d_openings::new_opening(oid, label, kind, wall);
        Command::SetOpening {
            room: id,
            opening: o,
        }
        .apply(&mut p)
        .expect("opening");
    }
    Command::SetFinish {
        room: id,
        target: FinishTarget::Wall(walls[1]),
        material: Some("tile.white-gloss".into()),
    }
    .apply(&mut p)
    .expect("finish");
    let room = p.room(id).expect("room").clone();
    let s = solve_room(p.ground(), &room, SolveOptions::default()).expect("solve");
    let g = build_room(p.ground(), &room, &s, Unit::Mm).expect("geometry");
    (room, g)
}

#[test]
fn scene_is_y_up_metres_with_materials_lights_and_cameras() {
    let (room, g) = kitchen();
    let scene = build_scene(&room, &g);
    // Every vertex within the room's extent (+ wall thickness and door swing), floor at y = 0.
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for m in &scene.meshes {
        assert_eq!(m.positions.len(), m.normals.len());
        assert_eq!(m.positions.len(), m.uvs.len());
        for p in &m.positions {
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
            assert!(p[0] > -0.2 && p[0] < 3.8, "{p:?}");
            assert!(p[2] < 0.2 && p[2] > -2.7, "{p:?}");
        }
    }
    assert!(
        min_y.abs() < 1e-6 && (max_y - 2.4).abs() < 1e-5,
        "{min_y} {max_y}"
    );
    // The floor faces up.
    let floor = scene
        .meshes
        .iter()
        .find(|m| m.id.ends_with(":floor"))
        .expect("floor");
    assert!(floor.normals.iter().all(|n| (n[1] - 1.0).abs() < 1e-6));
    // Finishes resolve to materials, none missing.
    let keys: Vec<&str> = scene.materials.iter().map(|m| m.key.as_str()).collect();
    for k in [
        "paint.warm-white",
        "tile.white-gloss",
        "floor.oak-natural",
        "glass.clear",
        "wood.door-white",
    ] {
        assert!(keys.contains(&k), "{k} in {keys:?}");
    }
    assert!(scene.materials.iter().all(|m| !m.missing));
    let tiled = scene
        .meshes
        .iter()
        .find(|m| m.id == format!("wall:{}:interior", room.walls[1].0))
        .expect("wall B");
    assert_eq!(
        scene.materials[tiled.material as usize].key,
        "tile.white-gloss"
    );
    // Lights: ceiling light, fill, and sun through the window.
    assert_eq!(scene.lights.len(), 3);
    assert!(matches!(scene.lights[2], Light::Directional { .. }));
    // Cameras: perspective, plan, one elevation per wall.
    let names: Vec<&str> = scene.cameras.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "perspective",
            "plan",
            "wall-A",
            "wall-B",
            "wall-C",
            "wall-D"
        ]
    );
    let eye = scene.cameras[0].position;
    assert!(
        (eye[1] - 1.6).abs() < 1e-6
            && eye[0] > 0.0
            && eye[0] < 3.6
            && eye[2] < 0.0
            && eye[2] > -2.45
    );
}

#[test]
fn encoding_round_trips_exactly() {
    let (room, g) = kitchen();
    let scene = build_scene(&room, &g);
    let bytes = encode(&scene);
    assert_eq!(&bytes[..4], MAGIC);
    let back = decode(&bytes).expect("decode");
    assert_eq!(back, scene);
}

#[test]
fn decoding_rejects_bad_data() {
    let (room, g) = kitchen();
    let bytes = encode(&build_scene(&room, &g));
    assert_eq!(decode(b"nope"), Err(DecodeError::BadMagic));
    let mut v2 = bytes.clone();
    v2[4] = 2;
    assert_eq!(decode(&v2), Err(DecodeError::UnsupportedVersion(2)));
    for cut in [5, 9, bytes.len() / 2, bytes.len() - 1] {
        assert!(decode(&bytes[..cut]).is_err(), "cut at {cut}");
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(matches!(decode(&extra), Err(DecodeError::Invalid(_))));
    // A huge claimed count must not allocate or panic.
    let mut huge = bytes[..8].to_vec();
    huge.extend_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(decode(&huge), Err(DecodeError::Truncated));
}
