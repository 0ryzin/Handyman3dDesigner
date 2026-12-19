//! Model data types.

use crate::ids::*;
use h3d_units::{Angle, Length, MeasureMethod, Unit};
use std::collections::BTreeMap;

/// A design project.
#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    /// Project name shown to the user.
    pub name: String,
    /// The user's preferred unit for input and display.
    pub units: Unit,
    /// Levels (storeys). M1a uses a single level.
    pub levels: Vec<Level>,
    /// ID allocator (persisted with the project).
    pub ids: IdAllocator,
}

impl Project {
    /// A new, empty project with one ground-floor level.
    pub fn new(name: impl Into<String>) -> Self {
        let mut ids = IdAllocator::default();
        let level = Level::new(ids.level(), "Ground floor");
        Project {
            name: name.into(),
            units: Unit::Mm,
            levels: vec![level],
            ids,
        }
    }

    /// The level with the given ID.
    pub fn level(&self, id: LevelId) -> Option<&Level> {
        self.levels.iter().find(|l| l.id == id)
    }

    /// Mutable access to a level.
    pub fn level_mut(&mut self, id: LevelId) -> Option<&mut Level> {
        self.levels.iter_mut().find(|l| l.id == id)
    }

    /// The first level (ground floor).
    pub fn ground(&self) -> &Level {
        &self.levels[0]
    }

    /// Finds the level containing a room.
    pub fn level_of_room(&self, room: RoomId) -> Option<&Level> {
        self.levels.iter().find(|l| l.rooms.contains_key(&room))
    }

    /// Finds a room anywhere in the project.
    pub fn room(&self, room: RoomId) -> Option<&Room> {
        self.levels.iter().find_map(|l| l.rooms.get(&room))
    }
}

/// A storey: wall graph (corners + walls) and the rooms built from it.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    /// ID.
    pub id: LevelId,
    /// Name, e.g. "Ground floor".
    pub name: String,
    /// Floor elevation of the level.
    pub elevation: Length,
    /// Wall-graph corners.
    pub corners: BTreeMap<CornerId, Corner>,
    /// Walls.
    pub walls: BTreeMap<WallId, Wall>,
    /// Rooms.
    pub rooms: BTreeMap<RoomId, Room>,
}

impl Level {
    /// An empty level.
    pub fn new(id: LevelId, name: impl Into<String>) -> Self {
        Level {
            id,
            name: name.into(),
            elevation: Length::ZERO,
            corners: BTreeMap::new(),
            walls: BTreeMap::new(),
            rooms: BTreeMap::new(),
        }
    }
}

/// A wall-graph node. Positions are *solved* from dimensions by the room
/// solver; the model only stores identity and an optional label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Corner {
    /// ID.
    pub id: CornerId,
    /// User-facing label (e.g. "1" or "A/B").
    pub label: String,
}

/// Which face of the wall its length refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WallAlignment {
    /// Length measured along the interior face (default: tradespeople measure inside).
    #[default]
    Interior,
}

/// Construction type (affects fixing advice later; not geometry in M1a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WallConstruction {
    /// Solid masonry.
    #[default]
    Solid,
    /// Stud partition.
    Stud,
    /// External cavity wall.
    Cavity,
}

/// A straight wall between two corners.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wall {
    /// ID.
    pub id: WallId,
    /// User-facing label (A, B, C… within its room).
    pub label: String,
    /// Start corner.
    pub start: CornerId,
    /// End corner.
    pub end: CornerId,
    /// Wall thickness.
    pub thickness: Length,
    /// Which face the length is measured on.
    pub alignment: WallAlignment,
    /// Construction type.
    pub construction: WallConstruction,
}

