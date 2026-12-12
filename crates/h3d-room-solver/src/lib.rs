//! Room measurement solver (see `docs/architecture/05-room-geometry.md` §3.4).
//!
//! Given a room's **driving** dimensions (wall lengths, interior angles,
//! diagonals — from the user or from the shape template), the solver finds the
//! corner positions in plan, then:
//!
//! * reports whether the room is **fully defined**, **under-defined** (and
//!   which extra measurements would fix it) or **in conflict**;
//! * checks every **reference** measurement against the result using
//!   practical tolerances (±3 mm tape up to 5 m etc.), never exact equality;
//! * explains conflicts in plain English, ranking the most likely single
//!   causes ("re-check wall C: the other measurements make it ≈ 3000 mm"),
//!   including template assumptions ("corner 2 may not be square");
//! * exposes **derived** values (wall lengths, angles, diagonals, area) at
//!   practical precision.
//!
//! Positions are in millimetres in a plan frame: corner 0 at the origin, wall
//! 0 along +x, interior on the left of each wall (counter-clockwise loop).

mod core;
mod linalg;

use crate::core::{Constraint, Quantity};
use h3d_room_model::{
    CornerId, DimensionId, DimensionRole, DimensionSource, DimensionTarget, DimensionValue, Level,
    Room, WallId,
};
use h3d_units::{format_length, Angle, Length, Tolerance, Unit};
use std::collections::HashMap;
use std::f64::consts::PI;

/// Options for solving.
#[derive(Clone, Copy, Debug, Default)]
pub struct SolveOptions {
    /// Unit used in messages.
    pub unit: Unit,
}

/// A solved corner.
#[derive(Clone, Debug, PartialEq)]
pub struct SolvedCorner {
    /// Corner.
    pub id: CornerId,
    /// User-facing label.
    pub label: String,
    /// Plan position (mm).
    pub position: [f64; 2],
}

/// Overall state of the room's measurements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveStatus {
    /// Exactly one shape fits all driving measurements (within tolerance).
    Defined,
    /// The measurements leave the shape free to change; the room shown is one
    /// plausible shape. `free_movements` more independent measurements needed.
    UnderDefined {
        /// Number of missing independent measurements.
        free_movements: usize,
    },
    /// Driving measurements contradict each other beyond tolerance.
    Conflict,
    /// The result is not a valid room (walls cross).
    Invalid,
}

/// How one dimension compares with the solved room.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionCheck {
    /// Dimension.
    pub dimension: DimensionId,
    /// Role.
    pub role: DimensionRole,
    /// Stated value.
    pub stated: DimensionValue,
    /// Value in the solved room.
    pub model: DimensionValue,
    /// True if within practical tolerance.
    pub agrees: bool,
}

/// Severity of an issue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// For information.
    Info,
    /// Needs attention but the room can be used.
    Warning,
    /// Must be resolved.
    Error,
}

/// Something to measure on site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeasureTarget {
    /// A wall's length.
    Wall(WallId),
    /// The angle at a corner (or confirm it's square).
    Angle(CornerId),
    /// The diagonal between two corners.
    Diagonal(CornerId, CornerId),
}

/// A suggested action.
#[derive(Clone, Debug, PartialEq)]
pub enum SuggestedAction {
    /// Re-check a measurement; the others imply `implied`.
    Recheck {
        /// Dimension.
        dimension: DimensionId,
        /// Value implied by the other measurements.
        implied: DimensionValue,
    },
    /// A corner assumed square (from the shape) may not be.
    CornerNotSquare {
        /// Dimension holding the assumption.
        dimension: DimensionId,
        /// Corner.
        corner: CornerId,
        /// Angle implied by the measurements.
        implied: Angle,
    },
    /// The shape's assumed square corners may not hold.
    DropShapeAssumptions,
    /// Take an extra measurement.
    Measure(MeasureTarget),
}

/// A suggestion with a user-facing message.
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    /// Plain-English message.
    pub message: String,
    /// Machine-usable action.
    pub action: SuggestedAction,
}

