//! Room creation: **Basic Shapes** (M1a).
//!
//! A shape turns a handful of user measurements into a room whose walls,
//! corners and dimensions are all in the universal model:
//!
//! * every wall whose length follows directly from the entered values gets a
//!   *driving* length (source: template parameter);
//! * every corner between two straight, axis-aligned walls gets a *driving*
//!   square-corner (or 270°) **assumption**, which the solver explains
//!   separately from measurements if the room turns out to be out of square;
//! * walls are labelled A, B, C… counter-clockwise starting with the front
//!   wall (A) along the bottom of the plan; corners are numbered 1, 2, 3…,
//!   corner 1 being where wall A starts (bottom-left).
//!
//! Predefined layouts, the guided builder, the custom 2D builder and direct
//! 3D editing (later milestones) emit the same [`Command::AddRoom`].

use h3d_room_model::*;
use h3d_units::{format_length, Angle, Length, MeasureMethod, Unit};
use std::collections::BTreeMap;
use std::fmt;

/// A basic room shape. All lengths are interior (finished wall face) sizes.
///
/// Plan orientation: wall A runs along the bottom (front) from left to right,
/// wall B up the right-hand side, and so on counter-clockwise.
#[derive(Clone, Debug, PartialEq)]
pub enum BasicShape {
    /// Rectangle `width` (along wall A) × `depth`.
    Rectangle {
        /// Width along wall A.
        width: Length,
        /// Depth along wall B.
        depth: Length,
    },
    /// Square.
    Square {
        /// Side length.
        side: Length,
    },
    /// Rectangle with the back-right corner cut off by a straight wall.
    ChamferedRectangle {
        /// Width along wall A.
        width: Length,
        /// Depth along wall B.
        depth: Length,
        /// How far the cut runs back along the back wall from the right-hand side.
        chamfer_along_back: Length,
        /// How far the cut runs down the right-hand wall from the back.
        chamfer_along_side: Length,
    },
    /// L-shaped room: a rectangle with the back-right rectangle removed.
    LShape {
        /// Overall width along wall A.
        width: Length,
        /// Overall depth along the left wall.
        depth: Length,
        /// Width of the removed part (measured along the back).
        cut_width: Length,
        /// Depth of the removed part (measured down the right-hand side).
        cut_depth: Length,
    },
    /// Rectangle with a recess (alcove) set back into the back wall.
    RectangleWithRecess {
        /// Width along wall A.
        width: Length,
        /// Depth along wall B (excluding the recess).
        depth: Length,
        /// Recess width.
        feature_width: Length,
        /// How far the recess goes back.
        feature_depth: Length,
        /// Distance from the left-hand wall to the recess, along the back wall.
        offset_from_left: Length,
    },
    /// Rectangle with a projection (e.g. chimney breast) into the room from the back wall.
    RectangleWithProjection {
        /// Width along wall A.
        width: Length,
        /// Depth along wall B.
        depth: Length,
        /// Projection width.
        feature_width: Length,
        /// How far the projection comes into the room.
        feature_depth: Length,
        /// Distance from the left-hand wall to the projection, along the back wall.
        offset_from_left: Length,
    },
}

