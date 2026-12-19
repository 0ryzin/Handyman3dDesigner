//! Binary scene encoding (`H3DS`, version 1), little-endian.
//!
//! ```text
//! "H3DS" u32:version
//! u32:n  material × n   = str:key str:name f32×3:base f32:rough f32:metal
//!                         f32:trans f32:ior u8:has_tex [str:tex] f32:tex_size u8:missing
//! u32:n  mesh × n       = str:id u32:material u32:verts f32×3v:pos f32×3v:normal
//!                         f32×2v:uv u32:count u32×count:indices
//! u32:n  light × n      = u8:tag (0 point: f32×3 pos, f32×3 colour, f32 lumens;
//!                         1 directional: f32×3 dir, f32×3 colour, f32 lux;
//!                         2 hemisphere: f32×3 sky, f32×3 ground, f32 intensity)
//! u32:n  camera × n     = str:name u8:tag (0 persp: f32 fov; 1 ortho: f32 w, f32 h)
//!                         f32×3 position f32×3 target f32×3 up
//! str = u32:byte length + UTF-8
//! ```

use crate::{Camera, Light, MaterialDef, Projection, Scene, SceneMesh};
use std::fmt;

/// File magic.
pub const MAGIC: &[u8; 4] = b"H3DS";
/// Current format version.
pub const FORMAT_VERSION: u32 = 1;

/// Why a scene could not be decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Not an H3DS scene.
    BadMagic,
    /// Newer or unknown version.
    UnsupportedVersion(u32),
    /// Data ended early.
    Truncated,
    /// Data is inconsistent.
    Invalid(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::BadMagic => write!(f, "not a Handyman 3D scene"),
            DecodeError::UnsupportedVersion(v) => {
                write!(f, "scene format version {v} is not supported")
            }
            DecodeError::Truncated => write!(f, "scene data is incomplete"),
            DecodeError::Invalid(s) => write!(f, "scene data is invalid: {s}"),
        }
    }
}

impl std::error::Error for DecodeError {}

struct W(Vec<u8>);

impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn v3(&mut self, v: [f32; 3]) {
        v.iter().for_each(|x| self.f32(*x));
    }
    fn str(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }
}

/// Encodes a scene.
pub fn encode(scene: &Scene) -> Vec<u8> {
    let mut w = W(Vec::new());
    w.0.extend_from_slice(MAGIC);
    w.u32(FORMAT_VERSION);
    w.u32(scene.materials.len() as u32);
    for m in &scene.materials {
        w.str(&m.key);
        w.str(&m.name);
        w.v3(m.base_color);
        w.f32(m.roughness);
        w.f32(m.metalness);
        w.f32(m.transmission);
        w.f32(m.ior);
        match &m.texture {
            Some(t) => {
                w.u8(1);
                w.str(t);
            }
            None => w.u8(0),
        }
        w.f32(m.texture_size_m);
        w.u8(m.missing as u8);
    }
    w.u32(scene.meshes.len() as u32);
    for m in &scene.meshes {
        w.str(&m.id);
        w.u32(m.material);
        w.u32(m.positions.len() as u32);
        m.positions.iter().for_each(|p| w.v3(*p));
        m.normals.iter().for_each(|p| w.v3(*p));
        m.uvs.iter().for_each(|p| {
            w.f32(p[0]);
            w.f32(p[1]);
        });
        w.u32(m.indices.len() as u32);
        m.indices.iter().for_each(|i| w.u32(*i));
    }
    w.u32(scene.lights.len() as u32);
    for l in &scene.lights {
        match l {
            Light::Point {
                position,
                color,
                lumens,
            } => {
                w.u8(0);
                w.v3(*position);
                w.v3(*color);
                w.f32(*lumens);
            }
            Light::Directional {
                direction,
                color,
                lux,
            } => {
                w.u8(1);
                w.v3(*direction);
                w.v3(*color);
                w.f32(*lux);
            }
            Light::Hemisphere {
                sky,
                ground,
                intensity,
            } => {
                w.u8(2);
                w.v3(*sky);
                w.v3(*ground);
                w.f32(*intensity);
            }
        }
    }
    w.u32(scene.cameras.len() as u32);
    for c in &scene.cameras {
        w.str(&c.name);
        match c.projection {
            Projection::Perspective { fov_deg } => {
                w.u8(0);
                w.f32(fov_deg);
            }
            Projection::Orthographic { width, height } => {
                w.u8(1);
                w.f32(width);
                w.f32(height);
            }
        }
        w.v3(c.position);
        w.v3(c.target);
        w.v3(c.up);
    }
    w.0
}

struct R<'a> {
    b: &'a [u8],
    at: usize,
}

