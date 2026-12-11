//! Lunární modul: kabina (interiér), vnější plášť, sestupový stupeň a nohy.

use crate::geom::*;
use macroquad::models::Mesh;
use macroquad::prelude::*;
use panel::lm_panels::{self, PanelKind};

/// Výška podlahy kabiny nad povrchem (m).
pub const FLOOR: f32 = 2.65;
pub const CEIL: f32 = FLOOR + 2.0;
pub const EYE: f32 = 1.62;

// vnitřní rozměry kabiny
pub const X_IN: f32 = 0.95;
pub const Z_FRONT: f32 = -0.75;
pub const Z_BACK: f32 = 0.95;

// otvory v přední stěně
pub const WIN_X0: f32 = 0.40;
pub const WIN_X1: f32 = 0.90;
pub const WIN_Y0: f32 = FLOOR + 0.95;
pub const WIN_Y1: f32 = FLOOR + 1.78;
pub const HATCH_X: f32 = 0.30;
pub const HATCH_Y: f32 = FLOOR + 0.85;

/// Poloha čtyřúhelníku s DSKY: levý dolní roh, šířka, výška.
pub const DSKY_W: f32 = 0.32;
pub const DSKY_H: f32 = DSKY_W * panel::DESIGN_H / panel::DESIGN_W;
pub const DSKY_X0: f32 = -DSKY_W * 0.5;
pub const DSKY_Y0: f32 = FLOOR + 0.98;
pub const DSKY_Z: f32 = Z_FRONT + 0.006;

pub struct Lm {
    pub interior: Vec<Mesh>,
    pub textured: Vec<Mesh>,
    pub dsky_mesh: Mesh,
    pub hatch_door: Mesh,
    pub exterior: Vec<Mesh>,
}

