//! The universal room model (see `docs/architecture/05-room-geometry.md`).
//!
//! * A [`Project`] holds one or more [`Level`]s. Each level stores **corners**
//!   and **walls** (the wall graph) and the **rooms** built from them.
//! * A [`Room`] is a closed loop of walls listed counter-clockwise in plan
//!   (interior on the left of each wall's direction).
//! * Every user-entered or template value is a [`Dimension`] with a
//!   [`DimensionRole`]: *driving* (defines geometry), *derived* (computed) or
//!   *reference* (a check measurement).
//! * Doors, windows and openings are [`Opening`]s hosted by walls and positioned
//!   by a measured reference from a wall end.
//! * All changes go through [`Command`]s, which are undoable via [`History`].
//!
//! This crate has no geometry maths: solving node positions is done by
//! `h3d-room-solver`, meshes by `h3d-geometry`.

mod command;
mod ids;
mod model;

pub use command::{Command, CommandError, History};
pub use ids::{CornerId, DimensionId, IdAllocator, LevelId, OpeningId, RoomId, WallId};
pub use model::*;