/// A problem or note about the room's measurements.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    /// Severity.
    pub severity: Severity,
    /// Plain-English message.
    pub message: String,
    /// Dimensions involved.
    pub dimensions: Vec<DimensionId>,
    /// Ranked suggestions (most likely first).
    pub suggestions: Vec<Suggestion>,
}

/// Solver output.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomSolution {
    /// Corners in loop order.
    pub corners: Vec<SolvedCorner>,
    /// Overall status.
    pub status: SolveStatus,
    /// One check per dimension.
    pub checks: Vec<DimensionCheck>,
    /// Issues, most severe first.
    pub issues: Vec<Issue>,
}

impl RoomSolution {
    /// Corner positions in loop order.
    pub fn points(&self) -> Vec<[f64; 2]> {
        self.corners.iter().map(|c| c.position).collect()
    }

    /// The solved interior length of wall `i` (loop index).
    pub fn wall_length(&self, i: usize) -> Length {
        let p = self.points();
        Length::from_mm_f64(core::eval(Quantity::Distance(i, (i + 1) % p.len()), &p))
    }

    /// The solved interior angle at corner `i` (loop index).
    pub fn interior_angle(&self, i: usize) -> Angle {
        Angle::from_radians(core::interior_angle(&self.points(), i))
    }

    /// Distance between corners `a` and `b` (loop indices).
    pub fn distance(&self, a: usize, b: usize) -> Length {
        Length::from_mm_f64(core::eval(Quantity::Distance(a, b), &self.points()))
    }

    /// Floor area (interior faces) in square millimetres.
    pub fn floor_area_mm2(&self) -> f64 {
        core::signed_area(&self.points()).abs()
    }

    /// Interior perimeter.
    pub fn perimeter(&self) -> Length {
        (0..self.corners.len()).map(|i| self.wall_length(i)).sum()
    }
}

/// Structural problems that prevent solving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolveError {
    /// The room refers to a wall or corner missing from the level.
    Inconsistent(String),
    /// A dimension refers to something not in this room.
    ForeignDimension(DimensionId),
}

impl std::fmt::Display for SolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SolveError::Inconsistent(s) => write!(f, "room data is inconsistent: {s}"),
            SolveError::ForeignDimension(d) => {
                write!(f, "dimension {d} does not belong to this room")
            }
        }
    }
}

impl std::error::Error for SolveError {}

/// A dimension translated to solver terms.
#[derive(Clone, Debug)]
struct Dim {
    id: DimensionId,
    role: DimensionRole,
    source: DimensionSource,
    stated: DimensionValue,
    c: Constraint,
    name: String,
}

struct Ctx<'a> {
    level: &'a Level,
    room: &'a Room,
    unit: Unit,
    corner_index: HashMap<CornerId, usize>,
}

impl Ctx<'_> {
    fn corner_label(&self, i: usize) -> String {
        let id = self.room.corners[i];
        self.level
            .corners
            .get(&id)
            .map(|c| c.label.clone())
            .unwrap_or_else(|| (i + 1).to_string())
    }

    fn wall_label(&self, i: usize) -> String {
        let id = self.room.walls[i];
        self.level
            .walls
            .get(&id)
            .map(|w| w.label.clone())
            .unwrap_or_else(|| format!("{}", i + 1))
    }

    fn fmt_len(&self, mm: f64) -> String {
        format_length(Length::from_mm_f64(mm), self.unit).text
    }

    fn fmt_value(&self, q: Quantity, v: f64) -> String {
        match q {
            Quantity::Distance(..) => self.fmt_len(v),
            Quantity::InteriorAngle(_) => Angle::from_radians(v).display(),
        }
    }

    fn quantity_name(&self, q: Quantity) -> String {
        let n = self.room.corners.len();
        match q {
            Quantity::Distance(a, b) if (a + 1) % n == b => format!("wall {}", self.wall_label(a)),
            Quantity::Distance(a, b) if (b + 1) % n == a => format!("wall {}", self.wall_label(b)),
            Quantity::Distance(a, b) => format!(
                "the diagonal from corner {} to corner {}",
                self.corner_label(a),
                self.corner_label(b)
            ),
            Quantity::InteriorAngle(i) => format!("corner {}", self.corner_label(i)),
        }
    }

    fn to_value(&self, q: Quantity, v: f64) -> DimensionValue {
        match q {
            Quantity::Distance(..) => DimensionValue::Length(Length::from_mm_f64(v)),
            Quantity::InteriorAngle(_) => DimensionValue::Angle(Angle::from_radians(v)),
        }
    }

    fn measure_target(&self, q: Quantity) -> MeasureTarget {
        let n = self.room.corners.len();
        match q {
            Quantity::Distance(a, b) if (a + 1) % n == b => MeasureTarget::Wall(self.room.walls[a]),
            Quantity::Distance(a, b) if (b + 1) % n == a => MeasureTarget::Wall(self.room.walls[b]),
            Quantity::Distance(a, b) => {
                MeasureTarget::Diagonal(self.room.corners[a], self.room.corners[b])
            }
            Quantity::InteriorAngle(i) => MeasureTarget::Angle(self.room.corners[i]),
        }
    }
}

