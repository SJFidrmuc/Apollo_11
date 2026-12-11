//! Pomocné nástroje pro stavbu sítí (mesh) s předpečeným osvětlením.

use macroquad::prelude::*;
use macroquad::models::{Mesh, Vertex};

pub struct MeshBuilder {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u16>,
    pub texture: Option<Texture2D>,
}

/// Jedno bodové světlo pro předpečené osvětlení.
#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec3,
    pub color: Vec3,
    pub range: f32,
}

pub struct Lighting {
    pub ambient: Vec3,
    pub sun_dir: Vec3, // směr ke Slunci
    pub sun_color: Vec3,
    pub lights: Vec<Light>,
}

impl Lighting {
    pub fn shade(&self, p: Vec3, n: Vec3, base: Vec3) -> Vec3 {
        let mut c = self.ambient;
        let sd = n.dot(self.sun_dir).max(0.0);
        c += self.sun_color * sd;
        for l in &self.lights {
            let d = l.pos - p;
            let dist = d.length();
            if dist < l.range {
                let f = (1.0 - dist / l.range).powi(2);
                c += l.color * (n.dot(d / dist.max(1e-4)).max(0.0) * 0.85 + 0.15) * f;
            }
        }
        (base * c).min(Vec3::splat(1.0))
    }
}

impl MeshBuilder {
    pub fn new() -> Self {
        MeshBuilder { verts: Vec::new(), idx: Vec::new(), texture: None }
    }
    pub fn with_texture(t: Texture2D) -> Self {
        MeshBuilder { verts: Vec::new(), idx: Vec::new(), texture: Some(t) }
    }

    fn v(&mut self, p: Vec3, uv: Vec2, c: Vec3) -> u16 {
        self.verts.push(Vertex::new2(p, uv, Color::new(c.x, c.y, c.z, 1.0)));
        (self.verts.len() - 1) as u16
    }

    /// Čtyřúhelník p0..p3 (proti směru hodin při pohledu zepředu), normála se počítá.
    pub fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4], base: Vec3, lt: &Lighting) {
        if self.verts.len() > 65000 {
            return;
        }
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
        let mut ids = [0u16; 4];
        for i in 0..4 {
            ids[i] = self.v(p[i], uv[i], lt.shade(p[i], n, base));
        }
        self.idx.extend_from_slice(&[ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
    }

    pub fn quad_flat(&mut self, p: [Vec3; 4], base: Vec3, lt: &Lighting) {
        self.quad(p, [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)], base, lt);
    }

    /// Trojúhelník.
    pub fn tri(&mut self, p: [Vec3; 3], base: Vec3, lt: &Lighting) {
        if self.verts.len() > 65000 {
            return;
        }
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let mut ids = [0u16; 3];
        for i in 0..3 {
            ids[i] = self.v(p[i], vec2(0.0, 0.0), lt.shade(p[i], n, base));
        }
        self.idx.extend_from_slice(&ids);
    }

    /// Kvádr se středem `c` a půlrozměry `h`, všech 6 stěn (normály ven).
    pub fn cuboid(&mut self, c: Vec3, h: Vec3, base: Vec3, lt: &Lighting) {
        let (x0, x1, y0, y1, z0, z1) = (c.x - h.x, c.x + h.x, c.y - h.y, c.y + h.y, c.z - h.z, c.z + h.z);
        let v = |x, y, z| vec3(x, y, z);
        // +Z
        self.quad_flat([v(x0, y0, z1), v(x1, y0, z1), v(x1, y1, z1), v(x0, y1, z1)], base, lt);
        // -Z
        self.quad_flat([v(x1, y0, z0), v(x0, y0, z0), v(x0, y1, z0), v(x1, y1, z0)], base, lt);
        // +X
        self.quad_flat([v(x1, y0, z1), v(x1, y0, z0), v(x1, y1, z0), v(x1, y1, z1)], base, lt);
        // -X
        self.quad_flat([v(x0, y0, z0), v(x0, y0, z1), v(x0, y1, z1), v(x0, y1, z0)], base, lt);
        // +Y
        self.quad_flat([v(x0, y1, z1), v(x1, y1, z1), v(x1, y1, z0), v(x0, y1, z0)], base, lt);
        // -Y
        self.quad_flat([v(x0, y0, z0), v(x1, y0, z0), v(x1, y0, z1), v(x0, y0, z1)], base, lt);
    }

    /// Válec (osa Y) s `n` stranami, spodní a horní víko volitelně.
    pub fn cylinder_y(&mut self, c: Vec3, r: f32, h: f32, n: usize, base: Vec3, caps: bool, lt: &Lighting) {
        for i in 0..n {
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let (p0, p1) = (vec3(a0.cos() * r, 0.0, a0.sin() * r), vec3(a1.cos() * r, 0.0, a1.sin() * r));
            let lo = c + vec3(0.0, -h * 0.5, 0.0);
            let hi = c + vec3(0.0, h * 0.5, 0.0);
            self.quad_flat([lo + p1, lo + p0, hi + p0, hi + p1], base, lt);
            if caps {
                self.tri([hi, hi + p1, hi + p0], base, lt);
                self.tri([lo, lo + p0, lo + p1], base, lt);
            }
        }
    }

    /// Válec s libovolnou osou (od `a` do `b`).
    pub fn cylinder(&mut self, a: Vec3, b: Vec3, r: f32, n: usize, base: Vec3, lt: &Lighting) {
        let axis = (b - a).normalize_or_zero();
        let up = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(up).normalize();
        let w = axis.cross(u).normalize();
        for i in 0..n {
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let d0 = (u * a0.cos() + w * a0.sin()) * r;
            let d1 = (u * a1.cos() + w * a1.sin()) * r;
            self.quad_flat([a + d0, a + d1, b + d1, b + d0], base, lt);
        }
    }

    pub fn into_mesh(self) -> Mesh {
        Mesh { vertices: self.verts, indices: self.idx, texture: self.texture }
    }
}

