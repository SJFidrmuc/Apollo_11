//! Ostatní panely kabiny LM (přístroje, spínače, jističe) – jen vzhled.

use crate::{col, rrect, Ctx};
use tiny_skia::*;

#[derive(Clone, Copy)]
pub enum PanelKind {
    /// Levý panel velitele: letové přístroje (FDAI, výška/rychlost).
    Left,
    /// Pravý panel pilota LM: jističe a spínače.
    Right,
    /// Horní střední panel: časovač, ukazatele motorů.
    CenterTop,
    /// Spodní boční spínače.
    Side,
}

const W: f32 = 1000.0;

fn circle(c: &mut Ctx, x: f32, y: f32, r: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.push_circle(x, y, r);
    let p = pb.finish().unwrap();
    c.fill(&p, color);
}

fn gauge(c: &mut Ctx, x: f32, y: f32, r: f32, label: &str, value: f32) {
    circle(c, x, y, r + 7.0, col(150, 152, 154, 255));
    circle(c, x, y, r, col(10, 10, 11, 255));
    for i in 0..=20 {
        let a = (-225.0 + 270.0 * i as f32 / 20.0).to_radians();
        let (r0, r1) = (r * if i % 5 == 0 { 0.74 } else { 0.84 }, r * 0.92);
        let mut pb = PathBuilder::new();
        pb.move_to(x + a.cos() * r0, y + a.sin() * r0);
        pb.line_to(x + a.cos() * r1, y + a.sin() * r1);
        let p = pb.finish().unwrap();
        c.stroke(&p, col(235, 235, 225, 255), if i % 5 == 0 { 3.0 } else { 1.6 });
    }
    let a = (-225.0 + 270.0 * value).to_radians();
    let mut pb = PathBuilder::new();
    pb.move_to(x, y);
    pb.line_to(x + a.cos() * r * 0.78, y + a.sin() * r * 0.78);
    let p = pb.finish().unwrap();
    c.stroke(&p, col(255, 250, 235, 255), 4.0);
    circle(c, x, y, r * 0.09, col(200, 200, 200, 255));
    c.text(label, x, y + r * 0.45, r * 0.22, col(230, 230, 220, 255), true, 1.0);
}

fn fdai(c: &mut Ctx, x: f32, y: f32, r: f32) {
    circle(c, x, y, r + 14.0, col(24, 24, 26, 255));
    circle(c, x, y, r + 8.0, col(160, 162, 164, 255));
    circle(c, x, y, r, col(236, 236, 230, 255));
    // spodní polovina koule
    let mut pb = PathBuilder::new();
    pb.move_to(x - r, y);
    pb.cubic_to(x - r, y + r * 1.33, x + r, y + r * 1.33, x + r, y);
    pb.close();
    let p = pb.finish().unwrap();
    c.fill(&p, col(30, 30, 33, 255));
    for k in -3..=3 {
        let mut pb = PathBuilder::new();
        pb.move_to(x - r * 0.95, y + k as f32 * r * 0.22);
        pb.line_to(x + r * 0.95, y + k as f32 * r * 0.22);
        let p = pb.finish().unwrap();
        c.stroke(&p, col(120, 120, 120, 140), 1.5);
    }
    // ukazatel polohy
    let mut pb = PathBuilder::new();
    pb.move_to(x - r * 0.7, y);
    pb.line_to(x - r * 0.25, y);
    pb.line_to(x, y + r * 0.2);
    pb.line_to(x + r * 0.25, y);
    pb.line_to(x + r * 0.7, y);
    let p = pb.finish().unwrap();
    c.stroke(&p, col(255, 140, 20, 255), 7.0);
    // stíny okraje
    let mut pb = PathBuilder::new();
    pb.push_circle(x, y, r);
    let p = pb.finish().unwrap();
    c.stroke(&p, col(0, 0, 0, 150), 6.0);
    c.text("FDAI", x, y - r - 38.0, 24.0, col(235, 235, 230, 255), true, 2.0);
}

fn toggle(c: &mut Ctx, x: f32, y: f32, up: bool, label: &str) {
    c.rect(x - 14.0, y - 8.0, 28.0, 30.0, 4.0, col(10, 10, 10, 255));
    circle(c, x, y + 4.0, 11.0, col(160, 162, 164, 255));
    let mut pb = PathBuilder::new();
    pb.move_to(x, y + 4.0);
    pb.line_to(x, if up { y - 22.0 } else { y + 30.0 });
    let p = pb.finish().unwrap();
    c.stroke(&p, col(20, 20, 20, 255), 9.0);
    c.stroke(&p, col(80, 80, 84, 255), 3.0);
    c.text(label, x, y - 38.0, 17.0, col(232, 232, 224, 255), true, 0.5);
}

