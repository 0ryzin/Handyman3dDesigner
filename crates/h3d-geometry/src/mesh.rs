//! Triangle meshes and checks.

use std::collections::HashMap;

/// A triangle mesh in millimetres (plan frame: x, y horizontal, z up).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    /// Vertex positions.
    pub positions: Vec<[f64; 3]>,
    /// Vertex normals (unit length).
    pub normals: Vec<[f64; 3]>,
    /// Texture coordinates in metres of real-world surface.
    pub uvs: Vec<[f64; 2]>,
    /// Triangle indices (counter-clockwise seen from the normal side).
    pub indices: Vec<u32>,
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn normalize(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    if l == 0.0 {
        a
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}

impl Mesh {
    /// Number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// True if there is no geometry.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Adds a triangle facing `normal` (winding is corrected to match).
    pub(crate) fn tri(&mut self, p: [[f64; 3]; 3], uv: [[f64; 2]; 3], normal: [f64; 3]) {
        let n = normalize(normal);
        let face = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(face, face) < 1e-12 {
            return; // degenerate
        }
        let order = if dot(face, n) >= 0.0 {
            [0, 1, 2]
        } else {
            [0, 2, 1]
        };
        let base = self.positions.len() as u32;
        for k in order {
            self.positions.push(p[k]);
            self.normals.push(n);
            self.uvs.push(uv[k]);
        }
        self.indices.extend([base, base + 1, base + 2]);
    }

    /// Adds a convex planar polygon (fan) facing `normal`.
    pub(crate) fn polygon(&mut self, p: &[[f64; 3]], uv: &[[f64; 2]], normal: [f64; 3]) {
        for i in 1..p.len().saturating_sub(1) {
            self.tri([p[0], p[i], p[i + 1]], [uv[0], uv[i], uv[i + 1]], normal);
        }
    }

    /// Appends another mesh.
    pub fn append(&mut self, other: &Mesh) {
        let base = self.positions.len() as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.uvs.extend_from_slice(&other.uvs);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }

    /// Total surface area (mm²).
    pub fn area(&self) -> f64 {
        self.indices
            .chunks(3)
            .map(|t| {
                let a = self.positions[t[0] as usize];
                let b = self.positions[t[1] as usize];
                let c = self.positions[t[2] as usize];
                let x = cross(sub(b, a), sub(c, a));
                dot(x, x).sqrt() / 2.0
            })
            .sum()
    }

    /// Axis-aligned bounds.
    pub fn bounds(&self) -> Option<([f64; 3], [f64; 3])> {
        let first = *self.positions.first()?;
        let mut lo = first;
        let mut hi = first;
        for p in &self.positions {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Some((lo, hi))
    }
}

/// Checks that a set of meshes forms one closed, consistently oriented
/// (edge-manifold) surface: after welding coincident vertices, every edge is
/// used by exactly two triangles, once in each direction.
pub fn check_closed(meshes: &[&Mesh]) -> Result<(), String> {
    let key = |p: [f64; 3]| {
        (
            (p[0] * 1000.0).round() as i64,
            (p[1] * 1000.0).round() as i64,
            (p[2] * 1000.0).round() as i64,
        )
    };
    let mut ids: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for m in meshes {
        for t in m.indices.chunks(3) {
            let mut v = [0u32; 3];
            for k in 0..3 {
                let next = ids.len() as u32;
                v[k] = *ids.entry(key(m.positions[t[k] as usize])).or_insert(next);
            }
            if v[0] == v[1] || v[1] == v[2] || v[0] == v[2] {
                return Err("degenerate triangle".into());
            }
            for k in 0..3 {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                *edges.entry((a, b)).or_insert(0) += 1;
            }
        }
    }
    for (&(a, b), &count) in &edges {
        let back = edges.get(&(b, a)).copied().unwrap_or(0);
        if count != 1 || back != 1 {
            return Err(format!(
                "edge {a}->{b} used {count} times forwards and {back} times backwards"
            ));
        }
    }
    Ok(())
}

/// Signed volume enclosed by closed meshes (positive if normals point out).
pub fn enclosed_volume(meshes: &[&Mesh]) -> f64 {
    let mut v = 0.0;
    for m in meshes {
        for t in m.indices.chunks(3) {
            let a = m.positions[t[0] as usize];
            let b = m.positions[t[1] as usize];
            let c = m.positions[t[2] as usize];
            v += dot(a, cross(b, c)) / 6.0;
        }
    }
    v
}

/// Triangulates a simple counter-clockwise polygon (ear clipping).
pub(crate) fn triangulate(poly: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    let mut idx: Vec<usize> = (0..n).collect();
    let mut out = Vec::new();
    let cross2 = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut guard = 0;
    while idx.len() > 3 && guard < 10 * n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross2(a, b, c) <= 1e-9 {
                continue; // reflex or collinear
            }
            let inside = idx.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let p = poly[j];
                cross2(a, b, p) >= -1e-9 && cross2(b, c, p) >= -1e-9 && cross2(c, a, p) >= -1e-9
            });
            if inside {
                continue;
            }
            out.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            // Remove a collinear vertex if that is what blocks progress.
            let m = idx.len();
            if let Some(i) = (0..m).find(|&i| {
                cross2(
                    poly[idx[(i + m - 1) % m]],
                    poly[idx[i]],
                    poly[idx[(i + 1) % m]],
                )
                .abs()
                    <= 1e-9
            }) {
                idx.remove(i);
                continue;
            }
            break;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangulates_l_shape() {
        let l = [
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 2.0],
            [2.0, 2.0],
            [2.0, 4.0],
            [0.0, 4.0],
        ];
        let t = triangulate(&l);
        assert_eq!(t.len(), 4);
        let area: f64 = t
            .iter()
            .map(|[a, b, c]| {
                let (a, b, c) = (l[*a], l[*b], l[*c]);
                ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0
            })
            .sum();
        assert!((area - 12.0).abs() < 1e-12);
    }

    #[test]
    fn closed_cube_passes_open_fails() {
        let mut m = Mesh::default();
        let c = |x: f64, y: f64, z: f64| [x, y, z];
        let faces: [([[f64; 3]; 4], [f64; 3]); 6] = [
            (
                [c(0., 0., 0.), c(1., 0., 0.), c(1., 1., 0.), c(0., 1., 0.)],
                [0., 0., -1.],
            ),
            (
                [c(0., 0., 1.), c(1., 0., 1.), c(1., 1., 1.), c(0., 1., 1.)],
                [0., 0., 1.],
            ),
            (
                [c(0., 0., 0.), c(1., 0., 0.), c(1., 0., 1.), c(0., 0., 1.)],
                [0., -1., 0.],
            ),
            (
                [c(0., 1., 0.), c(1., 1., 0.), c(1., 1., 1.), c(0., 1., 1.)],
                [0., 1., 0.],
            ),
            (
                [c(0., 0., 0.), c(0., 1., 0.), c(0., 1., 1.), c(0., 0., 1.)],
                [-1., 0., 0.],
            ),
            (
                [c(1., 0., 0.), c(1., 1., 0.), c(1., 1., 1.), c(1., 0., 1.)],
                [1., 0., 0.],
            ),
        ];
        for (p, n) in faces {
            m.polygon(&p, &[[0.0; 2]; 4], n);
        }
        assert_eq!(check_closed(&[&m]), Ok(()));
        assert!((enclosed_volume(&[&m]) - 1.0).abs() < 1e-12);
        m.indices.truncate(m.indices.len() - 3);
        assert!(check_closed(&[&m]).is_err());
    }
}