fn rgba_texture(pm: &tiny_skia::Pixmap) -> Texture2D {
    let img = Image { bytes: pm.data().to_vec(), width: pm.width() as u16, height: pm.height() as u16 };
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

pub fn dsky_image(pm: &tiny_skia::Pixmap) -> Image {
    Image { bytes: pm.data().to_vec(), width: pm.width() as u16, height: pm.height() as u16 }
}

fn panel_quad(mb: &mut MeshBuilder, p: [Vec3; 4], lt: &Lighting) {
    // textura: levý horní roh = (0,0)
    let uv = [vec2(0.0, 1.0), vec2(1.0, 1.0), vec2(1.0, 0.0), vec2(0.0, 0.0)];
    mb.quad(p, uv, vec3(1.0, 1.0, 1.0), lt);
}

pub fn lighting_inside() -> Lighting {
    Lighting {
        ambient: vec3(0.42, 0.43, 0.42),
        sun_dir: vec3(0.0, 1.0, 0.0),
        sun_color: Vec3::ZERO,
        lights: vec![
            Light { pos: vec3(-0.45, CEIL - 0.1, -0.35), color: vec3(0.55, 0.52, 0.45), range: 3.2 },
            Light { pos: vec3(0.45, CEIL - 0.1, -0.35), color: vec3(0.55, 0.52, 0.45), range: 3.2 },
            Light { pos: vec3(0.0, CEIL - 0.1, 0.5), color: vec3(0.35, 0.33, 0.30), range: 3.0 },
        ],
    }
}

pub fn lighting_outside() -> Lighting {
    Lighting {
        ambient: vec3(0.11, 0.11, 0.12),
        sun_dir: crate::moon::sun_dir(),
        sun_color: vec3(1.05, 1.0, 0.94),
        lights: vec![],
    }
}

/// Stěna s otvory: rozloží přední stěnu na obdélníky.
fn front_wall(mb: &mut MeshBuilder, z: f32, x_half: f32, y0: f32, y1: f32, base: Vec3, lt: &Lighting, flip: bool) {
    let mut rects: Vec<(f32, f32, f32, f32)> = Vec::new(); // x0,x1,y0,y1
    let (wy0, wy1) = (WIN_Y0, WIN_Y1);
    // spodní pás pod okny (s otvorem poklopu)
    rects.push((-x_half, -HATCH_X, y0, wy0));
    rects.push((HATCH_X, x_half, y0, wy0));
    rects.push((-HATCH_X, HATCH_X, HATCH_Y, wy0));
    // pás oken
    rects.push((-x_half, -WIN_X1, wy0, wy1));
    rects.push((-WIN_X0, WIN_X0, wy0, wy1));
    rects.push((WIN_X1, x_half, wy0, wy1));
    // horní pás
    rects.push((-x_half, x_half, wy1, y1));
    for (xa, xb, ya, yb) in rects {
        let p = if flip {
            [vec3(xb, ya, z), vec3(xa, ya, z), vec3(xa, yb, z), vec3(xb, yb, z)]
        } else {
            [vec3(xa, ya, z), vec3(xb, ya, z), vec3(xb, yb, z), vec3(xa, yb, z)]
        };
        mb.quad_flat(p, base, lt);
    }
}

pub fn build() -> Lm {
    let lin = lighting_inside();
    let lout = lighting_outside();
    let wall = vec3(0.62, 0.64, 0.62);
    let dark = vec3(0.16, 0.17, 0.18);

    // ------------------------------------------------------------ interiér
    let mut mb = MeshBuilder::new();
    // podlaha a strop
    mb.quad_flat(
        [vec3(-X_IN, FLOOR, Z_BACK), vec3(X_IN, FLOOR, Z_BACK), vec3(X_IN, FLOOR, Z_FRONT), vec3(-X_IN, FLOOR, Z_FRONT)],
        vec3(0.30, 0.31, 0.31),
        &lin,
    );
    mb.quad_flat(
        [vec3(-X_IN, CEIL, Z_FRONT), vec3(X_IN, CEIL, Z_FRONT), vec3(X_IN, CEIL, Z_BACK), vec3(-X_IN, CEIL, Z_BACK)],
        vec3(0.70, 0.71, 0.69),
        &lin,
    );
    // zadní a boční stěny
    mb.quad_flat(
        [vec3(X_IN, FLOOR, Z_BACK), vec3(-X_IN, FLOOR, Z_BACK), vec3(-X_IN, CEIL, Z_BACK), vec3(X_IN, CEIL, Z_BACK)],
        wall,
        &lin,
    );
    mb.quad_flat(
        [vec3(-X_IN, FLOOR, Z_BACK), vec3(-X_IN, FLOOR, Z_FRONT), vec3(-X_IN, CEIL, Z_FRONT), vec3(-X_IN, CEIL, Z_BACK)],
        wall,
        &lin,
    );
    mb.quad_flat(
        [vec3(X_IN, FLOOR, Z_FRONT), vec3(X_IN, FLOOR, Z_BACK), vec3(X_IN, CEIL, Z_BACK), vec3(X_IN, CEIL, Z_FRONT)],
        wall,
        &lin,
    );
    // přední stěna s otvory – vnitřní strana
    front_wall(&mut mb, Z_FRONT, X_IN, FLOOR, CEIL, wall, &lin, false);
    // ostění oken a poklopu (hloubka stěny 0.13 m)
    let d = 0.13;
    let zf = Z_FRONT;
    for s in [-1.0f32, 1.0] {
        let (xa, xb) = (WIN_X0 * s, WIN_X1 * s);
        let (xl, xr) = if s < 0.0 { (xb, xa) } else { (xa, xb) };
        mb.quad_flat([vec3(xl, WIN_Y0, zf), vec3(xr, WIN_Y0, zf), vec3(xr, WIN_Y0, zf - d), vec3(xl, WIN_Y0, zf - d)], dark, &lin);
        mb.quad_flat([vec3(xl, WIN_Y1, zf - d), vec3(xr, WIN_Y1, zf - d), vec3(xr, WIN_Y1, zf), vec3(xl, WIN_Y1, zf)], dark, &lin);
        mb.quad_flat([vec3(xl, WIN_Y0, zf - d), vec3(xl, WIN_Y0, zf), vec3(xl, WIN_Y1, zf), vec3(xl, WIN_Y1, zf - d)], dark, &lin);
        mb.quad_flat([vec3(xr, WIN_Y0, zf), vec3(xr, WIN_Y0, zf - d), vec3(xr, WIN_Y1, zf - d), vec3(xr, WIN_Y1, zf)], dark, &lin);
    }
    mb.quad_flat([vec3(-HATCH_X, HATCH_Y, zf), vec3(HATCH_X, HATCH_Y, zf), vec3(HATCH_X, HATCH_Y, zf - d), vec3(-HATCH_X, HATCH_Y, zf - d)], dark, &lin);
    mb.quad_flat([vec3(-HATCH_X, FLOOR, zf - d), vec3(-HATCH_X, FLOOR, zf), vec3(-HATCH_X, HATCH_Y, zf), vec3(-HATCH_X, HATCH_Y, zf - d)], dark, &lin);
    mb.quad_flat([vec3(HATCH_X, FLOOR, zf), vec3(HATCH_X, FLOOR, zf - d), vec3(HATCH_X, HATCH_Y, zf - d), vec3(HATCH_X, HATCH_Y, zf)], dark, &lin);
    // rámy oken (tmavé pruhy po obvodu)
    for s in [-1.0f32, 1.0] {
        let (xa, xb) = (WIN_X0 * s, WIN_X1 * s);
        let (xl, xr) = if s < 0.0 { (xb, xa) } else { (xa, xb) };
        let t = 0.025;
        mb.quad_flat([vec3(xl - t, WIN_Y0 - t, zf + 0.002), vec3(xr + t, WIN_Y0 - t, zf + 0.002), vec3(xr + t, WIN_Y0, zf + 0.002), vec3(xl - t, WIN_Y0, zf + 0.002)], dark, &lin);
        mb.quad_flat([vec3(xl - t, WIN_Y1, zf + 0.002), vec3(xr + t, WIN_Y1, zf + 0.002), vec3(xr + t, WIN_Y1 + t, zf + 0.002), vec3(xl - t, WIN_Y1 + t, zf + 0.002)], dark, &lin);
        mb.quad_flat([vec3(xl - t, WIN_Y0, zf + 0.002), vec3(xl, WIN_Y0, zf + 0.002), vec3(xl, WIN_Y1, zf + 0.002), vec3(xl - t, WIN_Y1, zf + 0.002)], dark, &lin);
        mb.quad_flat([vec3(xr, WIN_Y0, zf + 0.002), vec3(xr + t, WIN_Y0, zf + 0.002), vec3(xr + t, WIN_Y1, zf + 0.002), vec3(xr, WIN_Y1, zf + 0.002)], dark, &lin);
    }
    // středový kryt motoru vzadu (kvádr) a poličky
    mb.cuboid(vec3(0.0, FLOOR + 0.35, 0.55), vec3(0.32, 0.35, 0.28), vec3(0.34, 0.35, 0.34), &lin);
    // pásky jističů po stranách vzadu
    mb.cuboid(vec3(-0.80, FLOOR + 1.0, 0.7), vec3(0.12, 0.5, 0.2), vec3(0.28, 0.29, 0.30), &lin);
    mb.cuboid(vec3(0.80, FLOOR + 1.0, 0.7), vec3(0.12, 0.5, 0.2), vec3(0.28, 0.29, 0.30), &lin);
    // lampy na stropě
    for x in [-0.45f32, 0.45] {
        mb.cuboid(vec3(x, CEIL - 0.03, -0.35), vec3(0.12, 0.02, 0.05), vec3(1.0, 0.98, 0.9), &Lighting { ambient: Vec3::splat(1.0), sun_dir: Vec3::Y, sun_color: Vec3::ZERO, lights: vec![] });
    }
    // „madla“ a rukojeti u poklopu
    mb.cuboid(vec3(-HATCH_X - 0.08, FLOOR + 0.55, Z_FRONT + 0.03), vec3(0.015, 0.25, 0.03), vec3(0.8, 0.8, 0.82), &lin);
    mb.cuboid(vec3(HATCH_X + 0.08, FLOOR + 0.55, Z_FRONT + 0.03), vec3(0.015, 0.25, 0.03), vec3(0.8, 0.8, 0.82), &lin);
    let mut interior = vec![mb.into_mesh()];

    // ------------------------------------------------------- panely (textury)
    let mut textured = Vec::new();
    let mut add_panel = |kind: PanelKind, w: u32, h: u32, p: [Vec3; 4]| {
        let pm = lm_panels::render(kind, w, h);
        let tex = rgba_texture(&pm);
        let mut m = MeshBuilder::with_texture(tex);
        panel_quad(&mut m, p, &lin);
        textured.push(m.into_mesh());
    };
    let zp = Z_FRONT + 0.004;
    add_panel(
        PanelKind::Left,
        1000,
        750,
        [vec3(-0.93, FLOOR + 0.25, zp), vec3(-0.33, FLOOR + 0.25, zp), vec3(-0.33, FLOOR + 0.25 + 0.45, zp), vec3(-0.93, FLOOR + 0.25 + 0.45, zp)],
    );
    add_panel(
        PanelKind::Right,
        1000,
        750,
        [vec3(0.33, FLOOR + 0.25, zp), vec3(0.93, FLOOR + 0.25, zp), vec3(0.93, FLOOR + 0.25 + 0.45, zp), vec3(0.33, FLOOR + 0.25 + 0.45, zp)],
    );
    add_panel(
        PanelKind::CenterTop,
        1000,
        500,
        [vec3(-0.34, FLOOR + 1.42, zp), vec3(0.34, FLOOR + 1.42, zp), vec3(0.34, FLOOR + 1.42 + 0.34, zp), vec3(-0.34, FLOOR + 1.42 + 0.34, zp)],
    );
    // boční panely na stěnách
    add_panel(
        PanelKind::Side,
        1000,
        780,
        [vec3(-X_IN + 0.004, FLOOR + 0.55, 0.45), vec3(-X_IN + 0.004, FLOOR + 0.55, -0.45), vec3(-X_IN + 0.004, FLOOR + 1.25, -0.45), vec3(-X_IN + 0.004, FLOOR + 1.25, 0.45)],
    );
    add_panel(
        PanelKind::Side,
        1000,
        780,
        [vec3(X_IN - 0.004, FLOOR + 0.55, -0.45), vec3(X_IN - 0.004, FLOOR + 0.55, 0.45), vec3(X_IN - 0.004, FLOOR + 1.25, 0.45), vec3(X_IN - 0.004, FLOOR + 1.25, -0.45)],
    );

    // DSKY (textura se obnovuje za běhu)
    let first = panel::render(
        &panel::PanelState { dsky: &agc::Dsky::default(), restart: false, standby: false, pressed: None, time: 0.0, light_test: false },
        512,
    );
    let dsky_tex = rgba_texture(&first);
    let mut dm = MeshBuilder::with_texture(dsky_tex);
    let (x0, y0, x1, y1) = (DSKY_X0, DSKY_Y0, DSKY_X0 + DSKY_W, DSKY_Y0 + DSKY_H);
    // rámeček kolem DSKY
    interior.push({
        let mut f = MeshBuilder::new();
        f.cuboid(vec3(0.0, (y0 + y1) * 0.5, Z_FRONT + 0.003), vec3(DSKY_W * 0.5 + 0.02, DSKY_H * 0.5 + 0.02, 0.003), vec3(0.12, 0.12, 0.13), &lin);
        f.into_mesh()
    });
    panel_quad(&mut dm, [vec3(x0, y0, DSKY_Z), vec3(x1, y0, DSKY_Z), vec3(x1, y1, DSKY_Z), vec3(x0, y1, DSKY_Z)], &lin);
    // aby se barvy DSKY nezatemnily, použijeme plné osvětlení
    for v in dm.verts.iter_mut() {
        v.color = [255, 255, 255, 255];
    }
    let dsky_mesh = dm.into_mesh();

    // dveře poklopu (zavřený stav)
    let mut hd = MeshBuilder::new();
    hd.quad_flat(
        [vec3(-HATCH_X, FLOOR, Z_FRONT + 0.012), vec3(HATCH_X, FLOOR, Z_FRONT + 0.012), vec3(HATCH_X, HATCH_Y, Z_FRONT + 0.012), vec3(-HATCH_X, HATCH_Y, Z_FRONT + 0.012)],
        vec3(0.50, 0.52, 0.52),
        &lin,
    );
    hd.cuboid(vec3(0.0, FLOOR + 0.45, Z_FRONT + 0.04), vec3(0.14, 0.03, 0.03), vec3(0.85, 0.85, 0.87), &lin);
    hd.cuboid(vec3(0.0, FLOOR + 0.45, Z_FRONT + 0.04), vec3(0.03, 0.14, 0.03), vec3(0.85, 0.85, 0.87), &lin);
    let hatch_door = hd.into_mesh();

    // ------------------------------------------------------------- exteriér
    let mut ex = MeshBuilder::new();
    let skin = vec3(0.74, 0.74, 0.72);
    let d = 0.13;
    let xo = X_IN + d;
    let zb = Z_BACK + d;
    let zfo = Z_FRONT - d;
    // přední plášť s otvory (pohled zvenčí)
    front_wall(&mut ex, zfo, xo, FLOOR - d, CEIL + d, skin, &lout, true);
    // zadní, boční, horní plášť
    ex.quad_flat([vec3(xo, FLOOR - d, zb), vec3(-xo, FLOOR - d, zb), vec3(-xo, CEIL + d, zb), vec3(xo, CEIL + d, zb)], skin, &lout);
    // pohled zvenčí: normály ven (obrácené pořadí než interiér)
    ex.quad_flat([vec3(-xo, FLOOR - d, zfo), vec3(-xo, FLOOR - d, zb), vec3(-xo, CEIL + d, zb), vec3(-xo, CEIL + d, zfo)], skin, &lout);
    ex.quad_flat([vec3(xo, FLOOR - d, zb), vec3(xo, FLOOR - d, zfo), vec3(xo, CEIL + d, zfo), vec3(xo, CEIL + d, zb)], skin, &lout);
    ex.quad_flat([vec3(-xo, CEIL + d, zfo), vec3(xo, CEIL + d, zfo), vec3(xo, CEIL + d, zb), vec3(-xo, CEIL + d, zb)], skin, &lout);
    // okenní ostění v plášti (viditelné zvenčí)
    // sestupový stupeň: osmiboký hranol ve zlaté fólii
    let gold = vec3(0.78, 0.58, 0.20);
    let dcy = FLOOR - d - 0.95;
    ex.cylinder_y(vec3(0.0, dcy, 0.0), 2.25, 1.9, 8, gold, true, &lout);
    // motor sestupu
    ex.cylinder_y(vec3(0.0, dcy - 1.25, 0.0), 0.55, 0.7, 12, vec3(0.25, 0.25, 0.27), true, &lout);
    // nohy se stupačkami
    let metal = vec3(0.70, 0.70, 0.68);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2;
        let dir = vec3(a.sin(), 0.0, -a.cos()); // k=0: směrem dopředu (-Z)
        let top = dir * 2.25 + vec3(0.0, dcy + 0.4, 0.0);
        let pad = dir * 4.3 + vec3(0.0, 0.12, 0.0);
        ex.cylinder(top, pad, 0.07, 6, metal, &lout);
        let top2 = dir * 2.25 + vec3(0.0, dcy - 0.7, 0.0);
        ex.cylinder(top2, pad, 0.045, 6, metal, &lout);
        ex.cylinder_y(pad - vec3(0.0, 0.07, 0.0), 0.46, 0.1, 14, vec3(0.65, 0.65, 0.63), true, &lout);
        // zlatý kryt nohy
        ex.cylinder(dir * 2.25 + vec3(0.0, dcy + 0.4, 0.0), dir * 3.2 + vec3(0.0, 1.0, 0.0), 0.10, 6, gold, &lout);
    }
    // žebřík na přední noze
    let a = vec3(0.0, FLOOR - 0.05, Z_FRONT - 1.2);
    let b = vec3(0.0, 0.2, -4.1);
    for sx in [-0.2f32, 0.2] {
        ex.cylinder(a + vec3(sx, 0.0, 0.0), b + vec3(sx, 0.0, 0.0), 0.022, 5, vec3(0.8, 0.8, 0.8), &lout);
    }
    for i in 0..=9 {
        let t = i as f32 / 9.0;
        let p = a + (b - a) * t;
        ex.cylinder(p + vec3(-0.2, 0.0, 0.0), p + vec3(0.2, 0.0, 0.0), 0.018, 5, vec3(0.85, 0.85, 0.85), &lout);
    }
    // verandička (porch) před poklopem
    ex.quad_flat([vec3(-0.48, FLOOR - 0.02, Z_FRONT - 1.2), vec3(0.48, FLOOR - 0.02, Z_FRONT - 1.2), vec3(0.48, FLOOR - 0.02, zfo), vec3(-0.48, FLOOR - 0.02, zfo)], vec3(0.55, 0.55, 0.55), &lout);
    ex.cuboid(vec3(-0.5, FLOOR + 0.3, Z_FRONT - 0.65), vec3(0.015, 0.3, 0.55), vec3(0.8, 0.8, 0.8), &lout);
    ex.cuboid(vec3(0.5, FLOOR + 0.3, Z_FRONT - 0.65), vec3(0.015, 0.3, 0.55), vec3(0.8, 0.8, 0.8), &lout);
    // tryska RCS ve čtveřicích
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            ex.cuboid(vec3(sx * 1.16, FLOOR + 0.9, sz * 0.7), vec3(0.18, 0.18, 0.14), vec3(0.3, 0.3, 0.32), &lout);
            ex.cuboid(vec3(sx * 1.3, FLOOR + 0.9, sz * 0.7), vec3(0.08, 0.05, 0.05), vec3(0.12, 0.12, 0.12), &lout);
        }
    }
    // dokovací tunel nahoře a anténa
    ex.cylinder_y(vec3(0.0, CEIL + d + 0.18, 0.1), 0.5, 0.36, 14, vec3(0.7, 0.7, 0.68), true, &lout);
    ex.cylinder(vec3(0.8, CEIL + d, 0.5), vec3(0.8, CEIL + d + 0.7, 0.5), 0.03, 6, metal, &lout);
    ex.cylinder_y(vec3(0.8, CEIL + d + 0.75, 0.5), 0.28, 0.04, 16, vec3(0.9, 0.9, 0.9), true, &lout);
    // americká vlajka u LM přidává hlavní program (viz main)
    let exterior = split_mesh(ex);

    Lm { interior: std::mem::take(&mut interior), textured, dsky_mesh, hatch_door, exterior }
}

fn split_mesh(mb: MeshBuilder) -> Vec<Mesh> {
    vec![mb.into_mesh()]
}
