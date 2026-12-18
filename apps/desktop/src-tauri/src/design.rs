//! A project's room design.
//!
//! The design is stored as the list of edits the user made (create the room, change its size, add a
//! door, change a finish…). Opening a project replays the list onto the Rust room engine, so the
//! engine's room model is the only model; undo moves the last edit to a redo list and replays.
//! The 2D plan and the 3D view both send these edits, so they share one history, and the history
//! survives closing the app. Every edit is checked before it is kept: if the engine says the room
//! or an opening is impossible, the edit is refused with a plain-English reason and nothing changes.

use h3d_geometry::{build_room, RoomGeometry};
use h3d_room_authoring::{create_room, wall_label, BasicShape, RoomSpec};
use h3d_room_model::{
    Command, Corner, Dimension, DimensionRole, DimensionSource, DimensionTarget, DimensionValue,
    FinishTarget, Finishes, HingeSide, Opening, OpeningKind, PositionFrom, Project, Room, RoomId,
    RoomType, Swing, TemplateInfo, Wall, WallAlignment, WallConstruction,
};
use h3d_room_solver::{solve_room, RoomSolution, SolveOptions, SolveStatus};
use h3d_units::{Angle, Length, MeasureMethod};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn es(e: impl std::fmt::Display) -> String {
    e.to_string()
}

const MAX_MM: i64 = 50_000;
const DOC_VERSION: u32 = 1;

// ---------------------------------------------------------------------------------------------
// What the user entered

/// The room's outline, as the user described it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Outline {
    Rectangle {
        width_mm: i64,
        depth_mm: i64,
    },
    Square {
        side_mm: i64,
    },
    AngledCorner {
        width_mm: i64,
        depth_mm: i64,
        cut_back_mm: i64,
        cut_side_mm: i64,
    },
    LShape {
        width_mm: i64,
        depth_mm: i64,
        cut_width_mm: i64,
        cut_depth_mm: i64,
    },
    Recess {
        width_mm: i64,
        depth_mm: i64,
        feature_width_mm: i64,
        feature_depth_mm: i64,
        offset_mm: i64,
    },
    ChimneyBreast {
        width_mm: i64,
        depth_mm: i64,
        feature_width_mm: i64,
        feature_depth_mm: i64,
        offset_mm: i64,
    },
    /// Measured wall by wall, going round the room.
    Walls {
        walls: Vec<WallEntry>,
    },
}

/// One wall of a wall-by-wall room, and the corner at its far end.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WallEntry {
    pub length_mm: i64,
    /// Inside angle of the corner where this wall ends (90 = square, 270 = corner pointing into the room).
    pub corner_deg: f64,
    /// True if the user typed or chose the angle; false if it is the square default.
    #[serde(default)]
    pub corner_measured: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RoomRecipe {
    pub name: String,
    pub room_type: String,
    pub outline: Outline,
    pub ceiling_mm: i64,
    pub wall_thickness_mm: i64,
}

/// Wall panels placed on one part of one wall: a real wall panel product (`shop:` key) covering
/// the wall from `from_mm` to `to_mm` along it (from its start corner, as seen from inside) and
/// from `bottom_mm` to `top_mm` above the floor.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PanelArea {
    /// "W1", "W2"… Empty when adding.
    #[serde(default)]
    pub id: String,
    pub wall: usize,
    pub key: String,
    pub from_mm: f64,
    pub to_mm: f64,
    #[serde(default)]
    pub bottom_mm: f64,
    pub top_mm: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OpeningSpec {
    /// "D1", "W2"… Empty when adding: the next free label is given.
    #[serde(default)]
    pub label: String,
    /// "door", "doubleDoor", "window", "fixedWindow", "opening".
    pub kind: String,
    /// Wall index in the room (0 = wall A).
    pub wall: usize,
    /// "centre", "left" (from the left-hand corner, seen from inside) or "right".
    pub from: String,
    #[serde(default)]
    pub distance_mm: i64,
    pub width_mm: i64,
    pub height_mm: i64,
    #[serde(default)]
    pub sill_mm: i64,
    /// "left" or "right".
    #[serde(default = "left")]
    pub hinge: String,
    /// "in" or "out".
    #[serde(default = "inward")]
    pub swing: String,
    /// The door's or window's type and look (see `openings_style.rs`): e.g. "sash", "tiltTurn",
    /// "glazed". Empty: the plain type drawn by the engine.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub style: String,
    /// Further choices for the style (panes, frame colour, glass, handle).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

fn left() -> String {
    "left".into()
}
fn inward() -> String {
    "in".into()
}

/// A product placed in the room. Position is the centre of its footprint in plan (mm, y up);
/// `rotation_deg` turns its width direction anticlockwise from +x. Its front faces the direction
/// 90° clockwise from its width direction (so at 0° it stands against the back wall, facing wall A).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlacedItem {
    /// "P1", "P2"… Empty when adding.
    #[serde(default)]
    pub id: String,
    pub config: crate::products::ProductConfig,
    pub x_mm: f64,
    pub y_mm: f64,
    pub rotation_deg: f64,
}

/// One change to the design.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    tag = "edit",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Edit {
    /// Creates the room (or starts again with a new one).
    CreateRoom {
        recipe: RoomRecipe,
    },
    /// Changes the room's measurements, keeping doors, windows and finishes.
    SetOutline {
        outline: Outline,
    },
    /// Reshapes the room from the plan editor: the inside corners in order (mm, in the room's
    /// current plan coordinates). `wall_map[i]` is the new index of old wall `i` (None if it went),
    /// so doors, windows and wall finishes stay on their walls; products keep their place.
    ReshapeRoom {
        points: Vec<[f64; 2]>,
        #[serde(default)]
        wall_map: Vec<Option<usize>>,
    },
    SetCeiling {
        mm: i64,
    },
    /// Adds a door/window (empty label) or changes one (matching label).
    SetOpening {
        opening: OpeningSpec,
    },
    RemoveOpening {
        label: String,
    },
    /// target: "walls", "floor" or "wall:<index>".
    SetFinish {
        target: String,
        key: String,
    },
    /// A band of tiles or panelling up to a height on the walls, with the wall finish above.
    /// target: "walls" or "wall:<index>"; an empty key takes the band off.
    SetWallBand {
        target: String,
        key: String,
        #[serde(default)]
        height_mm: i64,
    },
    /// Places a product (empty id: the next free one is given).
    AddItem {
        item: PlacedItem,
    },
    /// Moves, turns or reconfigures a placed product (matched by id).
    UpdateItem {
        item: PlacedItem,
    },
    RemoveItem {
        id: String,
    },
    /// Puts one worktop on every base unit in the room (a kitchen has one worktop): its finish and
    /// the worktop product's own thickness, depth, edge, material and joint (`worktop…` options).
    SetWorktop {
        finish: String,
        #[serde(default)]
        options: BTreeMap<String, String>,
    },
    /// Places wall panels on part of a wall (empty id), or changes a placed area (matching id).
    SetPanels {
        area: PanelArea,
    },
    RemovePanels {
        id: String,
    },
}

