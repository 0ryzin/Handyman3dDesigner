//! Wall panels as the physical products they are: sheets of their real width, height and
//! thickness standing side by side on the wall from its start corner (as the materials list lays
//! them out), cut round doors and windows, with the joint between sheets, a trim in each corner
//! and a cap along the top where they stop below the ceiling. Each sheet carries the decor from
//! its own edge, as a printed sheet does, so the pattern restarts at every joint.

use crate::design::{MaterialView, MeshView, RoomView, SceneView};
use crate::products::{bx, part_mesh, Part};

/// A wall panel product's sheet: width, height and thickness (mm).
pub fn sheet(item: &crate::shop::ShopItem) -> (f64, f64, f64) {
    let mut d = [item.width_mm as f64, item.height_mm as f64, item.depth_mm as f64];
    d.sort_by(f64::total_cmp);
    let t = if d[0] >= 2.0 { d[0].min(20.0) } else { 10.0 };
    let (w, h) = if d[1] > 0.0 && d[2] > 0.0 { (d[1], d[2]) } else { (1000.0, 2400.0) };
    (w, h, t)
}

/// Rectangles [u0, u1, v0, v1] of `r` left after taking away `holes`.
fn subtract(r: [f64; 4], holes: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let mut out = vec![r];
    for h in holes {
        let mut next = Vec::new();
        for a in out {
            if h[1] <= a[0] || h[0] >= a[1] || h[3] <= a[2] || h[2] >= a[3] {
                next.push(a);
                continue;
            }
            // Left and right of the hole (full height), then below and above it.
            if h[0] > a[0] {
                next.push([a[0], h[0], a[2], a[3]]);
            }
            if h[1] < a[1] {
                next.push([h[1], a[1], a[2], a[3]]);
            }
            let (u0, u1) = (h[0].max(a[0]), h[1].min(a[1]));
            if h[2] > a[2] {
                next.push([u0, u1, a[2], h[2]]);
            }
            if h[3] < a[3] {
                next.push([u0, u1, h[3], a[3]]);
            }
        }
        out = next;
    }
    out.into_iter().filter(|a| a[1] - a[0] > 0.1 && a[3] - a[2] > 0.1).collect()
}

/// The parts of the panelling on one wall region (wall frame: u along the wall's interior face
/// from its start, v up, w towards the outside, so the room side is negative w). Each sheet's
/// parts come with the u where the sheet starts (its decor starts there).
pub fn region_parts(key: &str, sheet: (f64, f64, f64), len: f64, y0: f64, y1: f64, holes: &[[f64; 4]], ceiling: f64) -> Vec<(Part, f64)> {
    area_parts(key, sheet, 0.0, len, y0, y1, holes, ceiling)
}

/// The same for panels covering only `from`..`to` along the wall: sheets laid from `from`, an
/// edge trim at each end (a corner profile where the end is in a corner).
#[allow(clippy::too_many_arguments)]
pub fn area_parts(key: &str, sheet: (f64, f64, f64), from: f64, to: f64, y0: f64, y1: f64, holes: &[[f64; 4]], ceiling: f64) -> Vec<(Part, f64)> {
    let mut out = sheets(key, sheet, from, to, y0, y1, holes);
    let (_, ph, t) = sheet;
    let top = y1.min(y0 + ph);
    // Corner trims at both ends of the wall, and a cap along the top where the panels stop short
    // of the ceiling (or the band ends).
    for (i, at) in [from, to - 12.0].iter().enumerate() {
        out.push((bx(&format!("panel-corner{i}"), "trim.white", [*at, y0, -t - 2.0], [at + 12.0, top, -t + 0.5]), 0.0));
    }
    if top < ceiling - 2.0 {
        for (k, r) in subtract([from, to, top - 2.0, top + 10.0], holes).into_iter().enumerate() {
            out.push((bx(&format!("panel-cap{k}"), "trim.white", [r[0], r[2], -t - 3.0], [r[1], r[3], 0.0]), 0.0));
        }
    }
    out
}