fn breaker(c: &mut Ctx, x: f32, y: f32, on: bool, label: &str) {
    c.rect(x - 15.0, y, 30.0, 40.0, 3.0, col(8, 8, 9, 255));
    c.rect(x - 11.0, if on { y + 4.0 } else { y + 18.0 }, 22.0, 18.0, 2.0, col(60, 60, 64, 255));
    c.text(label, x, y - 12.0, 15.0, col(232, 232, 224, 255), true, 0.3);
}

fn label_box(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, text: &str) {
    let mut pb = PathBuilder::new();
    pb.move_to(x, y);
    pb.line_to(x + w, y);
    pb.line_to(x + w, y + h);
    pb.line_to(x, y + h);
    pb.close();
    let p = pb.finish().unwrap();
    c.stroke(&p, col(230, 230, 220, 255), 2.0);
    c.text(text, x + w * 0.5, y - 14.0, 20.0, col(235, 235, 228, 255), true, 2.0);
}

pub fn render(kind: PanelKind, width: u32, height: u32) -> Pixmap {
    let dh = W * height as f32 / width as f32;
    let mut c = Ctx::new(width, height, W);
    // barva panelu – šedá s jemným přechodem
    let bg = rrect(0.0, 0.0, W, dh, 0.0);
    c.fill_grad(&bg, 0.0, dh, col(112, 116, 116, 255), col(92, 96, 96, 255));
    // šroubky po okraji
    for i in 0..9 {
        for &yy in &[16.0, dh - 16.0] {
            circle(&mut c, 40.0 + i as f32 * 115.0, yy, 5.0, col(60, 62, 62, 255));
        }
    }
    match kind {
        PanelKind::Left => {
            fdai(&mut c, 250.0, dh * 0.42, 150.0);
            gauge(&mut c, 640.0, dh * 0.25, 85.0, "ALT", 0.62);
            gauge(&mut c, 840.0, dh * 0.25, 85.0, "ALT RATE", 0.45);
            gauge(&mut c, 640.0, dh * 0.62, 85.0, "THRUST", 0.55);
            gauge(&mut c, 840.0, dh * 0.62, 85.0, "FUEL", 0.8);
            for i in 0..7 {
                toggle(&mut c, 80.0 + i as f32 * 85.0, dh * 0.86, i % 3 == 0, ["ABORT", "ENG", "RCS", "ATT", "THR", "GDA", "MODE"][i]);
            }
        }
        PanelKind::Right => {
            for r in 0..4 {
                for i in 0..11 {
                    let on = (i * 7 + r * 3) % 5 != 0;
                    breaker(&mut c, 60.0 + i as f32 * 86.0, 50.0 + r as f32 * 85.0, on, ["BUS", "FDAI", "ECS", "PROP", "COMM", "LTG", "RCS", "EPS", "DSKY", "IMU", "AGC"][i]);
                }
            }
            label_box(&mut c, 40.0, 440.0, 920.0, dh - 480.0, "CIRCUIT BREAKERS");
            for i in 0..10 {
                toggle(&mut c, 80.0 + i as f32 * 88.0, 530.0, i % 2 == 0, ["PWR", "HTR", "GLY", "PUMP", "SUIT", "O2", "H2O", "CAB", "FAN", "LIGHT"][i]);
            }
        }
        PanelKind::CenterTop => {
            gauge(&mut c, 160.0, dh * 0.5, 90.0, "PRPLNT", 0.7);
            gauge(&mut c, 360.0, dh * 0.5, 90.0, "TEMP", 0.35);
            // časovač událostí
            c.rect(520.0, dh * 0.18, 300.0, dh * 0.64, 6.0, col(8, 8, 9, 255));
            c.text("EVENT TIMER", 670.0, dh * 0.18 - 14.0, 22.0, col(235, 235, 228, 255), true, 2.0);
            c.text("00:00", 670.0, dh * 0.5, 90.0, col(236, 236, 224, 255), false, 4.0);
            toggle(&mut c, 900.0, dh * 0.5, true, "TIMER");
        }
        PanelKind::Side => {
            for r in 0..2 {
                for i in 0..9 {
                    toggle(&mut c, 70.0 + i as f32 * 105.0, 70.0 + r as f32 * dh * 0.45, (i + r) % 2 == 0, ["SUIT", "O2", "CO2", "H2O", "FAN", "PUMP", "GLY", "HTR", "VENT"][i]);
                }
            }
        }
    }
    c.pm
}
