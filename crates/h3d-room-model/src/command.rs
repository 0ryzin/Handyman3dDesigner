//! Commands and undo/redo.
//!
//! Every change to a [`Project`] is a [`Command`]. Applying a command returns
//! its exact inverse, which [`History`] keeps for undo. Room-creation front-ends
//! (basic shapes, layouts, guided and custom builders, direct 3D) all emit these
//! same commands.

use crate::ids::*;
use crate::model::*;
use h3d_units::Length;
use std::fmt;

/// A model change.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Adds a complete room (its corners and walls) to a level.
    AddRoom {
        /// Target level.
        level: LevelId,
        /// Corners to add.
        corners: Vec<Corner>,
        /// Walls to add.
        walls: Vec<Wall>,
        /// The room.
        room: Box<Room>,
    },
    /// Removes a room and its corners and walls (inverse of `AddRoom`).
    RemoveRoom {
        /// Room to remove.
        room: RoomId,
    },
    /// Renames a room.
    RenameRoom {
        /// Room.
        room: RoomId,
        /// New name.
        name: String,
    },
    /// Changes a room's type.
    SetRoomType {
        /// Room.
        room: RoomId,
        /// New type.
        room_type: RoomType,
    },
    /// Sets the ceiling height.
    SetCeilingHeight {
        /// Room.
        room: RoomId,
        /// Height.
        height: Length,
    },
    /// Adds or replaces a dimension (matched by ID).
    SetDimension {
        /// Room.
        room: RoomId,
        /// Dimension.
        dimension: Dimension,
    },
    /// Removes a dimension.
    RemoveDimension {
        /// Room.
        room: RoomId,
        /// Dimension.
        dimension: DimensionId,
    },
    /// Changes a wall's thickness.
    SetWallThickness {
        /// Wall's level.
        level: LevelId,
        /// Wall.
        wall: WallId,
        /// Thickness.
        thickness: Length,
    },
    /// Adds or replaces an opening (matched by ID).
    SetOpening {
        /// Room.
        room: RoomId,
        /// Opening.
        opening: Opening,
    },
    /// Removes an opening.
    RemoveOpening {
        /// Room.
        room: RoomId,
        /// Opening.
        opening: OpeningId,
    },
    /// Sets a surface finish.
    SetFinish {
        /// Room.
        room: RoomId,
        /// Surface.
        target: FinishTarget,
        /// Material key; `None` removes a per-wall override.
        material: Option<String>,
    },
    /// Sets or clears the template record.
    SetTemplate {
        /// Room.
        room: RoomId,
        /// Template.
        template: Option<TemplateInfo>,
    },
    /// Several commands applied as one undo step.
    Batch(Vec<Command>),
}

/// Why a command could not be applied. The project is unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    /// The level does not exist.
    UnknownLevel(LevelId),
    /// The room does not exist.
    UnknownRoom(RoomId),
    /// The wall does not exist.
    UnknownWall(WallId),
    /// The opening does not exist.
    UnknownOpening(OpeningId),
    /// The dimension does not exist.
    UnknownDimension(DimensionId),
    /// An entity with this ID already exists.
    DuplicateId(String),
    /// The wall does not belong to the room.
    WallNotInRoom(WallId, RoomId),
    /// The room's walls/corners are inconsistent.
    InvalidRoom(String),
    /// A value is out of range.
    InvalidValue(String),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::UnknownLevel(id) => write!(f, "level {id} not found"),
            CommandError::UnknownRoom(id) => write!(f, "room {id} not found"),
            CommandError::UnknownWall(id) => write!(f, "wall {id} not found"),
            CommandError::UnknownOpening(id) => write!(f, "opening {id} not found"),
            CommandError::UnknownDimension(id) => write!(f, "dimension {id} not found"),
            CommandError::DuplicateId(s) => write!(f, "duplicate id {s}"),
            CommandError::WallNotInRoom(w, r) => write!(f, "wall {w} is not part of room {r}"),
            CommandError::InvalidRoom(s) => write!(f, "invalid room: {s}"),
            CommandError::InvalidValue(s) => write!(f, "invalid value: {s}"),
        }
    }
}

