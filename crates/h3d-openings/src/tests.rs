use super::*;

fn host() -> HostWall {
    HostWall {
        length: 3600.0,
        usable_from: 0.0,
        usable_to: 3600.0,
        thickness: 100.0,
        ceiling_height: 2400.0,
    }
}

fn door(kind: OpeningKind) -> Opening {
    new_opening(OpeningId(1), "D1".into(), kind, WallId(7))
}

fn bounds(parts: &[Part], name: &str) -> ([f64; 3], [f64; 3]) {
    let p = parts
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no part {name}"));
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for c in p.corners() {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    (lo, hi)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn span_from_each_reference() {
    let mut o = door(OpeningKind::SingleDoor);
    o.distance = Length::from_mm(200);
    o.position_from = PositionFrom::RightCorner;
    assert_eq!(span(&o, 3600.0), (200.0, 1038.0));
    o.position_from = PositionFrom::LeftCorner;
    assert_eq!(span(&o, 3600.0), (2562.0, 3400.0));
    o.position_from = PositionFrom::Centred;
    assert_eq!(span(&o, 3600.0), (1381.0, 2219.0));
}

#[test]
fn default_door_fits_and_has_no_issues() {
    let o = door(OpeningKind::SingleDoor);
    assert!(validate(&o, &host(), &[], Unit::Mm).is_empty());
}

#[test]
fn closed_leaf_sits_inside_the_lining() {
    for hinge in [HingeSide::Left, HingeSide::Right] {
        for swing in [Swing::Inward, Swing::Outward] {
            let mut o = door(OpeningKind::SingleDoor);
            o.hinge = hinge;
            o.swing = swing;
            o.leaf_open_degrees = 0;
            let parts = components(&o, &host());
            let (s, e) = span(&o, 3600.0);
            let (lo, hi) = bounds(&parts, "leaf");
            assert!(
                near(lo[0], s + LINING + LEAF_GAP) && near(hi[0], e - LINING - LEAF_GAP),
                "{hinge:?} {swing:?} u {lo:?} {hi:?}"
            );
            assert!(near(lo[1], FLOOR_GAP), "bottom");
            let (w0, w1) = if swing == Swing::Inward {
                (0.0, LEAF_THICKNESS)
            } else {
                (100.0 - LEAF_THICKNESS, 100.0)
            };
            assert!(
                near(lo[2], w0) && near(hi[2], w1),
                "{hinge:?} {swing:?} w {lo:?} {hi:?}"
            );
        }
    }
}

#[test]
fn open_leaf_swings_into_the_room_on_its_hinge_side() {
    let mut o = door(OpeningKind::SingleDoor);
    o.leaf_open_degrees = 90;
    let (s, e) = span(&o, 3600.0);
    let leaf_w = e - s - 2.0 * (LINING + LEAF_GAP);
    // Left hinge (seen from inside) = high-u end.
    o.hinge = HingeSide::Left;
    let (lo, hi) = bounds(&components(&o, &host()), "leaf");
    assert!(near(lo[2], -leaf_w) && near(hi[2], 0.0), "w {lo:?} {hi:?}");
    assert!(
        near(hi[0], e - LINING - LEAF_GAP) && near(lo[0], e - LINING - LEAF_GAP - LEAF_THICKNESS)
    );
    // Right hinge = low-u end.
    o.hinge = HingeSide::Right;
    let (lo, hi) = bounds(&components(&o, &host()), "leaf");
    assert!(near(lo[2], -leaf_w) && near(hi[2], 0.0));
    assert!(near(lo[0], s + LINING + LEAF_GAP));
    // Outward opens away from the room, beyond the far face.
    o.swing = Swing::Outward;
    let (lo, hi) = bounds(&components(&o, &host()), "leaf");
    assert!(
        near(lo[2], 100.0) && near(hi[2], 100.0 + leaf_w),
        "outward {lo:?} {hi:?}"
    );
}

#[test]
fn doors_are_closed_by_default() {
    for kind in [OpeningKind::SingleDoor, OpeningKind::DoubleDoor] {
        assert_eq!(door(kind).leaf_open_degrees, 0);
    }
}

#[test]
fn handles_are_on_both_faces_at_handle_height() {
    let o = door(OpeningKind::SingleDoor);
    let parts = components(&o, &host());
    let handles: Vec<&Part> = parts
        .iter()
        .filter(|p| p.role == PartRole::Handle)
        .collect();
    assert_eq!(handles.len(), 2);
    for h in handles {
        let (lo, hi) = bounds(&parts, &h.name);
        assert!(near(lo[1], 1000.0) && near(hi[1], 1020.0));
    }
}

#[test]
fn double_doors_have_two_leaves_meeting_in_the_middle() {
    let mut o = door(OpeningKind::DoubleDoor);
    o.leaf_open_degrees = 0;
    let parts = components(&o, &host());
    let (s, e) = span(&o, 3600.0);
    let (_, r_hi) = bounds(&parts, "leaf-right");
    let (l_lo, _) = bounds(&parts, "leaf-left");
    let gap = l_lo[0] - r_hi[0];
    assert!((LEAF_GAP - 1e-9..6.0).contains(&gap), "{gap}");
    assert!(near((r_hi[0] + l_lo[0]) / 2.0, (s + e) / 2.0));
}

#[test]
fn architraves_are_trimmed_at_corners_and_ceiling() {
    let mut o = door(OpeningKind::SingleDoor);
    o.position_from = PositionFrom::RightCorner;
    o.distance = Length::from_mm(30);
    o.height = Length::from_mm(2380);
    let parts = components(&o, &host());
    let (lo, _) = bounds(&parts, "architrave-right");
    assert!(near(lo[0], 0.0), "trimmed to the corner: {lo:?}");
    let (_, hi) = bounds(&parts, "architrave-left");
    assert!(near(hi[1], 2400.0), "trimmed to the ceiling: {hi:?}");
    o.distance = Length::from_mm(2);
    let parts = components(&o, &host());
    assert!(
        !parts.iter().any(|p| p.name == "architrave-right"),
        "a 2 mm sliver is left out"
    );
}

#[test]
fn narrow_double_door_leaves_never_collide_while_swinging() {
    let mut o = door(OpeningKind::DoubleDoor);
    o.width = Length::from_mm(600);
    let (s, e) = span(&o, 3600.0);
    let mid = (s + e) / 2.0;
    for deg in 0..=120 {
        o.leaf_open_degrees = deg;
        let parts = components(&o, &host());
        let (_, r_hi) = bounds(&parts, "leaf-right");
        let (l_lo, _) = bounds(&parts, "leaf-left");
        assert!(
            r_hi[0] < mid && l_lo[0] > mid,
            "{deg}°: {} / {}",
            r_hi[0],
            l_lo[0]
        );
    }
}

#[test]
fn window_parts_are_within_opening_and_wall() {
    let o = new_opening(
        OpeningId(2),
        "W1".into(),
        OpeningKind::CasementWindow,
        WallId(7),
    );
    let parts = components(&o, &host());
    let (s, e) = span(&o, 3600.0);
    for p in &parts {
        let (lo, hi) = bounds(&parts, &p.name);
        match p.role {
            PartRole::WindowFrame | PartRole::Glass => {
                assert!(lo[0] >= s - 1e-6 && hi[0] <= e + 1e-6, "{}", p.name);
                assert!(
                    lo[1] >= 900.0 - 1e-6 && hi[1] <= 1950.0 + 1e-6,
                    "{}",
                    p.name
                );
                assert!(lo[2] >= 0.0 && hi[2] <= 100.0, "{}", p.name);
            }
            PartRole::WindowBoard => {
                assert!(near(lo[1], 900.0) && near(lo[2], -BOARD_NOSING));
            }
            _ => {}
        }
    }
    assert_eq!(
        parts.iter().filter(|p| p.role == PartRole::Glass).count(),
        2
    );
}

#[test]
fn validation_messages() {
    let h = host();
    let mut o = door(OpeningKind::SingleDoor);
    o.position_from = PositionFrom::RightCorner;
    o.distance = Length::from_mm(3000);
    let issues = validate(&o, &h, &[], Unit::Mm);
    assert_eq!(issues[0].severity, OpeningSeverity::Error);
    assert!(
        issues[0].message.contains("runs past the end of the wall"),
        "{issues:?}"
    );
    assert!(issues[0].message.contains("2762 mm"), "{issues:?}");

    o.distance = Length::from_mm(30);
    let issues = validate(&o, &h, &[], Unit::Mm);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].severity, OpeningSeverity::Warning);
    assert!(issues[0].message.contains("architrave"));

    let mut tall = door(OpeningKind::SingleDoor);
    tall.height = Length::from_mm(2500);
    let issues = validate(&tall, &h, &[], Unit::Cm);
    assert!(
        issues[0].message.contains("above the 240.0 cm ceiling"),
        "{issues:?}"
    );

    let mut wide = door(OpeningKind::DoubleDoor);
    wide.width = Length::from_mm(4000);
    let issues = validate(&wide, &h, &[], Unit::Mm);
    assert!(
        issues[0].message.contains("only has 3600 mm available"),
        "{issues:?}"
    );

    let mut a = door(OpeningKind::SingleDoor);
    a.position_from = PositionFrom::RightCorner;
    a.distance = Length::from_mm(500);
    let mut b = new_opening(
        OpeningId(2),
        "W1".into(),
        OpeningKind::CasementWindow,
        WallId(7),
    );
    b.position_from = PositionFrom::RightCorner;
    b.distance = Length::from_mm(1000);
    let issues = validate(&b, &h, &[&a], Unit::Mm);
    assert!(issues[0].message.contains("overlaps D1"), "{issues:?}");
    b.distance = Length::from_mm(1400);
    let issues = validate(&b, &h, &[&a], Unit::Mm);
    assert!(
        issues.iter().any(|i| i.message.contains("will clash")),
        "{issues:?}"
    );
    b.distance = Length::from_mm(1600);
    assert!(validate(&b, &h, &[&a], Unit::Mm).is_empty());
    // Touching openings leave no wall between them: refused.
    b.distance = Length::from_mm(1338);
    let issues = validate(&b, &h, &[&a], Unit::Mm);
    assert_eq!(issues[0].severity, OpeningSeverity::Error);
    assert!(
        issues[0].message.contains(
            "at least 50 mm of wall between W1 (casement window) and D1 (currently 0 mm)"
        ),
        "{issues:?}"
    );

    let mut win = new_opening(
        OpeningId(3),
        "W2".into(),
        OpeningKind::FixedWindow,
        WallId(7),
    );
    win.sill_height = Length::ZERO;
    assert!(validate(&win, &h, &[], Unit::Mm)[0]
        .message
        .contains("sill height"));
}

