//! Writes a sample room (L-shaped kitchen with a door, double doors and two
//! windows) as Wavefront OBJ + MTL for visual inspection in any 3D viewer.
//!
//! `cargo run -p h3d-scene --example export_obj -- out/room`
#![allow(clippy::unwrap_used, clippy::expect_used)]

use h3d_geometry::build_room;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions};
use h3d_scene::{build_scene, encode};
use h3d_units::{Length, Unit};
use std::fmt::Write as _;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "room".into());
    let mm = Length::from_mm;
    let mut p = Project::new("Sample");
    let level = p.ground().id;
    let shape = BasicShape::LShape {
        width: mm(5000),
        depth: mm(4000),
        cut_width: mm(2000),
        cut_depth: mm(1500),
    };
    let cmd = create_room(
        &mut p,
        level,
        &RoomSpec::new("Kitchen", RoomType::Kitchen, shape),
    )
    .unwrap();
    let Command::AddRoom { room, .. } = &cmd else {
        unreachable!()
    };
    let id = room.id;
    cmd.apply(&mut p).unwrap();
    let walls = p.room(id).unwrap().walls.clone();
    let add = |p: &mut Project, kind, wall: WallId, from, d: i64, open: i32| {
        let oid = p.ids.opening();
        let label = h3d_openings::next_label(p.room(id).unwrap(), kind);
        let mut o = h3d_openings::new_opening(oid, label, kind, wall);
        o.position_from = from;
        o.distance = mm(d);
        o.leaf_open_degrees = open;
        Command::SetOpening {
            room: id,
            opening: o,
        }
        .apply(p)
        .unwrap();
    };
    add(
        &mut p,
        OpeningKind::SingleDoor,
        walls[0],
        PositionFrom::RightCorner,
        400,
        70,
    );
    add(
        &mut p,
        OpeningKind::CasementWindow,
        walls[0],
        PositionFrom::LeftCorner,
        600,
        0,
    );
    add(
        &mut p,
        OpeningKind::DoubleDoor,
        walls[4],
        PositionFrom::Centred,
        0,
        45,
    );
    add(
        &mut p,
        OpeningKind::FixedWindow,
        walls[5],
        PositionFrom::Centred,
        0,
        0,
    );
    Command::SetFinish {
        room: id,
        target: FinishTarget::Wall(walls[5]),
        material: Some("paint.sage-green".into()),
    }
    .apply(&mut p)
    .unwrap();
    let room = p.room(id).unwrap().clone();
    let s = solve_room(p.ground(), &room, SolveOptions::default()).unwrap();
    let g = build_room(p.ground(), &room, &s, Unit::Mm).unwrap();
    let scene = build_scene(&room, &g);

    let mut obj = format!(
        "mtllib {}.mtl\n",
        std::path::Path::new(&out)
            .file_name()
            .unwrap()
            .to_string_lossy()
    );
    let mut mtl = String::new();
    for m in &scene.materials {
        let c = m.base_color;
        writeln!(
            mtl,
            "newmtl {}\nKd {} {} {}\nd {}\n",
            m.key,
            c[0],
            c[1],
            c[2],
            1.0 - 0.8 * m.transmission
        )
        .unwrap();
    }
    let mut base = 1;
    for m in &scene.meshes {
        writeln!(
            obj,
            "o {}\nusemtl {}",
            m.id.replace(':', "_"),
            scene.materials[m.material as usize].key
        )
        .unwrap();
        for v in &m.positions {
            writeln!(obj, "v {} {} {}", v[0], v[1], v[2]).unwrap();
        }
        for n in &m.normals {
            writeln!(obj, "vn {} {} {}", n[0], n[1], n[2]).unwrap();
        }
        for t in m.indices.chunks(3) {
            let (a, b, c) = (t[0] + base, t[1] + base, t[2] + base);
            writeln!(obj, "f {a}//{a} {b}//{b} {c}//{c}").unwrap();
        }
        base += m.positions.len() as u32;
    }
    std::fs::write(format!("{out}.obj"), obj).unwrap();
    std::fs::write(format!("{out}.mtl"), mtl).unwrap();
    std::fs::write(format!("{out}.h3ds"), encode(&scene)).unwrap();
    println!(
        "{} meshes, {} triangles; floor {:.2} m², walls net {:.2} m², skirting {:.2} m",
        scene.meshes.len(),
        scene
            .meshes
            .iter()
            .map(|m| m.indices.len() / 3)
            .sum::<usize>(),
        g.quantities.floor_area_m2,
        g.quantities.wall_area_net_m2,
        g.quantities.skirting_m
    );
}