impl BasicShape {
    /// Template identifier stored with the room.
    pub fn kind(&self) -> &'static str {
        match self {
            BasicShape::Rectangle { .. } => "basic.rectangle",
            BasicShape::Square { .. } => "basic.square",
            BasicShape::ChamferedRectangle { .. } => "basic.chamfered-rectangle",
            BasicShape::LShape { .. } => "basic.l-shape",
            BasicShape::RectangleWithRecess { .. } => "basic.rectangle-recess",
            BasicShape::RectangleWithProjection { .. } => "basic.rectangle-projection",
        }
    }

    /// User-facing name.
    pub fn display_name(&self) -> &'static str {
        match self {
            BasicShape::Rectangle { .. } => "Rectangle",
            BasicShape::Square { .. } => "Square",
            BasicShape::ChamferedRectangle { .. } => "Rectangle with angled corner",
            BasicShape::LShape { .. } => "L-shape",
            BasicShape::RectangleWithRecess { .. } => "Rectangle with recess",
            BasicShape::RectangleWithProjection { .. } => {
                "Rectangle with chimney breast / projection"
            }
        }
    }

    /// Named parameters as entered.
    pub fn params(&self) -> BTreeMap<String, Length> {
        let mut m = BTreeMap::new();
        let mut put = |k: &str, v: Length| {
            m.insert(k.to_string(), v);
        };
        match *self {
            BasicShape::Rectangle { width, depth } => {
                put("width", width);
                put("depth", depth);
            }
            BasicShape::Square { side } => put("side", side),
            BasicShape::ChamferedRectangle {
                width,
                depth,
                chamfer_along_back,
                chamfer_along_side,
            } => {
                put("width", width);
                put("depth", depth);
                put("chamfer_along_back", chamfer_along_back);
                put("chamfer_along_side", chamfer_along_side);
            }
            BasicShape::LShape {
                width,
                depth,
                cut_width,
                cut_depth,
            } => {
                put("width", width);
                put("depth", depth);
                put("cut_width", cut_width);
                put("cut_depth", cut_depth);
            }
            BasicShape::RectangleWithRecess {
                width,
                depth,
                feature_width,
                feature_depth,
                offset_from_left,
            }
            | BasicShape::RectangleWithProjection {
                width,
                depth,
                feature_width,
                feature_depth,
                offset_from_left,
            } => {
                put("width", width);
                put("depth", depth);
                put("feature_width", feature_width);
                put("feature_depth", feature_depth);
                put("offset_from_left", offset_from_left);
            }
        }
        m
    }

    /// Plan outline (interior faces), counter-clockwise from the bottom-left
    /// corner, as exact fixed-point coordinates.
    pub fn outline(&self) -> Vec<(Length, Length)> {
        let z = Length::ZERO;
        match *self {
            BasicShape::Rectangle { width: w, depth: d } => vec![(z, z), (w, z), (w, d), (z, d)],
            BasicShape::Square { side: s } => vec![(z, z), (s, z), (s, s), (z, s)],
            BasicShape::ChamferedRectangle {
                width: w,
                depth: d,
                chamfer_along_back: a,
                chamfer_along_side: b,
            } => vec![(z, z), (w, z), (w, d - b), (w - a, d), (z, d)],
            BasicShape::LShape {
                width: w,
                depth: d,
                cut_width: cw,
                cut_depth: cd,
            } => vec![
                (z, z),
                (w, z),
                (w, d - cd),
                (w - cw, d - cd),
                (w - cw, d),
                (z, d),
            ],
            BasicShape::RectangleWithRecess {
                width: w,
                depth: d,
                feature_width: fw,
                feature_depth: fd,
                offset_from_left: o,
            } => vec![
                (z, z),
                (w, z),
                (w, d),
                (o + fw, d),
                (o + fw, d + fd),
                (o, d + fd),
                (o, d),
                (z, d),
            ],
            BasicShape::RectangleWithProjection {
                width: w,
                depth: d,
                feature_width: fw,
                feature_depth: fd,
                offset_from_left: o,
            } => vec![
                (z, z),
                (w, z),
                (w, d),
                (o + fw, d),
                (o + fw, d - fd),
                (o, d - fd),
                (o, d),
                (z, d),
            ],
        }
    }

    /// Checks the entered values make a buildable room. Messages are plain English.
    pub fn validate(&self, unit: Unit) -> Result<(), AuthoringError> {
        let f = |l: Length| format_length(l, unit).text;
        let min = MIN_WALL;
        let need = |name: &str, v: Length| -> Result<(), AuthoringError> {
            if v < min {
                Err(AuthoringError::Invalid(format!(
                    "The {name} must be at least {}.",
                    f(min)
                )))
            } else if v > MAX_ROOM {
                Err(AuthoringError::Invalid(format!(
                    "The {name} can't be more than {}.",
                    f(MAX_ROOM)
                )))
            } else {
                Ok(())
            }
        };
        match *self {
            BasicShape::Rectangle { width, depth } => {
                need("width", width)?;
                need("depth", depth)
            }
            BasicShape::Square { side } => need("side", side),
            BasicShape::ChamferedRectangle {
                width,
                depth,
                chamfer_along_back,
                chamfer_along_side,
            } => {
                need("width", width)?;
                need("depth", depth)?;
                need(
                    "angled corner's length along the back wall",
                    chamfer_along_back,
                )?;
                need(
                    "angled corner's length along the side wall",
                    chamfer_along_side,
                )?;
                if width - chamfer_along_back < min {
                    return Err(AuthoringError::Invalid(format!(
                        "The angled corner ({}) must leave at least {} of the back wall (width {}).",
                        f(chamfer_along_back),
                        f(min),
                        f(width)
                    )));
                }
                if depth - chamfer_along_side < min {
                    return Err(AuthoringError::Invalid(format!(
                        "The angled corner ({}) must leave at least {} of the side wall (depth {}).",
                        f(chamfer_along_side),
                        f(min),
                        f(depth)
                    )));
                }
                Ok(())
            }
            BasicShape::LShape {
                width,
                depth,
                cut_width,
                cut_depth,
            } => {
                need("width", width)?;
                need("depth", depth)?;
                need("cut-out width", cut_width)?;
                need("cut-out depth", cut_depth)?;
                if width - cut_width < min || depth - cut_depth < min {
                    return Err(AuthoringError::Invalid(format!(
                        "The cut-out ({} × {}) must be smaller than the room ({} × {}).",
                        f(cut_width),
                        f(cut_depth),
                        f(width),
                        f(depth)
                    )));
                }
                Ok(())
            }
            BasicShape::RectangleWithRecess {
                width,
                depth,
                feature_width,
                feature_depth,
                offset_from_left,
            }
            | BasicShape::RectangleWithProjection {
                width,
                depth,
                feature_width,
                feature_depth,
                offset_from_left,
            } => {
                let what = if matches!(self, BasicShape::RectangleWithRecess { .. }) {
                    "recess"
                } else {
                    "projection"
                };
                need("width", width)?;
                need("depth", depth)?;
                need(&format!("{what} width"), feature_width)?;
                need(&format!("{what} depth"), feature_depth)?;
                need(
                    &format!("distance from the left wall to the {what}"),
                    offset_from_left,
                )?;
                let right = width - offset_from_left - feature_width;
                if right < min {
                    return Err(AuthoringError::Invalid(format!(
                        "The {what} doesn't fit on the back wall: {} from the left plus {} wide \
                         leaves less than {} before the right-hand wall (width {}).",
                        f(offset_from_left),
                        f(feature_width),
                        f(min),
                        f(width)
                    )));
                }
                if what == "projection" && depth - feature_depth < min {
                    return Err(AuthoringError::Invalid(format!(
                        "The projection ({}) is deeper than the room ({}).",
                        f(feature_depth),
                        f(depth)
                    )));
                }
                Ok(())
            }
        }
    }
}

