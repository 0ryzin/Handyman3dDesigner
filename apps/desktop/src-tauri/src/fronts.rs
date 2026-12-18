//! A product's own front layout: which doors, drawers, mirror doors, open shelves and sliding
//! panels it has and where, written as a short layout line in the product's details
//! (`options["fronts"]`), checked against the retailer's photos.
//!
//! Layout line, from the top of the front down:
//! - rows are separated by `/`; a row may start with its height in mm (`300:`), otherwise rows
//!   share the height that's left;
//! - a row's columns are separated by `|`; a column may start with its width in mm (`450~`),
//!   otherwise columns share the width that's left;
//! - a column holds one or more cells stacked top to bottom, separated by `,`; a cell may give
//!   its height (`drawer@160`), otherwise cells share the column's height;
//! - a cell is `door`, `doorL`/`doorR` (hinged on the left/right), `mirror` (a door with a mirror),
//!   `glass` (a glazed door), `drawer`, `open` (open shelf), `slide` (a sliding door) or `panel`
//!   (a fixed front), `gdrawer` (a drawer with a frosted glass panel), `strip` (a fixed mirror strip); `.k` `.b` `.c` `.n` after it give a knob, bar, cup or no handle.
//!
//! Example (IKEA GULLABERG): `door|mirror|door / 220: drawer|drawer`.

use crate::products::{bx, front, rbx, HandleAt, Part, ProductConfig, DOOR_T};

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub kind: String,
    /// "L" or "R" for doors when given, "" otherwise.
    pub hinge: String,
    /// Handle override ("knob", "bar", "cup", "none"), "" = the product's handle.
    pub handle: String,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

fn size_prefix<'a>(s: &'a str, sep: char) -> (Option<f64>, &'a str) {
    match s.split_once(sep) {
        Some((n, rest)) => match n.trim().parse::<f64>() {
            Ok(v) => (Some(v), rest),
            Err(_) => (None, s),
        },
        None => (None, s),
    }
}

/// Shares `total` between parts with fixed sizes (Some) and shared ones (None).
fn share(sizes: &[Option<f64>], total: f64) -> Vec<f64> {
    let fixed: f64 = sizes.iter().flatten().sum();
    let free = sizes.iter().filter(|s| s.is_none()).count().max(1) as f64;
    let each = ((total - fixed) / free).max(0.0);
    sizes.iter().map(|s| s.unwrap_or(each)).collect()
}

/// Lays out a front line over `[x0, x1] × [y0, y1]`. Errors are plain words.
pub fn layout(line: &str, x0: f64, x1: f64, y0: f64, y1: f64) -> Result<Vec<Cell>, String> {
    let rows: Vec<&str> = line
        .split('/')
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .collect();
    if rows.is_empty() {
        return Err("The front layout is empty.".into());
    }
    let row_parts: Vec<(Option<f64>, &str)> = rows.iter().map(|r| size_prefix(r, ':')).collect();
    let heights = share(&row_parts.iter().map(|r| r.0).collect::<Vec<_>>(), y1 - y0);
    let mut out = Vec::new();
    let mut top = y1;
    for ((_, row), rh) in row_parts.iter().zip(heights) {
        let cols: Vec<(Option<f64>, &str)> =
            row.split('|').map(|c| size_prefix(c.trim(), '~')).collect();
        let widths = share(&cols.iter().map(|c| c.0).collect::<Vec<_>>(), x1 - x0);
        let mut left = x0;
        for ((_, col), cw) in cols.iter().zip(widths) {
            let cells: Vec<&str> = col
                .split(',')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            // A cell's own height, from "kind@h" or "kind@h.handle".
            let sizes: Vec<Option<f64>> = cells
                .iter()
                .map(|c| {
                    c.split_once('@').and_then(|(_, rest)| {
                        rest.split('.').next().and_then(|n| n.parse::<f64>().ok())
                    })
                })
                .collect();
            let hs = share(&sizes, rh);
            let mut ct = top;
            for (raw, ch) in cells.iter().zip(hs) {
                // Strip "@h" but keep ".handle".
                let (base, handle_code) = match raw.split_once('.') {
                    Some((b, h)) => (b, h.chars().last().unwrap_or(' ')),
                    None => (*raw, ' '),
                };
                let base = base.split('@').next().unwrap_or(base);
                let (kind, hinge) = match base {
                    "doorL" => ("door", "L"),
                    "doorR" => ("door", "R"),
                    "mirrorL" => ("mirror", "L"),
                    "mirrorR" => ("mirror", "R"),
                    "glassL" => ("glass", "L"),
                    "glassR" => ("glass", "R"),
                    k @ ("door" | "mirror" | "glass" | "drawer" | "gdrawer" | "open" | "slide"
                    | "panel" | "strip") => (k, ""),
                    other => {
                        return Err(format!("“{other}” isn't a kind of front the layout knows."))
                    }
                };
                let handle = match handle_code {
                    'k' => "knob",
                    'b' => "bar",
                    'c' => "cup",
                    'n' => "none",
                    _ => "",
                };
                out.push(Cell {
                    kind: kind.into(),
                    hinge: hinge.into(),
                    handle: handle.into(),
                    x0: left,
                    x1: left + cw,
                    y0: ct - ch,
                    y1: ct,
                });
                ct -= ch;
            }
            left += cw;
        }
        top -= rh;
    }
    if out.iter().any(|c| c.x1 - c.x0 < 40.0 || c.y1 - c.y0 < 40.0) {
        return Err("The front layout doesn't fit the product's size.".into());
    }
    Ok(out)
}