impl R<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], DecodeError> {
        let end = self.at.checked_add(n).ok_or(DecodeError::Truncated)?;
        let s = self.b.get(self.at..end).ok_or(DecodeError::Truncated)?;
        self.at = end;
        Ok(s)
    }
    fn remaining(&self) -> usize {
        self.b.len() - self.at
    }
    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, DecodeError> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn f32(&mut self) -> Result<f32, DecodeError> {
        let s = self.take(4)?;
        Ok(f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn v3(&mut self) -> Result<[f32; 3], DecodeError> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }
    fn str(&mut self) -> Result<String, DecodeError> {
        let n = self.u32()? as usize;
        let s = self.take(n)?;
        String::from_utf8(s.to_vec()).map_err(|_| DecodeError::Invalid("text is not UTF-8".into()))
    }
    /// Count of items each at least `min_bytes` long (guards huge allocations).
    fn count(&mut self, min_bytes: usize) -> Result<usize, DecodeError> {
        let n = self.u32()? as usize;
        if n.saturating_mul(min_bytes) > self.remaining() {
            return Err(DecodeError::Truncated);
        }
        Ok(n)
    }
}

/// Decodes and validates a scene.
pub fn decode(bytes: &[u8]) -> Result<Scene, DecodeError> {
    let mut r = R { b: bytes, at: 0 };
    if r.take(4).map_err(|_| DecodeError::BadMagic)? != MAGIC {
        return Err(DecodeError::BadMagic);
    }
    let version = r.u32()?;
    if version != FORMAT_VERSION {
        return Err(DecodeError::UnsupportedVersion(version));
    }
    let mut scene = Scene::default();
    for _ in 0..r.count(8)? {
        let key = r.str()?;
        let name = r.str()?;
        let base_color = r.v3()?;
        let roughness = r.f32()?;
        let metalness = r.f32()?;
        let transmission = r.f32()?;
        let ior = r.f32()?;
        let texture = match r.u8()? {
            0 => None,
            1 => Some(r.str()?),
            t => return Err(DecodeError::Invalid(format!("texture flag {t}"))),
        };
        let texture_size_m = r.f32()?;
        let missing = r.u8()? != 0;
        scene.materials.push(MaterialDef {
            key,
            name,
            base_color,
            roughness,
            metalness,
            transmission,
            ior,
            texture,
            texture_size_m,
            missing,
        });
    }
    for _ in 0..r.count(16)? {
        let id = r.str()?;
        let material = r.u32()?;
        if material as usize >= scene.materials.len() {
            return Err(DecodeError::Invalid(format!(
                "mesh {id} uses missing material {material}"
            )));
        }
        let nv = r.count(32)?;
        let positions = (0..nv).map(|_| r.v3()).collect::<Result<Vec<_>, _>>()?;
        let normals = (0..nv).map(|_| r.v3()).collect::<Result<Vec<_>, _>>()?;
        let uvs = (0..nv)
            .map(|_| Ok([r.f32()?, r.f32()?]))
            .collect::<Result<Vec<_>, _>>()?;
        let ni = r.count(4)?;
        if ni % 3 != 0 {
            return Err(DecodeError::Invalid(format!("mesh {id} index count {ni}")));
        }
        let indices = (0..ni).map(|_| r.u32()).collect::<Result<Vec<_>, _>>()?;
        if indices.iter().any(|i| *i as usize >= nv) {
            return Err(DecodeError::Invalid(format!(
                "mesh {id} index out of range"
            )));
        }
        scene.meshes.push(SceneMesh {
            id,
            material,
            positions,
            normals,
            uvs,
            indices,
        });
    }
    for _ in 0..r.count(1)? {
        let light = match r.u8()? {
            0 => Light::Point {
                position: r.v3()?,
                color: r.v3()?,
                lumens: r.f32()?,
            },
            1 => Light::Directional {
                direction: r.v3()?,
                color: r.v3()?,
                lux: r.f32()?,
            },
            2 => Light::Hemisphere {
                sky: r.v3()?,
                ground: r.v3()?,
                intensity: r.f32()?,
            },
            t => return Err(DecodeError::Invalid(format!("light type {t}"))),
        };
        scene.lights.push(light);
    }
    for _ in 0..r.count(4)? {
        let name = r.str()?;
        let projection = match r.u8()? {
            0 => Projection::Perspective { fov_deg: r.f32()? },
            1 => Projection::Orthographic {
                width: r.f32()?,
                height: r.f32()?,
            },
            t => return Err(DecodeError::Invalid(format!("camera type {t}"))),
        };
        scene.cameras.push(Camera {
            name,
            projection,
            position: r.v3()?,
            target: r.v3()?,
            up: r.v3()?,
        });
    }
    if r.remaining() != 0 {
        return Err(DecodeError::Invalid(
            "unexpected data after the scene".into(),
        ));
    }
    Ok(scene)
}