/// A pair of surfaces whose triangles lie in the same plane, facing the same
/// way and overlapping: the renderer cannot decide which is in front, so they
/// flicker ("z-fighting").
#[derive(Clone, Debug, PartialEq)]
pub struct CoplanarOverlap {
    /// Index of the first mesh.
    pub a: usize,
    /// Index of the second mesh.
    pub b: usize,
    /// Overlapping area (mm²).
    pub area: f64,
}

/// Finds same-facing coplanar overlaps between triangles of different meshes
/// (and within a mesh). Overlaps smaller than `min_area` mm² are ignored.
pub fn find_coplanar_overlaps(meshes: &[&Mesh], min_area: f64) -> Vec<CoplanarOverlap> {
    struct Tri {
        mesh: usize,
        n: [f64; 3],
        d: f64,
        p: [[f64; 3]; 3],
    }
    let mut tris = Vec::new();
    for (mi, m) in meshes.iter().enumerate() {
        for t in m.indices.chunks(3) {
            let p = [
                m.positions[t[0] as usize],
                m.positions[t[1] as usize],
                m.positions[t[2] as usize],
            ];
            let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            if dot(n, n) < 1e-12 {
                continue;
            }
            let n = normalize(n);
            tris.push(Tri {
                mesh: mi,
                n,
                d: dot(n, p[0]),
                p,
            });
        }
    }
    // Bucket by plane so only candidates are compared.
    let mut buckets: std::collections::HashMap<(i64, i64, i64, i64), Vec<usize>> =
        Default::default();
    for (i, t) in tris.iter().enumerate() {
        let k = (
            (t.n[0] * 1e4).round() as i64,
            (t.n[1] * 1e4).round() as i64,
            (t.n[2] * 1e4).round() as i64,
            (t.d * 10.0).round() as i64,
        );
        buckets.entry(k).or_default().push(i);
    }
    let mut found: std::collections::HashMap<(usize, usize), f64> = Default::default();
    for idx in buckets.values() {
        for x in 0..idx.len() {
            for y in (x + 1)..idx.len() {
                let (ta, tb) = (&tris[idx[x]], &tris[idx[y]]);
                // Project onto the dominant plane axes.
                let ax = (0..3)
                    .max_by(|&i, &j| ta.n[i].abs().total_cmp(&ta.n[j].abs()))
                    .unwrap_or(2);
                let (u, v) = match ax {
                    0 => (1, 2),
                    1 => (2, 0),
                    _ => (0, 1),
                };
                let pa: Vec<[f64; 2]> = ta.p.iter().map(|q| [q[u], q[v]]).collect();
                let pb: Vec<[f64; 2]> = tb.p.iter().map(|q| [q[u], q[v]]).collect();
                let area = overlap_area(&pa, &pb);
                if area > 1e-6 {
                    let key = (ta.mesh.min(tb.mesh), ta.mesh.max(tb.mesh));
                    *found.entry(key).or_insert(0.0) += area;
                }
            }
        }
    }
    let mut out: Vec<CoplanarOverlap> = found
        .into_iter()
        .filter(|(_, a)| *a >= min_area)
        .map(|((a, b), area)| CoplanarOverlap { a, b, area })
        .collect();
    out.sort_by_key(|x| (x.a, x.b));
    out
}

fn signed_area2(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1])
        .sum::<f64>()
        / 2.0
}

/// Area of intersection of two triangles (convex clipping).
pub(crate) fn overlap_area(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    let ccw = |p: &[[f64; 2]]| {
        let mut v = p.to_vec();
        if signed_area2(&v) < 0.0 {
            v.reverse();
        }
        v
    };
    let mut poly = ccw(a);
    let clip = ccw(b);
    for i in 0..clip.len() {
        let (c0, c1) = (clip[i], clip[(i + 1) % clip.len()]);
        let side =
            |p: [f64; 2]| (c1[0] - c0[0]) * (p[1] - c0[1]) - (c1[1] - c0[1]) * (p[0] - c0[0]);
        let input = std::mem::take(&mut poly);
        for j in 0..input.len() {
            let (p, q) = (input[j], input[(j + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                poly.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                poly.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            }
        }
        if poly.len() < 3 {
            return 0.0;
        }
    }
    signed_area2(&poly).abs()
}
