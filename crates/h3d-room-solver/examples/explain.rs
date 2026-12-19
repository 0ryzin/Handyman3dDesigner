//! Prints the solver's messages for a few typical situations.
//! Run with `cargo run -p h3d-room-solver --example explain`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    missing_debug_implementations,
    dead_code
)]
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

fn show(title: &str, b: &Builder) {
    let s = b.solve();
    println!("== {title}\nstatus: {:?}", s.status);
    for i in &s.issues {
        println!("  [{:?}] {}", i.severity, i.message);
        for sg in &i.suggestions {
            println!("      - {}", sg.message);
        }
    }
    println!();
}

fn main() {
    let mut b = Builder::rectangle(3000, 2000);
    let c = b.room().dimensions[2].id;
    b.set_wall(c, 3010);
    show("Rectangle, wall C entered as 3010 mm", &b);

    let mut b = Builder::rectangle(3000, 2000);
    let c = b.room().dimensions[2].id;
    b.set_wall(c, 3004);
    show("Rectangle, wall C entered as 3004 mm", &b);

    let mut b = Builder::rectangle(3000, 2000);
    b.diagonal(0, 2, 3640, DimensionRole::Reference);
    show("Rectangle, check diagonal measured 3640 mm", &b);

    let mut b = Builder::new(4);
    for (i, v) in [3000, 2000, 3000, 2000].into_iter().enumerate() {
        b.wall(i, v);
    }
    show("Four wall lengths only", &b);

    let mut b = Builder::new(3);
    b.wall(0, 1000);
    b.wall(1, 1000);
    b.wall(2, 5000);
    show("Impossible triangle", &b);
}