impl std::error::Error for CommandError {}

fn room_mut(p: &mut Project, id: RoomId) -> Result<&mut Room, CommandError> {
    p.levels
        .iter_mut()
        .find_map(|l| l.rooms.get_mut(&id))
        .ok_or(CommandError::UnknownRoom(id))
}

fn level_of_room_mut(p: &mut Project, id: RoomId) -> Result<&mut Level, CommandError> {
    p.levels
        .iter_mut()
        .find(|l| l.rooms.contains_key(&id))
        .ok_or(CommandError::UnknownRoom(id))
}

fn check_room_loop(room: &Room, corners: &[Corner], walls: &[Wall]) -> Result<(), CommandError> {
    let n = room.corners.len();
    if n < 3 {
        return Err(CommandError::InvalidRoom(
            "a room needs at least 3 walls".into(),
        ));
    }
    if room.walls.len() != n {
        return Err(CommandError::InvalidRoom(
            "corner and wall counts differ".into(),
        ));
    }
    for (i, wid) in room.walls.iter().enumerate() {
        let w = walls
            .iter()
            .find(|w| w.id == *wid)
            .ok_or_else(|| CommandError::InvalidRoom(format!("wall {wid} missing")))?;
        if w.start != room.corners[i] || w.end != room.corners[(i + 1) % n] {
            return Err(CommandError::InvalidRoom(format!(
                "wall {} does not join corners {} and {}",
                w.label,
                i,
                (i + 1) % n
            )));
        }
        if !w.thickness.is_positive() {
            return Err(CommandError::InvalidValue(format!(
                "wall {} thickness",
                w.label
            )));
        }
    }
    for c in &room.corners {
        if !corners.iter().any(|k| k.id == *c) {
            return Err(CommandError::InvalidRoom(format!("corner {c} missing")));
        }
    }
    if !room.ceiling_height.is_positive() {
        return Err(CommandError::InvalidValue(
            "ceiling height must be positive".into(),
        ));
    }
    Ok(())
}