/// Just the sheets of an area (with a fine shadow line where two sheets meet), no trims.
pub fn sheets(key: &str, sheet: (f64, f64, f64), from: f64, to: f64, y0: f64, y1: f64, holes: &[[f64; 4]]) -> Vec<(Part, f64)> {
    let (pw, ph, t) = sheet;
    let len = to;
    let mut out = Vec::new();
    let top = y1.min(y0 + ph);
    let mut u = from;
    let mut n = 0;
    while u < len - 1.0 {
        let u1 = (u + pw).min(len);
        for (k, r) in subtract([u, u1, y0, top], holes).into_iter().enumerate() {
            out.push((bx(&format!("panel{n}-{k}"), key, [r[0], r[2], -t], [r[1], r[3], 0.0]), u));
        }
        // The joint to the next sheet: a fine shadow line.
        if u1 < len - 1.0 {
            for (k, r) in subtract([u1 - 0.75, u1 + 0.75, y0, top], holes).into_iter().enumerate() {
                out.push((bx(&format!("panel{n}-joint{k}"), "shadow.gap", [r[0], r[2], -t - 0.3], [r[1], r[3], -t + 1.0]), 0.0));
            }
        }
        u = u1;
        n += 1;
    }
    out
}

fn material_index(materials: &mut Vec<MaterialView>, key: &str) -> u32 {
    if let Some(i) = materials.iter().position(|m| m.key == key) {
        return i as u32;
    }
    let (name, color, roughness, metalness) = if key.starts_with("shop:") {
        let m = h3d_scene::material(key);
        (if m.missing { "Wall panel".to_string() } else { m.name }, m.base_color, m.roughness, m.metalness)
    } else {
        let (n, rgb, r, m) = crate::products::material(key);
        (n.to_string(), h3d_scene::srgb_to_linear(rgb), r, m)
    };
    materials.push(MaterialView { key: key.into(), name, color, roughness, metalness, transmission: 0.0 });
    (materials.len() - 1) as u32
}

