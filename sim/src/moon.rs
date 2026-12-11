//! Měsíční povrch, obloha a hvězdy.

use crate::geom::*;
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

/// Výška terénu v bodě (x, z). V okolí lodi (0,0) je téměř rovina (místo přistání).
pub fn height(x: f32, z: f32) -> f32 {
    let r = (x * x + z * z).sqrt();
    let flat = ((r - 25.0) / 60.0).clamp(0.0, 1.0);
    let flat = flat * flat * (3.0 - 2.0 * flat);
    let mut h = 0.0;
    // zvlnění
    h += (noise(x * 0.012, z * 0.012) - 0.5) * 9.0;
    h += (noise(x * 0.05 + 40.0, z * 0.05) - 0.5) * 1.6;
    h += (noise(x * 0.3, z * 0.3 + 11.0) - 0.5) * 0.12;
    // krátery
    let cell = 70.0;
    let (cx, cz) = ((x / cell).floor() as i32, (z / cell).floor() as i32);
    for dx in -1..=1 {
        for dz in -1..=1 {
            let (gx, gz) = (cx + dx, cz + dz);
            let hv = hash(gx * 3 + 1, gz * 5 + 2);
            if hv < 0.55 {
                continue;
            }
            let px = (gx as f32 + hash(gx, gz + 7)) * cell;
            let pz = (gz as f32 + hash(gx + 13, gz)) * cell;
            let rad = 6.0 + hash(gx + 5, gz + 9) * 22.0;
            let d = ((x - px).powi(2) + (z - pz).powi(2)).sqrt() / rad;
            if d < 1.0 {
                h -= (1.0 - d * d) * rad * 0.16;
            } else if d < 1.35 {
                let t = (d - 1.0) / 0.35;
                h += (1.0 - t) * (1.0 - t) * rad * 0.035;
            }
        }
    }
    h * flat
}

fn normal_at(x: f32, z: f32, e: f32) -> Vec3 {
    let hx = height(x + e, z) - height(x - e, z);
    let hz = height(x, z + e) - height(x, z - e);
    vec3(-hx, 2.0 * e, -hz).normalize()
}

pub fn sun_dir() -> Vec3 {
    vec3(0.62, 0.32, -0.45).normalize()
}

/// Síť terénu: čtverec o hraně `size` metrů se středem v počátku, `n` × `n` buněk.
/// Vnitřní čtverec `hole` (půl-hrany v metrech) se vynechá, pokud je > 0.
pub fn terrain(size: f32, n: usize, hole: f32, lt: &Lighting) -> Vec<Mesh> {
    let step = size / n as f32;
    let half = size * 0.5;
    let mut meshes = Vec::new();
    // dlaždice po 100×100 buňkách (< 65 536 vrcholů)
    let tile = 100usize;
    let mut ty = 0;
    while ty < n {
        let mut tx = 0;
        while tx < n {
            let tw = tile.min(n - tx);
            let th = tile.min(n - ty);
            let mut mb = MeshBuilder::new();
            let mut idx_of = vec![0u16; (tw + 1) * (th + 1)];
            for j in 0..=th {
                for i in 0..=tw {
                    let x = -half + (tx + i) as f32 * step;
                    let z = -half + (ty + j) as f32 * step;
                    let h = height(x, z);
                    let nrm = normal_at(x, z, step.max(0.5));
                    let g = 0.50 + (noise(x * 0.8, z * 0.8) - 0.5) * 0.22 + (noise(x * 0.07, z * 0.07) - 0.5) * 0.18;
                    let p = vec3(x, h, z);
                    let c = lt.shade(p, nrm, vec3(g, g * 0.97, g * 0.93));
                    mb.verts.push(Vertex::new2(p, vec2(0.0, 0.0), Color::new(c.x, c.y, c.z, 1.0)));
                    idx_of[j * (tw + 1) + i] = (mb.verts.len() - 1) as u16;
                }
            }
            for j in 0..th {
                for i in 0..tw {
                    let x = -half + (tx + i) as f32 * step + step * 0.5;
                    let z = -half + (ty + j) as f32 * step + step * 0.5;
                    if hole > 0.0 && x.abs() < hole && z.abs() < hole {
                        continue;
                    }
                    let a = idx_of[j * (tw + 1) + i];
                    let b = idx_of[j * (tw + 1) + i + 1];
                    let c = idx_of[(j + 1) * (tw + 1) + i + 1];
                    let d = idx_of[(j + 1) * (tw + 1) + i];
                    mb.idx.extend_from_slice(&[a, d, c, a, c, b]);
                }
            }
            meshes.push(mb.into_mesh());
            tx += tile;
        }
        ty += tile;
    }
    meshes
}

/// Hvězdná obloha jako malé trojúhelníky na velké kouli.
pub fn stars(count: usize) -> Mesh {
    let mut verts = Vec::new();
    let mut idx = Vec::new();
    let r = 6000.0;
    for i in 0..count {
        let u = hash(i as i32, 1) * 2.0 - 1.0;
        let a = hash(i as i32, 2) * std::f32::consts::TAU;
        let s = (1.0 - u * u).sqrt();
        let dir = vec3(s * a.cos(), u.abs() * 0.98 + 0.02, s * a.sin());
        let dir = dir.normalize();
        let p = dir * r;
        let t1 = dir.cross(Vec3::Y).normalize_or_zero();
        let t2 = dir.cross(t1);
        let size = 3.0 + hash(i as i32, 3) * 9.0;
        let br = 0.45 + hash(i as i32, 4) * 0.55;
        let tint = vec3(br, br, br * (0.9 + hash(i as i32, 5) * 0.2));
        let c = Color::new(tint.x, tint.y, tint.z.min(1.0), 1.0);
        let base = verts.len() as u16;
        for q in [p + t1 * size, p - t1 * size * 0.5 + t2 * size, p - t1 * size * 0.5 - t2 * size] {
            verts.push(Vertex::new2(q, vec2(0.0, 0.0), c));
        }
        idx.extend_from_slice(&[base, base + 1, base + 2]);
    }
    Mesh { vertices: verts, indices: idx, texture: None }
}

/// Textura Země (jednoduchá procedurální: oceán, kontinenty, mraky).
pub fn earth_texture() -> Texture2D {
    let (w, h) = (256u16, 128u16);
    let mut img = Image::gen_image_color(w, h, BLACK);
    for y in 0..h as u32 {
        for x in 0..w as u32 {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let land = noise(u * 7.0, v * 5.0) * 0.6 + noise(u * 18.0, v * 11.0) * 0.4;
            let cloud = noise(u * 22.0 + 5.0, v * 14.0) * 0.6 + noise(u * 50.0, v * 30.0) * 0.4;
            let polar = ((v - 0.5).abs() * 2.0).powi(5);
            let mut c = if land > 0.55 {
                vec3(0.30 + land * 0.15, 0.42 + land * 0.12, 0.18)
            } else {
                vec3(0.05, 0.18, 0.45 + land * 0.2)
            };
            let cl = ((cloud - 0.48) * 3.2).clamp(0.0, 0.85);
            c = c * (1.0 - cl) + vec3(0.95, 0.95, 0.97) * cl;
            c = c * (1.0 - polar) + vec3(0.95, 0.97, 1.0) * polar;
            img.set_pixel(x, y, Color::new(c.x, c.y, c.z, 1.0));
        }
    }
    Texture2D::from_image(&img)
}