impl Command {
    /// Applies the command, returning its inverse. On error the project is
    /// left unchanged.
    pub fn apply(self, p: &mut Project) -> Result<Command, CommandError> {
        match self {
            Command::AddRoom {
                level,
                corners,
                walls,
                room,
            } => {
                check_room_loop(&room, &corners, &walls)?;
                let lvl = p
                    .level_mut(level)
                    .ok_or(CommandError::UnknownLevel(level))?;
                if lvl.rooms.contains_key(&room.id) {
                    return Err(CommandError::DuplicateId(room.id.to_string()));
                }
                for c in &corners {
                    if lvl.corners.contains_key(&c.id) {
                        return Err(CommandError::DuplicateId(c.id.to_string()));
                    }
                }
                for w in &walls {
                    if lvl.walls.contains_key(&w.id) {
                        return Err(CommandError::DuplicateId(w.id.to_string()));
                    }
                }
                for c in corners {
                    lvl.corners.insert(c.id, c);
                }
                for w in walls {
                    lvl.walls.insert(w.id, w);
                }
                let id = room.id;
                lvl.rooms.insert(id, *room);
                Ok(Command::RemoveRoom { room: id })
            }
            Command::RemoveRoom { room } => {
                let lvl = level_of_room_mut(p, room)?;
                let level = lvl.id;
                let r = lvl
                    .rooms
                    .remove(&room)
                    .ok_or(CommandError::UnknownRoom(room))?;
                // Remove walls/corners used only by this room (M1a: rooms don't share walls).
                let still_used =
                    |lvl: &Level, c: CornerId| lvl.rooms.values().any(|o| o.corners.contains(&c));
                let mut walls = Vec::new();
                for w in &r.walls {
                    if !lvl.rooms.values().any(|o| o.walls.contains(w)) {
                        if let Some(w) = lvl.walls.remove(w) {
                            walls.push(w);
                        }
                    }
                }
                let mut corners = Vec::new();
                for c in &r.corners {
                    if !still_used(lvl, *c) {
                        if let Some(c) = lvl.corners.remove(c) {
                            corners.push(c);
                        }
                    }
                }
                Ok(Command::AddRoom {
                    level,
                    corners,
                    walls,
                    room: Box::new(r),
                })
            }
            Command::RenameRoom { room, name } => {
                let r = room_mut(p, room)?;
                let old = std::mem::replace(&mut r.name, name);
                Ok(Command::RenameRoom { room, name: old })
            }
            Command::SetRoomType { room, room_type } => {
                let r = room_mut(p, room)?;
                let old = std::mem::replace(&mut r.room_type, room_type);
                Ok(Command::SetRoomType {
                    room,
                    room_type: old,
                })
            }
            Command::SetCeilingHeight { room, height } => {
                if !height.is_positive() {
                    return Err(CommandError::InvalidValue(
                        "ceiling height must be positive".into(),
                    ));
                }
                let r = room_mut(p, room)?;
                let old = std::mem::replace(&mut r.ceiling_height, height);
                Ok(Command::SetCeilingHeight { room, height: old })
            }
            Command::SetDimension { room, dimension } => {
                let r = room_mut(p, room)?;
                let id = dimension.id;
                match r.dimensions.iter_mut().find(|d| d.id == id) {
                    Some(existing) => {
                        let old = std::mem::replace(existing, dimension);
                        Ok(Command::SetDimension {
                            room,
                            dimension: old,
                        })
                    }
                    None => {
                        r.dimensions.push(dimension);
                        Ok(Command::RemoveDimension {
                            room,
                            dimension: id,
                        })
                    }
                }
            }
            Command::RemoveDimension { room, dimension } => {
                let r = room_mut(p, room)?;
                let idx = r
                    .dimensions
                    .iter()
                    .position(|d| d.id == dimension)
                    .ok_or(CommandError::UnknownDimension(dimension))?;
                let old = r.dimensions.remove(idx);
                Ok(Command::SetDimension {
                    room,
                    dimension: old,
                })
            }
            Command::SetWallThickness {
                level,
                wall,
                thickness,
            } => {
                if !thickness.is_positive() {
                    return Err(CommandError::InvalidValue(
                        "wall thickness must be positive".into(),
                    ));
                }
                let lvl = p
                    .level_mut(level)
                    .ok_or(CommandError::UnknownLevel(level))?;
                let w = lvl
                    .walls
                    .get_mut(&wall)
                    .ok_or(CommandError::UnknownWall(wall))?;
                let old = std::mem::replace(&mut w.thickness, thickness);
                Ok(Command::SetWallThickness {
                    level,
                    wall,
                    thickness: old,
                })
            }
            Command::SetOpening { room, opening } => {
                let r = room_mut(p, room)?;
                if r.wall_index(opening.wall).is_none() {
                    return Err(CommandError::WallNotInRoom(opening.wall, room));
                }
                let id = opening.id;
                match r.openings.iter_mut().find(|o| o.id == id) {
                    Some(existing) => {
                        let old = std::mem::replace(existing, opening);
                        Ok(Command::SetOpening { room, opening: old })
                    }
                    None => {
                        r.openings.push(opening);
                        Ok(Command::RemoveOpening { room, opening: id })
                    }
                }
            }
            Command::RemoveOpening { room, opening } => {
                let r = room_mut(p, room)?;
                let idx = r
                    .openings
                    .iter()
                    .position(|o| o.id == opening)
                    .ok_or(CommandError::UnknownOpening(opening))?;
                let old = r.openings.remove(idx);
                Ok(Command::SetOpening { room, opening: old })
            }
            Command::SetFinish {
                room,
                target,
                material,
            } => {
                let r = room_mut(p, room)?;
                let f = &mut r.finishes;
                let old = match target {
                    FinishTarget::AllWalls => Some(std::mem::replace(
                        &mut f.walls,
                        material.ok_or_else(|| {
                            CommandError::InvalidValue("wall finish required".into())
                        })?,
                    )),
                    FinishTarget::Floor => Some(std::mem::replace(
                        &mut f.floor,
                        material.ok_or_else(|| {
                            CommandError::InvalidValue("floor finish required".into())
                        })?,
                    )),
                    FinishTarget::Ceiling => Some(std::mem::replace(
                        &mut f.ceiling,
                        material.ok_or_else(|| {
                            CommandError::InvalidValue("ceiling finish required".into())
                        })?,
                    )),
                    FinishTarget::Wall(w) => {
                        if !r.walls.contains(&w) {
                            return Err(CommandError::WallNotInRoom(w, room));
                        }
                        let f = &mut r.finishes;
                        match material {
                            Some(m) => f.wall_overrides.insert(w, m),
                            None => f.wall_overrides.remove(&w),
                        }
                    }
                };
                Ok(Command::SetFinish {
                    room,
                    target,
                    material: old,
                })
            }
            Command::SetTemplate { room, template } => {
                let r = room_mut(p, room)?;
                let old = std::mem::replace(&mut r.template, template);
                Ok(Command::SetTemplate {
                    room,
                    template: old,
                })
            }
            Command::Batch(cmds) => {
                let mut inverses = Vec::with_capacity(cmds.len());
                for c in cmds {
                    match c.apply(p) {
                        Ok(inv) => inverses.push(inv),
                        Err(e) => {
                            // Roll back what was applied so far.
                            for inv in inverses.into_iter().rev() {
                                let _ = inv.apply(p);
                            }
                            return Err(e);
                        }
                    }
                }
                inverses.reverse();
                Ok(Command::Batch(inverses))
            }
        }
    }
}

