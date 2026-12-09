//! The shared **scene description** (ADR-0005): the single source every view
//! renders from — live 3D (three.js), Quick Render (path tracer), Final Render
//! (Cycles) and, later, drawings.
//!
//! * Units are **metres**, **Y up**, right-handed (three.js / glTF convention).
//!   Plan `(x, y, z-up)` in millimetres maps to `(x, z, −y) / 1000`.
//! * Materials are physically based (base colour in linear RGB, roughness,
//!   metalness, transmission, IOR) and keyed by the model's finish keys.
//! * [`encode`] / [`decode`] give a compact, versioned little-endian binary
//!   form (`H3DS`) for passing scenes from the Rust core to the UI and render
//!   workers. The byte layout is documented in the `codec` module.

mod codec;
mod materials;

pub use codec::{decode, encode, DecodeError, FORMAT_VERSION, MAGIC};
pub use materials::{material, srgb_to_linear};

use h3d_geometry::{RoomGeometry, SurfaceId};
use h3d_room_model::Room;

/// A PBR material.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialDef {
    /// Finish key, e.g. `"paint.warm-white"`.
    pub key: String,
    /// User-facing name.
    pub name: String,
    /// Base colour, linear RGB 0–1.
    pub base_color: [f32; 3],
    /// Roughness 0–1.
    pub roughness: f32,
    /// Metalness 0–1.
    pub metalness: f32,
    /// Transmission 0–1 (glass).
    pub transmission: f32,
    /// Index of refraction.
    pub ior: f32,
    /// Texture set key, when licensed textures are installed (none in M1a).
    pub texture: Option<String>,
    /// Real-world size of one texture repeat (metres).
    pub texture_size_m: f32,
    /// True if the key was not found and a fallback is used.
    pub missing: bool,
}

/// A mesh in scene space.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneMesh {
    /// Stable identifier of the surface (e.g. `"wall:7:interior"`), used for
    /// picking and for applying finishes.
    pub id: String,
    /// Index into [`Scene::materials`].
    pub material: u32,
    /// Positions (m).
    pub positions: Vec<[f32; 3]>,
    /// Unit normals.
    pub normals: Vec<[f32; 3]>,
    /// UVs in metres of real surface.
    pub uvs: Vec<[f32; 2]>,
    /// Triangle indices.
    pub indices: Vec<u32>,
}

/// A light.
#[derive(Clone, Debug, PartialEq)]
pub enum Light {
    /// A ceiling light (point source).
    Point {
        /// Position (m).
        position: [f32; 3],
        /// Linear RGB colour.
        color: [f32; 3],
        /// Luminous flux (lumens).
        lumens: f32,
    },
    /// Sunlight.
    Directional {
        /// Direction the light travels (unit vector).
        direction: [f32; 3],
        /// Linear RGB colour.
        color: [f32; 3],
        /// Illuminance (lux).
        lux: f32,
    },
    /// Sky/ground ambient fill.
    Hemisphere {
        /// Sky colour.
        sky: [f32; 3],
        /// Ground colour.
        ground: [f32; 3],
        /// Relative intensity.
        intensity: f32,
    },
}

/// Camera projection.
#[derive(Clone, Debug, PartialEq)]
pub enum Projection {
    /// Perspective with vertical field of view (degrees).
    Perspective {
        /// Vertical field of view.
        fov_deg: f32,
    },
    /// Orthographic with view size (m).
    Orthographic {
        /// View width.
        width: f32,
        /// View height.
        height: f32,
    },
}

/// A named camera preset.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// Name, e.g. `"perspective"`, `"plan"`, `"wall-A"`.
    pub name: String,
    /// Projection.
    pub projection: Projection,
    /// Eye position (m).
    pub position: [f32; 3],
    /// Look-at target (m).
    pub target: [f32; 3],
    /// Up vector.
    pub up: [f32; 3],
}

