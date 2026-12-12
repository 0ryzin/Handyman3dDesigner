//! End-to-end tests of the room solver on realistic rooms.

use h3d_room_model::*;
use h3d_room_solver::*;
use h3d_units::{Angle, Length, MeasureMethod};

struct Builder {
    project: Project,
    room: RoomId,
}

impl Builder {
    /// Room with `n` walls and no dimensions.
    fn new(n: usize) -> Self {
        let mut p = Project::new("t");
        let level = p.ground().id;
        let corners: Vec<Corner> = (0..n)
            .map(|i| Corner {
                id: p.ids.corner(),
                label: (i + 1).to_string(),
            })
            .collect();
        let walls: Vec<Wall> = (0..n)
            .map(|i| Wall {
                id: p.ids.wall(),
                label: ((b'A' + i as u8) as char).to_string(),
                start: corners[i].id,
                end: corners[(i + 1) % n].id,
                thickness: Length::from_mm(100),
                alignment: WallAlignment::Interior,
                construction: WallConstruction::Solid,
            })
            .collect();
        let id = p.ids.room();
        let room = Room {
            id,
            name: "Room".into(),
            room_type: RoomType::Other,
            corners: corners.iter().map(|c| c.id).collect(),
            walls: walls.iter().map(|w| w.id).collect(),
            ceiling_height: Length::from_mm(2400),
            dimensions: vec![],
            openings: vec![],
            finishes: Finishes::default(),
            template: None,
        };
        Command::AddRoom {
            level,
            corners,
            walls,
            room: Box::new(room),
        }
        .apply(&mut p)
        .expect("add room");
        Builder {
            project: p,
            room: id,
        }
    }

    fn room(&self) -> &Room {
        self.project.room(self.room).expect("room")
    }

    fn push(
        &mut self,
        target: DimensionTarget,
        value: DimensionValue,
        role: DimensionRole,
        source: DimensionSource,
        method: MeasureMethod,
    ) -> DimensionId {
        let id = self.project.ids.dimension();
        Command::SetDimension {
            room: self.room,
            dimension: Dimension {
                id,
                target,
                value,
                role,
                source,
                method,
            },
        }
        .apply(&mut self.project)
        .expect("dim");
        id
    }

    fn wall(&mut self, i: usize, mm: i64) -> DimensionId {
        self.wall_src(i, mm, DimensionSource::User)
    }

    fn wall_src(&mut self, i: usize, mm: i64, source: DimensionSource) -> DimensionId {
        let w = self.room().walls[i];
        self.push(
            DimensionTarget::WallLength(w),
            DimensionValue::Length(Length::from_mm(mm)),
            DimensionRole::Driving,
            source,
            MeasureMethod::Tape,
        )
    }

    fn square_assumption(&mut self, i: usize) -> DimensionId {
        let c = self.room().corners[i];
        self.push(
            DimensionTarget::InteriorAngle(c),
            DimensionValue::Angle(Angle::RIGHT),
            DimensionRole::Driving,
            DimensionSource::TemplateAssumption,
            MeasureMethod::Nominal,
        )
    }

    fn angle(&mut self, i: usize, deg: f64) -> DimensionId {
        let c = self.room().corners[i];
        self.push(
            DimensionTarget::InteriorAngle(c),
            DimensionValue::Angle(Angle::from_degrees_f64(deg)),
            DimensionRole::Driving,
            DimensionSource::User,
            MeasureMethod::Tape,
        )
    }

    fn diagonal(&mut self, a: usize, b: usize, mm: i64, role: DimensionRole) -> DimensionId {
        let (ca, cb) = (self.room().corners[a], self.room().corners[b]);
        self.push(
            DimensionTarget::CornerDistance(ca, cb),
            DimensionValue::Length(Length::from_mm(mm)),
            role,
            DimensionSource::User,
            MeasureMethod::Tape,
        )
    }

    /// Rectangle as the Basic Shapes template creates it.
    fn rectangle(w: i64, d: i64) -> Self {
        let mut b = Builder::new(4);
        for (i, v) in [w, d, w, d].into_iter().enumerate() {
            b.wall_src(i, v, DimensionSource::TemplateParameter);
        }
        for i in 0..4 {
            b.square_assumption(i);
        }
        b
    }

    fn solve(&self) -> RoomSolution {
        solve_room(self.project.ground(), self.room(), SolveOptions::default()).expect("solve")
    }

    fn set_wall(&mut self, dim: DimensionId, mm: i64) {
        let mut d = self.room().dimension(dim).expect("dim").clone();
        d.value = DimensionValue::Length(Length::from_mm(mm));
        d.source = DimensionSource::User;
        Command::SetDimension {
            room: self.room,
            dimension: d,
        }
        .apply(&mut self.project)
        .expect("set");
    }
}