#[test]
fn labels_count_up() {
    let mut room = Room {
        id: RoomId(1),
        name: "r".into(),
        room_type: RoomType::Other,
        corners: vec![],
        walls: vec![],
        ceiling_height: Length::from_mm(2400),
        dimensions: vec![],
        openings: vec![],
        finishes: Finishes::default(),
        template: None,
    };
    assert_eq!(next_label(&room, OpeningKind::SingleDoor), "D1");
    room.openings.push(door(OpeningKind::SingleDoor));
    assert_eq!(next_label(&room, OpeningKind::DoubleDoor), "D2");
    assert_eq!(next_label(&room, OpeningKind::FixedWindow), "W1");
}

#[test]
fn door_leaves_are_panelled_on_both_faces_and_swing_with_the_leaf() {
    let mut o = door(OpeningKind::SingleDoor);
    let parts = components(&o, &host());
    for side in ["room", "far"] {
        for piece in [
            "stile-hinge",
            "stile-latch",
            "rail-bottom",
            "rail-middle",
            "rail-top",
        ] {
            let name = format!("leaf-{piece}-{side}");
            assert!(parts.iter().any(|p| p.name == name), "missing {name}");
        }
    }
    // Opened, the panels turn with the leaf: their yaw matches the leaf's.
    o.leaf_open_degrees = 90;
    let parts = components(&o, &host());
    let leaf_yaw = parts.iter().find(|p| p.name == "leaf").map(|p| p.yaw);
    for p in parts.iter().filter(|p| p.name.starts_with("leaf-stile")) {
        assert_eq!(Some(p.yaw), leaf_yaw, "{}", p.name);
    }
}

#[test]
fn casement_windows_have_an_opening_sash_with_its_handle_in_front() {
    let o = new_opening(
        OpeningId(2),
        "W1".into(),
        OpeningKind::CasementWindow,
        WallId(7),
    );
    let parts = components(&o, &host());
    for name in ["sash-right", "sash-left", "sash-head", "sash-bottom"] {
        assert!(parts.iter().any(|p| p.name == name), "missing {name}");
    }
    let (_, sash_hi) = bounds(&parts, "sash-right");
    let (sash_lo, _) = bounds(&parts, "sash-right");
    let (_, handle_hi) = bounds(&parts, "handle");
    assert!(
        handle_hi[2] <= sash_lo[2] + 1e-9,
        "handle stands in front of the sash"
    );
    assert!(sash_hi[2] > sash_lo[2]);
}