fn natural_diff(q: Quantity, model: f64, stated: f64) -> f64 {
    match q {
        Quantity::Distance(..) => model - stated,
        Quantity::InteriorAngle(_) => {
            let mut d = (model - stated) % (2.0 * PI);
            if d > PI {
                d -= 2.0 * PI;
            } else if d < -PI {
                d += 2.0 * PI;
            }
            d
        }
    }
}

fn translate(ctx: &Ctx<'_>) -> Result<Vec<Dim>, SolveError> {
    let n = ctx.room.corners.len();
    let mut out = Vec::new();
    for d in &ctx.room.dimensions {
        let tol = Tolerance::for_method(d.method);
        let (q, target, tol_v) = match (d.target, d.value) {
            (DimensionTarget::WallLength(w), DimensionValue::Length(l)) => {
                let i = ctx
                    .room
                    .wall_index(w)
                    .ok_or(SolveError::ForeignDimension(d.id))?;
                (
                    Quantity::Distance(i, (i + 1) % n),
                    l.mm_f64(),
                    tol.for_length(l).mm_f64(),
                )
            }
            (DimensionTarget::CornerDistance(a, b), DimensionValue::Length(l)) => {
                let ia = *ctx
                    .corner_index
                    .get(&a)
                    .ok_or(SolveError::ForeignDimension(d.id))?;
                let ib = *ctx
                    .corner_index
                    .get(&b)
                    .ok_or(SolveError::ForeignDimension(d.id))?;
                if ia == ib {
                    return Err(SolveError::ForeignDimension(d.id));
                }
                (
                    Quantity::Distance(ia, ib),
                    l.mm_f64(),
                    tol.for_length(l).mm_f64(),
                )
            }
            (DimensionTarget::InteriorAngle(c), DimensionValue::Angle(a)) => {
                let i = *ctx
                    .corner_index
                    .get(&c)
                    .ok_or(SolveError::ForeignDimension(d.id))?;
                (Quantity::InteriorAngle(i), a.radians(), tol.angle.radians())
            }
            _ => return Err(SolveError::ForeignDimension(d.id)),
        };
        out.push(Dim {
            id: d.id,
            role: d.role,
            source: d.source,
            stated: d.value,
            c: Constraint {
                q,
                target,
                tol: tol_v.max(1e-6),
            },
            name: ctx.quantity_name(q),
        });
    }
    Ok(out)
}