fn close(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

#[test]
fn rectangle_is_fully_defined_with_exact_derived_values() {
    let s = Builder::rectangle(3000, 2000).solve();
    assert_eq!(s.status, SolveStatus::Defined);
    assert!(s.issues.is_empty(), "{:?}", s.issues);
    assert_eq!(s.wall_length(0), Length::from_mm(3000));
    assert_eq!(s.wall_length(1), Length::from_mm(2000));
    assert_eq!(s.interior_angle(2), Angle::RIGHT);
    assert!(close(s.floor_area_mm2(), 6.0e6, 1.0));
    assert_eq!(s.perimeter(), Length::from_mm(10_000));
    // Derived diagonal: √(3000² + 2000²) = 3605.551… mm → shown "≈ 3606 mm".
    let diag = s.distance(0, 2);
    assert_eq!(diag.round_mm(), 3606);
    assert_eq!(format!("{diag}"), "≈ 3606 mm");
    assert!(s.checks.iter().all(|c| c.agrees));
}

#[test]
fn conflicting_opposite_walls_are_explained() {
    let mut b = Builder::rectangle(3000, 2000);
    let c_dim = b.room().dimensions[2].id;
    b.set_wall(c_dim, 3010);
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Conflict);
    let issue = &s.issues[0];
    assert_eq!(issue.severity, Severity::Error);
    assert!(
        issue.message.contains("can't all be right"),
        "{}",
        issue.message
    );
    assert!(
        issue.message.contains("wall C (3010 mm)"),
        "{}",
        issue.message
    );
    // Most likely single causes: wall A or wall C is wrong; both fully fix the room.
    let msgs: Vec<&str> = issue
        .suggestions
        .iter()
        .map(|s| s.message.as_str())
        .collect();
    assert!(msgs[0].starts_with("Re-check wall"), "{msgs:?}");
    assert!(
        msgs.iter()
            .any(|m| m.contains("Re-check wall C") && m.contains("3000 mm, not 3010 mm")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("Re-check wall A") && m.contains("3010 mm, not 3000 mm")),
        "{msgs:?}"
    );
    // And the shape assumption itself is offered.
    assert!(issue
        .suggestions
        .iter()
        .any(|s| s.action == SuggestedAction::DropShapeAssumptions));
}

#[test]
fn small_differences_within_tolerance_are_accepted_and_noted() {
    let mut b = Builder::rectangle(3000, 2000);
    let c_dim = b.room().dimensions[2].id;
    b.set_wall(c_dim, 3004);
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Defined, "{:?}", s.issues);
    // Averaged to ≈ 3002 mm; no error, only information.
    assert!(s.issues.iter().all(|i| i.severity == Severity::Info));
    assert!(s
        .issues
        .iter()
        .any(|i| i.message.contains("within normal measuring accuracy")));
    assert_eq!(s.wall_length(0).round_mm(), 3002);
}

#[test]
fn reference_diagonal_within_tolerance_passes() {
    let mut b = Builder::rectangle(3000, 2000);
    let r = b.diagonal(0, 2, 3607, DimensionRole::Reference);
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Defined);
    assert!(s.issues.is_empty(), "{:?}", s.issues);
    let check = s.checks.iter().find(|c| c.dimension == r).expect("check");
    assert!(check.agrees);
    assert_eq!(check.role, DimensionRole::Reference);
}

#[test]
fn reference_diagonal_mismatch_suggests_out_of_square_corner() {
    let mut b = Builder::rectangle(3000, 2000);
    b.diagonal(0, 2, 3640, DimensionRole::Reference);
    let s = b.solve();
    // A reference never moves the room.
    assert_eq!(s.status, SolveStatus::Defined);
    assert_eq!(s.wall_length(0), Length::from_mm(3000));
    let issue = s
        .issues
        .iter()
        .find(|i| i.severity == Severity::Warning)
        .expect("warning");
    assert!(issue.message.contains("3640 mm"), "{}", issue.message);
    assert!(issue.message.contains("≈ 3606 mm"), "{}", issue.message);
    assert!(issue.message.contains("allowed ±3 mm"), "{}", issue.message);
    let msgs: Vec<&str> = issue
        .suggestions
        .iter()
        .map(|s| s.message.as_str())
        .collect();
    assert!(
        msgs[0].contains("out of square") && msgs[0].contains("corner 2 ≈ 91.2°"),
        "{msgs:?}"
    );
    assert!(
        msgs.last().expect("last").contains("re-check the diagonal"),
        "{msgs:?}"
    );
}

