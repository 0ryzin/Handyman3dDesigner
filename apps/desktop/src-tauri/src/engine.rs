//! Proof that the application is wired to the existing Rust engine crates.

use h3d_geometry::build_room;
use h3d_room_authoring::{create_room, BasicShape, RoomSpec};
use h3d_room_model::{Command, Project, RoomType};
use h3d_room_solver::{solve_room, SolveOptions, SolveStatus};
use h3d_units::Length;
use serde::Serialize;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EngineCheck {
    pub width_mm: i64,
    pub depth_mm: i64,
    pub walls: usize,
    pub floor_area_m2: f64,
    pub volume_m3: f64,
}

/// Creates a 4000 x 3000 mm room, solves it and builds its 3D geometry.
pub fn self_check() -> Result<EngineCheck, String> {
    let mut project = Project::new("Engine self-check");
    let level = project.ground().id;
    let spec = RoomSpec::new(
        "Check room",
        RoomType::Kitchen,
        BasicShape::Rectangle {
            width: Length::from_mm(4000),
            depth: Length::from_mm(3000),
        },
    );
    let cmd = create_room(&mut project, level, &spec).map_err(|e| format!("{e:?}"))?;
    let Command::AddRoom { room, .. } = &cmd else {
        return Err("unexpected command".into());
    };
    let id = room.id;
    cmd.apply(&mut project).map_err(|e| format!("{e:?}"))?;
    let room = project.room(id).ok_or("room missing")?;
    let solution = solve_room(project.ground(), room, SolveOptions::default())
        .map_err(|e| format!("{e:?}"))?;
    if solution.status != SolveStatus::Defined {
        return Err(format!("room not fully defined: {:?}", solution.status));
    }
    let geometry = build_room(project.ground(), room, &solution, project.units)
        .map_err(|e| format!("{e:?}"))?;
    Ok(EngineCheck {
        width_mm: 4000,
        depth_mm: 3000,
        walls: room.walls.len(),
        floor_area_m2: geometry.quantities.floor_area_m2,
        volume_m3: geometry.quantities.volume_m3,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn engine_builds_a_four_by_three_room() {
        let c = super::self_check().expect("self check");
        assert_eq!(c.walls, 4);
        assert!(
            (c.floor_area_m2 - 12.0).abs() < 0.001,
            "{}",
            c.floor_area_m2
        );
        assert!(c.volume_m3 > 25.0);
    }
}