/// Initial guess: walk the loop using known lengths/angles (defaults where
/// unknown), then spread the closing error (Bowditch adjustment).
fn initial_guess(n: usize, dims: &[Dim]) -> Vec<[f64; 2]> {
    let mut lens: Vec<Option<f64>> = vec![None; n];
    let mut angs: Vec<Option<f64>> = vec![None; n];
    for d in dims.iter().filter(|d| d.role == DimensionRole::Driving) {
        match d.c.q {
            Quantity::Distance(a, b) if (a + 1) % n == b => lens[a] = Some(d.c.target),
            Quantity::Distance(a, b) if (b + 1) % n == a => lens[b] = Some(d.c.target),
            Quantity::InteriorAngle(i) => angs[i] = Some(d.c.target),
            _ => {}
        }
    }
    let known: Vec<f64> = lens.iter().flatten().copied().collect();
    let mean = if known.is_empty() {
        3000.0
    } else {
        known.iter().sum::<f64>() / known.len() as f64
    };
    let default_angle = (n as f64 - 2.0) * PI / n as f64;
    let mut p = vec![[0.0, 0.0]; n + 1];
    let mut heading = 0.0_f64;
    let mut cum = vec![0.0; n + 1];
    for i in 0..n {
        let l = lens[i].unwrap_or(mean);
        p[i + 1] = [p[i][0] + l * heading.cos(), p[i][1] + l * heading.sin()];
        cum[i + 1] = cum[i] + l;
        let corner = (i + 1) % n;
        heading += PI - angs[corner].unwrap_or(default_angle);
    }
    let e = [p[n][0] - p[0][0], p[n][1] - p[0][1]];
    let total = cum[n].max(1e-9);
    let mut pts: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let f = cum[i] / total;
            [p[i][0] - e[0] * f, p[i][1] - e[1] * f]
        })
        .collect();
    if core::signed_area(&pts) <= 0.0 || core::self_intersects(&pts) {
        // Fall back to a regular polygon of the mean wall length.
        let r = mean / (2.0 * (PI / n as f64).sin());
        pts = (0..n)
            .map(|i| {
                let a = -PI / 2.0 - PI / n as f64 + 2.0 * PI * i as f64 / n as f64;
                [r * a.cos(), r * a.sin()]
            })
            .collect();
    }
    pts
}

/// One candidate explanation for a conflict.
struct Candidate {
    removed: Vec<usize>,
    determined: bool,
    deviation: f64,
    implied: Option<f64>,
    points: Vec<[f64; 2]>,
}

/// Tries removing each single driving dimension (and the group of shape
/// assumptions); keeps removals that make the rest consistent.
fn explain(drivers: &[&Dim], extra: Option<Constraint>, start: &[[f64; 2]]) -> Vec<Candidate> {
    let mut groups: Vec<Vec<usize>> = (0..drivers.len()).map(|i| vec![i]).collect();
    let assumptions: Vec<usize> = (0..drivers.len())
        .filter(|&i| drivers[i].source == DimensionSource::TemplateAssumption)
        .collect();
    if assumptions.len() > 1 {
        groups.push(assumptions);
    }
    let mut out = Vec::new();
    for g in groups {
        let mut cs: Vec<Constraint> = drivers
            .iter()
            .enumerate()
            .filter(|(i, _)| !g.contains(i))
            .map(|(_, d)| d.c)
            .collect();
        if let Some(e) = extra {
            cs.push(e);
        }
        let f = core::fit(&cs, start);
        if !f.consistent()
            || core::signed_area(&f.points) <= 0.0
            || core::self_intersects(&f.points)
        {
            continue;
        }
        let (implied, deviation) = if g.len() == 1 {
            let d = drivers[g[0]];
            let v = core::eval(d.c.q, &f.points);
            (Some(v), natural_diff(d.c.q, v, d.c.target).abs() / d.c.tol)
        } else {
            (None, f64::INFINITY)
        };
        out.push(Candidate {
            removed: g,
            determined: f.determined(),
            deviation,
            implied,
            points: f.points,
        });
    }
    out.sort_by(|a, b| {
        b.determined
            .cmp(&a.determined)
            .then(a.removed.len().cmp(&b.removed.len()))
            .then(a.deviation.total_cmp(&b.deviation))
    });
    out
}