/// Pseudonáhodné číslo 0..1 z celočíselného klíče.
pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393) as u32) ^ (y.wrapping_mul(668265263) as u32);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.0
}

/// Hodnotový šum 2D s hladkou interpolací.
pub fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (xf, yf) = (x - xi as f32, y - yi as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(xf), s(yf));
    let a = hash(xi, yi);
    let b = hash(xi + 1, yi);
    let c = hash(xi, yi + 1);
    let d = hash(xi + 1, yi + 1);
    (a + (b - a) * u) * (1.0 - v) + (c + (d - c) * u) * v
}

/// Rozdělí mesh na kusy, které se vejdou do jednoho volání draw_mesh (macroquad).
pub fn chunk(m: Mesh) -> Vec<Mesh> {
    const MAXI: usize = 4998;
    if m.indices.len() <= MAXI && m.vertices.len() <= 9990 {
        return vec![m];
    }
    let mut out = Vec::new();
    let mut map = std::collections::HashMap::<u16, u16>::new();
    let mut cur = Mesh { vertices: vec![], indices: vec![], texture: m.texture.clone() };
    for tri in m.indices.chunks(3) {
        let new_v = tri.iter().filter(|i| !map.contains_key(i)).count();
        if cur.indices.len() + 3 > MAXI || cur.vertices.len() + new_v > 9990 {
            out.push(std::mem::replace(&mut cur, Mesh { vertices: vec![], indices: vec![], texture: m.texture.clone() }));
            map.clear();
        }
        for &i in tri {
            let ni = *map.entry(i).or_insert_with(|| {
                cur.vertices.push(m.vertices[i as usize]);
                (cur.vertices.len() - 1) as u16
            });
            cur.indices.push(ni);
        }
    }
    if !cur.indices.is_empty() {
        out.push(cur);
    }
    out
}

pub fn chunk_all(v: Vec<Mesh>) -> Vec<Mesh> {
    v.into_iter().flat_map(chunk).collect()
}
