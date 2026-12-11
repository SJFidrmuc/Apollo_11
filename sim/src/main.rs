//! Apollo 11 – kabina lunárního modulu s funkčním DSKY a řídicím počítačem.

mod geom;
mod lm;
mod moon;

use agc::{Agc, Dsky, MCT_PER_SECOND};
use macroquad::prelude::*;
use panel::{Key, PanelState};

const ROM: &[u8] = include_bytes!("../../rom/Luminary099.bin");
const FONT: &[u8] = include_bytes!("../../panel/assets/LiberationSans-Bold.ttf");

#[derive(PartialEq, Clone, Copy)]
enum Where {
    Cabin,
    Surface,
}

struct Player {
    pos: Vec3, // poloha očí
    yaw: f32,
    pitch: f32,
    vy: f32,
    place: Where,
}

impl Player {
    fn forward(&self) -> Vec3 {
        vec3(self.yaw.cos() * self.pitch.cos(), self.pitch.sin(), self.yaw.sin() * self.pitch.cos())
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "Apollo 11 – kabina LM".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

/// Klávesy PC -> klávesy DSKY.
fn keyboard_dsky() -> Option<Key> {
    let digits = [
        (KeyCode::Key0, 0), (KeyCode::Key1, 1), (KeyCode::Key2, 2), (KeyCode::Key3, 3), (KeyCode::Key4, 4),
        (KeyCode::Key5, 5), (KeyCode::Key6, 6), (KeyCode::Key7, 7), (KeyCode::Key8, 8), (KeyCode::Key9, 9),
        (KeyCode::Kp0, 0), (KeyCode::Kp1, 1), (KeyCode::Kp2, 2), (KeyCode::Kp3, 3), (KeyCode::Kp4, 4),
        (KeyCode::Kp5, 5), (KeyCode::Kp6, 6), (KeyCode::Kp7, 7), (KeyCode::Kp8, 8), (KeyCode::Kp9, 9),
    ];
    for (k, d) in digits {
        if is_key_pressed(k) {
            return Some(Key::Digit(d));
        }
    }
    let others = [
        (KeyCode::V, Key::Verb), (KeyCode::N, Key::Noun), (KeyCode::Enter, Key::Entr), (KeyCode::KpEnter, Key::Entr),
        (KeyCode::KpAdd, Key::Plus), (KeyCode::Equal, Key::Plus), (KeyCode::KpSubtract, Key::Minus), (KeyCode::Minus, Key::Minus),
        (KeyCode::C, Key::Clr), (KeyCode::K, Key::KeyRel), (KeyCode::R, Key::Rset), (KeyCode::P, Key::Pro),
    ];
    for (k, key) in others {
        if is_key_pressed(k) {
            return Some(key);
        }
    }
    None
}

/// Průsečík paprsku s plochou DSKY -> klávesa.
fn dsky_pick(origin: Vec3, dir: Vec3) -> Option<Key> {
    if dir.z.abs() < 1e-4 {
        return None;
    }
    let t = (lm::DSKY_Z - origin.z) / dir.z;
    if t <= 0.0 || t > 1.4 {
        return None;
    }
    let p = origin + dir * t;
    let u = (p.x - lm::DSKY_X0) / lm::DSKY_W;
    let v = 1.0 - (p.y - lm::DSKY_Y0) / lm::DSKY_H;
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return None;
    }
    panel::hit_test(u * panel::DESIGN_W, v * panel::DESIGN_H)
}

#[macroquad::main(conf)]
async fn main() {
    let font = load_ttf_font_from_bytes(FONT).ok();

    // ----------------------------------------------------------- svět
    let lout = lm::lighting_outside();
    let near = geom::chunk_all(moon::terrain(300.0, 200, 0.0, &lout));
    let far = geom::chunk_all(moon::terrain(7000.0, 100, 160.0, &lout));
    let stars = geom::chunk(moon::stars(2600));
    let earth_tex = moon::earth_texture();
    let mut lmodel = lm::build();
    lmodel.interior = geom::chunk_all(std::mem::take(&mut lmodel.interior));
    lmodel.exterior = geom::chunk_all(std::mem::take(&mut lmodel.exterior));
    let sun = moon::sun_dir();

    // ------------------------------------------------------- počítač
    let mut agc = Agc::new(ROM);
    let mut dsky = Dsky::default();
    let mut pressed: Option<(Key, f64)> = None;
    let mut pro_until = 0.0f64;
    let dsky_tex = lmodel.dsky_mesh.texture.clone().unwrap();
    let mut last_panel = -1.0f64;
    let mut sim_time = 0.0f64;

    // ----------------------------------------------------------- hráč
    let mut pl = Player {
        pos: vec3(0.0, lm::FLOOR + lm::EYE, 0.1),
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: -0.12,
        vy: 0.0,
        place: Where::Cabin,
    };
    let mut hatch_open = false;
    let mut grabbed = true;
    set_cursor_grab(true);
    show_mouse(false);
    let shot = std::env::var("APOLLO_SHOT").ok();
    let mut frame_no = 0u32;
    if let Some(s) = &shot {
        // volitelné nastavení pohledu pro snímky: "x,y,z,yaw,pitch[,hatch]"
        let v: Vec<f32> = s.split(',').skip(1).filter_map(|t| t.parse().ok()).collect();
        if v.len() >= 5 {
            pl.pos = vec3(v[0], v[1], v[2]);
            pl.yaw = v[3].to_radians();
            pl.pitch = v[4].to_radians();
            if v.len() > 5 && v[5] > 0.5 {
                hatch_open = true;
            }
            if pl.pos.y < lm::FLOOR - 0.5 {
                pl.place = Where::Surface;
            }
        }
    }
    let shot_path = shot.as_ref().map(|s| s.split(',').next().unwrap_or("/tmp/shot.png").to_string());

    loop {
        let dt = get_frame_time().min(0.1) as f64;
        sim_time += dt;

        // --------------------------------------------- řídicí počítač v reálném čase
        let steps = (dt * MCT_PER_SECOND) as u64;
        for _ in 0..steps {
            agc.step();
            while let Some(o) = agc.outputs.pop_front() {
                dsky.feed(o);
            }
        }
        if let Some((_, t)) = pressed {
            if sim_time > t {
                pressed = None;
            }
        }
        if pro_until > 0.0 && sim_time > pro_until {
            agc.set_pro(false);
            pro_until = 0.0;
        }

        // ------------------------------------------------------- vstup
        if is_key_pressed(KeyCode::Escape) {
            grabbed = !grabbed;
            set_cursor_grab(grabbed);
            show_mouse(!grabbed);
        }
        if !grabbed && is_mouse_button_pressed(MouseButton::Left) {
            grabbed = true;
            set_cursor_grab(true);
            show_mouse(false);
        }
        let mut key_event = keyboard_dsky();
        if grabbed {
            let md = mouse_delta_position();
            pl.yaw -= md.x * 1.6;
            pl.pitch = (pl.pitch + md.y * 1.6).clamp(-1.5, 1.5);
            if is_mouse_button_pressed(MouseButton::Left) && pl.place == Where::Cabin {
                if let Some(k) = dsky_pick(pl.pos, pl.forward()) {
                    key_event = Some(k);
                }
            }
        }
        if let Some(k) = key_event {
            pressed = Some((k, sim_time + 0.18));
            match k.code() {
                Some(c) => agc.press_key(c),
                None => {
                    agc.set_pro(true);
                    pro_until = sim_time + 0.6;
                }
            }
        }

        // ------------------------------------------------------ pohyb
        let fwd = vec3(pl.yaw.cos(), 0.0, pl.yaw.sin());
        let right = vec3(-fwd.z, 0.0, fwd.x);
        let mut mv = Vec3::ZERO;
        if is_key_down(KeyCode::W) { mv += fwd; }
        if is_key_down(KeyCode::S) { mv -= fwd; }
        if is_key_down(KeyCode::D) { mv += right; }
        if is_key_down(KeyCode::A) { mv -= right; }
        if shot.is_none() && mv.length() > 0.0 {
            let base = if pl.place == Where::Cabin { 1.3 } else { 2.8 };
            let speed = base * if is_key_down(KeyCode::LeftShift) { 2.0 } else { 1.0 };
            let np = pl.pos + mv.normalize() * speed * dt as f32;
            pl.pos.x = np.x;
            pl.pos.z = np.z;
        }
        let mut prompt = String::new();
        match pl.place {
            Where::Cabin => {
                // omezení pohybu: kabina, otevřený poklop a verandička
                let on_porch = pl.pos.z < lm::Z_FRONT + 0.1;
                if hatch_open && (pl.pos.x.abs() < 0.26 || on_porch) {
                    pl.pos.x = pl.pos.x.clamp(if on_porch { -0.40 } else { -0.86 }, if on_porch { 0.40 } else { 0.86 });
                    pl.pos.z = pl.pos.z.clamp(lm::Z_FRONT - 1.12, lm::Z_BACK - 0.1);
                    if on_porch && pl.pos.x.abs() > 0.28 && pl.pos.z > lm::Z_FRONT - 0.1 {
                        pl.pos.z = lm::Z_FRONT + 0.1;
                    }
                } else {
                    pl.pos.x = pl.pos.x.clamp(-0.86, 0.86);
                    pl.pos.z = pl.pos.z.clamp(lm::Z_FRONT + 0.13, lm::Z_BACK - 0.1);
                }
                pl.pos.y = lm::FLOOR + lm::EYE;
                let near_hatch = pl.pos.x.abs() < 0.6 && pl.pos.z < lm::Z_FRONT + 0.7 && pl.pos.z > lm::Z_FRONT - 1.4;
                if near_hatch {
                    prompt = if hatch_open { "E – zavřít poklop".into() } else { "E – otevřít poklop".into() };
                    if is_key_pressed(KeyCode::E) {
                        hatch_open = !hatch_open;
                    }
                }
                if hatch_open && pl.pos.z < lm::Z_FRONT - 0.7 {
                    prompt = "E – sestoupit po žebříku na povrch".into();
                    if is_key_pressed(KeyCode::E) {
                        pl.place = Where::Surface;
                        pl.pos = vec3(0.0, moon::height(0.0, -4.4) + 1.7, -4.4);
                        pl.yaw = std::f32::consts::FRAC_PI_2 * -1.0 - 0.0;
                        pl.yaw = -std::f32::consts::FRAC_PI_2 - std::f32::consts::PI; // pohled od LM
                        pl.pitch = -0.1;
                    }
                }
                if !hatch_open && pl.pos.z < lm::Z_FRONT + 0.55 && (pl.pos.x - 0.0).abs() < 0.5 {
                    // nad DSKY: nápověda ke klávesám
                }
            }
            Where::Surface => {
                // gravitace 1,62 m/s², skok mezerníkem
                let g = 1.62f32;
                let gy = moon::height(pl.pos.x, pl.pos.z) + 1.7;
                if pl.pos.y <= gy + 0.01 && is_key_pressed(KeyCode::Space) {
                    pl.vy = 2.6;
                }
                pl.vy -= g * dt as f32;
                pl.pos.y += pl.vy * dt as f32;
                if pl.pos.y < gy {
                    pl.pos.y = gy;
                    pl.vy = 0.0;
                }
                // omezení: oblast, těleso sestupového stupně
                let r = (pl.pos.x * pl.pos.x + pl.pos.z * pl.pos.z).sqrt();
                if r < 2.5 && pl.pos.y < lm::FLOOR {
                    pl.pos.x *= 2.5 / r.max(0.01);
                    pl.pos.z *= 2.5 / r.max(0.01);
                }
                if r > 145.0 {
                    pl.pos.x *= 145.0 / r;
                    pl.pos.z *= 145.0 / r;
                }
                let dl = ((pl.pos.x).powi(2) + (pl.pos.z + 4.2).powi(2)).sqrt();
                if dl < 1.6 && hatch_open {
                    prompt = "E – vylézt po žebříku do kabiny".into();
                    if is_key_pressed(KeyCode::E) {
                        pl.place = Where::Cabin;
                        pl.pos = vec3(0.0, lm::FLOOR + lm::EYE, lm::Z_FRONT - 0.6);
                        pl.yaw = std::f32::consts::FRAC_PI_2;
                        pl.pitch = 0.0;
                        pl.vy = 0.0;
                    }
                } else if dl < 1.6 {
                    prompt = "Poklop je zavřený – nejdřív ho otevři zevnitř".into();
                }
            }
        }

        // ------------------------------------------- textura DSKY (cca 12×/s)
        if sim_time - last_panel > 0.08 {
            last_panel = sim_time;
            let st = PanelState {
                dsky: &dsky,
                restart: agc.restart_light,
                standby: false,
                pressed: pressed.map(|p| p.0),
                time: sim_time,
                light_test: false,
            };
            let pm = panel::render(&st, 512);
            dsky_tex.update(&lm::dsky_image(&pm));
        }

        // ------------------------------------------------------ kreslení
        clear_background(BLACK);
        let cam = Camera3D {
            position: pl.pos,
            target: pl.pos + pl.forward(),
            up: vec3(0.0, 1.0, 0.0),
            fovy: 65f32.to_radians(),
            ..Default::default()
        };
        set_camera(&cam);
        // obloha
        for m in &stars { draw_mesh(m); }
        let edir = vec3(-0.25, 0.52, -0.82).normalize();
        draw_sphere(edir * 5200.0 + pl.pos, 5200.0 * 0.0166, Some(&earth_tex), WHITE);
        draw_sphere(sun * 5400.0 + pl.pos, 5400.0 * 0.0094, None, Color::new(1.0, 0.98, 0.92, 1.0));
        for m in &far {
            draw_mesh_at(m, vec3(0.0, -0.4, 0.0));
        }
        for m in &near {
            draw_mesh(m);
        }
        for m in &lmodel.exterior {
            draw_mesh(m);
        }
        for m in &lmodel.interior {
            draw_mesh(m);
        }
        for m in &lmodel.textured {
            draw_mesh(m);
        }
        draw_mesh(&lmodel.dsky_mesh);
        if !hatch_open {
            draw_mesh(&lmodel.hatch_door);
        }

        // ------------------------------------------------------------ HUD
        set_default_camera();
        let (w, h) = (screen_width(), screen_height());
        draw_circle(w * 0.5, h * 0.5, 2.5, Color::new(1.0, 1.0, 1.0, 0.7));
        let tp = |t: &str, x: f32, y: f32, s: f32, c: Color| {
            draw_text_ex(t, x, y, TextParams { font: font.as_ref(), font_size: s as u16, color: c, ..Default::default() });
        };
        if !prompt.is_empty() {
            tp(&prompt, w * 0.5 - 150.0, h * 0.5 + 60.0, 26.0, Color::new(1.0, 0.95, 0.6, 1.0));
        }
        let hud = Color::new(0.85, 0.9, 0.85, 0.85);
        tp("WASD – chůze, myš – rozhlížení, Shift – běh, Esc – uvolnit myš", 14.0, h - 54.0, 18.0, hud);
        tp("DSKY: klik myší nebo klávesy 0–9, V, N, Enter, +, –, C=CLR, K=KEY REL, R=RSET, P=PRO", 14.0, h - 30.0, 18.0, hud);
        tp(&format!("Čas AGC {:.0} s", agc.seconds()), w - 190.0, 28.0, 20.0, hud);

        frame_no += 1;
        if let Some(path) = &shot_path {
            if frame_no == 40 {
                get_screen_data().export_png(path);
                break;
            }
        }
        next_frame().await;
    }
}

fn draw_mesh_at(m: &macroquad::models::Mesh, off: Vec3) {
    let mut c = macroquad::models::Mesh { vertices: m.vertices.clone(), indices: m.indices.clone(), texture: m.texture.clone() };
    for v in c.vertices.iter_mut() {
        v.position += off;
    }
    draw_mesh(&c);
}