fn candidate_suggestions(ctx: &Ctx<'_>, drivers: &[&Dim], cands: &[Candidate]) -> Vec<Suggestion> {
    let mut out = Vec::new();
    for c in cands.iter().take(4) {
        if c.removed.len() > 1 {
            let message = if c.determined {
                let angles: Vec<String> = c
                    .removed
                    .iter()
                    .filter_map(|&k| match drivers[k].c.q {
                        Quantity::InteriorAngle(i) => Some(format!(
                            "corner {} {}",
                            ctx.corner_label(i),
                            Angle::from_radians(core::interior_angle(&c.points, i)).display()
                        )),
                        _ => None,
                    })
                    .collect();
                format!(
                    "The room is probably out of square. Everything fits if the corners are: {}.",
                    angles.join(", ")
                )
            } else {
                "The corners may not all be square. Measure a diagonal so the true shape can be \
                 worked out."
                    .to_string()
            };
            out.push(Suggestion {
                message,
                action: SuggestedAction::DropShapeAssumptions,
            });
            continue;
        }
        let d = drivers[c.removed[0]];
        let Some(v) = c.implied else { continue };
        if !c.determined {
            // The other measurements don't pin this value down, so no number is given.
            let what = match d.source {
                DimensionSource::TemplateAssumption => continue,
                _ => format!(
                    "Re-check {} ({}). If it is wrong, one more measurement will be needed to fix \
                     the shape.",
                    d.name,
                    ctx.fmt_value(d.c.q, d.c.target)
                ),
            };
            out.push(Suggestion {
                message: what,
                action: SuggestedAction::Measure(ctx.measure_target(d.c.q)),
            });
            continue;
        }
        match (d.source, d.c.q) {
            (DimensionSource::TemplateAssumption, Quantity::InteriorAngle(i)) => {
                out.push(Suggestion {
                    message: format!(
                        "Corner {} may not be square: the measurements fit if it is {}.",
                        ctx.corner_label(i),
                        Angle::from_radians(v).display(),
                    ),
                    action: SuggestedAction::CornerNotSquare {
                        dimension: d.id,
                        corner: ctx.room.corners[i],
                        implied: Angle::from_radians(v),
                    },
                });
            }
            _ => {
                let diff = natural_diff(d.c.q, v, d.c.target).abs();
                let diff_text = match d.c.q {
                    Quantity::Distance(..) => ctx.fmt_len(diff),
                    Quantity::InteriorAngle(_) => Angle::from_radians(diff).display(),
                };
                out.push(Suggestion {
                    message: format!(
                        "Re-check {}: the other measurements make it {}, not {} ({} different).",
                        d.name,
                        ctx.fmt_value(d.c.q, v),
                        ctx.fmt_value(d.c.q, d.c.target),
                        diff_text,
                    ),
                    action: SuggestedAction::Recheck {
                        dimension: d.id,
                        implied: ctx.to_value(d.c.q, v),
                    },
                });
            }
        }
    }
    out
}

/// Greedy choice of extra measurements that would fix the shape.
fn missing_measurements(
    ctx: &Ctx<'_>,
    cs: &[Constraint],
    pts: &[[f64; 2]],
    unknowns: usize,
) -> Vec<Suggestion> {
    let n = pts.len();
    let constrained = |q: Quantity| {
        cs.iter().any(|c| match (c.q, q) {
            (Quantity::Distance(a, b), Quantity::Distance(x, y)) => {
                (a, b) == (x, y) || (a, b) == (y, x)
            }
            (a, b) => a == b,
        })
    };
    let mut candidates: Vec<Quantity> = Vec::new();
    for i in 0..n {
        candidates.push(Quantity::Distance(i, (i + 1) % n));
    }
    for i in 0..n {
        for j in (i + 2)..n {
            if !(i == 0 && j == n - 1) {
                candidates.push(Quantity::Distance(i, j));
            }
        }
    }
    for i in 0..n {
        candidates.push(Quantity::InteriorAngle(i));
    }
    let mut set: Vec<Constraint> = cs.to_vec();
    let mut r = core::constraint_rank(&set, pts);
    let mut out = Vec::new();
    for q in candidates {
        if r >= unknowns {
            break;
        }
        if constrained(q) {
            continue;
        }
        let tol = match q {
            Quantity::Distance(..) => 3.0,
            Quantity::InteriorAngle(_) => 0.5_f64.to_radians(),
        };
        let c = Constraint {
            q,
            target: core::eval(q, pts),
            tol,
        };
        set.push(c);
        let nr = core::constraint_rank(&set, pts);
        if nr > r {
            r = nr;
            let message = match q {
                Quantity::InteriorAngle(i) => {
                    format!(
                        "Measure the angle at corner {} (or confirm it is square).",
                        ctx.corner_label(i)
                    )
                }
                Quantity::Distance(a, b) if (a + 1) % n == b || (b + 1) % n == a => {
                    format!("Measure the length of {}.", ctx.quantity_name(q))
                }
                _ => format!("Measure {}.", ctx.quantity_name(q)),
            };
            out.push(Suggestion {
                message,
                action: SuggestedAction::Measure(ctx.measure_target(q)),
            });
        } else {
            set.pop();
        }
    }
    out
}