/// Room type (a property of the room; selects a room-type pack later).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum RoomType {
    /// Kitchen.
    Kitchen,
    /// Bathroom.
    Bathroom,
    /// En-suite.
    EnSuite,
    /// Shower room.
    ShowerRoom,
    /// Cloakroom.
    Cloakroom,
    /// Bedroom.
    Bedroom,
    /// Dressing room / walk-in wardrobe.
    DressingRoom,
    /// Living room.
    LivingRoom,
    /// Dining room.
    DiningRoom,
    /// Utility room.
    UtilityRoom,
    /// Conservatory.
    Conservatory,
    /// Home office.
    HomeOffice,
    /// Hallway.
    Hallway,
    /// Garage.
    Garage,
    /// Anything else.
    #[default]
    Other,
}

/// Surface finish keys (material library keys, e.g. `"paint.warm-white"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finishes {
    /// Default finish for all wall interior faces.
    pub walls: String,
    /// Per-wall overrides.
    pub wall_overrides: BTreeMap<WallId, String>,
    /// Floor finish.
    pub floor: String,
    /// Ceiling finish.
    pub ceiling: String,
}

impl Default for Finishes {
    /// Real-material defaults: painted plaster walls and ceiling, oak floor.
    fn default() -> Self {
        Finishes {
            walls: "paint.warm-white".into(),
            wall_overrides: BTreeMap::new(),
            floor: "floor.oak-natural".into(),
            ceiling: "paint.ceiling-white".into(),
        }
    }
}

/// Which surface of a room a finish applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishTarget {
    /// All walls (default wall finish).
    AllWalls,
    /// One wall's interior face.
    Wall(WallId),
    /// Floor.
    Floor,
    /// Ceiling.
    Ceiling,
}

/// The basic-shape or layout template a room was created from. Kept while the
/// room still matches it, so the simple form remains available.
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateInfo {
    /// Template identifier, e.g. `"basic.rectangle"`.
    pub kind: String,
    /// Named parameters as entered by the user.
    pub params: BTreeMap<String, Length>,
}

/// A room: a closed, counter-clockwise loop of walls on one level.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// ID.
    pub id: RoomId,
    /// Name, e.g. "Bathroom".
    pub name: String,
    /// Room type.
    pub room_type: RoomType,
    /// Corners in loop order (counter-clockwise; corner `i` is the start of wall `i`).
    pub corners: Vec<CornerId>,
    /// Walls in loop order (wall `i` runs from corner `i` to corner `i+1`).
    pub walls: Vec<WallId>,
    /// Flat ceiling height (zones and slopes come in M2).
    pub ceiling_height: Length,
    /// All dimensions (driving, derived-on-demand are not stored, reference).
    pub dimensions: Vec<Dimension>,
    /// Doors, windows and openings hosted by this room's walls.
    pub openings: Vec<Opening>,
    /// Surface finishes.
    pub finishes: Finishes,
    /// Creation template, while the room still matches it.
    pub template: Option<TemplateInfo>,
}

impl Room {
    /// Index of a wall in the loop.
    pub fn wall_index(&self, wall: WallId) -> Option<usize> {
        self.walls.iter().position(|w| *w == wall)
    }

    /// Finds an opening.
    pub fn opening(&self, id: OpeningId) -> Option<&Opening> {
        self.openings.iter().find(|o| o.id == id)
    }

    /// Finds a dimension.
    pub fn dimension(&self, id: DimensionId) -> Option<&Dimension> {
        self.dimensions.iter().find(|d| d.id == id)
    }

    /// The finish key of a wall's interior face.
    pub fn wall_finish(&self, wall: WallId) -> &str {
        self.finishes
            .wall_overrides
            .get(&wall)
            .map(String::as_str)
            .unwrap_or(&self.finishes.walls)
    }
}

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionTarget {
    /// Length of a wall (on the face given by its alignment).
    WallLength(WallId),
    /// Interior angle at a corner of a room (between the incoming and outgoing wall).
    InteriorAngle(CornerId),
    /// Straight distance between two corners (e.g. a diagonal).
    CornerDistance(CornerId, CornerId),
}

/// A dimension's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionValue {
    /// A length.
    Length(Length),
    /// An angle.
    Angle(Angle),
}