#[test]
fn lengths_only_quadrilateral_is_under_defined_and_suggests_a_diagonal() {
    let mut b = Builder::new(4);
    for (i, v) in [3000, 2000, 3000, 2000].into_iter().enumerate() {
        b.wall(i, v);
    }
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::UnderDefined { free_movements: 1 });
    let issue = &s.issues[0];
    assert_eq!(issue.severity, Severity::Warning);
    assert_eq!(issue.suggestions.len(), 1);
    assert!(
        issue.suggestions[0].message.contains("diagonal"),
        "{:?}",
        issue.suggestions
    );
    // The plausible shape shown still honours every measurement.
    assert!(s.checks.iter().all(|c| c.agrees));
}

#[test]
fn surveyed_irregular_room_is_recovered_from_lengths_and_diagonal() {
    // A real out-of-square room (interior corners, mm), counter-clockwise.
    let truth: [[f64; 2]; 4] = [[0.0, 0.0], [3512.0, 0.0], [3540.0, 2687.0], [-21.0, 2650.0]];
    let d = |a: usize, b: usize| {
        let (p, q) = (truth[a], truth[b]);
        ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2))
            .sqrt()
            .round() as i64
    };
    let mut b = Builder::new(4);
    for i in 0..4 {
        b.wall(i, d(i, (i + 1) % 4));
    }
    b.diagonal(0, 2, d(0, 2), DimensionRole::Driving);
    b.diagonal(1, 3, d(1, 3), DimensionRole::Reference);
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Defined, "{:?}", s.issues);
    assert!(
        s.issues.iter().all(|i| i.severity == Severity::Info),
        "{:?}",
        s.issues
    );
    for i in 0..4 {
        for j in (i + 1)..4 {
            assert!(
                (s.distance(i, j).mm_f64() - d(i, j) as f64).abs() < 1.5,
                "{i}-{j}"
            );
        }
    }
    assert!(s.interior_angle(0).degrees() > 90.0);
}

#[test]
fn l_shaped_room_with_reflex_corner() {
    // 4000 x 3000 with a 1500 x 1200 notch at top-right.
    let lens = [4000, 1800, 1500, 1200, 2500, 3000];
    let angles = [90.0, 90.0, 90.0, 270.0, 90.0, 90.0];
    let mut b = Builder::new(6);
    for (i, l) in lens.into_iter().enumerate() {
        b.wall(i, l);
    }
    for (i, a) in angles.into_iter().enumerate().skip(1) {
        b.angle(i, a);
    }
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Defined, "{:?}", s.issues);
    assert!(close(s.interior_angle(3).degrees(), 270.0, 1e-6));
    assert!(close(
        s.floor_area_mm2(),
        4000.0 * 3000.0 - 1500.0 * 1200.0,
        1.0
    ));
}

#[test]
fn triangle_from_three_lengths() {
    let mut b = Builder::new(3);
    b.wall(0, 3000);
    b.wall(1, 4000);
    b.wall(2, 5000);
    let s = b.solve();
    assert_eq!(s.status, SolveStatus::Defined);
    assert!(close(s.interior_angle(1).degrees(), 90.0, 1e-6));
}

#[test]
fn impossible_triangle_is_reported() {
    let mut b = Builder::new(3);
    b.wall(0, 1000);
    b.wall(1, 1000);
    b.wall(2, 5000);
    let s = b.solve();
    assert!(
        matches!(s.status, SolveStatus::Conflict | SolveStatus::Invalid),
        "{:?}",
        s.status
    );
    assert!(s.issues.iter().any(|i| i.severity == Severity::Error));
}

#[test]
fn no_measurements_at_all_is_under_defined_not_a_crash() {
    let s = Builder::new(4).solve();
    assert!(matches!(
        s.status,
        SolveStatus::UnderDefined { free_movements: 5 }
    ));
    let suggestions = &s.issues[0].suggestions;
    assert_eq!(suggestions.len(), 5, "{suggestions:?}");
}

#[test]
fn laser_measurements_use_tighter_tolerance() {
    let mut b = Builder::rectangle(3000, 2000);
    let c = b.room().corners[0];
    let c2 = b.room().corners[2];
    b.push(
        DimensionTarget::CornerDistance(c, c2),
        DimensionValue::Length(Length::from_mm(3609)),
        DimensionRole::Reference,
        DimensionSource::User,
        MeasureMethod::Laser,
    );
    // 3609 vs 3605.55: within ±3 tape but not ±2 laser… (3.45 mm out) → warning both ways;
    // 3608 is within tape (2.45) but outside laser (±2).
    let s = b.solve();
    assert!(
        s.issues.iter().any(|i| i.message.contains("allowed ±2 mm")),
        "{:?}",
        s.issues
    );
}
