//! Every basic shape produces a fully defined room whose solved geometry
//! matches the entered measurements.

use h3d_room_authoring::*;
use h3d_room_model::*;
use h3d_room_solver::{solve_room, SolveOptions, SolveStatus};
use h3d_units::{parse_length, Length, Unit};

fn mm(v: i64) -> Length {
    Length::from_mm(v)
}

fn build(shape: BasicShape) -> (Project, History, RoomId) {
    let mut p = Project::new("Test job");
    let mut h = History::default();
    let level = p.ground().id;
    let spec = RoomSpec::new("Room", RoomType::LivingRoom, shape);
    let cmd = create_room(&mut p, level, &spec).expect("create");
    let Command::AddRoom { room, .. } = &cmd else {
        unreachable!()
    };
    let id = room.id;
    h.execute(&mut p, "Create room", cmd).expect("apply");
    (p, h, id)
}

fn check_shape(shape: BasicShape, expected_area_mm2: f64) {
    let outline = shape.outline();
    let (p, _, id) = build(shape.clone());
    let room = p.room(id).expect("room");
    let s = solve_room(p.ground(), room, SolveOptions::default()).expect("solve");
    assert_eq!(
        s.status,
        SolveStatus::Defined,
        "{}: {:?}",
        shape.kind(),
        s.issues
    );
    assert!(s.issues.is_empty(), "{}: {:?}", shape.kind(), s.issues);
    assert!(
        (s.floor_area_mm2() - expected_area_mm2).abs() < 1.0,
        "{}: area {} vs {}",
        shape.kind(),
        s.floor_area_mm2(),
        expected_area_mm2
    );
    // Solved corners match the exact outline (to well under a millimetre).
    for (c, (x, y)) in s.corners.iter().zip(&outline) {
        assert!(
            (c.position[0] - x.mm_f64()).abs() < 0.01,
            "{}: x",
            shape.kind()
        );
        assert!(
            (c.position[1] - y.mm_f64()).abs() < 0.01,
            "{}: y",
            shape.kind()
        );
    }
    assert_eq!(room.template.as_ref().expect("template").kind, shape.kind());
}

#[test]
fn rectangle() {
    check_shape(
        BasicShape::Rectangle {
            width: mm(3600),
            depth: mm(2450),
        },
        3600.0 * 2450.0,
    );
}

#[test]
fn square() {
    check_shape(BasicShape::Square { side: mm(2000) }, 4.0e6);
}

#[test]
fn chamfered_rectangle() {
    check_shape(
        BasicShape::ChamferedRectangle {
            width: mm(4000),
            depth: mm(3000),
            chamfer_along_back: mm(800),
            chamfer_along_side: mm(600),
        },
        12.0e6 - 0.5 * 800.0 * 600.0,
    );
}

#[test]
fn l_shape() {
    check_shape(
        BasicShape::LShape {
            width: mm(5000),
            depth: mm(4000),
            cut_width: mm(2000),
            cut_depth: mm(1500),
        },
        20.0e6 - 3.0e6,
    );
}

#[test]
fn recess_and_projection() {
    check_shape(
        BasicShape::RectangleWithRecess {
            width: mm(4000),
            depth: mm(3500),
            feature_width: mm(1200),
            feature_depth: mm(600),
            offset_from_left: mm(400),
        },
        14.0e6 + 1200.0 * 600.0,
    );
    check_shape(
        BasicShape::RectangleWithProjection {
            width: mm(4200),
            depth: mm(3800),
            feature_width: mm(1400),
            feature_depth: mm(350),
            offset_from_left: mm(1400),
        },
        4200.0 * 3800.0 - 1400.0 * 350.0,
    );
}

#[test]
fn typed_values_in_any_unit_give_the_same_room() {
    let a = BasicShape::Rectangle {
        width: parse_length("3.6 m", Unit::Mm).expect("p"),
        depth: parse_length("245cm", Unit::Mm).expect("p"),
    };
    let b = BasicShape::Rectangle {
        width: parse_length("3600", Unit::Mm).expect("p"),
        depth: parse_length("2.45", Unit::M).expect("p"),
    };
    assert_eq!(a, b);
}

#[test]
fn labels_and_dimension_roles() {
    let (p, _, id) = build(BasicShape::Rectangle {
        width: mm(3000),
        depth: mm(2000),
    });
    let room = p.room(id).expect("room");
    let labels: Vec<&str> = room
        .walls
        .iter()
        .map(|w| p.ground().walls[w].label.as_str())
        .collect();
    assert_eq!(labels, ["A", "B", "C", "D"]);
    let lengths = room
        .dimensions
        .iter()
        .filter(|d| d.source == DimensionSource::TemplateParameter)
        .count();
    let assumptions = room
        .dimensions
        .iter()
        .filter(|d| d.source == DimensionSource::TemplateAssumption)
        .count();
    assert_eq!((lengths, assumptions), (4, 4));
    assert!(room
        .dimensions
        .iter()
        .all(|d| d.role == DimensionRole::Driving));
}

#[test]
fn undo_removes_created_room() {
    let (mut p, mut h, _) = build(BasicShape::Square { side: mm(2500) });
    h.undo(&mut p).expect("undo");
    assert!(p.ground().rooms.is_empty());
    assert!(p.ground().walls.is_empty());
}

#[test]
fn invalid_inputs_have_clear_messages() {
    let err = |shape: BasicShape| {
        shape
            .validate(Unit::Mm)
            .expect_err("should fail")
            .to_string()
    };
    assert_eq!(
        err(BasicShape::Rectangle {
            width: mm(0),
            depth: mm(2000)
        }),
        "The width must be at least 100 mm."
    );
    assert!(err(BasicShape::Rectangle {
        width: mm(60_000),
        depth: mm(2000)
    })
    .contains("can't be more than"));
    let m = err(BasicShape::LShape {
        width: mm(3000),
        depth: mm(3000),
        cut_width: mm(3000),
        cut_depth: mm(1000),
    });
    assert!(m.contains("smaller than the room"), "{m}");
    let m = err(BasicShape::RectangleWithRecess {
        width: mm(3000),
        depth: mm(3000),
        feature_width: mm(1500),
        feature_depth: mm(500),
        offset_from_left: mm(1450),
    });
    assert!(m.contains("doesn't fit on the back wall"), "{m}");
    let m = err(BasicShape::ChamferedRectangle {
        width: mm(3000),
        depth: mm(3000),
        chamfer_along_back: mm(2950),
        chamfer_along_side: mm(500),
    });
    assert!(m.contains("angled corner"), "{m}");
    // Messages follow the user's unit.
    let m = BasicShape::Square { side: mm(50) }
        .validate(Unit::M)
        .expect_err("fail")
        .to_string();
    assert_eq!(m, "The side must be at least 0.100 m.");

    let mut p = Project::new("x");
    let level = p.ground().id;
    let mut spec = RoomSpec::new(
        "R",
        RoomType::Kitchen,
        BasicShape::Square { side: mm(3000) },
    );
    spec.ceiling_height = mm(900);
    assert!(create_room(&mut p, level, &spec)
        .expect_err("fail")
        .to_string()
        .contains("ceiling height"));
}