/// Adds the panelling of every wall (and wall band) finished with a wall panel product.
pub fn add(scene: &mut SceneView, room: &RoomView) {
    let ceiling = room.ceiling_mm as f64;
    for w in &room.walls {
        let holes: Vec<[f64; 4]> = room
            .openings
            .iter()
            .filter(|o| o.spec.wall == w.index)
            .filter_map(|o| o.span.map(|s| [s[0], s[1], o.spec.sill_mm as f64, (o.spec.sill_mm + o.spec.height_mm) as f64]))
            .collect();
        let split = w.band.as_ref().map(|b| (b.height_mm as f64).min(ceiling)).unwrap_or(0.0);
        let mut regions: Vec<(String, f64, f64)> = Vec::new();
        if let Some(b) = &w.band {
            regions.push((b.key.clone(), 0.0, split));
        }
        regions.push((w.finish.clone(), split, ceiling));
        let dir = {
            let (dx, dy) = (w.end[0] - w.start[0], w.end[1] - w.start[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            [dx / l, dy / l]
        };
        for (ri, (key, y0, y1)) in regions.iter().enumerate() {
            let Some(item) = key.strip_prefix("shop:").and_then(|k| crate::shop::items().iter().find(|i| i.key == k)) else { continue };
            if item.category != "Wall panels" || y1 - y0 < 10.0 {
                continue;
            }
            for (p, u0) in region_parts(key, sheet(item), w.length_mm, *y0, *y1, &holes, ceiling) {
                let mat = material_index(&mut scene.materials, &p.material);
                let (pos, nor, uv, idx) = part_mesh(&p);
                let mut positions = Vec::with_capacity(pos.len() * 3);
                let mut normals = Vec::with_capacity(nor.len() * 3);
                let mut uvs = Vec::with_capacity(pos.len() * 2);
                for ((q, n), t) in pos.iter().zip(&nor).zip(&uv) {
                    let x = w.start[0] + dir[0] * q[0] + w.outward[0] * q[2];
                    let y = w.start[1] + dir[1] * q[0] + w.outward[1] * q[2];
                    positions.extend([(x / 1000.0) as f32, (q[1] / 1000.0) as f32, (-y / 1000.0) as f32]);
                    let (nx, ny) = (dir[0] * n[0] + w.outward[0] * n[2], dir[1] * n[0] + w.outward[1] * n[2]);
                    normals.extend([nx as f32, n[1] as f32, -ny as f32]);
                    // The decor starts at the sheet's own edge and runs up from the floor.
                    if n[2].abs() > 0.5 {
                        uvs.extend([((q[0] - u0) / 1000.0) as f32, (q[1] / 1000.0) as f32]);
                    } else {
                        uvs.extend([t[0] as f32, t[1] as f32]);
                    }
                }
                scene.meshes.push(MeshView { id: format!("wall:{}:panels{ri}:{}", w.id, p.name), material: mat, positions, normals, uvs, indices: idx });
            }
        }
        // Panels placed on part of this wall: the sheets, then the profiles Smart Fit chose.
        for a in room.panel_areas.iter().filter(|a| a.wall == w.index) {
            let Some(item) = a.key.strip_prefix("shop:").and_then(|k| crate::shop::items().iter().find(|i| i.key == k)) else { continue };
            let parts = sheets(&a.key, sheet(item), a.from_mm, a.to_mm, a.bottom_mm, a.top_mm, &holes);
            push_area(scene, w, dir, &a.id, parts);
        }
    }
    let joins = crate::smartfit::joins(room);
    for j in &joins {
        let Some(a) = room.panel_areas.iter().find(|a| j.areas.first() == Some(&a.id)) else { continue };
        let Some(item) = crate::smartfit::item(&a.key) else { continue };
        let (_, _, t) = sheet(item);
        let mat = j.product.as_deref().and_then(crate::smartfit::item).map(|p| trim_material(p.spec.options.get("trimFinish").map(String::as_str).unwrap_or(""))).unwrap_or("trim.white");
        let w = &room.walls[j.wall];
        let dir = {
            let (dx, dy) = (w.end[0] - w.start[0], w.end[1] - w.start[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            [dx / l, dy / l]
        };
        let mut parts: Vec<(Part, f64)> = Vec::new();
        let n = format!("fit-{}-{:.0}", j.kind, j.at_mm);
        match (j.kind.as_str(), j.product.is_some()) {
            // A straight join: an H profile over the meeting edges, or just the fine line.
            ("straight", true) => parts.push((bx(&n, mat, [j.at_mm - 12.0, j.bottom_mm, -t - 2.0], [j.at_mm + 12.0, j.top_mm, -t + 0.5]), 0.0)),
            ("straight", false) => {}
            // An end cap wrapping the open edge.
            ("edge", true) => {
                let inward = if (j.at_mm - a.from_mm).abs() < 1.0 { 1.0 } else { -1.0 };
                let (u0, u1) = if inward > 0.0 { (j.at_mm - 2.0, j.at_mm + 12.0) } else { (j.at_mm - 12.0, j.at_mm + 2.0) };
                parts.push((bx(&n, mat, [u0, j.bottom_mm, -t - 2.0], [u1, j.top_mm, 0.0]), 0.0));
            }
            // Corner profiles: one leg on this wall, the other on the next.
            ("internalCorner" | "externalCorner", true) => {
                parts.push((bx(&n, mat, [j.at_mm - 14.0, j.bottom_mm, -t - 2.0], [j.at_mm, j.top_mm, -t + 0.5]), 0.0));
                let next = &room.walls[(j.wall + 1) % room.walls.len()];
                let ndir = {
                    let (dx, dy) = (next.end[0] - next.start[0], next.end[1] - next.start[1]);
                    let l = (dx * dx + dy * dy).sqrt().max(1e-9);
                    [dx / l, dy / l]
                };
                push_area(scene, next, ndir, &j.areas[0], vec![(bx(&format!("{n}-b"), mat, [0.0, j.bottom_mm, -t - 2.0], [14.0, j.top_mm, -t + 0.5]), 0.0)]);
            }
            // A cap along the top edge.
            ("top", true) => parts.push((bx(&n, mat, [j.at_mm, j.top_mm - 2.0, -t - 3.0], [j.to_mm, j.top_mm + 10.0, 0.0]), 0.0)),
            _ => {}
        }
        if !parts.is_empty() {
            push_area(scene, w, dir, &a.id, parts);
        }
    }
}

/// The scene material for a trim finish.
fn trim_material(finish: &str) -> &'static str {
    let f = finish.to_lowercase();
    if f.contains("brass") {
        "metal.brass"
    } else if f.contains("black") {
        "metal.black"
    } else if f.contains("polished") || f.contains("chrome") {
        "metal.chrome"
    } else if f.contains("satin") || f.contains("silver") {
        "metal.satin-chrome"
    } else {
        "trim.white"
    }
}

/// Adds a placed panel area's parts (wall frame) with ids the 3D view can pick: "panel:<area>:…".
fn push_area(scene: &mut SceneView, w: &crate::design::WallView, dir: [f64; 2], area: &str, parts: Vec<(Part, f64)>) {
    let start = scene.meshes.len();
    push_parts(scene, w, dir, "x", parts);
    for m in &mut scene.meshes[start..] {
        let rest = m.id.splitn(4, ':').nth(3).unwrap_or("").to_string();
        m.id = format!("panel:{area}:{}:{rest}", w.id);
    }
}

/// Adds wall-frame parts (u along the wall, v up, w outwards) to the scene for wall `w`.
fn push_parts(scene: &mut SceneView, w: &crate::design::WallView, dir: [f64; 2], group: &str, parts: Vec<(Part, f64)>) {
    for (p, u0) in parts {
        let mat = material_index(&mut scene.materials, &p.material);
        let (pos, nor, uv, idx) = part_mesh(&p);
        let mut positions = Vec::with_capacity(pos.len() * 3);
        let mut normals = Vec::with_capacity(nor.len() * 3);
        let mut uvs = Vec::with_capacity(pos.len() * 2);
        for ((q, n), t) in pos.iter().zip(&nor).zip(&uv) {
            let x = w.start[0] + dir[0] * q[0] + w.outward[0] * q[2];
            let y = w.start[1] + dir[1] * q[0] + w.outward[1] * q[2];
            positions.extend([(x / 1000.0) as f32, (q[1] / 1000.0) as f32, (-y / 1000.0) as f32]);
            let (nx, ny) = (dir[0] * n[0] + w.outward[0] * n[2], dir[1] * n[0] + w.outward[1] * n[2]);
            normals.extend([nx as f32, n[1] as f32, -ny as f32]);
            if n[2].abs() > 0.5 {
                uvs.extend([((q[0] - u0) / 1000.0) as f32, (q[1] / 1000.0) as f32]);
            } else {
                uvs.extend([t[0] as f32, t[1] as f32]);
            }
        }
        scene.meshes.push(MeshView { id: format!("wall:{}:{group}:{}", w.id, p.name), material: mat, positions, normals, uvs, indices: idx });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_stand_side_by_side_and_go_round_a_window() {
        let parts = region_parts("shop:x", (1000.0, 2400.0, 10.0), 2500.0, 0.0, 2400.0, &[[1200.0, 2000.0, 900.0, 2100.0]], 2400.0);
        let sheets: Vec<&Part> = parts.iter().map(|(p, _)| p).filter(|p| p.material == "shop:x").collect();
        let area: f64 = sheets
            .iter()
            .map(|p| match p.shape {
                crate::products::Shape::Box { min, max } => (max[0] - min[0]) * (max[1] - min[1]),
                _ => 0.0,
            })
            .sum();
        // The wall less the window.
        assert!((area - (2500.0 * 2400.0 - 800.0 * 1200.0)).abs() < 1.0, "{area}");
        // Two joints (at 1000 and 2000 mm), corner trims, no top cap (they reach the ceiling).
        assert!(parts.iter().any(|(p, _)| p.name.starts_with("panel0-joint")));
        assert!(parts.iter().any(|(p, _)| p.name.starts_with("panel1-joint")));
        assert!(!parts.iter().any(|(p, _)| p.name.starts_with("panel-cap")));
        // A band up to 1200 mm gets a cap.
        let band = region_parts("shop:x", (1000.0, 2400.0, 10.0), 2500.0, 0.0, 1200.0, &[], 2400.0);
        assert!(band.iter().any(|(p, _)| p.name.starts_with("panel-cap")));
        // Part of a wall (a shower's back wall, 1200 mm from 300 mm along, up to 2000 mm): sheets
        // from 300, the second one cut to 200 mm, trims at both ends and a cap along the top.
        let part = area_parts("shop:x", (1000.0, 2400.0, 10.0), 300.0, 1500.0, 0.0, 2000.0, &[], 2400.0);
        let xs: Vec<(f64, f64)> = part.iter().filter(|(p, _)| p.material == "shop:x").filter_map(|(p, _)| match p.shape { crate::products::Shape::Box { min, max } => Some((min[0], max[0])), _ => None }).collect();
        assert_eq!(xs, vec![(300.0, 1300.0), (1300.0, 1500.0)]);
        assert!(part.iter().any(|(p, _)| p.name == "panel-corner0") && part.iter().any(|(p, _)| p.name.starts_with("panel-cap")));
    }
}