/// A complete scene.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Scene {
    /// Materials.
    pub materials: Vec<MaterialDef>,
    /// Meshes.
    pub meshes: Vec<SceneMesh>,
    /// Lights.
    pub lights: Vec<Light>,
    /// Camera presets.
    pub cameras: Vec<Camera>,
}

/// Plan millimetres (z up) → scene metres (y up).
pub fn to_scene(p: [f64; 3]) -> [f32; 3] {
    [
        (p[0] / 1000.0) as f32,
        (p[2] / 1000.0) as f32,
        (-p[1] / 1000.0) as f32,
    ]
}

fn dir_to_scene(d: [f64; 3]) -> [f32; 3] {
    [d[0] as f32, d[2] as f32, -d[1] as f32]
}

/// Stable string form of a surface identity.
pub fn surface_key(id: &SurfaceId) -> String {
    match id {
        SurfaceId::WallInterior(w) => format!("wall:{}:interior", w.0),
        SurfaceId::WallExterior(w) => format!("wall:{}:exterior", w.0),
        SurfaceId::WallTop(w) => format!("wall:{}:top", w.0),
        SurfaceId::WallBottom(w) => format!("wall:{}:bottom", w.0),
        SurfaceId::WallStartEnd(w) => format!("wall:{}:start", w.0),
        SurfaceId::WallEndEnd(w) => format!("wall:{}:end", w.0),
        SurfaceId::Reveal(o) => format!("opening:{}:reveal", o.0),
        SurfaceId::Floor(r) => format!("room:{}:floor", r.0),
        SurfaceId::Ceiling(r) => format!("room:{}:ceiling", r.0),
        SurfaceId::OpeningPart(o, p) => format!("opening:{}:part:{p}", o.0),
    }
}

/// Builds the scene for one room.
pub fn build_scene(room: &Room, geom: &RoomGeometry) -> Scene {
    let mut scene = Scene::default();
    let mut index_of = std::collections::HashMap::<String, u32>::new();
    for s in &geom.surfaces {
        if s.mesh.is_empty() {
            continue;
        }
        let material = *index_of.entry(s.material.clone()).or_insert_with(|| {
            scene.materials.push(material(&s.material));
            (scene.materials.len() - 1) as u32
        });
        scene.meshes.push(SceneMesh {
            id: surface_key(&s.id),
            material,
            positions: s.mesh.positions.iter().map(|p| to_scene(*p)).collect(),
            normals: s.mesh.normals.iter().map(|n| dir_to_scene(*n)).collect(),
            uvs: s
                .mesh
                .uvs
                .iter()
                .map(|uv| [uv[0] as f32, uv[1] as f32])
                .collect(),
            indices: s.mesh.indices.clone(),
        });
    }

    let h = room.ceiling_height.mm_f64();
    let pts: Vec<[f64; 2]> = geom.walls.iter().map(|w| w.origin).collect();
    let c = centroid(&pts);
    let (lo, hi) = bounds2(&pts);

    // Lighting: a warm ceiling light, sky fill and, with windows, sunlight.
    scene.lights.push(Light::Point {
        position: to_scene([c[0], c[1], h - 100.0]),
        color: [1.0, 0.85, 0.7],
        lumens: 800.0 + 60.0 * (geom.quantities.floor_area_m2 as f32),
    });
    scene.lights.push(Light::Hemisphere {
        sky: [0.85, 0.9, 1.0],
        ground: [0.45, 0.4, 0.35],
        intensity: 0.35,
    });
    if let Some(win) = room.openings.iter().find(|o| o.kind.is_window()) {
        if let Some(f) = geom.walls.iter().find(|w| w.wall == win.wall) {
            // Into the room through the window, 40° below horizontal.
            let (s, cdown) = (40f64.to_radians().sin(), 40f64.to_radians().cos());
            let d = [-f.w[0] * cdown, -f.w[1] * cdown, -s];
            scene.lights.push(Light::Directional {
                direction: dir_to_scene(d),
                color: [1.0, 0.96, 0.9],
                lux: 20_000.0,
            });
        }
    }

    // Cameras.
    let eye = perspective_eye(&pts, c);
    scene.cameras.push(Camera {
        name: "perspective".into(),
        projection: Projection::Perspective { fov_deg: 60.0 },
        position: to_scene([eye[0], eye[1], 1600.0]),
        target: to_scene([c[0], c[1], 1100.0]),
        up: [0.0, 1.0, 0.0],
    });
    let margin = 600.0;
    scene.cameras.push(Camera {
        name: "plan".into(),
        projection: Projection::Orthographic {
            width: ((hi[0] - lo[0] + 2.0 * margin) / 1000.0) as f32,
            height: ((hi[1] - lo[1] + 2.0 * margin) / 1000.0) as f32,
        },
        position: to_scene([c[0], c[1], h + 5000.0]),
        target: to_scene([c[0], c[1], 0.0]),
        // Plan "up" on screen is +y in plan → −z in scene.
        up: [0.0, 0.0, -1.0],
    });
    for (f, wall_id) in geom.walls.iter().zip(&room.walls) {
        let mid = [
            f.origin[0] + f.u[0] * f.length / 2.0,
            f.origin[1] + f.u[1] * f.length / 2.0,
        ];
        let back = 4000.0;
        let label = geom
            .walls
            .iter()
            .position(|w| w.wall == *wall_id)
            .map(wall_letter)
            .unwrap_or_default();
        scene.cameras.push(Camera {
            name: format!("wall-{label}"),
            projection: Projection::Orthographic {
                width: ((f.length + 2.0 * margin) / 1000.0) as f32,
                height: ((h + 2.0 * margin) / 1000.0) as f32,
            },
            position: to_scene([mid[0] - f.w[0] * back, mid[1] - f.w[1] * back, h / 2.0]),
            target: to_scene([mid[0], mid[1], h / 2.0]),
            up: [0.0, 1.0, 0.0],
        });
    }
    scene
}