fn is_door(k: &str) -> bool {
    matches!(k, "door" | "mirror" | "glass")
}

/// Doors (including mirror and glazed doors) and drawers in a layout.
pub fn counts(cells: &[Cell]) -> (u32, u32) {
    let doors = cells
        .iter()
        .filter(|c| is_door(&c.kind) || c.kind == "slide")
        .count() as u32;
    let drawers = cells
        .iter()
        .filter(|c| c.kind == "drawer" || c.kind == "gdrawer")
        .count() as u32;
    (doors, drawers)
}

/// The product's layout line, if it has one that still matches its door and drawer counts (if
/// the counts were changed in the configurator, the plain arrangement is drawn instead).
pub fn for_config(c: &ProductConfig, x0: f64, x1: f64, y0: f64, y1: f64) -> Option<Vec<Cell>> {
    let line = c.options.get("fronts")?;
    let cells = layout(line, x0, x1, y0, y1).ok()?;
    (counts(&cells) == (c.doors, c.drawers)).then_some(cells)
}

/// Draws the cells on the front plane `z` (the carcass front).
pub fn draw(out: &mut Vec<Part>, c: &ProductConfig, cells: &[Cell], z: f64) {
    // The dark line between fronts sits behind each front only, so open shelves show their inside.
    out.retain(|p| p.name != "front-gaps");
    for (i, cell) in cells.iter().enumerate().filter(|(_, c)| c.kind != "open") {
        out.push(bx(
            &format!("front{i}-gap"),
            "shadow.gap",
            [cell.x0 + 1.0, cell.y0 + 1.0, z - 1.5],
            [cell.x1 - 1.0, cell.y1 - 1.0, z - 0.2],
        ));
    }
    // Hinges: given ones are kept; otherwise doors next to each other in a row open from the
    // middle, and a single door opens from its left edge.
    let doors: Vec<usize> = (0..cells.len())
        .filter(|&i| is_door(&cells[i].kind))
        .collect();
    let mut hinge: Vec<String> = cells.iter().map(|c| c.hinge.clone()).collect();
    for &i in &doors {
        if !hinge[i].is_empty() {
            continue;
        }
        // Side by side: touching edges and overlapping heights.
        let same_row =
            |j: usize| cells[j].y0 < cells[i].y1 - 1.0 && cells[j].y1 > cells[i].y0 + 1.0;
        let left_door = doors.iter().any(|&j| {
            j != i
                && same_row(j)
                && (cells[j].x1 - cells[i].x0).abs() < 1.0
                && cells[j].hinge != "R"
        });
        let right_door = doors
            .iter()
            .any(|&j| j != i && same_row(j) && (cells[j].x0 - cells[i].x1).abs() < 1.0);
        hinge[i] = if right_door && !left_door {
            "L".into()
        } else if left_door {
            "R".into()
        } else {
            "R".into()
        };
    }
    let glass_frame = 60.0;
    for (i, cell) in cells.iter().enumerate() {
        let mut cc = c.clone();
        if !cell.handle.is_empty() {
            cc.handle = cell.handle.clone();
        }
        let name = format!("front{i}");
        let (x0, x1, y0, y1) = (cell.x0, cell.x1, cell.y0, cell.y1);
        match cell.kind.as_str() {
            "door" | "mirror" | "glass" => {
                // Hinged on the left → the handle is on the right edge, and the other way round.
                let at = if hinge[i] == "L" {
                    HandleAt::Right
                } else {
                    HandleAt::Left
                };
                if cell.kind == "mirror" {
                    // A mirror door: the mirror fills the door (inside its frame on framed doors).
                    cc.door_style = "slab".into();
                    front(out, &cc, &name, x0, x1, y0, y1, z, at);
                    let m = if c.door_style == "shaker" { 55.0 } else { 6.0 };
                    out.push(bx(
                        &format!("{name}-mirror"),
                        "glass.mirror",
                        [x0 + m, y0 + m, z + DOOR_T],
                        [x1 - m, y1 - m, z + DOOR_T + 2.5],
                    ));
                } else if cell.kind == "glass" {
                    cc.door_style = "slab".into();
                    front(out, &cc, &name, x0, x1, y0, y1, z, at);
                    out.push(bx(
                        &format!("{name}-glass"),
                        "glass.clear",
                        [x0 + glass_frame, y0 + glass_frame, z + DOOR_T - 1.0],
                        [x1 - glass_frame, y1 - glass_frame, z + DOOR_T + 1.0],
                    ));
                } else {
                    front(out, &cc, &name, x0, x1, y0, y1, z, at);
                }
            }
            "drawer" | "gdrawer" => {
                let at = if cc.handle == "knob" && y1 - y0 < 260.0 {
                    HandleAt::Centre
                } else {
                    HandleAt::Top
                };
                if cell.kind == "gdrawer" {
                    cc.door_style = "slab".into();
                }
                front(out, &cc, &name, x0, x1, y0, y1, z, at);
                if cell.kind == "gdrawer" {
                    // A frosted glass panel set in the drawer front (e.g. IKEA BRIMNES).
                    out.push(bx(
                        &format!("{name}-glass"),
                        "glass.frosted",
                        [x0 + 45.0, y0 + 35.0, z + DOOR_T - 0.5],
                        [x1 - 45.0, y1 - 45.0, z + DOOR_T + 1.0],
                    ));
                }
            }
            "strip" => {
                // A fixed mirror strip between doors (part of the carcass front, not a door).
                out.push(bx(
                    &format!("{name}-frame"),
                    &c.carcass,
                    [x0, y0, z],
                    [x1, y1, z + DOOR_T],
                ));
                out.push(bx(
                    &format!("{name}-mirror"),
                    "glass.mirror",
                    [x0 + 4.0, y0 + 4.0, z + DOOR_T],
                    [x1 - 4.0, y1 - 4.0, z + DOOR_T + 2.5],
                ));
            }
            "panel" => {
                cc.handle = "separate".into();
                front(out, &cc, &name, x0, x1, y0, y1, z, HandleAt::Left);
            }
            "slide" => {
                // A sliding door runs in front of the carcass on its own track, with a finger grip.
                cc.handle = "none".into();
                front(
                    out,
                    &cc,
                    &name,
                    x0,
                    x1,
                    y0,
                    y1,
                    z + 6.0,
                    if x0 < 1.0 {
                        HandleAt::Right
                    } else {
                        HandleAt::Left
                    },
                );
            }
            _ => {
                // Open shelf: the inside back shows, with a shelf board at the bottom.
                let back = c
                    .options
                    .get("openBack")
                    .map(String::as_str)
                    .unwrap_or(c.carcass.as_str());
                out.push(bx(
                    &format!("{name}-back"),
                    back,
                    [x0 + 2.0, y0, 9.0],
                    [x1 - 2.0, y1, 10.0],
                ));
                out.push(rbx(
                    &format!("{name}-shelf"),
                    &c.carcass,
                    [x0, y0, 10.0],
                    [x1, y0 + 18.0, z + DOOR_T],
                    1.0,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_lines_share_space_and_count_fronts() {
        let cells = layout(
            "door|mirror|door / 220: drawer|drawer",
            0.0,
            1280.0,
            100.0,
            2000.0,
        )
        .expect("layout");
        assert_eq!(cells.len(), 5);
        assert_eq!(counts(&cells), (3, 2));
        assert!((cells[0].x1 - 1280.0 / 3.0).abs() < 0.01);
        assert!((cells[3].y1 - 320.0).abs() < 0.01 && (cells[3].y0 - 100.0).abs() < 0.01);
        let cells = layout(
            "600~slide | open, drawer@150.k, drawer@150, drawer@150",
            0.0,
            1180.0,
            0.0,
            1800.0,
        )
        .expect("layout");
        assert_eq!(counts(&cells), (1, 3));
        assert_eq!(cells[2].handle, "knob");
        assert!((cells[1].y1 - cells[1].y0 - 1350.0).abs() < 0.01);
        assert!(layout("door|cupboard", 0.0, 800.0, 0.0, 800.0).is_err());
        assert!(
            layout("10~door|door", 0.0, 800.0, 0.0, 800.0).is_err(),
            "a 10 mm door doesn't fit"
        );
    }
}