/// Undo/redo history.
#[derive(Clone, Debug, Default)]
pub struct History {
    undo: Vec<(String, Command)>,
    redo: Vec<(String, Command)>,
}

impl History {
    /// Applies a command and records it for undo, with a user-facing label
    /// (e.g. "Add door D1").
    pub fn execute(
        &mut self,
        p: &mut Project,
        label: impl Into<String>,
        cmd: Command,
    ) -> Result<(), CommandError> {
        let inv = cmd.apply(p)?;
        self.undo.push((label.into(), inv));
        self.redo.clear();
        Ok(())
    }

    /// Undoes the last command. Returns its label, or `None` if nothing to undo.
    pub fn undo(&mut self, p: &mut Project) -> Result<Option<String>, CommandError> {
        let Some((label, inv)) = self.undo.pop() else {
            return Ok(None);
        };
        let redo = inv.apply(p)?;
        self.redo.push((label.clone(), redo));
        Ok(Some(label))
    }

    /// Redoes the last undone command.
    pub fn redo(&mut self, p: &mut Project) -> Result<Option<String>, CommandError> {
        let Some((label, cmd)) = self.redo.pop() else {
            return Ok(None);
        };
        let inv = cmd.apply(p)?;
        self.undo.push((label.clone(), inv));
        Ok(Some(label))
    }