/// Solves a room's measurements.
pub fn solve_room(
    level: &Level,
    room: &Room,
    opts: SolveOptions,
) -> Result<RoomSolution, SolveError> {
    let n = room.corners.len();
    if n < 3 || room.walls.len() != n {
        return Err(SolveError::Inconsistent(
            "a room needs at least three walls".into(),
        ));
    }
    for (i, w) in room.walls.iter().enumerate() {
        let wall = level
            .walls
            .get(w)
            .ok_or_else(|| SolveError::Inconsistent(format!("wall {w} missing")))?;
        if wall.start != room.corners[i] || wall.end != room.corners[(i + 1) % n] {
            return Err(SolveError::Inconsistent(format!(
                "wall {} is not in loop order",
                wall.label
            )));
        }
    }
    let corner_index: HashMap<CornerId, usize> = room
        .corners
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, i))
        .collect();
    let ctx = Ctx {
        level,
        room,
        unit: opts.unit,
        corner_index,
    };
    let dims = translate(&ctx)?;
    let drivers: Vec<&Dim> = dims
        .iter()
        .filter(|d| d.role == DimensionRole::Driving)
        .collect();
    let refs: Vec<&Dim> = dims
        .iter()
        .filter(|d| d.role == DimensionRole::Reference)
        .collect();
    let driving_cs: Vec<Constraint> = drivers.iter().map(|d| d.c).collect();

    let start = initial_guess(n, &dims);
    let f = core::fit(&driving_cs, &start);
    let pts = f.points.clone();
    let unknowns = f.unknowns;

    let mut issues = Vec::new();
    let mut status = if !f.consistent() {
        SolveStatus::Conflict
    } else if !f.determined() {
        SolveStatus::UnderDefined {
            free_movements: unknowns - f.rank,
        }
    } else {
        SolveStatus::Defined
    };

    if core::signed_area(&pts) <= 0.0 || core::self_intersects(&pts) {
        status = SolveStatus::Invalid;
        issues.push(Issue {
            severity: Severity::Error,
            message: "With these measurements the walls would cross each other, so this isn't a \
                      possible room. Check the wall lengths and angles."
                .into(),
            dimensions: drivers.iter().map(|d| d.id).collect(),
            suggestions: vec![],
        });
    }

    // Conflict between driving measurements.
    if status == SolveStatus::Conflict {
        let bad: Vec<&Dim> = drivers
            .iter()
            .zip(&f.residuals)
            .filter(|(_, r)| r.abs() > 1.0 + 1e-6)
            .map(|(d, _)| *d)
            .collect();
        let mut names: Vec<String> = Vec::new();
        let mut assumption_named = false;
        for d in &bad {
            if d.source == DimensionSource::TemplateAssumption {
                if !assumption_named {
                    names.push("the square corners of the room shape".into());
                    assumption_named = true;
                }
            } else {
                names.push(format!("{} ({})", d.name, ctx.fmt_value(d.c.q, d.c.target)));
            }
        }
        let cands = explain(&drivers, None, &start);
        let mut suggestions = candidate_suggestions(&ctx, &drivers, &cands);
        if suggestions.is_empty() {
            suggestions.push(Suggestion {
                message: "More than one measurement seems to be wrong. Re-measure the walls and \
                          add a diagonal."
                    .into(),
                action: SuggestedAction::DropShapeAssumptions,
            });
        }
        issues.push(Issue {
            severity: Severity::Error,
            message: format!(
                "These measurements can't all be right: {}. The room shown is the closest fit.",
                join_names(&names)
            ),
            dimensions: bad.iter().map(|d| d.id).collect(),
            suggestions,
        });
    }

    if let SolveStatus::UnderDefined { free_movements } = status {
        let suggestions = missing_measurements(&ctx, &driving_cs, &pts, unknowns);
        issues.push(Issue {
            severity: Severity::Warning,
            message: format!(
                "The measurements don't fix the room's shape yet: {} more measurement{} needed. \
                 The room shown is one possible shape.",
                free_movements,
                if free_movements == 1 { " is" } else { "s are" }
            ),
            dimensions: vec![],
            suggestions,
        });
    }

    // Driving dimensions slightly adjusted within tolerance.
    if status == SolveStatus::Defined {
        for (d, r) in drivers.iter().zip(&f.residuals) {
            if d.source == DimensionSource::TemplateAssumption {
                continue;
            }
            let model = core::eval(d.c.q, &pts);
            let shown_differs = ctx.fmt_value(d.c.q, model).trim_start_matches("≈ ")
                != ctx.fmt_value(d.c.q, d.c.target).trim_start_matches("≈ ");
            if r.abs() > 1e-3 && shown_differs {
                issues.push(Issue {
                    severity: Severity::Info,
                    message: format!(
                        "{} was entered as {} and fits the room as {} — within normal measuring \
                         accuracy.",
                        capitalise(&d.name),
                        ctx.fmt_value(d.c.q, d.c.target),
                        ctx.fmt_value(d.c.q, model)
                    ),
                    dimensions: vec![d.id],
                    suggestions: vec![],
                });
            }
        }
    }

    // Reference checks.
    for r in &refs {
        let model = core::eval(r.c.q, &pts);
        let diff = natural_diff(r.c.q, model, r.c.target);
        if diff.abs() <= r.c.tol + 1e-9 {
            continue;
        }
        let diff_text = match r.c.q {
            Quantity::Distance(..) => ctx.fmt_len(diff.abs()),
            Quantity::InteriorAngle(_) => Angle::from_radians(diff.abs()).display(),
        };
        let tol_text = match r.c.q {
            Quantity::Distance(..) => ctx.fmt_len(r.c.tol),
            Quantity::InteriorAngle(_) => Angle::from_radians(r.c.tol).display(),
        };
        let mut suggestions = Vec::new();
        if status == SolveStatus::Defined {
            let cands = explain(&drivers, Some(r.c), &pts);
            suggestions = candidate_suggestions(&ctx, &drivers, &cands);
        }
        suggestions.push(Suggestion {
            message: format!("Or re-check {} itself.", r.name),
            action: SuggestedAction::Recheck {
                dimension: r.id,
                implied: ctx.to_value(r.c.q, model),
            },
        });
        issues.push(Issue {
            severity: Severity::Warning,
            message: format!(
                "Your check measurement of {} is {}, but the room as drawn gives {} — {} out \
                 (allowed ±{}).",
                r.name,
                ctx.fmt_value(r.c.q, r.c.target),
                ctx.fmt_value(r.c.q, model),
                diff_text,
                tol_text.trim_start_matches("≈ ")
            ),
            dimensions: vec![r.id],
            suggestions,
        });
    }

    issues.sort_by_key(|i| std::cmp::Reverse(i.severity));

    let checks = dims
        .iter()
        .map(|d| {
            let model = core::eval(d.c.q, &pts);
            DimensionCheck {
                dimension: d.id,
                role: d.role,
                stated: d.stated,
                model: ctx.to_value(d.c.q, model),
                agrees: natural_diff(d.c.q, model, d.c.target).abs() <= d.c.tol + 1e-9,
            }
        })
        .collect();

    let corners = room
        .corners
        .iter()
        .enumerate()
        .map(|(i, id)| SolvedCorner {
            id: *id,
            label: ctx.corner_label(i),
            position: pts[i],
        })
        .collect();

    Ok(RoomSolution {
        corners,
        status,
        checks,
        issues,
    })
}

fn join_names(names: &[String]) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        _ => format!(
            "{} and {}",
            names[..names.len() - 1].join(", "),
            names[names.len() - 1]
        ),
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