/// Shortest wall the shapes accept (100 mm): shorter is almost always a typo.
pub const MIN_WALL: Length = Length::from_mm(100);
/// Largest room dimension accepted (50 m).
pub const MAX_ROOM: Length = Length::from_mm(50_000);
/// Default wall thickness (100 mm: a typical plastered stud or block partition).
pub const DEFAULT_WALL_THICKNESS: Length = Length::from_mm(100);
/// Default ceiling height (2400 mm).
pub const DEFAULT_CEILING_HEIGHT: Length = Length::from_mm(2400);

/// Everything needed to create a room.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomSpec {
    /// Room name.
    pub name: String,
    /// Room type.
    pub room_type: RoomType,
    /// Shape.
    pub shape: BasicShape,
    /// Ceiling height.
    pub ceiling_height: Length,
    /// Wall thickness for all walls.
    pub wall_thickness: Length,
    /// How the user measured (sets tolerance on the entered sizes).
    pub method: MeasureMethod,
}

impl RoomSpec {
    /// A spec with default height, thickness and tape measurement.
    pub fn new(name: impl Into<String>, room_type: RoomType, shape: BasicShape) -> Self {
        RoomSpec {
            name: name.into(),
            room_type,
            shape,
            ceiling_height: DEFAULT_CEILING_HEIGHT,
            wall_thickness: DEFAULT_WALL_THICKNESS,
            method: MeasureMethod::Tape,
        }
    }
}

/// Authoring errors (plain English).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthoringError {
    /// Invalid input.
    Invalid(String),
    /// The level doesn't exist.
    UnknownLevel(LevelId),
}