    /// Label of the next undo step.
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|(l, _)| l.as_str())
    }

    /// Label of the next redo step.
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|(l, _)| l.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use h3d_units::MeasureMethod;

    fn simple_room(p: &mut Project) -> Command {
        let level = p.ground().id;
        let corners: Vec<Corner> = (0..4)
            .map(|i| Corner {
                id: p.ids.corner(),
                label: format!("{}", i + 1),
            })
            .collect();
        let walls: Vec<Wall> = (0..4)
            .map(|i| Wall {
                id: p.ids.wall(),
                label: ["A", "B", "C", "D"][i].into(),
                start: corners[i].id,
                end: corners[(i + 1) % 4].id,
                thickness: Length::from_mm(100),
                alignment: WallAlignment::Interior,
                construction: WallConstruction::Solid,
            })
            .collect();
        let room = Room {
            id: p.ids.room(),
            name: "Bathroom".into(),
            room_type: RoomType::Bathroom,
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
    }

    #[test]
    fn add_undo_redo_room() {
        let mut p = Project::new("Test");
        let mut h = History::default();
        let cmd = simple_room(&mut p);
        h.execute(&mut p, "Create room", cmd).expect("add");
        let after_add = p.clone();
        assert_eq!(p.ground().rooms.len(), 1);
        assert_eq!(p.ground().walls.len(), 4);
        assert_eq!(h.undo(&mut p).expect("undo"), Some("Create room".into()));
        assert!(p.ground().rooms.is_empty());
        assert!(p.ground().walls.is_empty());
        assert!(p.ground().corners.is_empty());
        h.redo(&mut p).expect("redo");
        assert_eq!(p, after_add);
    }

    #[test]
    fn edits_are_exactly_reversible() {
        let mut p = Project::new("Test");
        let mut h = History::default();
        let cmd = simple_room(&mut p);
        h.execute(&mut p, "Create room", cmd).expect("add");
        let room = *p.ground().rooms.keys().next().expect("room");
        let wall = p.ground().walls.keys().next().copied().expect("wall");
        let level = p.ground().id;
        let before = p.clone();
        let dim_id = p.ids.dimension();
        let op_id = p.ids.opening();
        let after_ids = p.clone();
        let steps = vec![
            Command::RenameRoom {
                room,
                name: "Main bathroom".into(),
            },
            Command::SetCeilingHeight {
                room,
                height: Length::from_mm(2350),
            },
            Command::SetWallThickness {
                level,
                wall,
                thickness: Length::from_mm(75),
            },
            Command::SetDimension {
                room,
                dimension: Dimension {
                    id: dim_id,
                    target: DimensionTarget::WallLength(wall),
                    value: DimensionValue::Length(Length::from_mm(2400)),
                    role: DimensionRole::Driving,
                    source: DimensionSource::User,
                    method: MeasureMethod::Tape,
                },
            },
            Command::SetOpening {
                room,
                opening: Opening {
                    id: op_id,
                    label: "D1".into(),
                    kind: OpeningKind::SingleDoor,
                    wall,
                    position_from: PositionFrom::LeftCorner,
                    distance: Length::from_mm(200),
                    width: Length::from_mm(838),
                    height: Length::from_mm(1981),
                    sill_height: Length::ZERO,
                    frame_width: Length::from_mm(70),
                    hinge: HingeSide::Left,
                    swing: Swing::Inward,
                    leaf_open_degrees: 90,
                },
            },
            Command::SetFinish {
                room,
                target: FinishTarget::Wall(wall),
                material: Some("tile.white-gloss".into()),
            },
            Command::SetFinish {
                room,
                target: FinishTarget::Floor,
                material: Some("tile.grey-porcelain".into()),
            },
        ];
        for (i, s) in steps.into_iter().enumerate() {
            h.execute(&mut p, format!("step {i}"), s).expect("step");
        }
        assert_eq!(p.room(room).expect("room").name, "Main bathroom");
        assert_eq!(
            p.room(room).expect("room").wall_finish(wall),
            "tile.white-gloss"
        );
        while h.undo_label() != Some("Create room") {
            h.undo(&mut p).expect("undo");
        }
        // Everything back except allocator state, which never goes backwards.
        let mut cmp = p.clone();
        cmp.ids = before.ids.clone();
        assert_eq!(cmp.levels, before.levels);
        assert_eq!(p.ids, after_ids.ids);
    }

    #[test]
    fn failed_batch_rolls_back() {
        let mut p = Project::new("Test");
        let cmd = simple_room(&mut p);
        cmd.apply(&mut p).expect("add");
        let room = *p.ground().rooms.keys().next().expect("room");
        let before = p.clone();
        let batch = Command::Batch(vec![
            Command::RenameRoom {
                room,
                name: "X".into(),
            },
            Command::SetCeilingHeight {
                room,
                height: Length::ZERO,
            },
        ]);
        assert!(batch.apply(&mut p).is_err());
        assert_eq!(p, before);
    }

    #[test]
    fn rejects_broken_loop_and_bad_values() {
        let mut p = Project::new("Test");
        let Command::AddRoom {
            level,
            corners,
            mut walls,
            room,
        } = simple_room(&mut p)
        else {
            unreachable!()
        };
        walls[1].start = walls[3].start;
        let bad = Command::AddRoom {
            level,
            corners,
            walls,
            room,
        };
        assert!(matches!(
            bad.apply(&mut p),
            Err(CommandError::InvalidRoom(_))
        ));
        assert!(p.ground().rooms.is_empty());
    }
}