/// The role of a dimension (see architecture 05 §3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionRole {
    /// Defines the geometry; the solver must satisfy it.
    Driving,
    /// A site measurement used only to check the room; never moves geometry.
    Reference,
}

/// Where a dimension came from (affects how conflicts are explained).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionSource {
    /// Typed by the user.
    User,
    /// Implied by a template, e.g. "corners of a rectangle are square".
    /// These are *assumptions*, explained differently from measurements.
    TemplateAssumption,
    /// Computed from template parameters the user entered (e.g. wall B of a
    /// chamfered rectangle = width − chamfer leg).
    TemplateParameter,
}

/// A measurement attached to a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dimension {
    /// ID.
    pub id: DimensionId,
    /// What is measured.
    pub target: DimensionTarget,
    /// Value.
    pub value: DimensionValue,
    /// Role.
    pub role: DimensionRole,
    /// Source.
    pub source: DimensionSource,
    /// How it was measured (sets the expected accuracy).
    pub method: MeasureMethod,
}

/// Kind of opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpeningKind {
    /// Single hinged door.
    SingleDoor,
    /// Double (French) doors.
    DoubleDoor,
    /// Side- or top-hung casement window.
    CasementWindow,
    /// Fixed (non-opening) window.
    FixedWindow,
    /// Opening without a door.
    SquareOpening,
}

impl OpeningKind {
    /// True for doors and openings that reach the floor.
    pub const fn is_floor_level(self) -> bool {
        matches!(
            self,
            OpeningKind::SingleDoor | OpeningKind::DoubleDoor | OpeningKind::SquareOpening
        )
    }

    /// True for windows.
    pub const fn is_window(self) -> bool {
        matches!(self, OpeningKind::CasementWindow | OpeningKind::FixedWindow)
    }

    /// User-facing name.
    pub const fn display_name(self) -> &'static str {
        match self {
            OpeningKind::SingleDoor => "Single door",
            OpeningKind::DoubleDoor => "Double doors",
            OpeningKind::CasementWindow => "Casement window",
            OpeningKind::FixedWindow => "Fixed window",
            OpeningKind::SquareOpening => "Opening (no door)",
        }
    }
}

/// Which end of the host wall an opening's position is measured from.
/// "Left" and "right" are as seen from inside the room facing the wall:
/// the wall's *end* corner is on the left, its *start* corner on the right
/// (walls run counter-clockwise).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionFrom {
    /// Measured from the corner on the left (the wall's end corner).
    LeftCorner,
    /// Measured from the corner on the right (the wall's start corner).
    RightCorner,
    /// Centred on the wall (`distance` ignored).
    Centred,
}

/// Hinge side as seen from inside the room facing the opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HingeSide {
    /// Hinges on the left.
    Left,
    /// Hinges on the right.
    Right,
}

/// Opening direction of a door or casement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing {
    /// Opens into the room.
    Inward,
    /// Opens away from the room.
    Outward,
}

/// A door, window or opening hosted by a wall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// ID.
    pub id: OpeningId,
    /// Label, e.g. "D1" or "W1".
    pub label: String,
    /// Kind.
    pub kind: OpeningKind,
    /// Host wall.
    pub wall: WallId,
    /// Position reference.
    pub position_from: PositionFrom,
    /// Distance from the reference corner to the near edge of the structural opening.
    pub distance: Length,
    /// Structural opening width.
    pub width: Length,
    /// Structural opening height (from the sill, or from the floor for doors).
    pub height: Length,
    /// Sill height above the floor (windows); zero for floor-level openings.
    pub sill_height: Length,
    /// Visible frame or lining width.
    pub frame_width: Length,
    /// Hinge side (doors and casements).
    pub hinge: HingeSide,
    /// Opening direction (doors and casements).
    pub swing: Swing,
    /// Door leaf opening angle shown in 3D (degrees; 0 = closed).
    pub leaf_open_degrees: i32,
}