fn wall_letter(i: usize) -> String {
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

fn centroid(p: &[[f64; 2]]) -> [f64; 2] {
    let n = p.len();
    let mut a = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for i in 0..n {
        let (x0, y0) = (p[i][0], p[i][1]);
        let (x1, y1) = (p[(i + 1) % n][0], p[(i + 1) % n][1]);
        let cr = x0 * y1 - x1 * y0;
        a += cr;
        cx += (x0 + x1) * cr;
        cy += (y0 + y1) * cr;
    }
    if a.abs() < 1e-9 {
        return p.first().copied().unwrap_or([0.0, 0.0]);
    }
    [cx / (3.0 * a), cy / (3.0 * a)]
}

fn bounds2(p: &[[f64; 2]]) -> ([f64; 2], [f64; 2]) {
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    for q in p {
        for k in 0..2 {
            lo[k] = lo[k].min(q[k]);
            hi[k] = hi[k].max(q[k]);
        }
    }
    (lo, hi)
}

fn inside(p: &[[f64; 2]], q: [f64; 2]) -> bool {
    let n = p.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (a[1] > q[1]) != (b[1] > q[1]) {
            let x = a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if q[0] < x {
                c = !c;
            }
        }
    }
    c
}

/// A standing position near a corner (inside the room), looking across it.
fn perspective_eye(p: &[[f64; 2]], centre: [f64; 2]) -> [f64; 2] {
    // Prefer the corner farthest from the centre (widest view), stepped 400 mm in.
    let mut best: Option<([f64; 2], f64)> = None;
    for q in p {
        let d = [centre[0] - q[0], centre[1] - q[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 1.0 {
            continue;
        }
        let e = [q[0] + d[0] / len * 400.0, q[1] + d[1] / len * 400.0];
        if inside(p, e) && best.is_none_or(|(_, l)| len > l) {
            best = Some((e, len));
        }
    }
    best.map(|(e, _)| e).unwrap_or(centre)
}