impl fmt::Display for AuthoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthoringError::Invalid(s) => f.write_str(s),
            AuthoringError::UnknownLevel(l) => write!(f, "level {l} not found"),
        }
    }
}

impl std::error::Error for AuthoringError {}

/// Wall label for loop index `i`: A…Z, then AA, AB…
pub fn wall_label(i: usize) -> String {
    let mut n = i;
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (n % 26) as u8);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// Builds the command that adds the room described by `spec` to `level`.
/// IDs are allocated from the project; the project itself is not changed until
/// the command is applied (normally through `History::execute`).
pub fn create_room(
    project: &mut Project,
    level: LevelId,
    spec: &RoomSpec,
) -> Result<Command, AuthoringError> {
    spec.shape.validate(project.units)?;
    if project.level(level).is_none() {
        return Err(AuthoringError::UnknownLevel(level));
    }
    let f = |l: Length| format_length(l, project.units).text;
    if spec.ceiling_height < Length::from_mm(1500) || spec.ceiling_height > Length::from_mm(10_000)
    {
        return Err(AuthoringError::Invalid(format!(
            "The ceiling height should be between {} and {}.",
            f(Length::from_mm(1500)),
            f(Length::from_mm(10_000))
        )));
    }
    if spec.wall_thickness < Length::from_mm(25) || spec.wall_thickness > Length::from_mm(1000) {
        return Err(AuthoringError::Invalid(format!(
            "The wall thickness should be between {} and {}.",
            f(Length::from_mm(25)),
            f(Length::from_mm(1000))
        )));
    }

    let outline = spec.shape.outline();
    let n = outline.len();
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
            thickness: spec.wall_thickness,
            alignment: WallAlignment::Interior,
            construction: WallConstruction::Solid,
        })
        .collect();

    // Axis-aligned walls have exact lengths from the entered values.
    let seg = |i: usize| {
        let a = outline[i];
        let b = outline[(i + 1) % n];
        (b.0 - a.0, b.1 - a.1)
    };
    let axis_aligned = |i: usize| {
        let (dx, dy) = seg(i);
        dx == Length::ZERO || dy == Length::ZERO
    };
    let mut dimensions = Vec::new();
    for i in 0..n {
        if axis_aligned(i) {
            let (dx, dy) = seg(i);
            dimensions.push(Dimension {
                id: project.ids.dimension(),
                target: DimensionTarget::WallLength(walls[i].id),
                value: DimensionValue::Length((dx + dy).abs()),
                role: DimensionRole::Driving,
                source: DimensionSource::TemplateParameter,
                method: spec.method,
            });
        }
    }
    for i in 0..n {
        let prev = (i + n - 1) % n;
        if axis_aligned(prev) && axis_aligned(i) {
            let (ax, ay) = seg(prev);
            let (bx, by) = seg(i);
            // Cross product sign gives left (90°) or right (270°) turn.
            let cross = ax.mm_f64() * by.mm_f64() - ay.mm_f64() * bx.mm_f64();
            let angle = if cross > 0.0 {
                Angle::RIGHT
            } else {
                Angle::from_degrees(270)
            };
            dimensions.push(Dimension {
                id: project.ids.dimension(),
                target: DimensionTarget::InteriorAngle(corners[i].id),
                value: DimensionValue::Angle(angle),
                role: DimensionRole::Driving,
                source: DimensionSource::TemplateAssumption,
                method: MeasureMethod::Nominal,
            });
        }
    }

    let room = Room {
        id: project.ids.room(),
        name: spec.name.clone(),
        room_type: spec.room_type,
        corners: corners.iter().map(|c| c.id).collect(),
        walls: walls.iter().map(|w| w.id).collect(),
        ceiling_height: spec.ceiling_height,
        dimensions,
        openings: Vec::new(),
        finishes: Finishes::default(),
        template: Some(TemplateInfo {
            kind: spec.shape.kind().to_string(),
            params: spec.shape.params(),
        }),
    };
    Ok(Command::AddRoom {
        level,
        corners,
        walls,
        room: Box::new(room),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(wall_label(0), "A");
        assert_eq!(wall_label(25), "Z");
        assert_eq!(wall_label(26), "AA");
        assert_eq!(wall_label(27), "AB");
    }
}
