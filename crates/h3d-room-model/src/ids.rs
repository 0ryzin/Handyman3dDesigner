//! Strongly-typed identifiers.

use std::fmt;

macro_rules! id_type {
    ($(#[$m:meta])* $name:ident, $prefix:literal) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u64);

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!($prefix, "{}"), self.0)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!($prefix, "{}"), self.0)
            }
        }
    };
}

id_type!(
    /// Identifies a level (storey).
    LevelId,
    "level-"
);
id_type!(
    /// Identifies a corner (wall graph node).
    CornerId,
    "corner-"
);
id_type!(
    /// Identifies a wall.
    WallId,
    "wall-"
);
id_type!(
    /// Identifies a room.
    RoomId,
    "room-"
);
id_type!(
    /// Identifies a door, window or opening.
    OpeningId,
    "opening-"
);
id_type!(
    /// Identifies a dimension (measurement).
    DimensionId,
    "dim-"
);

/// Allocates unique identifiers within a project. IDs are never reused, so
/// undo/redo and the journal can always refer to the same entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdAllocator {
    next: u64,
}

impl Default for IdAllocator {
    fn default() -> Self {
        IdAllocator { next: 1 }
    }
}

impl IdAllocator {
    /// Creates an allocator that will hand out IDs starting from `next`.
    pub fn starting_at(next: u64) -> Self {
        IdAllocator { next: next.max(1) }
    }

    /// The next value that will be handed out.
    pub fn peek(&self) -> u64 {
        self.next
    }

    fn take(&mut self) -> u64 {
        let v = self.next;
        self.next += 1;
        v
    }

    /// New level ID.
    pub fn level(&mut self) -> LevelId {
        LevelId(self.take())
    }
    /// New corner ID.
    pub fn corner(&mut self) -> CornerId {
        CornerId(self.take())
    }
    /// New wall ID.
    pub fn wall(&mut self) -> WallId {
        WallId(self.take())
    }
    /// New room ID.
    pub fn room(&mut self) -> RoomId {
        RoomId(self.take())
    }
    /// New opening ID.
    pub fn opening(&mut self) -> OpeningId {
        OpeningId(self.take())
    }
    /// New dimension ID.
    pub fn dimension(&mut self) -> DimensionId {
        DimensionId(self.take())
    }
}