impl Edit {
    /// What Undo / Redo will say.
    fn describe(&self) -> String {
        match self {
            Edit::CreateRoom { .. } => "creating the room".into(),
            Edit::SetOutline { .. } => "changing the room size".into(),
            Edit::SetCeiling { .. } => "changing the ceiling height".into(),
            Edit::SetOpening { opening } => format!("changes to {}", opening.label),
            Edit::RemoveOpening { label } => format!("removing {label}"),
            Edit::SetFinish { target, .. } if target == "floor" => "changing the floor".into(),
            Edit::SetFinish { .. } => "changing the wall colour".into(),
            Edit::ReshapeRoom { .. } => "reshaping the room".into(),
            Edit::SetWallBand { key, .. } if key.is_empty() => "taking off the tiled band".into(),
            Edit::SetWallBand { .. } => "the tiled band".into(),
            Edit::AddItem { item } => format!(
                "adding the {}",
                crate::products::kind_name(&item.config.kind).to_lowercase()
            ),
            Edit::UpdateItem { item } => format!(
                "changes to the {}",
                crate::products::kind_name(&item.config.kind).to_lowercase()
            ),
            Edit::RemoveItem { .. } => "removing a product".into(),
            Edit::SetWorktop { .. } => "changing the worktop".into(),
            Edit::SetPanels { .. } => "the wall panels".into(),
            Edit::RemovePanels { .. } => "removing wall panels".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct DesignDoc {
    pub version: u32,
    pub edits: Vec<Edit>,
    pub undone: Vec<Edit>,
    /// How far each door is shown open (degrees). A display choice: saved, but not part of Undo,
    /// and it never changes the room's layout.
    #[serde(default)]
    pub door_open: BTreeMap<String, i32>,
}

// ---------------------------------------------------------------------------------------------
// Replaying edits

/// The design after replaying the edits, before it is given to the engine.
#[derive(Clone, Debug, Default)]
struct State {
    door_open: BTreeMap<String, i32>,
    recipe: Option<RoomRecipe>,
    openings: Vec<OpeningSpec>,
    wall_finish: Option<String>,
    wall_overrides: BTreeMap<usize, String>,
    /// Band on every wall (key, height mm), and per-wall changes (None: no band on that wall).
    wall_band: Option<(String, i64)>,
    band_overrides: BTreeMap<usize, Option<(String, i64)>>,
    panel_areas: Vec<PanelArea>,
    floor_finish: Option<String>,
    items: Vec<PlacedItem>,
}

impl State {
    /// The tiled band on wall `index`, if any: (finish key, height mm).
    fn band(&self, index: usize) -> Option<(String, i64)> {
        match self.band_overrides.get(&index) {
            Some(b) => b.clone(),
            None => self.wall_band.clone(),
        }
    }
}

fn next_label(openings: &[OpeningSpec], kind: &str) -> String {
    let prefix = match kind {
        "door" | "doubleDoor" => "D",
        "window" | "fixedWindow" => "W",
        _ => "O",
    };
    (1..)
        .map(|n| format!("{prefix}{n}"))
        .find(|l| !openings.iter().any(|o| &o.label == l))
        .unwrap_or_default()
}

fn replay(edits: &[Edit]) -> State {
    let mut s = State::default();
    for e in edits {
        apply_edit(&mut s, e);
    }
    s
}

fn apply_edit(s: &mut State, e: &Edit) {
    match e {
        Edit::CreateRoom { recipe } => {
            *s = State {
                recipe: Some(recipe.clone()),
                ..State::default()
            };
        }
        Edit::SetOutline { outline } => {
            if let Some(r) = s.recipe.as_mut() {
                r.outline = outline.clone();
            }
        }
        Edit::ReshapeRoom { points, wall_map } => {
            let Some(r) = s.recipe.as_mut() else { return };
            r.outline = Outline::Walls {
                walls: walls_from_points(points),
            };
            // Keep doors, windows and per-wall finishes on the same walls.
            let map = |i: usize| wall_map.get(i).copied().unwrap_or(Some(i));
            for o in s.openings.iter_mut() {
                o.wall = map(o.wall).unwrap_or(ORPHAN_WALL);
            }
            s.wall_overrides = std::mem::take(&mut s.wall_overrides)
                .into_iter()
                .filter_map(|(i, k)| map(i).map(|j| (j, k)))
                .collect();
            s.band_overrides = std::mem::take(&mut s.band_overrides)
                .into_iter()
                .filter_map(|(i, b)| map(i).map(|j| (j, b)))
                .collect();
            // The engine puts corner 1 at the origin with wall A along +x: move products with the
            // room so they stay where they were relative to the walls.
            if points.len() >= 2 {
                let (p0, p1) = (points[0], points[1]);
                let t = (p1[1] - p0[1]).atan2(p1[0] - p0[0]);
                let (c, sn) = (t.cos(), t.sin());
                for it in s.items.iter_mut() {
                    let (x, y) = (it.x_mm - p0[0], it.y_mm - p0[1]);
                    it.x_mm = x * c + y * sn;
                    it.y_mm = -x * sn + y * c;
                    it.rotation_deg -= t.to_degrees();
                }
            }
        }
        Edit::SetCeiling { mm } => {
            if let Some(r) = s.recipe.as_mut() {
                r.ceiling_mm = *mm;
            }
        }
        Edit::SetOpening { opening } => {
            if let Some(o) = s.openings.iter_mut().find(|o| o.label == opening.label) {
                *o = opening.clone();
            } else {
                s.openings.push(opening.clone());
            }
        }
        Edit::RemoveOpening { label } => s.openings.retain(|o| &o.label != label),
        Edit::AddItem { item } | Edit::UpdateItem { item } => {
            if let Some(x) = s.items.iter_mut().find(|x| x.id == item.id) {
                *x = item.clone();
            } else {
                s.items.push(item.clone());
            }
        }
        Edit::RemoveItem { id } => s.items.retain(|x| &x.id != id),
        Edit::SetPanels { area } => {
            if let Some(a) = s.panel_areas.iter_mut().find(|a| a.id == area.id) {
                *a = area.clone();
            } else {
                s.panel_areas.push(area.clone());
            }
        }
        Edit::RemovePanels { id } => s.panel_areas.retain(|a| &a.id != id),
        Edit::SetWorktop { finish, options } => {
            for it in s.items.iter_mut().filter(|it| {
                it.config.worktop
                    && it.config.kind != "worktop"
                    && crate::products::band(&it.config).0 < 1.0
            }) {
                it.config.worktop_finish = finish.clone();
                it.config.options.retain(|k, _| !k.starts_with("worktop"));
                for (k, v) in options.iter().filter(|(k, _)| k.starts_with("worktop")) {
                    it.config.options.insert(k.clone(), v.clone());
                }
            }
        }
        Edit::SetFinish { target, key } => match target.as_str() {
            "walls" => {
                s.wall_finish = Some(key.clone());
                s.wall_overrides.clear();
            }
            "floor" => s.floor_finish = Some(key.clone()),
            t => {
                if let Some(i) = t.strip_prefix("wall:").and_then(|i| i.parse().ok()) {
                    s.wall_overrides.insert(i, key.clone());
                }
            }
        },
        Edit::SetWallBand {
            target,
            key,
            height_mm,
        } => {
            let band = if key.is_empty() {
                None
            } else {
                Some((key.clone(), *height_mm))
            };
            if target == "walls" {
                s.wall_band = band;
                s.band_overrides.clear();
            } else if let Some(i) = target.strip_prefix("wall:").and_then(|i| i.parse().ok()) {
                s.band_overrides.insert(i, band);
            }
        }
    }
}

fn room_type(s: &str) -> RoomType {
    match s {
        "kitchen" => RoomType::Kitchen,
        "bathroom" => RoomType::Bathroom,
        "bedroom" => RoomType::Bedroom,
        "utility" => RoomType::UtilityRoom,
        "living" => RoomType::LivingRoom,
        _ => RoomType::Other,
    }
}

fn mm(v: i64) -> Length {
    Length::from_mm(v)
}

fn check_mm(name: &str, v: i64) -> Result<(), String> {
    if v <= 0 {
        Err(format!("Please enter the {name}."))
    } else if v > MAX_MM {
        Err(format!(
            "The {name} looks too big ({v} mm). Sizes are in millimetres: 4 metres is 4000."
        ))
    } else {
        Ok(())
    }
}

fn basic_shape(o: &Outline) -> Result<Option<BasicShape>, String> {
    use Outline as O;
    let shape = match *o {
        O::Rectangle { width_mm, depth_mm } => {
            check_mm("width", width_mm)?;
            check_mm("length", depth_mm)?;
            BasicShape::Rectangle {
                width: mm(width_mm),
                depth: mm(depth_mm),
            }
        }
        O::Square { side_mm } => {
            check_mm("wall length", side_mm)?;
            BasicShape::Square { side: mm(side_mm) }
        }
        O::AngledCorner {
            width_mm,
            depth_mm,
            cut_back_mm,
            cut_side_mm,
        } => BasicShape::ChamferedRectangle {
            width: mm(width_mm),
            depth: mm(depth_mm),
            chamfer_along_back: mm(cut_back_mm),
            chamfer_along_side: mm(cut_side_mm),
        },
        O::LShape {
            width_mm,
            depth_mm,
            cut_width_mm,
            cut_depth_mm,
        } => BasicShape::LShape {
            width: mm(width_mm),
            depth: mm(depth_mm),
            cut_width: mm(cut_width_mm),
            cut_depth: mm(cut_depth_mm),
        },
        O::Recess {
            width_mm,
            depth_mm,
            feature_width_mm,
            feature_depth_mm,
            offset_mm,
        } => BasicShape::RectangleWithRecess {
            width: mm(width_mm),
            depth: mm(depth_mm),
            feature_width: mm(feature_width_mm),
            feature_depth: mm(feature_depth_mm),
            offset_from_left: mm(offset_mm),
        },
        O::ChimneyBreast {
            width_mm,
            depth_mm,
            feature_width_mm,
            feature_depth_mm,
            offset_mm,
        } => BasicShape::RectangleWithProjection {
            width: mm(width_mm),
            depth: mm(depth_mm),
            feature_width: mm(feature_width_mm),
            feature_depth: mm(feature_depth_mm),
            offset_from_left: mm(offset_mm),
        },
        O::Walls { .. } => return Ok(None),
    };
    Ok(Some(shape))
}

/// A room measured wall by wall: every wall length drives the shape; each corner is either a
/// measured angle or assumed square, so the solver can say "corner 3 may not be square" if the
/// walls don't close up.
/// Wall index given to a door or window whose wall was taken away (shown as "no longer fits").
const ORPHAN_WALL: usize = 999;

/// Wall-by-wall measurements (lengths to the mm, inside angles) from plan corner points in order.
fn walls_from_points(points: &[[f64; 2]]) -> Vec<WallEntry> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    (0..n)
        .map(|i| {
            let (a, b, c) = (points[i], points[(i + 1) % n], points[(i + 2) % n]);
            let d1 = [b[0] - a[0], b[1] - a[1]];
            let d2 = [c[0] - b[0], c[1] - b[1]];
            let turn = (d1[0] * d2[1] - d1[1] * d2[0])
                .atan2(d1[0] * d2[0] + d1[1] * d2[1])
                .to_degrees();
            let corner = 180.0 - sign * turn;
            WallEntry {
                length_mm: d1[0].hypot(d1[1]).round() as i64,
                corner_deg: (corner * 100.0).round() / 100.0,
                corner_measured: (corner - 90.0).abs() > 0.005,
            }
        })
        .collect()
}

fn walls_room(
    project: &mut Project,
    recipe: &RoomRecipe,
    walls_in: &[WallEntry],
) -> Result<Command, String> {
    let n = walls_in.len();
    if n < 3 {
        return Err("A room needs at least three walls.".into());
    }
    if n > 40 {
        return Err("That's a lot of walls. Please use at most 40.".into());
    }
    for (i, w) in walls_in.iter().enumerate() {
        let name = format!("length of wall {}", wall_label(i));
        check_mm(&name, w.length_mm)?;
        if w.length_mm < 100 {
            return Err(format!(
                "Wall {} is very short ({} mm). Walls must be at least 100 mm.",
                wall_label(i),
                w.length_mm
            ));
        }
        if !(10.0..=350.0).contains(&w.corner_deg) {
            return Err(format!(
                "The corner after wall {} should be between 10° and 350°.",
                wall_label(i)
            ));
        }
    }
    let level = project.ground().id;
    let corners: Vec<Corner> = (0..n)
        .map(|i| Corner {
            id: project.ids.corner(),
            label: (i + 1).to_string(),
        })
        .collect();
    let walls: Vec<Wall> = (0..n)
        .map(|i| Wall {
            id: project.ids.wall(),
            label: wall_label(i),
            start: corners[i].id,
            end: corners[(i + 1) % n].id,
            thickness: mm(recipe.wall_thickness_mm),
            alignment: WallAlignment::Interior,
            construction: WallConstruction::Solid,
        })
        .collect();
    let mut dimensions = Vec::new();
    let mut params = BTreeMap::new();
    for (i, w) in walls_in.iter().enumerate() {
        params.insert(format!("wall {}", wall_label(i)), mm(w.length_mm));
        dimensions.push(Dimension {
            id: project.ids.dimension(),
            target: DimensionTarget::WallLength(walls[i].id),
            value: DimensionValue::Length(mm(w.length_mm)),
            role: DimensionRole::Driving,
            source: DimensionSource::User,
            method: MeasureMethod::Tape,
        });
    }
    for (i, w) in walls_in.iter().enumerate() {
        let corner = corners[(i + 1) % n].id;
        let (source, method) = if w.corner_measured {
            (DimensionSource::User, MeasureMethod::Tape)
        } else {
            (DimensionSource::TemplateAssumption, MeasureMethod::Nominal)
        };
        dimensions.push(Dimension {
            id: project.ids.dimension(),
            target: DimensionTarget::InteriorAngle(corner),
            value: DimensionValue::Angle(Angle::from_degrees_f64(w.corner_deg)),
            role: DimensionRole::Driving,
            source,
            method,
        });
    }
    let room = Room {
        id: project.ids.room(),
        name: recipe.name.clone(),
        room_type: room_type(&recipe.room_type),
        corners: corners.iter().map(|c| c.id).collect(),
        walls: walls.iter().map(|w| w.id).collect(),
        ceiling_height: mm(recipe.ceiling_mm),
        dimensions,
        openings: Vec::new(),
        finishes: Finishes::default(),
        template: Some(TemplateInfo {
            kind: "guided.walls".into(),
            params,
        }),
    };
    Ok(Command::AddRoom {
        level,
        corners,
        walls,
        room: Box::new(room),
    })
}

fn opening_kind(k: &str) -> Result<OpeningKind, String> {
    Ok(match k {
        "door" => OpeningKind::SingleDoor,
        "doubleDoor" => OpeningKind::DoubleDoor,
        "window" => OpeningKind::CasementWindow,
        "fixedWindow" => OpeningKind::FixedWindow,
        "opening" => OpeningKind::SquareOpening,
        _ => return Err("Please choose a door or window type.".into()),
    })
}

fn kind_key(k: OpeningKind) -> &'static str {
    match k {
        OpeningKind::SingleDoor => "door",
        OpeningKind::DoubleDoor => "doubleDoor",
        OpeningKind::CasementWindow => "window",
        OpeningKind::FixedWindow => "fixedWindow",
        OpeningKind::SquareOpening => "opening",
    }
}

/// The engine's room built from the state, with its solution and geometry.
struct Built {
    project: Project,
    room: RoomId,
    solution: RoomSolution,
    geometry: Option<RoomGeometry>,
    geometry_error: Option<String>,
    /// Engine opening ID for each opening label that is on an existing wall.
    opening_ids: Vec<(String, u64)>,
    /// Openings whose wall no longer exists (after the room was changed).
    orphans: Vec<String>,
}

fn build(state: &State) -> Result<Option<Built>, String> {
    let Some(recipe) = state.recipe.as_ref() else {
        return Ok(None);
    };
    if !(1500..=10_000).contains(&recipe.ceiling_mm) {
        return Err("The ceiling height should be between 1500 mm and 10000 mm.".into());
    }
    let mut project = Project::new("design");
    let level = project.ground().id;
    let cmd = match basic_shape(&recipe.outline)? {
        Some(shape) => {
            let mut spec = RoomSpec::new(recipe.name.clone(), room_type(&recipe.room_type), shape);
            spec.ceiling_height = mm(recipe.ceiling_mm);
            spec.wall_thickness = mm(recipe.wall_thickness_mm);
            create_room(&mut project, level, &spec).map_err(es)?
        }
        None => match &recipe.outline {
            Outline::Walls { walls } => walls_room(&mut project, recipe, walls)?,
            _ => return Err("Unknown room shape.".into()),
        },
    };
    let Command::AddRoom { room, .. } = &cmd else {
        return Err("Unexpected room command.".into());
    };
    let room_id = room.id;
    cmd.apply(&mut project).map_err(|e| format!("{e:?}"))?;

    let wall_ids: Vec<_> = project
        .room(room_id)
        .map(|r| r.walls.clone())
        .unwrap_or_default();
    let mut opening_ids = Vec::new();
    let mut orphans = Vec::new();
    for spec in &state.openings {
        let Some(&wall) = wall_ids.get(spec.wall) else {
            orphans.push(spec.label.clone());
            continue;
        };
        let id = project.ids.opening();
        let opening = Opening {
            id,
            label: spec.label.clone(),
            kind: opening_kind(&spec.kind)?,
            wall,
            position_from: match spec.from.as_str() {
                "left" => PositionFrom::LeftCorner,
                "right" => PositionFrom::RightCorner,
                _ => PositionFrom::Centred,
            },
            distance: mm(spec.distance_mm.max(0)),
            width: mm(spec.width_mm),
            height: mm(spec.height_mm),
            sill_height: mm(spec.sill_mm.max(0)),
            frame_width: h3d_openings::defaults(opening_kind(&spec.kind)?).frame_width,
            hinge: if spec.hinge == "right" {
                HingeSide::Right
            } else {
                HingeSide::Left
            },
            swing: if spec.swing == "out" {
                Swing::Outward
            } else {
                Swing::Inward
            },
            leaf_open_degrees: state
                .door_open
                .get(&spec.label)
                .copied()
                .unwrap_or(0)
                .clamp(0, h3d_openings::MAX_LEAF_ANGLE),
        };
        Command::SetOpening {
            room: room_id,
            opening,
        }
        .apply(&mut project)
        .map_err(|e| format!("{e:?}"))?;
        opening_ids.push((spec.label.clone(), id.0));
    }
    let mut finishes = Vec::new();
    if let Some(k) = &state.wall_finish {
        finishes.push((FinishTarget::AllWalls, k.clone()));
    }
    if let Some(k) = &state.floor_finish {
        finishes.push((FinishTarget::Floor, k.clone()));
    }
    for (i, k) in &state.wall_overrides {
        if let Some(&w) = wall_ids.get(*i) {
            finishes.push((FinishTarget::Wall(w), k.clone()));
        }
    }
    for (target, key) in finishes {
        Command::SetFinish {
            room: room_id,
            target,
            material: Some(key),
        }
        .apply(&mut project)
        .map_err(|e| format!("{e:?}"))?;
    }

    let room = project.room(room_id).ok_or("The room is missing.")?;
    let solution = solve_room(
        project.ground(),
        room,
        SolveOptions {
            unit: project.units,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    let (geometry, geometry_error) = match solution.status {
        SolveStatus::Conflict | SolveStatus::Invalid => (None, None),
        _ => match build_room(project.ground(), room, &solution, project.units) {
            Ok(g) => (Some(g), None),
            Err(e) => (None, Some(e.to_string())),
        },
    };
    Ok(Some(Built {
        project,
        room: room_id,
        solution,
        geometry,
        geometry_error,
        opening_ids,
        orphans,
    }))
}

/// The first reason the room as a whole can't be used, if any.
fn room_problem(b: &Built) -> Option<String> {
    match b.solution.status {
        SolveStatus::Conflict | SolveStatus::Invalid => {
            let mut msg = b
                .solution
                .issues
                .first()
                .map(|i| i.message.clone())
                .unwrap_or_else(|| "Those measurements don't make a room.".into());
            if let Some(s) = b
                .solution
                .issues
                .first()
                .and_then(|i| i.suggestions.first())
            {
                msg.push(' ');
                msg.push_str(&s.message);
            }
            Some(msg)
        }
        _ => b.geometry_error.clone(),
    }
}

// ---------------------------------------------------------------------------------------------
// Placed products: where they stand and whether they fit

struct ItemFrame {
    c: [f64; 2],
    a: [f64; 2],
    f: [f64; 2],
    w: f64,
    d: f64,
}

fn item_frame(it: &PlacedItem) -> ItemFrame {
    let r = it.rotation_deg.to_radians();
    ItemFrame {
        c: [it.x_mm, it.y_mm],
        a: [r.cos(), r.sin()],
        f: [r.sin(), -r.cos()],
        w: it.config.width_mm as f64,
        d: crate::products::footprint_depth(&it.config),
    }
}

impl ItemFrame {
    /// Product frame (x along the width, z from back to front) → plan millimetres.
    fn plan(&self, lx: f64, lz: f64) -> [f64; 2] {
        let (u, v) = (lx - self.w / 2.0, lz - self.d / 2.0);
        [
            self.c[0] + self.a[0] * u + self.f[0] * v,
            self.c[1] + self.a[1] * u + self.f[1] * v,
        ]
    }
    /// Footprint corners, shrunk by `inset` mm so touching neighbours don't count as overlapping.
    fn corners(&self, inset: f64) -> [[f64; 2]; 4] {
        let (x0, x1, z0, z1) = (inset, self.w - inset, inset, self.d - inset);
        [
            self.plan(x0, z0),
            self.plan(x1, z0),
            self.plan(x1, z1),
            self.plan(x0, z1),
        ]
    }
}

fn point_in_polygon(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Separating-axis test for two convex quadrilaterals.
fn quads_overlap(p: &[[f64; 2]; 4], q: &[[f64; 2]; 4]) -> bool {
    for poly in [p, q] {
        for i in 0..4 {
            let (a, b) = (poly[i], poly[(i + 1) % 4]);
            let axis = [b[1] - a[1], a[0] - b[0]];
            let proj = |pts: &[[f64; 2]; 4]| {
                let v: Vec<f64> = pts
                    .iter()
                    .map(|c| c[0] * axis[0] + c[1] * axis[1])
                    .collect();
                (
                    v.iter().cloned().fold(f64::MAX, f64::min),
                    v.iter().cloned().fold(f64::MIN, f64::max),
                )
            };
            let (a0, a1) = proj(p);
            let (b0, b1) = proj(q);
            if a1 <= b0 || b1 <= a0 {
                return false;
            }
        }
    }
    true
}

/// Why a placed product can't stand where it is, in plain English, or None if it fits.
fn item_problem(state: &State, b: &Built, item: &PlacedItem) -> Option<String> {
    let name = crate::products::kind_name(&item.config.kind).to_lowercase();
    let room_poly = b.solution.points();
    let fr = item_frame(item);
    let quad = fr.corners(1.0);
    let outside = quad.iter().any(|c| !point_in_polygon(*c, &room_poly))
        || room_poly.iter().any(|c| point_in_polygon(*c, &quad));
    if outside {
        return Some(format!(
            "The {name} doesn't fit there: it would go through a wall. Move it into the room."
        ));
    }
    let (lo, hi) = crate::products::band(&item.config);
    for other in state.items.iter().filter(|o| o.id != item.id) {
        let (olo, ohi) = crate::products::band(&other.config);
        if hi - olo <= 1.0 || ohi - lo <= 1.0 {
            continue;
        }
        if quads_overlap(&quad, &item_frame(other).corners(1.0)) {
            return Some(format!(
                "The {name} would overlap the {} ({}). Move it to a free space.",
                crate::products::kind_name(&other.config.kind).to_lowercase(),
                other.id
            ));
        }
    }
    // Kitchen fit: a sink must suit the worktop and cabinet under it; at a corner, units mustn't
    // stop each other's doors and drawers opening.
    if item.config.kind == "sink" {
        if let Some(p) = crate::kitchen::sink_problem(&state.items, item) {
            return Some(p);
        }
    }
    if let Some(p) = crate::kitchen::corner_problem(&state.items, item)
        .or_else(|| crate::kitchen::blocks_other(&state.items, item))
    {
        return Some(p);
    }
    // Doors that open into the room need their swing clear; windows shouldn't be covered by tall
    // or wall-mounted units.
    let Some(g) = &b.geometry else {
        return None;
    };
    for o in &state.openings {
        let Some(wf) = g.walls.get(o.wall) else {
            continue;
        };
        let room = b.project.room(b.room)?;
        let Some(eo) = b
            .opening_ids
            .iter()
            .find(|(l, _)| *l == o.label)
            .and_then(|(_, id)| room.openings.iter().find(|x| x.id.0 == *id))
        else {
            continue;
        };
        let (s0, s1) = h3d_openings::span(eo, wf.length);
        let inward = [-wf.w[0], -wf.w[1]];
        let at = |u: f64, depth: f64| {
            [
                wf.origin[0] + wf.u[0] * u + inward[0] * depth,
                wf.origin[1] + wf.u[1] * u + inward[1] * depth,
            ]
        };
        let is_door = matches!(o.kind.as_str(), "door" | "doubleDoor");
        let is_window = matches!(o.kind.as_str(), "window" | "fixedWindow");
        if is_door && o.swing != "out" && lo < o.height_mm as f64 {
            let reach = if o.kind == "doubleDoor" {
                (s1 - s0) / 2.0
            } else {
                s1 - s0
            };
            let zone = [at(s0, 0.0), at(s1, 0.0), at(s1, reach), at(s0, reach)];
            if quads_overlap(&quad, &zone) {
                return Some(format!(
                    "The {name} would stop door {} from opening. Move it out of the door's way.",
                    o.label
                ));
            }
        }
        if is_window {
            let (wlo, whi) = (o.sill_mm as f64, (o.sill_mm + o.height_mm) as f64);
            let covered = hi.min(whi) - lo.max(wlo);
            let zone = [at(s0, 0.0), at(s1, 0.0), at(s1, 60.0), at(s0, 60.0)];
            if covered > 150.0 && quads_overlap(&quad, &zone) {
                return Some(format!(
                    "The {name} would cover window {}. Move it along the wall.",
                    o.label
                ));
            }
        }
    }
    None
}

fn next_item_id(items: &[PlacedItem]) -> String {
    (1..)
        .map(|n| format!("P{n}"))
        .find(|l| !items.iter().any(|o| &o.id == l))
        .unwrap_or_default()
}

/// The meshes of one placed product, in scene metres, added to a scene being built.
fn add_item_meshes(
    materials: &mut Vec<MaterialView>,
    meshes: &mut Vec<MeshView>,
    item: &PlacedItem,
) {
    add_part_meshes(
        materials,
        meshes,
        item,
        crate::products::generate(&item.config),
    );
}

fn add_part_meshes(
    materials: &mut Vec<MaterialView>,
    meshes: &mut Vec<MeshView>,
    item: &PlacedItem,
    parts: Vec<crate::products::Part>,
) {
    let fr = item_frame(item);
    for part in parts {
        let mat = match materials.iter().position(|m| m.key == part.material) {
            Some(i) => i as u32,
            None => {
                let (name, rgb, roughness, metalness) = crate::products::material(&part.material);
                materials.push(MaterialView {
                    key: part.material.clone(),
                    name: name.into(),
                    color: h3d_scene::srgb_to_linear(rgb),
                    roughness,
                    metalness,
                    transmission: 0.0,
                });
                (materials.len() - 1) as u32
            }
        };
        let (pos, nor, uv, idx) = crate::products::part_mesh(&part);
        let mut positions = Vec::with_capacity(pos.len() * 3);
        let mut normals = Vec::with_capacity(nor.len() * 3);
        for (p, n) in pos.iter().zip(&nor) {
            let q = fr.plan(p[0], p[2]);
            positions.extend([
                (q[0] / 1000.0) as f32,
                (p[1] / 1000.0) as f32,
                (-q[1] / 1000.0) as f32,
            ]);
            let dx = fr.a[0] * n[0] + fr.f[0] * n[2];
            let dy = fr.a[1] * n[0] + fr.f[1] * n[2];
            normals.extend([dx as f32, n[1] as f32, -dy as f32]);
        }
        // Worktops: the grain runs along the run of units and carries on from one unit's worktop
        // to the next (texture placed by position along the wall, not per unit), so a run of
        // separate units reads as one continuous worktop.
        let uvs: Vec<f32> = if part.material.starts_with("worktop.") {
            let mut out = Vec::with_capacity(pos.len() * 2);
            for (p, n) in pos.iter().zip(&nor) {
                let q = fr.plan(p[0], p[2]);
                let along = (q[0] * fr.a[0] + q[1] * fr.a[1]) / 1000.0;
                let across = (q[0] * fr.f[0] + q[1] * fr.f[1]) / 1000.0;
                // The side length of an L-shaped corner worktop has its grain along its own length.
                let (along, across) = if part.name.ends_with("-b") {
                    (across, along)
                } else {
                    (along, across)
                };
                let (s, t) = if n[1].abs() > 0.5 {
                    (along, across)
                } else if n[2].abs() > n[0].abs() {
                    (along, p[1] / 1000.0)
                } else {
                    (across, p[1] / 1000.0)
                };
                out.extend([s as f32, t as f32]);
            }
            out
        } else if part.name.starts_with("drawer")
            && (part.material.contains("oak") || part.material.contains("walnut"))
        {
            // Wood-effect drawer fronts are cut with the grain running across them (doors run it
            // up the door), as on the real fronts.
            uv.iter().flat_map(|v| [v[1] as f32, v[0] as f32]).collect()
        } else {
            uv.iter().flatten().map(|v| *v as f32).collect()
        };
        meshes.push(MeshView {
            id: format!("item:{}:{}", item.id, part.name),
            material: mat,
            positions,
            normals,
            uvs,
            indices: idx,
        });
    }
}

/// A product on its own (centred on the origin, unturned) for previews and for dragging.
pub fn product_preview(config: &crate::products::ProductConfig) -> Result<SceneView, String> {
    crate::products::validate(config)?;
    let mut materials = Vec::new();
    let mut meshes = Vec::new();
    let item = PlacedItem {
        id: "preview".into(),
        config: config.clone(),
        x_mm: 0.0,
        y_mm: 0.0,
        rotation_deg: 0.0,
    };
    add_item_meshes(&mut materials, &mut meshes, &item);
    Ok(SceneView {
        materials,
        meshes,
        camera: None,
    })
}

/// The preview with a faint line on the floor where the product meets a wall (e.g. a shower's
/// valve wall). No wall is drawn: a shower is its tray, glass and fittings, and the walls round it
/// are finished separately (wall panels, tiles or paint). Used by the configurator only.
pub fn product_preview_in_context(
    config: &crate::products::ProductConfig,
) -> Result<SceneView, String> {
    let mut view = product_preview(config)?;
    let walls = crate::options::for_config(config).walls;
    if walls.is_empty() {
        return Ok(view);
    }
    let item = PlacedItem {
        id: "preview".into(),
        config: config.clone(),
        x_mm: 0.0,
        y_mm: 0.0,
        rotation_deg: 0.0,
    };
    let t = 20.0;
    let parts = walls
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let (x0, x1) = (l[0].min(l[2]), l[0].max(l[2]));
            let (z0, z1) = (l[1].min(l[3]), l[1].max(l[3]));
            // Thicken the line away from the product (behind the back wall, outside a side wall).
            let (min, max) = if (z1 - z0).abs() < 1e-6 {
                ([x0, 0.0, z0 - t], [x1, 3.0, z0])
            } else if x0 < 1.0 {
                ([x0 - t, 0.0, z0 - t], [x0, 3.0, z1])
            } else {
                ([x0, 0.0, z0 - t], [x0 + t, 3.0, z1])
            };
            crate::products::Part {
                name: format!("context-wall{i}"),
                material: "context.wall".into(),
                shape: crate::products::Shape::Box { min, max },
            }
        })
        .collect();
    add_part_meshes(&mut view.materials, &mut view.meshes, &item, parts);
    Ok(view)
}

// ---------------------------------------------------------------------------------------------
// What the interface receives

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WallView {
    pub index: usize,
    pub label: String,
    pub id: u64,
    pub length_mm: f64,
    pub thickness_mm: f64,
    /// Interior face start and end, plan millimetres (y up).
    pub start: [f64; 2],
    pub end: [f64; 2],
    /// Unit vector from the interior face towards the outside.
    pub outward: [f64; 2],
    pub finish: String,
    /// Tiled band on the lower part of this wall, if any.
    pub band: Option<WallBand>,
}

/// A band of tiles or panelling from the floor up to a height, with the wall finish above.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WallBand {
    pub key: String,
    pub height_mm: i64,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OpeningView {
    #[serde(flatten)]
    pub spec: OpeningSpec,
    pub id: Option<u64>,
    pub name: String,
    /// Where it sits along its wall, measured from the wall's start corner (mm).
    pub span: Option<[f64; 2]>,
    /// Plain-English problem if it can't be built where it is.
    pub problem: Option<String>,
    /// How far it is shown open (doors).
    pub open_degrees: i32,
    /// What the door would hit when open, if anything (plain English).
    pub swing_note: Option<String>,
    /// Distance from the left-hand and right-hand corners (as seen from inside), mm.
    pub from_left_mm: Option<f64>,
    pub from_right_mm: Option<f64>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RoomView {
    pub name: String,
    pub recipe: RoomRecipe,
    pub walls: Vec<WallView>,
    pub corners: Vec<[f64; 2]>,
    pub openings: Vec<OpeningView>,
    pub area_m2: f64,
    pub perimeter_mm: f64,
    pub ceiling_mm: i64,
    pub floor_finish: String,
    pub wall_finish: String,
    /// The band on every wall (before per-wall changes), if any.
    pub wall_band: Option<WallBand>,
    /// Wall panels placed on parts of walls.
    #[serde(default)]
    pub panel_areas: Vec<PanelArea>,
    /// "ok", "unsure" (shape not fully fixed by the measurements) or "problem".
    pub status: String,
    /// Plain-English notes about the measurements (not errors).
    pub notes: Vec<String>,
    /// Plain-English reason the room can't be built, if any.
    pub problem: Option<String>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MaterialView {
    pub key: String,
    pub name: String,
    /// Linear RGB 0–1.
    pub color: [f32; 3],
    pub roughness: f32,
    pub metalness: f32,
    pub transmission: f32,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MeshView {
    pub id: String,
    pub material: u32,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    /// Texture coordinates in metres of real surface (so a 600 mm tile is 0.6 long).
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SceneView {
    pub materials: Vec<MaterialView>,
    pub meshes: Vec<MeshView>,
    /// Suggested starting camera: [position, target] in metres.
    pub camera: Option<[[f32; 3]; 2]>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    #[serde(flatten)]
    pub item: PlacedItem,
    pub name: String,
    /// Footprint depth including any worktop overhang (mm).
    pub depth_mm: f64,
    /// Footprint corners in plan (mm): back-left, back-right, front-right, front-left.
    pub corners: [[f64; 2]; 4],
    pub problem: Option<String>,
    /// How its worktop is joined to the others at corners, in plain words.
    #[serde(default)]
    pub joins: Vec<String>,
}

#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DesignView {
    pub room: Option<RoomView>,
    pub items: Vec<ItemView>,
    pub scene: Option<SceneView>,
    /// "Undo creating the room" etc.; None when there is nothing to undo.
    pub undo: Option<String>,
    pub redo: Option<String>,
    pub saved_at: i64,
}

fn room_view(state: &State, b: &Built) -> Option<RoomView> {
    let recipe = state.recipe.clone()?;
    let room = b.project.room(b.room)?;
    let geom = b.geometry.as_ref();
    let walls: Vec<WallView> = match geom {
        Some(g) => g
            .walls
            .iter()
            .enumerate()
            .map(|(i, f)| WallView {
                index: i,
                label: wall_label(i),
                id: f.wall.0,
                length_mm: f.length,
                thickness_mm: f.thickness,
                start: f.origin,
                end: [
                    f.origin[0] + f.u[0] * f.length,
                    f.origin[1] + f.u[1] * f.length,
                ],
                outward: f.w,
                finish: room.wall_finish(f.wall).to_string(),
                band: state
                    .band(i)
                    .map(|(key, height_mm)| WallBand { key, height_mm }),
            })
            .collect(),
        None => {
            let p = b.solution.points();
            (0..p.len())
                .map(|i| WallView {
                    index: i,
                    label: wall_label(i),
                    id: room.walls[i].0,
                    length_mm: b.solution.wall_length(i).mm_f64(),
                    thickness_mm: recipe.wall_thickness_mm as f64,
                    start: p[i],
                    end: p[(i + 1) % p.len()],
                    outward: [0.0, 0.0],
                    finish: room.wall_finish(room.walls[i]).to_string(),
                    band: state
                        .band(i)
                        .map(|(key, height_mm)| WallBand { key, height_mm }),
                })
                .collect()
        }
    };
    let openings = state
        .openings
        .iter()
        .map(|spec| {
            let id = b
                .opening_ids
                .iter()
                .find(|(l, _)| *l == spec.label)
                .map(|(_, id)| *id);
            let engine = id.and_then(|id| room.openings.iter().find(|o| o.id.0 == id));
            let span = engine.and_then(|o| {
                walls
                    .get(spec.wall)
                    .map(|w| h3d_openings::span(o, w.length_mm))
                    .map(|(s, e)| [s, e])
            });
            let problem = if b.orphans.contains(&spec.label) {
                Some(format!(
                    "{} was on a wall that is no longer there. Move it to another wall or remove it.",
                    spec.label
                ))
            } else {
                geom.and_then(|g| {
                    g.opening_problems
                        .iter()
                        .find(|p| Some(p.opening.0) == id)
                        .and_then(|p| p.issues.first())
                        .map(|i| i.message.clone())
                })
            };
            let wall_len = walls.get(spec.wall).map(|w| w.length_mm);
            let swing_note = geom.and_then(|g| {
                g.swing_clashes
                    .iter()
                    .find(|c| Some(c.opening.0) == id)
                    .map(|c| match c.target {
                        h3d_geometry::ClashTarget::Wall(w) => {
                            let label = room
                                .wall_index(w)
                                .map(wall_label)
                                .unwrap_or_else(|| "?".into());
                            format!("When it's open, {} would hit wall {label}.", spec.label)
                        }
                        h3d_geometry::ClashTarget::Opening(o) => {
                            let other = room
                                .opening(o)
                                .map(|x| x.label.clone())
                                .unwrap_or_default();
                            format!("When it's open, {} would hit {other}.", spec.label)
                        }
                    })
            });
            OpeningView {
                spec: spec.clone(),
                id,
                name: engine
                    .map(|o| o.kind.display_name().to_string())
                    .unwrap_or_else(|| spec.kind.clone()),
                span,
                problem,
                open_degrees: engine.map(|o| o.leaf_open_degrees).unwrap_or(0),
                swing_note,
                from_left_mm: span.zip(wall_len).map(|(s, l)| l - s[1]),
                from_right_mm: span.map(|s| s[0]),
            }
        })
        .collect();
    let (status, problem) = match room_problem(b) {
        Some(p) => ("problem", Some(p)),
        None => match b.solution.status {
            SolveStatus::UnderDefined { .. } => ("unsure", None),
            _ => ("ok", None),
        },
    };
    let notes = b
        .solution
        .issues
        .iter()
        .filter(|_| problem.is_none())
        .map(|i| i.message.clone())
        .collect();
    Some(RoomView {
        name: recipe.name.clone(),
        walls,
        corners: b.solution.points(),
        openings,
        area_m2: b.solution.floor_area_mm2() / 1_000_000.0,
        perimeter_mm: b.solution.perimeter().mm_f64(),
        ceiling_mm: recipe.ceiling_mm,
        floor_finish: room.finishes.floor.clone(),
        wall_finish: room.finishes.walls.clone(),
        wall_band: state
            .wall_band
            .clone()
            .map(|(key, height_mm)| WallBand { key, height_mm }),
        panel_areas: state.panel_areas.clone(),
        status: status.into(),
        notes,
        problem,
        recipe,
    })
}

fn scene_view(state: &State, b: &Built) -> Option<SceneView> {
    let g = b.geometry.as_ref()?;
    let room = b.project.room(b.room)?;
    let s = h3d_scene::build_scene(room, g);
    let camera = s
        .cameras
        .iter()
        .find(|c| c.name == "perspective")
        .or_else(|| s.cameras.first())
        .map(|c| [c.position, c.target]);
    let mut view = SceneView {
        materials: s
            .materials
            .iter()
            .map(|m| MaterialView {
                key: m.key.clone(),
                name: m.name.clone(),
                color: m.base_color,
                roughness: m.roughness,
                metalness: m.metalness,
                transmission: m.transmission,
            })
            .collect(),
        meshes: s
            .meshes
            .iter()
            .map(|m| MeshView {
                id: m.id.clone(),
                material: m.material,
                positions: m.positions.iter().flatten().copied().collect(),
                normals: m.normals.iter().flatten().copied().collect(),
                uvs: m.uvs.iter().flatten().copied().collect(),
                indices: m.indices.clone(),
            })
            .collect(),
        camera,
    };
    // Tiled bands: the lower part of a wall's inside face takes the band's finish.
    for (i, w) in room.walls.iter().enumerate() {
        let Some((key, height_mm)) = state.band(i) else {
            continue;
        };
        add_wall_band(
            &mut view,
            &format!("wall:{}:interior", w.0),
            &key,
            height_mm as f32 / 1000.0,
        );
    }
    // Door and window types: the chosen style replaces the engine's frame, sashes or leaf.
    let ceiling = room.ceiling_height.mm_f64();
    for spec in state
        .openings
        .iter()
        .filter(|o| !o.style.is_empty() || !o.options.is_empty())
    {
        let Some(o) = room.openings.iter().find(|o| o.label == spec.label) else {
            continue;
        };
        let Some(f) = g.walls.iter().find(|f| f.wall == o.wall) else {
            continue;
        };
        let engine = h3d_openings::components(o, &f.host(ceiling));
        let open = o.leaf_open_degrees as f64;
        let Some((remove, add)) = crate::openings_style::restyle(
            &spec.kind,
            &spec.style,
            &spec.options,
            &engine,
            f.thickness,
            open,
        ) else {
            continue;
        };
        let prefix = format!("opening:{}:part:", o.id.0);
        view.meshes.retain(|m| {
            !m.id
                .strip_prefix(&prefix)
                .is_some_and(|n| remove.iter().any(|r| r == n))
        });
        add_wall_parts(&mut view.materials, &mut view.meshes, &prefix, f, add);
    }
    for item in &state.items {
        // Each product as it stands in this room: worktops joined at corners, cut out for sinks.
        add_part_meshes(
            &mut view.materials,
            &mut view.meshes,
            item,
            crate::kitchen::parts_in_room(&state.items, item),
        );
    }
    Some(view)
}

/// Adds parts given in a wall's own frame (u along, v up, w into the wall) as scene meshes.
fn add_wall_parts(
    materials: &mut Vec<MaterialView>,
    meshes: &mut Vec<MeshView>,
    prefix: &str,
    f: &h3d_geometry::WallFrame,
    parts: Vec<crate::products::Part>,
) {
    for part in parts {
        let mat = match materials.iter().position(|m| m.key == part.material) {
            Some(i) => i as u32,
            None => {
                let (name, rgb, roughness, metalness) = crate::products::material(&part.material);
                materials.push(MaterialView {
                    key: part.material.clone(),
                    name: name.into(),
                    color: h3d_scene::srgb_to_linear(rgb),
                    roughness,
                    metalness,
                    transmission: if part.material.starts_with("glass.")
                        && part.material != "glass.mirror"
                    {
                        0.9
                    } else {
                        0.0
                    },
                });
                (materials.len() - 1) as u32
            }
        };
        let (pos, nor, uv, idx) = crate::products::part_mesh(&part);
        let mut positions = Vec::with_capacity(pos.len() * 3);
        let mut normals = Vec::with_capacity(nor.len() * 3);
        for (p, n) in pos.iter().zip(&nor) {
            let q = f.to_world([p[0], p[1], p[2]]);
            positions.extend([
                (q[0] / 1000.0) as f32,
                (q[2] / 1000.0) as f32,
                (-q[1] / 1000.0) as f32,
            ]);
            let dx = f.u[0] * n[0] + f.w[0] * n[2];
            let dy = f.u[1] * n[0] + f.w[1] * n[2];
            normals.extend([dx as f32, n[1] as f32, -dy as f32]);
        }
        meshes.push(MeshView {
            id: format!("{prefix}{}", part.name),
            material: mat,
            positions,
            normals,
            uvs: uv.iter().flatten().map(|v| *v as f32).collect(),
            indices: idx,
        });
    }
}

/// Splits a wall's inside face at `height` (metres above the floor): the part below gets the
/// band's finish as a mesh of its own (id ending ":band"), the part above keeps the wall finish.
fn add_wall_band(view: &mut SceneView, id: &str, key: &str, height: f32) {
    let Some(at) = view.meshes.iter().position(|m| m.id == id) else {
        return;
    };
    let mat = match view.materials.iter().position(|m| m.key == key) {
        Some(i) => i as u32,
        None => {
            let m = h3d_scene::material(key);
            view.materials.push(MaterialView {
                key: m.key,
                name: if m.missing {
                    "Tiled band".into()
                } else {
                    m.name
                },
                color: m.base_color,
                roughness: m.roughness,
                metalness: m.metalness,
                transmission: m.transmission,
            });
            (view.materials.len() - 1) as u32
        }
    };
    let wall = view.meshes[at].clone();
    let (below, above) = split_mesh_at_height(&wall, height);
    view.meshes[at] = MeshView {
        id: wall.id.clone(),
        ..above
    };
    if !below.indices.is_empty() {
        view.meshes.push(MeshView {
            id: format!("{}:band", wall.id),
            material: mat,
            ..below
        });
    }
}

/// Cuts a mesh by the horizontal plane y = `h`; returns (below, above) with positions, normals
/// and texture coordinates interpolated along cut edges. Both keep the mesh's material.
fn split_mesh_at_height(m: &MeshView, h: f32) -> (MeshView, MeshView) {
    #[derive(Clone, Copy)]
    struct V {
        p: [f32; 3],
        n: [f32; 3],
        t: [f32; 2],
    }
    let get = |i: u32| {
        let i = i as usize;
        V {
            p: [
                m.positions[i * 3],
                m.positions[i * 3 + 1],
                m.positions[i * 3 + 2],
            ],
            n: [m.normals[i * 3], m.normals[i * 3 + 1], m.normals[i * 3 + 2]],
            t: if m.uvs.len() >= i * 2 + 2 {
                [m.uvs[i * 2], m.uvs[i * 2 + 1]]
            } else {
                [0.0, 0.0]
            },
        }
    };
    let lerp = |a: V, b: V| {
        let f = (h - a.p[1]) / (b.p[1] - a.p[1]);
        let l = |x: f32, y: f32| x + (y - x) * f;
        V {
            p: [l(a.p[0], b.p[0]), h, l(a.p[2], b.p[2])],
            n: [l(a.n[0], b.n[0]), l(a.n[1], b.n[1]), l(a.n[2], b.n[2])],
            t: [l(a.t[0], b.t[0]), l(a.t[1], b.t[1])],
        }
    };
    let empty = || MeshView {
        id: m.id.clone(),
        material: m.material,
        positions: vec![],
        normals: vec![],
        uvs: vec![],
        indices: vec![],
    };
    let (mut lo, mut hi) = (empty(), empty());
    let has_uv = !m.uvs.is_empty();
    let push = |out: &mut MeshView, poly: &[V]| {
        // Fan-triangulate a convex polygon (3 or 4 corners), keeping the winding.
        for k in 1..poly.len().saturating_sub(1) {
            for v in [poly[0], poly[k], poly[k + 1]] {
                out.indices.push((out.positions.len() / 3) as u32);
                out.positions.extend_from_slice(&v.p);
                out.normals.extend_from_slice(&v.n);
                if has_uv {
                    out.uvs.extend_from_slice(&v.t);
                }
            }
        }
    };
    for tri in m.indices.chunks_exact(3) {
        let vs = [get(tri[0]), get(tri[1]), get(tri[2])];
        let mut below: Vec<V> = Vec::with_capacity(4);
        let mut above: Vec<V> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (vs[k], vs[(k + 1) % 3]);
            let (ain, bin) = (a.p[1] <= h, b.p[1] <= h);
            if ain {
                below.push(a)
            } else {
                above.push(a)
            }
            if ain != bin {
                let c = lerp(a, b);
                below.push(c);
                above.push(c);
            }
        }
        if below.len() >= 3 {
            push(&mut lo, &below);
        }
        if above.len() >= 3 {
            push(&mut hi, &above);
        }
    }
    (lo, hi)
}

fn state_of(doc: &DesignDoc) -> State {
    let mut s = replay(&doc.edits);
    s.door_open = doc.door_open.clone();
    s
}

fn view_of(doc: &DesignDoc, saved_at: i64) -> Result<DesignView, String> {
    let state = state_of(doc);
    let built = build(&state)?;
    let (room, scene) = match &built {
        Some(b) => (room_view(&state, b), scene_view(&state, b)),
        None => (None, None),
    };
    // Walls finished with wall panel products get the sheets themselves (joints, trims, cut-outs).
    let mut scene = scene;
    if let (Some(r), Some(s)) = (&room, scene.as_mut()) {
        crate::panels::add(s, r);
    }
    let items = state
        .items
        .iter()
        .map(|it| {
            let fr = item_frame(it);
            ItemView {
                item: it.clone(),
                name: crate::products::kind_name(&it.config.kind).into(),
                depth_mm: fr.d,
                corners: fr.corners(0.0),
                problem: built.as_ref().and_then(|b| item_problem(&state, b, it)),
                joins: crate::kitchen::corner_joins(&state.items, it),
            }
        })
        .collect();
    Ok(DesignView {
        room,
        items,
        scene,
        // The room's creation can't be undone from inside the designer ("Start again" replaces it).
        undo: if doc.edits.len() > 1 {
            doc.edits.last().map(Edit::describe)
        } else {
            None
        },
        redo: doc.undone.last().map(Edit::describe),
        saved_at,
    })
}

// ---------------------------------------------------------------------------------------------
// Storage

pub fn load(c: &Connection, project: i64) -> Result<(DesignDoc, i64), String> {
    let row: Option<(String, i64)> = c
        .query_row(
            "SELECT doc, updated_at FROM project_designs WHERE project_id = ?1",
            params![project],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(es)?;
    match row {
        None => Ok((DesignDoc::default(), 0)),
        Some((json, at)) => {
            let doc: DesignDoc = serde_json::from_str(&json).map_err(|_| {
                "This project's room design could not be read. It may have been made by a newer version of the app."
                    .to_string()
            })?;
            if doc.version > DOC_VERSION {
                return Err("This room design was made by a newer version of the app. Please update the app.".into());
            }
            Ok((doc, at))
        }
    }
}

fn store(c: &Connection, project: i64, doc: &DesignDoc) -> Result<i64, String> {
    let exists: bool = c
        .query_row(
            "SELECT 1 FROM projects WHERE id = ?1",
            params![project],
            |_| Ok(true),
        )
        .optional()
        .map_err(es)?
        .unwrap_or(false);
    if !exists {
        return Err("That project could not be found.".into());
    }
    let at = crate::db::now();
    let mut doc = doc.clone();
    doc.version = DOC_VERSION;
    let json = serde_json::to_string(&doc).map_err(es)?;
    let tx = c.unchecked_transaction().map_err(es)?;
    tx.execute(
        "INSERT INTO project_designs (project_id, doc, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(project_id) DO UPDATE SET doc = excluded.doc, updated_at = excluded.updated_at",
        params![project, json, at],
    )
    .map_err(es)?;
    tx.execute(
        "UPDATE projects SET updated_at = ?1 WHERE id = ?2",
        params![at, project],
    )
    .map_err(es)?;
    tx.commit().map_err(es)?;
    Ok(at)
}

// ---------------------------------------------------------------------------------------------
// Operations used by the commands

/// The products currently placed in a project's room (after undo/redo), without building the scene.
pub fn placed_items(c: &Connection, project: i64) -> Result<Vec<PlacedItem>, String> {
    let (doc, _) = load(c, project)?;
    Ok(state_of(&doc).items)
}

pub fn get(c: &Connection, project: i64) -> Result<DesignView, String> {
    let (doc, at) = load(c, project)?;
    view_of(&doc, at)
}

/// Checks a room before it is created (for the live preview in the room wizard). Nothing is saved.
pub fn preview(recipe: &RoomRecipe) -> Result<RoomView, String> {
    let state = replay(&[Edit::CreateRoom {
        recipe: recipe.clone(),
    }]);
    let b = build(&state)?.ok_or("No room.")?;
    room_view(&state, &b).ok_or_else(|| "No room.".into())
}

fn validate_opening(spec: &OpeningSpec) -> Result<(), String> {
    opening_kind(&spec.kind)?;
    check_mm("width", spec.width_mm)?;
    check_mm("height", spec.height_mm)?;
    if spec.distance_mm < 0 || spec.distance_mm > MAX_MM {
        return Err("Please enter the distance from the corner in millimetres.".into());
    }
    Ok(())
}

/// Applies one edit if the result is possible; saves and returns the new view.
pub fn apply(c: &Connection, project: i64, edit: Edit) -> Result<DesignView, String> {
    let (mut doc, _) = load(c, project)?;
    let edit = check(&doc, edit)?;
    doc.edits.push(edit);
    doc.undone.clear();
    let at = store(c, project, &doc)?;
    view_of(&doc, at)
}

/// Shows what an edit would look like without saving it (used while dragging a door or window).
pub fn try_edit(c: &Connection, project: i64, edit: Edit) -> Result<DesignView, String> {
    let (mut doc, at) = load(c, project)?;
    let edit = check(&doc, edit)?;
    doc.edits.push(edit);
    view_of(&doc, at)
}

/// Opens or closes a door in the 3D view (not an undo step; the layout is unchanged).
pub fn set_door_open(
    c: &Connection,
    project: i64,
    label: &str,
    degrees: i32,
) -> Result<DesignView, String> {
    let (mut doc, _) = load(c, project)?;
    let state = state_of(&doc);
    if !state.openings.iter().any(|o| o.label == label) {
        return Err(format!("{label} could not be found."));
    }
    let d = degrees.clamp(0, 90);
    if d == 0 {
        doc.door_open.remove(label);
    } else {
        doc.door_open.insert(label.to_string(), d);
    }
    let at = store(c, project, &doc)?;
    view_of(&doc, at)
}

/// Validates an edit against the current design; returns it ready to keep (labels filled in).
fn check(doc: &DesignDoc, edit: Edit) -> Result<Edit, String> {
    let before = state_of(doc);
    let mut edit = edit;
    match &mut edit {
        Edit::CreateRoom { recipe } => {
            if recipe.name.trim().is_empty() {
                recipe.name = "Room".into();
            }
            if recipe.wall_thickness_mm <= 0 {
                recipe.wall_thickness_mm = 100;
            }
        }
        Edit::SetOpening { opening } => {
            validate_opening(opening)?;
            if opening.label.is_empty() {
                opening.label = next_label(&before.openings, &opening.kind);
            } else if !before.openings.iter().any(|o| o.label == opening.label) {
                return Err(format!("{} could not be found.", opening.label));
            }
            let walls = match before.recipe.as_ref().map(|r| &r.outline) {
                Some(_) => build(&before)?
                    .map(|b| b.solution.corners.len())
                    .unwrap_or(0),
                None => 0,
            };
            if opening.wall >= walls {
                return Err("Please choose a wall for it.".into());
            }
        }
        _ => {}
    }
    match &mut edit {
        Edit::AddItem { item } => {
            crate::products::validate(&item.config)?;
            item.id = next_item_id(&before.items);
        }
        Edit::UpdateItem { item } => {
            crate::products::validate(&item.config)?;
            if !before.items.iter().any(|x| x.id == item.id) {
                return Err("That product could not be found.".into());
            }
        }
        Edit::RemoveItem { id } => {
            if !before.items.iter().any(|x| &x.id == id) {
                return Err("That product could not be found.".into());
            }
        }
        Edit::SetPanels { area } => {
            let Some(item) = area
                .key
                .strip_prefix("shop:")
                .and_then(|k| crate::shop::items().iter().find(|i| i.key == k))
            else {
                return Err("Choose a wall panel product.".into());
            };
            if item.category != "Wall panels" {
                return Err(format!("{} isn't a wall panel.", item.name));
            }
            let built = build(&before)?;
            let room = built
                .as_ref()
                .and_then(|b| room_view(&before, b))
                .ok_or("Create the room first.")?;
            let wall = room
                .walls
                .get(area.wall)
                .ok_or("Choose a wall for the panels.")?;
            let ceiling = room.ceiling_mm as f64;
            area.from_mm = area.from_mm.max(0.0);
            area.to_mm = area.to_mm.min(wall.length_mm);
            area.bottom_mm = area.bottom_mm.max(0.0);
            area.top_mm = area.top_mm.min(ceiling);
            if area.to_mm - area.from_mm < 50.0 {
                return Err(format!(
                    "The panels must cover at least 50 mm of wall {} (it is {} mm long).",
                    wall.label,
                    wall.length_mm.round()
                ));
            }
            if area.top_mm - area.bottom_mm < 50.0 {
                return Err("The panels must be at least 50 mm high.".into());
            }
            if area.id.is_empty() {
                let n = before
                    .panel_areas
                    .iter()
                    .filter_map(|a| a.id.strip_prefix('W').and_then(|n| n.parse::<u32>().ok()))
                    .max()
                    .unwrap_or(0);
                area.id = format!("W{}", n + 1);
            } else if !before.panel_areas.iter().any(|a| a.id == area.id) {
                return Err("Those wall panels could not be found.".into());
            }
        }
        Edit::RemovePanels { id } => {
            if !before.panel_areas.iter().any(|a| &a.id == id) {
                return Err("Those wall panels could not be found.".into());
            }
        }
        Edit::ReshapeRoom { points, wall_map } => {
            if before.recipe.is_none() {
                return Err("Create the room first.".into());
            }
            let n = points.len();
            if n < 3 {
                return Err("A room needs at least three corners.".into());
            }
            if n > 40 {
                return Err("That's a lot of corners. Please use at most 40.".into());
            }
            if points.iter().any(|p| {
                !p[0].is_finite()
                    || !p[1].is_finite()
                    || p[0].abs() > 100_000.0
                    || p[1].abs() > 100_000.0
            }) {
                return Err("A corner is too far away.".into());
            }
            if wall_map.iter().flatten().any(|&j| j >= n) {
                return Err("The walls could not be matched up after the change.".into());
            }
            for i in 0..n {
                let (a, b) = (points[i], points[(i + 1) % n]);
                if (b[0] - a[0]).hypot(b[1] - a[1]) < 100.0 {
                    return Err(format!("Wall {} would be shorter than 100 mm. Move the corner further away, or remove it.", wall_label(i)));
                }
            }
            // Walls that aren't neighbours must not cross or touch.
            let seg = |i: usize| (points[i], points[(i + 1) % n]);
            let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
                (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
            };
            for i in 0..n {
                for j in i + 1..n {
                    if j == i + 1 || (i == 0 && j == n - 1) {
                        continue;
                    }
                    let ((a, b), (c, d)) = (seg(i), seg(j));
                    let (d1, d2, d3, d4) = (
                        cross(c, d, a),
                        cross(c, d, b),
                        cross(a, b, c),
                        cross(a, b, d),
                    );
                    if d1 * d2 <= 0.0 && d3 * d4 <= 0.0 {
                        return Err(format!("Walls {} and {} would cross. Move the corner back so the walls go round the room without crossing.", wall_label(i), wall_label(j)));
                    }
                }
            }
        }
        Edit::SetWallBand {
            target,
            key,
            height_mm,
        } => {
            if target != "walls"
                && !target
                    .strip_prefix("wall:")
                    .is_some_and(|i| i.parse::<usize>().is_ok())
            {
                return Err("Choose all walls or one wall for the tiled band.".into());
            }
            if !key.is_empty() {
                let ceiling = before.recipe.as_ref().map(|r| r.ceiling_mm).unwrap_or(2400);
                if *height_mm < 100 {
                    return Err("A tiled band needs to be at least 100 mm high.".into());
                }
                if *height_mm >= ceiling {
                    return Err(format!(
                        "The band would reach the ceiling ({ceiling} mm). To tile the whole wall, choose it as the wall's finish instead."
                    ));
                }
            }
        }
        _ => {}
    }
    if before.recipe.is_none() && !matches!(edit, Edit::CreateRoom { .. }) {
        return Err("Create the room first.".into());
    }
    let mut after = before.clone();
    apply_edit(&mut after, &edit);
    let b = build(&after)?.ok_or("No room.")?;
    if let Some(p) = room_problem(&b) {
        return Err(p);
    }
    // A product being placed or moved must fit where it is put.
    if let Edit::AddItem { item } | Edit::UpdateItem { item } = &edit {
        if let Some(p) = item_problem(&after, &b, item) {
            return Err(p);
        }
    }
    // A door or window being added or changed must fit where it is put.
    if let Edit::SetOpening { opening } = &edit {
        let id = b
            .opening_ids
            .iter()
            .find(|(l, _)| *l == opening.label)
            .map(|(_, id)| *id);
        if let Some(g) = &b.geometry {
            if let Some(p) = g.opening_problems.iter().find(|p| Some(p.opening.0) == id) {
                if let Some(i) = p
                    .issues
                    .iter()
                    .find(|i| i.severity == h3d_openings::OpeningSeverity::Error)
                {
                    return Err(i.message.clone());
                }
            }
        }
    }
    Ok(edit)
}

pub fn undo(c: &Connection, project: i64) -> Result<DesignView, String> {
    let (mut doc, _) = load(c, project)?;
    if doc.edits.len() <= 1 {
        return Err("There is nothing to undo.".into());
    }
    if let Some(e) = doc.edits.pop() {
        doc.undone.push(e);
    }
    let at = store(c, project, &doc)?;
    view_of(&doc, at)
}

pub fn redo(c: &Connection, project: i64) -> Result<DesignView, String> {
    let (mut doc, _) = load(c, project)?;
    let Some(e) = doc.undone.pop() else {
        return Err("There is nothing to redo.".into());
    };
    doc.edits.push(e);
    let at = store(c, project, &doc)?;
    view_of(&doc, at)
}

/// The engine's own name for a door or window kind (used by the interface's pickers).
pub fn opening_defaults() -> Vec<serde_json::Value> {
    [
        OpeningKind::SingleDoor,
        OpeningKind::DoubleDoor,
        OpeningKind::CasementWindow,
        OpeningKind::FixedWindow,
        OpeningKind::SquareOpening,
    ]
    .iter()
    .map(|&k| {
        let d = h3d_openings::defaults(k);
        serde_json::json!({
            "kind": kind_key(k),
            "name": k.display_name(),
            "widthMm": d.width.round_mm(),
            "heightMm": d.height.round_mm(),
            "sillMm": d.sill_height.round_mm(),
        })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Connection, i64) {
        let c = crate::catalogue::test_conn();
        let contact = crate::db::ContactInput {
            name: "Test customer".into(),
            ..Default::default()
        };
        let p = crate::db::create_project(&c, None, Some(&contact), "Kitchen", "kitchen")
            .expect("project");
        (c, p.id)
    }

    fn rect(w: i64, d: i64) -> RoomRecipe {
        RoomRecipe {
            name: "Kitchen".into(),
            room_type: "kitchen".into(),
            outline: Outline::Rectangle {
                width_mm: w,
                depth_mm: d,
            },
            ceiling_mm: 2400,
            wall_thickness_mm: 100,
        }
    }

    fn door(wall: usize) -> OpeningSpec {
        OpeningSpec {
            style: String::new(),
            options: BTreeMap::new(),
            label: String::new(),
            kind: "door".into(),
            wall,
            from: "centre".into(),
            distance_mm: 0,
            width_mm: 838,
            height_mm: 2040,
            sill_mm: 0,
            hinge: "left".into(),
            swing: "in".into(),
        }
    }

    #[test]
    fn styled_windows_and_doors_replace_the_plain_parts_and_keep_their_place() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let mut w = door(0);
        w.kind = "window".into();
        w.width_mm = 1200;
        w.height_mm = 1200;
        w.sill_mm = 900;
        w.style = "sash".into();
        w.options.insert("panes".into(), "3x2".into());
        let v = apply(&c, p, Edit::SetOpening { opening: w }).expect("sash window");
        let ids: Vec<&str> = v
            .scene
            .as_ref()
            .expect("scene")
            .meshes
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert!(
            ids.iter().any(|i| i.ends_with(":part:sash-upper-glass")),
            "{ids:?}"
        );
        assert!(
            !ids.iter().any(|i| i.ends_with(":part:glass-left")),
            "the plain casement glass is replaced"
        );
        assert!(
            ids.iter().any(|i| i.ends_with(":part:window-board")),
            "the board and architraves stay"
        );
        let mut d = door(2);
        d.style = "glazed".into();
        let v = apply(&c, p, Edit::SetOpening { opening: d }).expect("glazed door");
        let ids: Vec<&str> = v
            .scene
            .as_ref()
            .expect("scene")
            .meshes
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert!(
            ids.iter().any(|i| i.ends_with(":part:leaf-glass")),
            "{ids:?}"
        );
        // The style is kept through moving it.
        let mut moved = v
            .room
            .as_ref()
            .expect("room")
            .openings
            .iter()
            .find(|o| o.spec.kind == "door")
            .expect("door")
            .spec
            .clone();
        moved.distance_mm = 500;
        moved.from = "left".into();
        let v = apply(&c, p, Edit::SetOpening { opening: moved }).expect("moved");
        assert_eq!(
            v.room
                .as_ref()
                .expect("room")
                .openings
                .iter()
                .find(|o| o.spec.kind == "door")
                .expect("door")
                .spec
                .style,
            "glazed"
        );
    }

    #[test]
    fn a_new_project_has_no_room_and_a_rectangle_can_be_created() {
        let (c, p) = setup();
        let v = get(&c, p).expect("get");
        assert!(v.room.is_none() && v.scene.is_none());
        let v = apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let r = v.room.expect("room");
        assert_eq!(r.walls.len(), 4);
        assert!((r.area_m2 - 12.0).abs() < 0.001, "{}", r.area_m2);
        assert_eq!(r.status, "ok");
        assert!(!v.scene.expect("scene").meshes.is_empty());
        assert!(
            v.undo.is_none(),
            "creating the room is not undone from inside"
        );
        assert!(v.saved_at > 0);
    }

    #[test]
    fn doors_undo_redo_and_survive_reopening() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let v = apply(&c, p, Edit::SetOpening { opening: door(0) }).expect("door");
        let r = v.room.expect("room");
        assert_eq!(r.openings.len(), 1);
        assert_eq!(r.openings[0].spec.label, "D1");
        let span = r.openings[0].span.expect("span");
        assert!((span[0] - (4000.0 - 838.0) / 2.0).abs() < 0.5, "{span:?}");
        assert_eq!(v.undo.as_deref(), Some("changes to D1"));
        let v = undo(&c, p).expect("undo");
        assert_eq!(v.room.expect("room").openings.len(), 0);
        assert!(v.redo.is_some());
        let v = redo(&c, p).expect("redo");
        assert_eq!(v.room.expect("room").openings.len(), 1);
        // Reopening reads the same design back.
        let again = get(&c, p).expect("reopen");
        assert_eq!(again.room.expect("room").openings[0].spec.label, "D1");
        // A new edit clears redo.
        undo(&c, p).expect("undo");
        let v = apply(&c, p, Edit::SetCeiling { mm: 2500 }).expect("ceiling");
        assert!(v.redo.is_none());
    }

    #[test]
    fn impossible_edits_are_refused_in_plain_english_and_nothing_changes() {
        let (c, p) = setup();
        let e = apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(0, 3000),
            },
        )
        .expect_err("no width");
        assert!(e.contains("width"), "{e}");
        let e = apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(400_000, 3000),
            },
        )
        .expect_err("huge");
        assert!(e.contains("millimetres"), "{e}");
        assert!(get(&c, p).expect("get").room.is_none(), "nothing saved");
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(2000, 3000),
            },
        )
        .expect("create");
        let mut wide = door(0);
        wide.width_mm = 2500;
        let e = apply(&c, p, Edit::SetOpening { opening: wide }).expect_err("too wide");
        assert!(!e.is_empty());
        assert_eq!(
            get(&c, p).expect("get").room.expect("room").openings.len(),
            0
        );
        let e = apply(&c, p, Edit::SetOpening { opening: door(9) }).expect_err("no wall");
        assert!(e.contains("wall"), "{e}");
    }

    #[test]
    fn shrinking_the_room_keeps_a_door_that_no_longer_fits_and_says_so() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let mut d = door(0);
        d.from = "right".into();
        d.distance_mm = 3000;
        apply(&c, p, Edit::SetOpening { opening: d }).expect("door");
        let v = apply(
            &c,
            p,
            Edit::SetOutline {
                outline: Outline::Rectangle {
                    width_mm: 3000,
                    depth_mm: 3000,
                },
            },
        )
        .expect("shrink");
        let r = v.room.expect("room");
        assert_eq!(r.openings.len(), 1, "the door is not silently dropped");
        assert!(r.openings[0].problem.is_some(), "and its problem is shown");
        undo(&c, p).expect("undo puts it back");
        let r = get(&c, p).expect("get").room.expect("room");
        assert!(r.openings[0].problem.is_none());
    }

    fn wall(length_mm: i64, corner_deg: f64) -> WallEntry {
        WallEntry {
            length_mm,
            corner_deg,
            corner_measured: corner_deg != 90.0,
        }
    }

    #[test]
    fn a_room_measured_wall_by_wall_is_built() {
        // An L-shaped room: 4000 x 3000 with a 1000 x 1000 corner taken out at the back right.
        let walls = vec![
            wall(4000, 90.0),
            wall(2000, 90.0),
            wall(1000, 270.0),
            wall(1000, 90.0),
            wall(3000, 90.0),
            wall(3000, 90.0),
        ];
        let mut r = rect(1, 1);
        r.outline = Outline::Walls { walls };
        let v = preview(&r).expect("preview");
        assert_eq!(v.status, "ok", "{:?} {:?}", v.problem, v.notes);
        assert!((v.area_m2 - 11.0).abs() < 0.01, "{}", v.area_m2);
        assert_eq!(v.walls.len(), 6);
    }

    #[test]
    fn walls_that_dont_close_are_explained() {
        let walls = vec![
            wall(4000, 90.0),
            wall(3000, 90.0),
            wall(3500, 90.0),
            wall(3000, 90.0),
        ];
        let mut r = rect(1, 1);
        r.outline = Outline::Walls { walls };
        let v = preview(&r).expect("preview");
        assert_eq!(v.status, "problem");
        let p = v.problem.expect("problem");
        assert!(p.len() > 20, "{p}");
        let (c, pid) = setup();
        let e = apply(&c, pid, Edit::CreateRoom { recipe: r }).expect_err("refused");
        assert_eq!(e, p);
    }

    #[test]
    fn finishes_are_applied_and_the_ready_made_layouts_build() {
        let (c, p) = setup();
        let mut r = rect(1, 1);
        r.outline = Outline::LShape {
            width_mm: 5000,
            depth_mm: 4000,
            cut_width_mm: 2000,
            cut_depth_mm: 1500,
        };
        apply(&c, p, Edit::CreateRoom { recipe: r }).expect("l-shape");
        let v = apply(
            &c,
            p,
            Edit::SetFinish {
                target: "floor".into(),
                key: "floor.grey-vinyl".into(),
            },
        )
        .expect("floor");
        let room = v.room.expect("room");
        assert_eq!(room.floor_finish, "floor.grey-vinyl");
        assert_eq!(room.walls.len(), 6);
        let scene = v.scene.expect("scene");
        assert!(scene.materials.iter().any(|m| m.key == "floor.grey-vinyl"));
        assert!(scene.camera.is_some());
    }

    #[test]
    fn reshaping_in_the_plan_keeps_doors_finishes_and_products_in_place() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let door = OpeningSpec {
            style: String::new(),
            options: BTreeMap::new(),
            label: String::new(),
            kind: "door".into(),
            wall: 2,
            from: "centre".into(),
            distance_mm: 0,
            width_mm: 762,
            height_mm: 1981,
            sill_mm: 0,
            hinge: "left".into(),
            swing: "in".into(),
        };
        apply(&c, p, Edit::SetOpening { opening: door }).expect("door");
        apply(
            &c,
            p,
            Edit::SetFinish {
                target: "wall:2".into(),
                key: "paint.sage-green".into(),
            },
        )
        .expect("finish");
        let v = apply(
            &c,
            p,
            Edit::SetWallBand {
                target: "wall:3".into(),
                key: "paint.navy".into(),
                height_mm: 900,
            },
        )
        .expect("band");
        let room = v.room.expect("room");
        let pts: Vec<[f64; 2]> = room.walls.iter().map(|w| w.start).collect();
        assert_eq!(pts.len(), 4);
        // Same corners: nothing changes.
        let same = apply(
            &c,
            p,
            Edit::ReshapeRoom {
                points: pts.clone(),
                wall_map: vec![],
            },
        )
        .expect("same");
        let r2 = same.room.expect("room");
        let (o1, o2) = (room.walls[0].start, r2.walls[0].start);
        for (a, b) in room.walls.iter().zip(&r2.walls) {
            assert!(
                (a.start[0] - o1[0] - (b.start[0] - o2[0])).abs() < 1.0
                    && (a.start[1] - o1[1] - (b.start[1] - o2[1])).abs() < 1.0
            );
        }
        // Split wall B (index 1) in the middle: walls after it move up by one.
        let mid = [(pts[1][0] + pts[2][0]) / 2.0, (pts[1][1] + pts[2][1]) / 2.0];
        let split = vec![pts[0], pts[1], mid, pts[2], pts[3]];
        let v = apply(
            &c,
            p,
            Edit::ReshapeRoom {
                points: split,
                wall_map: vec![Some(0), Some(1), Some(3), Some(4)],
            },
        )
        .expect("split");
        let r3 = v.room.expect("room");
        assert_eq!(r3.walls.len(), 5);
        assert_eq!(r3.openings[0].spec.wall, 3, "the door stays on its wall");
        assert_eq!(r3.walls[3].finish, "paint.sage-green");
        assert!(r3.walls[4].band.is_some() && r3.walls[3].band.is_none());
        // Walls that cross are refused in plain words.
        let bow = vec![pts[0], pts[2], pts[1], pts[3]];
        assert!(apply(
            &c,
            p,
            Edit::ReshapeRoom {
                points: bow,
                wall_map: vec![]
            }
        )
        .unwrap_err()
        .contains("cross"));
        // A wall under 100 mm is refused.
        let short = vec![pts[0], [pts[0][0] + 50.0, pts[0][1]], pts[2], pts[3]];
        assert!(apply(
            &c,
            p,
            Edit::ReshapeRoom {
                points: short,
                wall_map: vec![]
            }
        )
        .unwrap_err()
        .contains("100 mm"));
    }

    #[test]
    fn reshaping_moves_products_with_the_room_when_wall_a_turns() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let mut s = State::default();
        s.recipe = Some(rect(4000, 3000));
        s.items.push(PlacedItem {
            id: "P1".into(),
            config: crate::products::defaults().remove(0),
            x_mm: 1000.0,
            y_mm: 500.0,
            rotation_deg: 0.0,
        });
        // Turn the whole room by 90° about corner 1: the product turns with it.
        let pts = vec![[0.0, 0.0], [0.0, 4000.0], [-3000.0, 4000.0], [-3000.0, 0.0]];
        apply_edit(
            &mut s,
            &Edit::ReshapeRoom {
                points: pts,
                wall_map: vec![],
            },
        );
        let it = &s.items[0];
        assert!(
            (it.x_mm - 500.0).abs() < 0.01 && (it.y_mm + 1000.0).abs() < 0.01,
            "{} {}",
            it.x_mm,
            it.y_mm
        );
        assert!((it.rotation_deg + 90.0).abs() < 0.01);
        let Some(RoomRecipe {
            outline: Outline::Walls { walls },
            ..
        }) = &s.recipe
        else {
            panic!("walls")
        };
        assert_eq!(
            walls.iter().map(|w| w.length_mm).collect::<Vec<_>>(),
            vec![4000, 3000, 4000, 3000]
        );
        assert!(walls.iter().all(|w| (w.corner_deg - 90.0).abs() < 0.01));
    }

    #[test]
    fn a_tiled_band_covers_the_lower_wall_and_the_finish_stays_above() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        // A window on wall A so the band has to go round an opening.
        let w = OpeningSpec {
            style: String::new(),
            options: BTreeMap::new(),
            label: String::new(),
            kind: "window".into(),
            wall: 0,
            from: "centre".into(),
            distance_mm: 0,
            width_mm: 1000,
            height_mm: 1000,
            sill_mm: 900,
            hinge: "left".into(),
            swing: "in".into(),
        };
        apply(&c, p, Edit::SetOpening { opening: w }).expect("window");
        let band = |target: &str, key: &str, h: i64| Edit::SetWallBand {
            target: target.into(),
            key: key.into(),
            height_mm: h,
        };
        assert!(apply(&c, p, band("walls", "shop:wk-tile", 2400))
            .unwrap_err()
            .contains("ceiling"));
        assert!(apply(&c, p, band("walls", "shop:wk-tile", 50))
            .unwrap_err()
            .contains("100 mm"));
        let v = apply(&c, p, band("walls", "shop:wk-tile", 1200)).expect("band");
        let room = v.room.expect("room");
        assert_eq!(
            room.wall_band,
            Some(WallBand {
                key: "shop:wk-tile".into(),
                height_mm: 1200
            })
        );
        assert!(room
            .walls
            .iter()
            .all(|w| w.band.as_ref().map(|b| b.height_mm) == Some(1200)));
        let scene = v.scene.expect("scene");
        let mat = scene
            .materials
            .iter()
            .position(|m| m.key == "shop:wk-tile")
            .expect("band material") as u32;
        let area = |m: &MeshView| -> f32 {
            m.indices
                .chunks_exact(3)
                .map(|t| {
                    let p = |i: u32| {
                        [
                            m.positions[i as usize * 3],
                            m.positions[i as usize * 3 + 1],
                            m.positions[i as usize * 3 + 2],
                        ]
                    };
                    let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                    let (u, v) = (
                        [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                    );
                    let x = [
                        u[1] * v[2] - u[2] * v[1],
                        u[2] * v[0] - u[0] * v[2],
                        u[0] * v[1] - u[1] * v[0],
                    ];
                    0.5 * (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt()
                })
                .sum()
        };
        for w in &room.walls {
            let id = format!("wall:{}:interior", w.id);
            let top = scene
                .meshes
                .iter()
                .find(|m| m.id == id)
                .expect("upper wall");
            let low = scene
                .meshes
                .iter()
                .find(|m| m.id == format!("{id}:band"))
                .expect("band mesh");
            assert_eq!(low.material, mat);
            assert!(
                low.positions.chunks(3).all(|q| q[1] <= 1.2001),
                "band stays below 1.2 m"
            );
            assert!(
                top.positions.chunks(3).all(|q| q[1] >= 1.1999),
                "wall finish stays above"
            );
            // Nothing lost or doubled: the two parts add up to the wall less any opening.
            let len = w.length_mm as f32 / 1000.0;
            let total = area(low) + area(top);
            assert!(total <= len * 2.4 + 0.01, "{id}: {total}");
            if w.index != 0 {
                assert!(
                    (area(low) - len * 1.2).abs() < 0.01,
                    "{id}: band {}",
                    area(low)
                );
                assert!((total - len * 2.4).abs() < 0.01);
            }
        }
        // One wall without a band; then the band comes off everywhere.
        let v = apply(&c, p, band("wall:1", "", 0)).expect("off one wall");
        let room = v.room.expect("room");
        assert!(room.walls[1].band.is_none() && room.walls[0].band.is_some());
        let v = apply(&c, p, band("walls", "", 0)).expect("off");
        assert!(v
            .scene
            .expect("scene")
            .meshes
            .iter()
            .all(|m| !m.id.ends_with(":band")));
    }

    #[test]
    fn doors_open_without_touching_the_layout_or_undo_and_dragging_previews_without_saving() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        apply(&c, p, Edit::SetOpening { opening: door(0) }).expect("door");
        let before = get(&c, p).expect("get");
        let v = set_door_open(&c, p, "D1", 80).expect("open");
        let o = &v.room.as_ref().expect("room").openings[0];
        assert_eq!(o.open_degrees, 80);
        assert_eq!(
            o.span,
            before.room.as_ref().expect("room").openings[0].span,
            "same place"
        );
        assert_eq!(v.undo, before.undo, "opening a door is not an undo step");
        assert_eq!(
            get(&c, p).expect("get").room.expect("room").openings[0].open_degrees,
            80,
            "saved"
        );
        assert!(set_door_open(&c, p, "D9", 10).is_err());
        // Distances from both corners are given.
        let left = o.from_left_mm.expect("left");
        let right = o.from_right_mm.expect("right");
        assert!(
            (left + right + 838.0 - 4000.0).abs() < 0.5,
            "{left} {right}"
        );
        // A drag preview is not saved.
        let mut moved = o.spec.clone();
        moved.from = "right".into();
        moved.distance_mm = 200;
        let t = try_edit(&c, p, Edit::SetOpening { opening: moved }).expect("try");
        assert!((t.room.expect("room").openings[0].from_right_mm.expect("r") - 200.0).abs() < 0.5);
        let saved = get(&c, p).expect("get").room.expect("room");
        assert!(
            (saved.openings[0].from_right_mm.expect("r") - right).abs() < 0.5,
            "unchanged"
        );
    }

    fn product(kind: &str) -> crate::products::ProductConfig {
        crate::products::defaults()
            .into_iter()
            .find(|c| c.kind == kind)
            .expect("default")
    }

    /// A product standing against the back wall (wall C) of a 4000 x 3000 room, `x` from the left.
    fn against_back(kind: &str, x: f64) -> PlacedItem {
        let config = product(kind);
        let d = crate::products::footprint_depth(&config);
        PlacedItem {
            id: String::new(),
            x_mm: x + config.width_mm as f64 / 2.0,
            y_mm: 3000.0 - d / 2.0,
            rotation_deg: 0.0,
            config,
        }
    }

    #[test]
    fn the_room_and_the_basket_are_separate_and_never_double_count() {
        use crate::basket;
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let mut input = crate::catalogue::sample_input("IKEA", "R1");
        input.price = "10.50".into();
        let pid = crate::catalogue::save_product(&c, &input, "manual")
            .expect("product")
            .id;
        // Add to Room (twice): placed, nothing in the basket, nothing in the total.
        for x in [100.0, 900.0] {
            let mut it = against_back("baseCabinet", x);
            it.config.source = Some(crate::products::SourceRef {
                catalogue_id: pid,
                name: "Unit".into(),
                ..Default::default()
            });
            apply(&c, p, Edit::AddItem { item: it }).expect("place");
        }
        let b = basket::get_basket(&c, p).expect("basket");
        assert!(b.items.is_empty());
        assert_eq!(b.total_pence, 0, "placing does not add to the basket");
        assert_eq!(
            (
                b.placed_only.len(),
                b.placed_only[0].count,
                b.placed_only[0].price_pence
            ),
            (1, 2, 1050)
        );
        // "Add the room's products": one line for both, and doing it again changes nothing.
        let b = basket::ensure_quantity(&c, p, pid, 2).expect("ensure");
        assert_eq!(
            (
                b.items.len(),
                b.items[0].quantity,
                b.items[0].placed,
                b.total_pence
            ),
            (1, 2, 2, 2100)
        );
        assert!(b.placed_only.is_empty());
        let b = basket::ensure_quantity(&c, p, pid, 2).expect("ensure again");
        assert_eq!((b.items.len(), b.total_pence), (1, 2100), "no duplicate");
        // Add to Basket adds a spare without touching the room.
        let b = basket::add_item(&c, p, pid, 1).expect("add");
        assert_eq!(
            (b.items[0].quantity, b.items[0].placed, b.total_pence),
            (3, 2, 3150)
        );
        assert_eq!(placed_items(&c, p).expect("items").len(), 2);
        // Bought or supplied: still part of the project's cost, not still to buy.
        let line = b.items[0].id;
        let b = basket::set_supplied(&c, line, true).expect("supplied");
        assert_eq!((b.total_pence, b.to_buy_pence), (3150, 0));
        // A product typed in by the user is "entered"; a hand-typed basket price too.
        assert_eq!(b.items[0].price_status, "entered");
        let b = basket::set_price(&c, line, 2000).expect("price");
        assert_eq!(
            (
                b.total_pence,
                b.entered_pence,
                b.items[0].price_status.as_str()
            ),
            (6000, 6000, "entered")
        );
        // Removing a placed product changes what is placed, not the basket.
        apply(&c, p, Edit::RemoveItem { id: "P1".into() }).expect("remove");
        let b = basket::get_basket(&c, p).expect("basket");
        assert_eq!((b.items[0].placed, b.total_pence), (1, 6000));
    }

    #[test]
    fn floor_and_wall_panel_quantities_follow_the_room() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3450),
            },
        )
        .expect("create");
        apply(
            &c,
            p,
            Edit::SetFinish {
                target: "floor".into(),
                key: "shop:wk-hayfield-grey-oak-8".into(),
            },
        )
        .expect("floor");
        let v = apply(
            &c,
            p,
            Edit::SetFinish {
                target: "walls".into(),
                key: "shop:bq-aquadry-white-marble".into(),
            },
        )
        .expect("walls");
        let m = crate::materials::for_room(v.room.as_ref().expect("room"));
        let floor = m.iter().find(|l| l.kind == "floor").expect("floor line");
        // 13.8 m² + 10% = 15.18 m² in 2.22 m² packs → 7 packs.
        assert_eq!((floor.packs, floor.buy_unit.as_str()), (Some(7), "pack"));
        assert!(floor.full_pieces > 0 && !floor.cut_pieces.is_empty());
        let panels = m.iter().find(|l| l.kind == "panels").expect("panel line");
        // Walls 4000, 3450, 4000, 3450 with 1000 mm panels: 14 whole + two 450 mm strips, and Smart
        // Cut takes both strips from one panel → 15 panels.
        assert_eq!(panels.full_pieces, 14);
        assert_eq!(panels.cut_pieces.len(), 2);
        assert_eq!(panels.pieces_to_buy, 15);
        assert_eq!(panels.total_pence, 15 * 11000);
        // In the basket, the panels follow the room: a wider room updates the quantity and total.
        let pid = crate::shop::add_to_catalogue(&c, "bq-aquadry-white-marble")
            .expect("add")
            .id;
        let b = crate::basket::add_material(&c, p, pid, panels.buy_qty).expect("basket");
        assert_eq!(
            (b.items[0].quantity, b.items[0].follows_room, b.total_pence),
            (15, true, 15 * 11000)
        );
        let mut o = rect(5000, 3450).outline;
        if let Outline::Rectangle {
            ref mut width_mm, ..
        } = o
        {
            *width_mm = 5000;
        }
        let v = apply(&c, p, Edit::SetOutline { outline: o }).expect("wider");
        let m = crate::materials::for_room(v.room.as_ref().expect("room"));
        assert!(
            m.iter()
                .find(|l| l.kind == "floor")
                .expect("floor")
                .packs
                .expect("packs")
                > 7
        );
        let want = m
            .iter()
            .find(|l| l.kind == "panels")
            .expect("panels")
            .buy_qty;
        assert_eq!(
            want, 17,
            "5000 + 3450 + 5000 + 3450: 16 whole + one panel for both 450 mm strips"
        );
        let b = crate::basket::get_basket(&c, p).expect("basket");
        assert_eq!((b.items[0].quantity, b.total_pence), (17, 17 * 11000));
        // Setting the quantity by hand stops it following.
        let b = crate::basket::set_quantity(&c, b.items[0].id, 20).expect("qty");
        assert!(!b.items[0].follows_room);
        assert_eq!(b.items[0].quantity, 20);
    }

    #[test]
    fn shop_prices_count_as_checked_only_when_read_on_the_page() {
        use crate::basket;
        let (c, p) = setup();
        let checked = crate::shop::items()
            .iter()
            .find(|e| {
                e.price_pence > 0 && e.spec.status.get("price").is_some_and(|v| v == "verified")
            })
            .expect("checked");
        let unsure = crate::shop::items()
            .iter()
            .find(|e| {
                e.price_pence > 0 && e.spec.status.get("price").is_some_and(|v| v != "verified")
            })
            .expect("unsure");
        for (e, want) in [(checked, "checked"), (unsure, "unconfirmed")] {
            let id = crate::shop::add_to_catalogue(&c, &e.key).expect("add").id;
            let b = basket::add_item(&c, p, id, 1).expect("basket");
            assert_eq!(
                b.items
                    .iter()
                    .find(|i| i.product_id == Some(id))
                    .expect("line")
                    .price_status,
                want,
                "{}",
                e.key
            );
        }
    }

    #[test]
    fn wall_hung_basins_and_vanities_fit_flush_against_every_wall() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        for (kind, style) in [
            ("basin", "wallHung"),
            ("basin", "semiPedestal"),
            ("vanityUnit", ""),
        ] {
            let mut config = product(kind);
            if kind == "basin" {
                config.style = style.into();
                config.mounting = "wall".into();
                config.height_mm = 160;
                config.elevation_mm = 690;
            } else {
                config.mounting = "wall".into();
                config.height_mm = 500;
                config.elevation_mm = 350;
            }
            let d = crate::products::footprint_depth(&config);
            let w = config.width_mm as f64;
            // Flush against walls C (back), A (front), D (left) and B (right).
            for (x, y, rot) in [
                (1000.0, 3000.0 - d / 2.0, 0.0),
                (1000.0, d / 2.0, 180.0),
                (d / 2.0, 1500.0, 90.0),
                (4000.0 - d / 2.0, 1500.0, 270.0),
            ] {
                let v = apply(
                    &c,
                    p,
                    Edit::AddItem {
                        item: PlacedItem {
                            id: String::new(),
                            config: config.clone(),
                            x_mm: x,
                            y_mm: y,
                            rotation_deg: rot,
                        },
                    },
                )
                .unwrap_or_else(|e| panic!("{kind} {style} at rotation {rot}: {e}"));
                let last = v.items.last().expect("item");
                assert!(
                    last.problem.is_none(),
                    "{kind} {style} at rotation {rot}: {:?}",
                    last.problem
                );
                let _ = w;
                apply(
                    &c,
                    p,
                    Edit::RemoveItem {
                        id: last.item.id.clone(),
                    },
                )
                .expect("remove");
            }
        }
        // A wall-hung basin may hang above a low floor-standing unit, but not overlap one at its height.
        let mut basin = product("basin");
        basin.style = "wallHung".into();
        basin.mounting = "wall".into();
        basin.height_mm = 160;
        basin.elevation_mm = 690;
        let d = crate::products::footprint_depth(&basin);
        let hung = PlacedItem {
            id: String::new(),
            config: basin,
            x_mm: 1000.0,
            y_mm: 3000.0 - d / 2.0,
            rotation_deg: 0.0,
        };
        apply(&c, p, Edit::AddItem { item: hung }).expect("hung basin");
        let mut low = product("bedsideTable");
        low.height_mm = 550;
        let ld = crate::products::footprint_depth(&low);
        apply(
            &c,
            p,
            Edit::AddItem {
                item: PlacedItem {
                    id: String::new(),
                    config: low,
                    x_mm: 1000.0,
                    y_mm: 3000.0 - ld / 2.0,
                    rotation_deg: 0.0,
                },
            },
        )
        .expect("a low unit can go under a wall-hung basin");
    }

    #[test]
    fn products_are_placed_checked_and_undone_like_any_other_edit() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let v = apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("baseCabinet", 0.0),
            },
        )
        .expect("base cabinet in the corner");
        assert_eq!(v.items.len(), 1);
        assert_eq!(v.items[0].item.id, "P1");
        assert!(v.items[0].problem.is_none());
        let scene = v.scene.expect("scene");
        assert!(scene.meshes.iter().any(|m| m.id == "item:P1:door0"));
        assert!(scene.materials.iter().any(|m| m.key == "worktop.oak"));
        // Next to it is fine; on top of it is not.
        apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("baseCabinet", 600.0),
            },
        )
        .expect("next to it");
        let e = apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("drawerCabinet", 300.0),
            },
        )
        .expect_err("overlap");
        assert!(e.contains("overlap"), "{e}");
        // A wall cabinet above the base units is fine (different height).
        apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("wallCabinet", 0.0),
            },
        )
        .expect("wall unit");
        // Through the wall is refused.
        let mut out = against_back("baseCabinet", 2000.0);
        out.y_mm += 200.0;
        let e = apply(&c, p, Edit::AddItem { item: out }).expect_err("through wall");
        assert!(e.contains("wall"), "{e}");
        // Moving one is a single undo step.
        let mut moved = get(&c, p).expect("get").items[0].item.clone();
        moved.x_mm += 1500.0;
        let v = apply(&c, p, Edit::UpdateItem { item: moved }).expect("move");
        assert_eq!(v.undo.as_deref(), Some("changes to the base cabinet"));
        let v = undo(&c, p).expect("undo");
        assert!((v.items[0].item.x_mm - 300.0).abs() < 0.5);
        let v = apply(&c, p, Edit::RemoveItem { id: "P2".into() }).expect("remove");
        assert_eq!(v.items.len(), 2);
    }

    #[test]
    fn products_may_not_block_a_door_or_cover_a_window() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        // A door on the back wall, 300 mm from the right-hand corner as seen from inside.
        let mut d = door(2);
        d.from = "right".into();
        d.distance_mm = 300;
        apply(&c, p, Edit::SetOpening { opening: d }).expect("door");
        // Wall C runs right to left; its right-hand corner (seen from inside) is at x = 4000.
        let e = apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("baseCabinet", 3000.0),
            },
        )
        .expect_err("blocks the door");
        assert!(e.contains("door D1"), "{e}");
        apply(
            &c,
            p,
            Edit::AddItem {
                item: against_back("baseCabinet", 0.0),
            },
        )
        .expect("clear of it");
        let mut w = door(0);
        w.kind = "window".into();
        w.width_mm = 1200;
        w.height_mm = 1050;
        w.sill_mm = 900;
        apply(&c, p, Edit::SetOpening { opening: w }).expect("window on wall A");
        // A tall cabinet against wall A in front of the window.
        let config = product("tallCabinet");
        let d = crate::products::footprint_depth(&config);
        let tall = PlacedItem {
            id: String::new(),
            x_mm: 2000.0,
            y_mm: d / 2.0,
            rotation_deg: 180.0,
            config,
        };
        let e = apply(&c, p, Edit::AddItem { item: tall }).expect_err("covers window");
        assert!(e.contains("window W1"), "{e}");
    }

    #[test]
    fn a_product_preview_is_built_round_the_origin() {
        let v = product_preview(&product("fridge")).expect("preview");
        assert!(!v.meshes.is_empty());
        let xs: Vec<f32> = v
            .meshes
            .iter()
            .flat_map(|m| m.positions.chunks(3).map(|p| p[0]))
            .collect();
        let (lo, hi) = xs
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!((lo + hi).abs() < 0.01, "centred: {lo} {hi}");
        let mut bad = product("fridge");
        bad.width_mm = 10;
        assert!(product_preview(&bad).is_err());
    }

    /// Prints real engine output for sample rooms so the interface can be checked in a browser
    /// against true geometry. Run by CI with `--ignored --nocapture`; not part of the normal tests.
    /// Writes every Shop product's model (one per product family) to a folder for the visual
    /// review against the retailer's photos. CI uploads the folder; nothing here is shipped.
    #[test]
    #[ignore]
    fn dump_shop_models_for_review() {
        let dir = std::env::var("H3D_MODEL_DUMP").unwrap_or_else(|_| "target/model-review".into());
        std::fs::create_dir_all(&dir).expect("dir");
        let mut seen = std::collections::BTreeSet::new();
        let mut index = Vec::new();
        let mut files: Vec<(String, String)> = Vec::new();
        for e in crate::shop::items() {
            let c0 = crate::catalogue::test_conn();
            let prod = crate::shop::add_to_catalogue(&c0, &e.key).expect("add");
            let comp = crate::products::from_catalogue(&prod);
            index.push(serde_json::json!({
                "key": e.key, "retailer": e.retailer, "name": e.name, "kind": e.spec.kind,
                "family": e.family, "status": comp.status, "message": comp.message, "config": comp.config,
            }));
            let fam = if e.family.is_empty() {
                e.key.clone()
            } else {
                e.family.clone()
            };
            let Some(cfg) = comp.config else { continue };
            if !seen.insert(fam) {
                continue;
            }
            let pv = product_preview_in_context(&cfg).expect("preview");
            files.push((
                format!("{}.json", e.key),
                serde_json::to_string(&pv).expect("json"),
            ));
        }
        files.push((
            "index.json".into(),
            serde_json::to_string(&index).expect("json"),
        ));
        // Also printed as a zip in base64 lines (the build log is readable where artifacts aren't).
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            use std::io::Write;
            let mut z = zip::ZipWriter::new(&mut buf);
            let opt = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for (name, body) in &files {
                std::fs::write(format!("{dir}/{name}"), body).expect("write");
                z.start_file(name.as_str(), opt).expect("zip");
                z.write_all(body.as_bytes()).expect("zip write");
            }
            z.finish().expect("zip finish");
        }
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
        for (i, chunk) in b64.as_bytes().chunks(60_000).enumerate() {
            println!("H3D-ZIP {i} {}", std::str::from_utf8(chunk).expect("ascii"));
        }
        println!(
            "H3D-MODEL-DUMP {} products, {} models",
            index.len(),
            seen.len()
        );
    }

    /// Where a product lands when dropped against wall `wall`, `from_start` mm along it: the same
    /// rule as the interface's snapping (flush against the wall, facing into the room).
    fn snap_to_wall(
        v: &DesignView,
        wall: usize,
        from_start: f64,
        config: crate::products::ProductConfig,
    ) -> PlacedItem {
        let w = &v.room.as_ref().expect("room").walls[wall];
        let len = ((w.end[0] - w.start[0]).powi(2) + (w.end[1] - w.start[1]).powi(2)).sqrt();
        let u = [(w.end[0] - w.start[0]) / len, (w.end[1] - w.start[1]) / len];
        let n = [-w.outward[0], -w.outward[1]];
        let d = crate::products::footprint_depth(&config);
        let sc = from_start + config.width_mm as f64 / 2.0;
        let rot = n[0].atan2(-n[1]).to_degrees();
        PlacedItem {
            id: String::new(),
            x_mm: w.start[0] + u[0] * sc + n[0] * d / 2.0,
            y_mm: w.start[1] + u[1] * sc + n[1] * d / 2.0,
            rotation_deg: rot,
            config,
        }
    }

    fn shop_config(key: &str) -> crate::products::ProductConfig {
        // "gen:kind:style:width": a home-made unit (e.g. a blind corner unit) rather than a Shop product.
        // "key@style": a Shop product built the other way round (e.g. a blind corner's blind side).
        if let Some((k, style)) = key.split_once('@') {
            let mut c = shop_config(k);
            c.style = style.into();
            return c;
        }
        if let Some(rest) = key.strip_prefix("gen:") {
            let parts: Vec<&str> = rest.split(':').collect();
            let mut c = crate::products::defaults()
                .into_iter()
                .find(|c| c.kind == parts[0])
                .expect("kind");
            c.style = parts[1].into();
            c.width_mm = parts[2].parse().expect("width");
            c.front = "front.white-matt".into();
            return c;
        }
        let c0 = crate::catalogue::test_conn();
        let prod = crate::shop::add_to_catalogue(&c0, key).expect("add");
        crate::products::from_catalogue(&prod)
            .config
            .unwrap_or_else(|| panic!("{key} has no model"))
    }

    #[test]
    fn every_wall_mounted_product_fits_against_every_wall_of_an_empty_room() {
        // Wall-hung basins, toilets and vanities, wall cabinets, mirrors, cabinets, radiators and
        // towel rails: each placed by the interface's snapping rule in the middle of each wall.
        let mut tried = 0;
        let mut problems = Vec::new();
        for e in crate::shop::items() {
            let c0 = crate::catalogue::test_conn();
            let prod = crate::shop::add_to_catalogue(&c0, &e.key).expect("add");
            let Some(cfg) = crate::products::from_catalogue(&prod).config else {
                continue;
            };
            let wall_mounted = cfg.mounting == "wall"
                || matches!(cfg.style.as_str(), "wallHung" | "semiPedestal")
                || matches!(
                    cfg.kind.as_str(),
                    "wallCabinet"
                        | "mirror"
                        | "mirrorCabinet"
                        | "bathroomWallCabinet"
                        | "radiator"
                        | "towelRail"
                );
            if !wall_mounted || cfg.width_mm > 2400 {
                continue;
            }
            let (c, p) = setup();
            let v = apply(
                &c,
                p,
                Edit::CreateRoom {
                    recipe: rect(3000, 2600),
                },
            )
            .expect("room");
            for wall in 0..4 {
                let len = if wall % 2 == 0 { 3000.0 } else { 2600.0 };
                let item = snap_to_wall(&v, wall, (len - cfg.width_mm as f64) / 2.0, cfg.clone());
                tried += 1;
                if let Err(e2) = apply(&c, p, Edit::AddItem { item }) {
                    problems.push(format!("{} on wall {wall}: {e2}", e.key));
                }
                let _ = apply(&c, p, Edit::RemoveItem { id: "P1".into() });
            }
        }
        assert!(tried > 100, "{tried}");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The three representative rooms for the visual review (kitchen, bathroom, bedroom), made from
    /// real catalogue products placed the way the interface places them. Placement problems are
    /// printed, not hidden.
    #[test]
    #[ignore]
    fn print_qa_rooms() {
        type Plan<'a> = Vec<(usize, f64, &'a str, Option<i64>)>;
        let rooms: Vec<(&str, i64, i64, Option<&str>, Option<&str>, Plan)> = vec![
            (
                "kitchen",
                4200,
                3200,
                Some("shop:wk-livingstone-grey-600"),
                None,
                vec![
                    // An L-shaped kitchen: a blind corner unit where wall C meets wall B.
                    // IKEA METOD 128 × 68 blind corner unit, built with its blind part on the right.
                    (
                        2,
                        0.0,
                        "ik-metod-corner-shelf-voxtorp-oak@cornerRight",
                        None,
                    ),
                    (2, 1275.0, "gen:sinkCabinet::600", None),
                    // A separate inset sink on the sink unit's worktop (wall 9 = "on the unit just placed").
                    (9, 0.0, "hw-snk5181", None),
                    (2, 1875.0, "wk-orlando-white-slab-base-600", None),
                    (2, 2475.0, "wk-madison-white-drawer-600", None),
                    (2, 3075.0, "wk-orlando-white-oven-600", None),
                    (9, 0.0, "hw-lam1804", None),
                    (2, 0.0, "gen:wallCabinet:lCornerRight:600", None),
                    (2, 600.0, "wk-madison-grey-wall-600", None),
                    (2, 1200.0, "ik-knoxhult-wall-60x75-white", None),
                    (2, 1800.0, "bq-stevia-wall-600", None),
                    (2, 2400.0, "wk-madison-grey-narrow-wall-600", None),
                    (1, 2000.0, "wk-madison-grey-base-600", None),
                    (1, 1500.0, "wk-dakota-base-500", None),
                    (1, 1200.0, "wk-dakota-base-300", None),
                    (1, 600.0, "wk-universal-tower-600", None),
                    // Wall units on the side wall, meeting the L-shaped corner unit.
                    (1, 2000.0, "bq-stevia-wall-600", None),
                    (1, 1400.0, "ik-knoxhult-wall-60x75-white", None),
                ],
            ),
            (
                "kitchen-l",
                3600,
                3000,
                Some("shop:wk-livingstone-grey-600"),
                None,
                vec![
                    // The other corner configuration: an L-shaped corner base unit with its own L worktop,
                    // runs on both walls meeting its ends, an undermount sink and a hob.
                    // Wickes Ohio Porcelain 925 mm L-shaped corner unit (two 300 mm doors and a corner filler).
                    (2, 0.0, "wk-ohio-porcelain-corner-base-925", None),
                    (2, 925.0, "gen:sinkCabinet::1000", None),
                    (9, 0.0, "hw-snk1027-sized", None),
                    (2, 1925.0, "wk-madison-white-drawer-600", None),
                    (2, 2525.0, "wk-orlando-white-oven-600", None),
                    (9, 0.0, "hw-lam1725", None),
                    (1, 1475.0, "wk-madison-grey-base-600", None),
                    (1, 875.0, "wk-ohio-grey-shaker-base-600", None),
                    (2, 0.0, "gen:wallCabinet:lCornerRight:600", None),
                    (2, 600.0, "bq-stevia-wall-600", None),
                    (2, 1200.0, "bq-stevia-wall-600", None),
                    (1, 1800.0, "bq-stevia-wall-600", None),
                ],
            ),
            (
                "bathroom",
                3000,
                2600,
                Some("shop:wk-porto-grey-600"),
                None,
                vec![
                    (0, 0.0, "bq-shaftesbury-1700", None),
                    (1, 1200.0, "bq-cl-lanzo-cc", None),
                    (1, 300.0, "bq-vito-semi-550", None),
                    (2, 150.0, "ik-hemnes-orrsjon-62-tap", None),
                    (2, 2100.0, "bq-balterley-sq-900", None),
                    (2, 1150.0, "wk-kerala-square-wh", None),
                    (3, 1300.0, "wk-lakemoor-gloss-white-std-600", None),
                    (3, 1300.0, "wk-concept-oval-ct-600", Some(840)),
                ],
            ),
            (
                "bedroom",
                4000,
                3600,
                Some("shop:bq-albury-oak-7"),
                None,
                vec![
                    (2, 200.0, "ik-gullaberg-wardrobe", None),
                    (2, 1500.0, "ik-pax-forsand-200", None),
                    (0, 300.0, "ik-brimnes-chest-4", None),
                    (0, 1300.0, "ik-radmanso-6", None),
                    (3, 600.0, "ik-tonstad-bedside", None),
                    (3, 2600.0, "ik-radmanso-bedside", None),
                ],
            ),
        ];
        for (name, w, d, floor, walls, plan) in rooms {
            let (c, p) = setup();
            let mut r = rect(w, d);
            r.room_type = if name == "bedroom" {
                "bedroom".into()
            } else if name == "bathroom" {
                "bathroom".into()
            } else {
                "kitchen".into()
            };
            let mut v = apply(&c, p, Edit::CreateRoom { recipe: r }).expect("room");
            if let Some(f) = floor {
                v = apply(
                    &c,
                    p,
                    Edit::SetFinish {
                        target: "floor".into(),
                        key: f.into(),
                    },
                )
                .expect("floor");
            }
            if let Some(f) = walls {
                v = apply(
                    &c,
                    p,
                    Edit::SetWallBand {
                        target: "walls".into(),
                        key: f.into(),
                        height_mm: 2000,
                    },
                )
                .expect("band");
            }
            let mut door = door(if name.starts_with("kitchen") {
                0
            } else if name == "bedroom" {
                1
            } else {
                3
            });
            door.from = "right".into();
            door.distance_mm = 200;
            if name == "bathroom" {
                door.wall = 3;
                door.distance_mm = 1950;
            }
            v = apply(&c, p, Edit::SetOpening { opening: door }).unwrap_or(v);
            // What's already on each wall: (wall, from, to, config), to line new units up the way the
            // interface does (levelled legs, wall units' tops in line).
            let mut placed: Vec<(usize, f64, f64, crate::products::ProductConfig)> = Vec::new();
            for (wall, at, key, elev) in plan {
                if wall == 9 {
                    // A sink or hob on the worktop of the unit placed just before it.
                    let host = v
                        .items
                        .last()
                        .map(|i| i.item.clone())
                        .expect("a unit to stand on");
                    let mut cfg = if key == "hw-snk1027-sized" {
                        // Howdens doesn't give this undermount sink's size: a typical one, for the test.
                        let mut sc = crate::products::defaults()
                            .into_iter()
                            .find(|d| d.kind == "sink")
                            .expect("sink");
                        (sc.width_mm, sc.depth_mm, sc.height_mm) = (540, 440, 200);
                        sc.style = "undermount".into();
                        sc.worktop_finish.clear();
                        sc
                    } else {
                        shop_config(key)
                    };
                    let hf = item_frame(&host);
                    let (sw, sd) = (cfg.width_mm as f64, cfg.depth_mm as f64);
                    let pos = if cfg.kind == "sink" {
                        let (b0, b1) = crate::sink::bowl_zone(&cfg);
                        hf.plan(
                            hf.w / 2.0 - (b0 + b1) / 2.0 + sw / 2.0,
                            crate::kitchen::sink_setback(&cfg, host.config.depth_mm as f64)
                                + sd / 2.0,
                        )
                    } else {
                        hf.plan(hf.w / 2.0, 40.0 + sd / 2.0)
                    };
                    cfg.elevation_mm = crate::products::band(&host.config).1 as i64;
                    let item = PlacedItem {
                        id: String::new(),
                        config: cfg,
                        x_mm: pos[0],
                        y_mm: pos[1],
                        rotation_deg: host.rotation_deg,
                    };
                    match apply(&c, p, Edit::AddItem { item }) {
                        Ok(nv) => v = nv,
                        Err(e) => println!("H3D-QA {name}: {key} on the worktop: {e}"),
                    }
                    continue;
                }
                let mut cfg = shop_config(key);
                if let Some(e) = elev {
                    cfg.elevation_mm = e;
                }
                let floor_unit = |k: &str| {
                    matches!(
                        k,
                        "baseCabinet" | "drawerCabinet" | "sinkCabinet" | "ovenCabinet"
                    )
                };
                let (s0, s1) = (at, at + cfg.width_mm as f64);
                let touching = |p: &&(usize, f64, f64, crate::products::ProductConfig)| {
                    p.0 == wall && ((p.2 - s0).abs() < 2.0 || (p.1 - s1).abs() < 2.0)
                };
                if floor_unit(&cfg.kind) && cfg.plinth {
                    // Beside it on the same wall, or else met round a corner (as the interface does).
                    let corner = || {
                        let it = snap_to_wall(&v, wall, at, cfg.clone());
                        let (r, d) = (
                            it.rotation_deg.to_radians(),
                            crate::products::footprint_depth(&cfg),
                        );
                        let (a, f) = ([r.cos(), r.sin()], [r.sin(), -r.cos()]);
                        let ours: Vec<[f64; 2]> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                            .iter()
                            .map(|(i, j)| {
                                let (du, dv) = ((i - 0.5) * cfg.width_mm as f64, (j - 0.5) * d);
                                [
                                    it.x_mm + a[0] * du + f[0] * dv,
                                    it.y_mm + a[1] * du + f[1] * dv,
                                ]
                            })
                            .collect();
                        let bx = |q: &[[f64; 2]]| {
                            let xs = q.iter().map(|p| p[0]);
                            let ys = q.iter().map(|p| p[1]);
                            (
                                xs.clone().fold(f64::MAX, f64::min),
                                ys.clone().fold(f64::MAX, f64::min),
                                xs.fold(f64::MIN, f64::max),
                                ys.fold(f64::MIN, f64::max),
                            )
                        };
                        let (ax0, ay0, ax1, ay1) = bx(&ours[..]);
                        v.items
                            .iter()
                            .find(|o| {
                                let (bx0, by0, bx1, by1) = bx(&o.corners[..]);
                                floor_unit(&o.item.config.kind)
                                    && o.item.config.plinth
                                    && (bx0 - ax1).max(ax0 - bx1).max(0.0) < 3.0
                                    && (by0 - ay1).max(ay0 - by1).max(0.0) < 3.0
                            })
                            .map(|o| o.item.config.clone())
                    };
                    if let Some(n) = placed
                        .iter()
                        .filter(touching)
                        .find(|p| floor_unit(&p.3.kind) && p.3.plinth)
                        .map(|p| p.3.clone())
                        .or_else(corner)
                    {
                        let delta =
                            (n.elevation_mm + n.height_mm) - (cfg.elevation_mm + cfg.height_mm);
                        let leg = crate::products::leg_h(&cfg) + delta as f64;
                        if delta != 0 && delta.abs() <= 80 && (80.0..=250.0).contains(&leg) {
                            cfg.height_mm += delta;
                            cfg.options
                                .insert("legMm".into(), format!("{}", leg.round()));
                        }
                    }
                }
                if cfg.kind == "wallCabinet" {
                    let n = placed
                        .iter()
                        .filter(touching)
                        .find(|p| matches!(p.3.kind.as_str(), "wallCabinet" | "tallCabinet"))
                        .or_else(|| {
                            placed
                                .iter()
                                .find(|p| p.0 == wall && p.3.kind == "wallCabinet")
                        });
                    if let Some(n) = n {
                        let e = n.3.elevation_mm + n.3.height_mm - cfg.height_mm;
                        if e >= 1000 {
                            cfg.elevation_mm = e;
                        }
                    }
                }
                placed.push((wall, s0, s1, cfg.clone()));
                let item = snap_to_wall(&v, wall, at, cfg);
                match apply(&c, p, Edit::AddItem { item }) {
                    Ok(nv) => v = nv,
                    Err(e) => println!("H3D-QA {name}: {key} on wall {wall} at {at} mm: {e}"),
                }
            }
            // Wall panels only where they belong: the two walls of the shower corner and behind the
            // bath; the other walls stay painted.
            if name == "bathroom" {
                for (wall, from, to, top) in [
                    (2, 2100.0, 3000.0, 2000.0),
                    (3, 0.0, 900.0, 2000.0),
                    (0, 0.0, 1700.0, 1200.0),
                ] {
                    let area = PanelArea {
                        id: String::new(),
                        wall,
                        key: "shop:bq-aquadry-white-marble".into(),
                        from_mm: from,
                        to_mm: to,
                        bottom_mm: 0.0,
                        top_mm: top,
                    };
                    if let Err(e) = apply(&c, p, Edit::SetPanels { area }) {
                        println!("H3D-QA {name}: wall panels on wall {wall}: {e}");
                    }
                }
            }
            // One retailer worktop on every base unit: post-formed laminate (mason's mitre) in the
            // blind-corner kitchen, square-edged compact laminate (mitre) in the L-shaped one.
            let worktop = match name {
                "kitchen" => Some("bq-kabsa-walnut"),
                "kitchen-l" => Some("hw-wok2160"),
                _ => None,
            };
            if let Some(k) = worktop {
                let wc = shop_config(k);
                let options = wc
                    .options
                    .iter()
                    .filter(|(o, _)| o.starts_with("worktop"))
                    .map(|(a, b)| (a.clone(), b.clone()))
                    .collect();
                if let Err(e) = apply(
                    &c,
                    p,
                    Edit::SetWorktop {
                        finish: wc.worktop_finish.clone(),
                        options,
                    },
                ) {
                    println!("H3D-QA {name}: worktop {k}: {e}");
                }
            }
            let v = get(&c, p).expect("view");
            for it in &v.items {
                for j in &it.joins {
                    println!("H3D-QA-JOIN {name} {}: {j}", it.item.id);
                }
            }
            println!(
                "H3D-FIXTURE qa-{name} {}",
                serde_json::to_string(&v).expect("json")
            );
        }
    }

    #[test]
    #[ignore]
    fn print_design_fixtures() {
        let (c, p) = setup();
        apply(
            &c,
            p,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("create");
        let mut d = door(0);
        d.from = "right".into();
        d.distance_mm = 400;
        apply(&c, p, Edit::SetOpening { opening: d }).expect("door");
        let mut w = door(2);
        w.kind = "window".into();
        w.width_mm = 1200;
        w.height_mm = 1050;
        w.sill_mm = 900;
        let v = apply(&c, p, Edit::SetOpening { opening: w }).expect("window");
        println!(
            "H3D-FIXTURE rect {}",
            serde_json::to_string(&v).expect("json")
        );
        let mut r = rect(1, 1);
        r.outline = Outline::LShape {
            width_mm: 5000,
            depth_mm: 4000,
            cut_width_mm: 2000,
            cut_depth_mm: 1500,
        };
        let v = apply(&c, p, Edit::CreateRoom { recipe: r }).expect("l");
        println!(
            "H3D-FIXTURE lshape {}",
            serde_json::to_string(&v).expect("json")
        );
        // A bathroom with a tiled band to 1200 mm (a real Wickes tile) and paint above, one wall to 2000 mm.
        let (cb, pb) = setup();
        apply(
            &cb,
            pb,
            Edit::CreateRoom {
                recipe: rect(3000, 2400),
            },
        )
        .expect("bath room");
        let tile = crate::shop::items()
            .iter()
            .find(|i| i.spec.kind == "surface" && i.spec.uses.iter().any(|u| u == "wall"))
            .expect("wall tile");
        apply(
            &cb,
            pb,
            Edit::SetWallBand {
                target: "walls".into(),
                key: format!("shop:{}", tile.key),
                height_mm: 1200,
            },
        )
        .expect("band");
        let vb = apply(
            &cb,
            pb,
            Edit::SetWallBand {
                target: "wall:1".into(),
                key: format!("shop:{}", tile.key),
                height_mm: 2000,
            },
        )
        .expect("band 2");
        println!(
            "H3D-FIXTURE bandroom {}",
            serde_json::to_string(&vb).expect("json")
        );
        // Door and window types for the visual review: one room, a window of each type and doors.
        let (cs, ps) = setup();
        apply(
            &cs,
            ps,
            Edit::CreateRoom {
                recipe: rect(9000, 6000),
            },
        )
        .expect("styles room");
        let styles = [
            "", "sideHung", "tiltTurn", "french", "sliding", "sash", "topHung",
        ];
        for (i, st) in styles.iter().enumerate() {
            let mut w = door((i % 2) * 2);
            w.kind = "window".into();
            w.width_mm = 1000;
            w.height_mm = 1200;
            w.sill_mm = 900;
            w.from = "left".into();
            w.distance_mm = 300 + (i / 2) as i64 * 2100;
            w.style = st.to_string();
            w.options.insert(
                "panes".into(),
                if *st == "sash" {
                    "3x2".into()
                } else {
                    "2x1".into()
                },
            );
            if i == 3 {
                w.options.insert("frame".into(), "anthracite".into());
            }
            apply(&cs, ps, Edit::SetOpening { opening: w }).expect("styled window");
        }
        for (i, st) in ["glazed", "partGlazed", "sliding", "bifold"]
            .iter()
            .enumerate()
        {
            let mut d = door(1 + (i % 2) * 2);
            d.from = "left".into();
            d.distance_mm = 300 + (i / 2) as i64 * 1500;
            d.style = st.to_string();
            d.options.insert(
                "colour".into(),
                if i == 1 { "oak".into() } else { "white".into() },
            );
            apply(&cs, ps, Edit::SetOpening { opening: d }).expect("styled door");
        }
        let vs = get(&cs, ps).expect("styles");
        println!(
            "H3D-FIXTURE styles {}",
            serde_json::to_string(&vs).expect("json")
        );
        let mut base = product("baseCabinet");
        base.front = "front.sage".into();
        base.drawers = 1;
        let pv = product_preview(&base).expect("preview");
        println!(
            "H3D-FIXTURE product {}",
            serde_json::to_string(&pv).expect("json")
        );
        // Real Shop products as the room shows them.
        for key in [
            "wk-malmo-600-mistyblue-fs",
            "ik-enhet-drawers-grey",
            "wk-cleveland-cc",
            "bq-kartell-550",
            "bq-shaftesbury-1700",
            "bq-balterley-sq-900",
            "bq-mira-flight-quad-900",
            "ik-kleppstad-2d-white",
            "ik-malm-2-white",
            "bq-vito-semi-550",
            "wk-norden-round-ct-400",
            "wk-kerala-square-wh",
            "wk-chennai-btw",
            "ik-vihals-chest-4",
            "ik-hauga-sliding-white",
            "bq-atomia-mirrored-750-white",
            "ik-knoxhult-120-white-frame",
            "bq-kitchenkit-base-1000-cashmere",
        ] {
            let e = crate::shop::items()
                .iter()
                .find(|i| i.key == key)
                .expect("shop item");
            let c0 = crate::catalogue::test_conn();
            let prod = crate::shop::add_to_catalogue(&c0, &e.key).expect("add");
            let cfg = crate::products::from_catalogue(&prod)
                .config
                .expect("config");
            let pv = product_preview(&cfg).expect("preview");
            println!(
                "H3D-FIXTURE shop-{key} {}",
                serde_json::to_string(&pv).expect("json")
            );
        }
        // Shower assemblies for the visual review.
        let showers: [(i64, i64, &str, &[(&str, &str)], &str); 6] = [
            (
                900,
                900,
                "quadrant",
                &[("shower", "mixerBar")],
                "metal.chrome",
            ),
            (
                1400,
                900,
                "",
                &[
                    ("enclosure", "walkIn"),
                    ("shower", "concealed"),
                    ("head", "rain300"),
                    ("bodyJets", "2"),
                ],
                "metal.black",
            ),
            (
                1700,
                800,
                "",
                &[
                    ("enclosure", "sliding"),
                    ("shower", "rigidRiser"),
                    ("head", "rain200"),
                    ("walls", "recess"),
                ],
                "metal.chrome",
            ),
            (
                900,
                900,
                "",
                &[
                    ("enclosure", "cornerEntry"),
                    ("walls", "corner"),
                    ("shower", "electric"),
                ],
                "metal.chrome",
            ),
            (
                1200,
                800,
                "quadrant",
                &[("side", "right"), ("glass", "tinted")],
                "metal.brass",
            ),
            (
                900,
                900,
                "",
                &[
                    ("enclosure", "hinged"),
                    ("walls", "corner"),
                    ("frame", "framed"),
                    ("glass", "frosted"),
                    ("controls", "side"),
                ],
                "metal.brushed-steel",
            ),
        ];
        for (i, (w, d, style, opts, finish)) in showers.iter().enumerate() {
            let mut cfg = crate::products::defaults()
                .into_iter()
                .find(|c| c.kind == "showerTray")
                .expect("tray");
            cfg.width_mm = *w;
            cfg.depth_mm = *d;
            cfg.style = style.to_string();
            cfg.handle_finish = finish.to_string();
            for (k, v) in opts.iter() {
                cfg.options.insert(k.to_string(), v.to_string());
            }
            let pv = product_preview_in_context(&cfg).expect("preview");
            println!(
                "H3D-FIXTURE shower-{i} {}",
                serde_json::to_string(&pv).expect("json")
            );
        }
        // New bathroom products for the visual review.
        let extra: [(&str, i64, i64, &[(&str, &str)]); 9] = [
            (
                "mirror",
                500,
                900,
                &[("shape", "pill"), ("light", "backlit")],
            ),
            (
                "mirror",
                600,
                600,
                &[("shape", "round"), ("frame", "metal")],
            ),
            ("mirrorCabinet", 800, 700, &[("light", "top")]),
            (
                "towelRail",
                500,
                1200,
                &[("style", "curved"), ("finish", "anthracite")],
            ),
            ("radiator", 1000, 600, &[("type", "double")]),
            (
                "radiator",
                600,
                1500,
                &[("type", "column"), ("finish", "anthracite")],
            ),
            ("accessory", 300, 200, &[("item", "towelRing")]),
            ("bath", 1700, 550, &[("screen", "hinged")]),
            ("tallBathroomCabinet", 350, 1700, &[]),
        ];
        for (i, (kind, w, h, opts)) in extra.iter().enumerate() {
            let mut cfg = crate::products::defaults()
                .into_iter()
                .find(|c| c.kind == *kind)
                .expect("kind");
            cfg.width_mm = *w;
            if *kind != "bath" {
                cfg.height_mm = *h;
            }
            if *kind == "radiator" && *h > 1000 {
                cfg.height_mm = 1000;
            }
            if *kind == "tallBathroomCabinet" || *kind == "mirrorCabinet" {
                cfg.front = "front.sage".into();
            }
            for (k, v) in opts.iter() {
                cfg.options.insert(k.to_string(), v.to_string());
            }
            let pv = product_preview(&cfg).expect("preview");
            println!(
                "H3D-FIXTURE bath-{i} {}",
                serde_json::to_string(&pv).expect("json")
            );
        }
        crate::products::set_detail(2);
        for key in [
            "bq-kartell-550",
            "ik-enhet-drawers-grey",
            "bq-kitchenkit-base-1000-cashmere",
        ] {
            let c0 = crate::catalogue::test_conn();
            let prod = crate::shop::add_to_catalogue(&c0, key).expect("add");
            let cfg = crate::products::from_catalogue(&prod)
                .config
                .expect("config");
            let pv = product_preview(&cfg).expect("preview");
            println!(
                "H3D-FIXTURE shophigh-{key} {}",
                serde_json::to_string(&pv).expect("json")
            );
        }
        crate::products::set_detail(1);
        // A small kitchen along the back wall of a fresh room.
        let (c2, p2) = setup();
        apply(
            &c2,
            p2,
            Edit::CreateRoom {
                recipe: rect(4000, 3000),
            },
        )
        .expect("room");
        let mut x = 0.0;
        for kind in [
            "tallCabinet",
            "baseCabinet",
            "ovenCabinet",
            "sinkCabinet",
            "drawerCabinet",
        ] {
            let mut it = against_back(kind, x);
            it.config.front = "front.sage".into();
            it.config.appliance_finish = "appliance.black-glass".into();
            x += it.config.width_mm as f64;
            apply(&c2, p2, Edit::AddItem { item: it }).expect(kind);
        }
        let mut wall = against_back("wallCabinet", 600.0);
        wall.config.front = "front.sage".into();
        apply(&c2, p2, Edit::AddItem { item: wall }).expect("wall unit");
        let mut fridge = against_back("fridge", 3200.0);
        fridge.config.appliance_finish = "appliance.steel".into();
        let mut hob = against_back("hob", 1200.0);
        hob.y_mm = 3000.0 - 40.0 - 260.0;
        hob.config.appliance_finish = "appliance.black-glass".into();
        let _ = apply(&c2, p2, Edit::AddItem { item: hob });
        let mut d = door(0);
        d.from = "right".into();
        d.distance_mm = 300;
        apply(&c2, p2, Edit::SetOpening { opening: d }).expect("door");
        let v = apply(&c2, p2, Edit::AddItem { item: fridge })
            .unwrap_or_else(|_| get(&c2, p2).expect("get"));
        println!(
            "H3D-FIXTURE kitchen {}",
            serde_json::to_string(&v).expect("json")
        );
    }
}
