//! Panel DSKY kreslený softwarově (tiny-skia). Používá se jako 2D okno i jako
//! textura v 3D kabině. Rozměry jsou v „návrhových“ jednotkách (1000 × 1130).

use agc::{keys, Dsky};
use fontdue::Font;
use tiny_skia::*;

pub mod lm_panels;

pub const DESIGN_W: f32 = 1000.0;
pub const DESIGN_H: f32 = 1160.0;

static FONT_BOLD: &[u8] = include_bytes!("../assets/LiberationSans-Bold.ttf");
static FONT_NARROW: &[u8] = include_bytes!("../assets/LiberationSansNarrow-Bold.ttf");

/// Klávesy panelu. `Pro` se do AGC posílá jinou cestou (kanál 032).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Verb,
    Noun,
    Plus,
    Minus,
    Digit(u8),
    Clr,
    Pro,
    KeyRel,
    Entr,
    Rset,
}

impl Key {
    /// Kód klávesy pro kanál 015 (u PRO `None`).
    pub fn code(self) -> Option<u16> {
        Some(match self {
            Key::Verb => keys::VERB,
            Key::Noun => keys::NOUN,
            Key::Plus => keys::PLUS,
            Key::Minus => keys::MINUS,
            Key::Digit(d) => keys::digit(d as u16),
            Key::Clr => keys::CLR,
            Key::KeyRel => keys::KEY_REL,
            Key::Entr => keys::ENTR,
            Key::Rset => keys::RSET,
            Key::Pro => return None,
        })
    }
    pub fn label(self) -> String {
        match self {
            Key::Verb => "VERB".into(),
            Key::Noun => "NOUN".into(),
            Key::Plus => "+".into(),
            Key::Minus => "–".into(),
            Key::Digit(d) => d.to_string(),
            Key::Clr => "CLR".into(),
            Key::Pro => "PRO".into(),
            Key::KeyRel => "KEY REL".into(),
            Key::Entr => "ENTR".into(),
            Key::Rset => "RSET".into(),
        }
    }
}

/// Rozložení kláves: (sloupec, řádek) podle skutečného DSKY.
const KEY_LAYOUT: [(Key, usize, usize); 19] = [
    (Key::Verb, 0, 0),
    (Key::Noun, 0, 1),
    (Key::Plus, 1, 0),
    (Key::Minus, 1, 1),
    (Key::Digit(0), 1, 2),
    (Key::Digit(7), 2, 0),
    (Key::Digit(4), 2, 1),
    (Key::Digit(1), 2, 2),
    (Key::Digit(8), 3, 0),
    (Key::Digit(5), 3, 1),
    (Key::Digit(2), 3, 2),
    (Key::Digit(9), 4, 0),
    (Key::Digit(6), 4, 1),
    (Key::Digit(3), 4, 2),
    (Key::Clr, 5, 0),
    (Key::Pro, 5, 1),
    (Key::KeyRel, 5, 2),
    (Key::Entr, 6, 0),
    (Key::Rset, 6, 1),
];

const KEY_X0: f32 = 66.0;
const KEY_Y0: f32 = 800.0;
const KEY_W: f32 = 118.0;
const KEY_H: f32 = 100.0;
const KEY_PITCH_X: f32 = 125.0;
const KEY_PITCH_Y: f32 = 108.0;

fn key_rect(col: usize, row: usize) -> (f32, f32, f32, f32) {
    (KEY_X0 + col as f32 * KEY_PITCH_X, KEY_Y0 + row as f32 * KEY_PITCH_Y, KEY_W, KEY_H)
}

/// Která klávesa leží na pozici (x, y) v návrhových jednotkách.
pub fn hit_test(x: f32, y: f32) -> Option<Key> {
    for (k, c, r) in KEY_LAYOUT {
        let (kx, ky, w, h) = key_rect(c, r);
        if x >= kx && x <= kx + w && y >= ky && y <= ky + h {
            return Some(k);
        }
    }
    None
}

/// Okamžitý stav, který panel zobrazuje.
pub struct PanelState<'a> {
    pub dsky: &'a Dsky,
    pub restart: bool,
    pub standby: bool,
    pub pressed: Option<Key>,
    /// Čas v sekundách (pro blikání VERB/NOUN).
    pub time: f64,
    pub light_test: bool,
}

// ------------------------------------------------------------ pomocné kreslení

pub(crate) struct Ctx {
    pub(crate) pm: Pixmap,
    pub(crate) s: f32,
    pub(crate) bold: Font,
    pub(crate) narrow: Font,
}

pub(crate) fn col(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

pub(crate) fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let mut pb = PathBuilder::new();
    let k = 0.5523 * r;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish().unwrap()
}

impl Ctx {
    pub(crate) fn new(width: u32, height: u32, design_w: f32) -> Ctx {
        Ctx {
            pm: Pixmap::new(width, height).unwrap(),
            s: width as f32 / design_w,
            bold: Font::from_bytes(FONT_BOLD, fontdue::FontSettings::default()).unwrap(),
            narrow: Font::from_bytes(FONT_NARROW, fontdue::FontSettings::default()).unwrap(),
        }
    }
    fn tf(&self) -> Transform {
        Transform::from_scale(self.s, self.s)
    }
    pub(crate) fn fill(&mut self, path: &Path, c: Color) {
        let mut p = Paint::default();
        p.set_color(c);
        p.anti_alias = true;
        let t = self.tf();
        self.pm.fill_path(path, &p, FillRule::Winding, t, None);
    }
    pub(crate) fn fill_grad(&mut self, path: &Path, y0: f32, y1: f32, c0: Color, c1: Color) {
        let mut p = Paint::default();
        p.anti_alias = true;
        p.shader = LinearGradient::new(
            Point::from_xy(0.0, y0),
            Point::from_xy(0.0, y1),
            vec![GradientStop::new(0.0, c0), GradientStop::new(1.0, c1)],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        let t = self.tf();
        self.pm.fill_path(path, &p, FillRule::Winding, t, None);
    }
    pub(crate) fn stroke(&mut self, path: &Path, c: Color, w: f32) {
        let mut p = Paint::default();
        p.set_color(c);
        p.anti_alias = true;
        let st = Stroke { width: w, ..Stroke::default() };
        let t = self.tf();
        self.pm.stroke_path(path, &p, &st, t, None);
    }
    pub(crate) fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        let p = rrect(x, y, w, h, r);
        self.fill(&p, c);
    }

    /// Text zarovnaný na střed (cx, cy) v návrhových jednotkách.
    pub(crate) fn text(&mut self, s: &str, cx: f32, cy: f32, size: f32, color: Color, narrow: bool, spacing: f32) {
        let px = size * self.s;
        let font = if narrow { &self.narrow } else { &self.bold };
        // šířka
        let mut glyphs = Vec::new();
        let mut width = 0.0f32;
        for ch in s.chars() {
            let (m, bm) = font.rasterize(ch, px);
            width += m.advance_width + spacing * self.s;
            glyphs.push((m, bm));
        }
        width -= spacing * self.s;
        let lm = font.horizontal_line_metrics(px).unwrap();
        let base = cy * self.s + (lm.ascent + lm.descent) * 0.5 - lm.ascent * 0.0 - (lm.ascent + lm.descent) * 0.0;
        // svislé vystředění podle výšky velkých písmen
        let cap = px * 0.72;
        let baseline = cy * self.s + cap * 0.5;
        let _ = base;
        let mut x = cx * self.s - width * 0.5;
        let (cr, cg, cb, ca) = (color.red(), color.green(), color.blue(), color.alpha());
        let pw = self.pm.width() as i32;
        let ph = self.pm.height() as i32;
        let data = self.pm.data_mut();
        for (m, bm) in glyphs {
            let gx = (x + m.xmin as f32).round() as i32;
            let gy = (baseline - m.height as f32 - m.ymin as f32).round() as i32;
            for yy in 0..m.height as i32 {
                for xx in 0..m.width as i32 {
                    let cov = bm[(yy * m.width as i32 + xx) as usize] as f32 / 255.0 * ca;
                    if cov <= 0.0 {
                        continue;
                    }
                    let (dx, dy) = (gx + xx, gy + yy);
                    if dx < 0 || dy < 0 || dx >= pw || dy >= ph {
                        continue;
                    }
                    let i = ((dy * pw + dx) * 4) as usize;
                    // předmultiplikovaná alfa
                    for (k, c) in [cr, cg, cb].iter().enumerate() {
                        let dst = data[i + k] as f32 / 255.0;
                        data[i + k] = ((c * cov + dst * (1.0 - cov)) * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                    let da = data[i + 3] as f32 / 255.0;
                    data[i + 3] = ((cov + da * (1.0 - cov)) * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            x += m.advance_width + spacing * self.s;
        }
    }
}

// -------------------------------------------------------------------- segmenty

/// Segmenty a–g sedmisegmentové číslice (bit0 = a ... bit6 = g).
fn seg_mask(c: u8) -> u8 {
    match c {
        b'0' => 0b0111111,
        b'1' => 0b0000110,
        b'2' => 0b1011011,
        b'3' => 0b1001111,
        b'4' => 0b1100110,
        b'5' => 0b1101101,
        b'6' => 0b1111101,
        b'7' => 0b0000111,
        b'8' => 0b1111111,
        b'9' => 0b1101111,
        _ => 0,
    }
}

fn seg_poly(i: usize, x: f32, y: f32, w: f32, h: f32, t: f32) -> Path {
    // vodorovné a svislé segmenty se zkosenými konci
    let g = t * 0.12;
    let mut pb = PathBuilder::new();
    let (hx0, hx1) = (x + t * 0.55 + g, x + w - t * 0.55 - g);
    let hor = |pb: &mut PathBuilder, yy: f32| {
        pb.move_to(hx0 - t * 0.5, yy);
        pb.line_to(hx0, yy - t * 0.5);
        pb.line_to(hx1, yy - t * 0.5);
        pb.line_to(hx1 + t * 0.5, yy);
        pb.line_to(hx1, yy + t * 0.5);
        pb.line_to(hx0, yy + t * 0.5);
        pb.close();
    };
    let ver = |pb: &mut PathBuilder, xx: f32, y0: f32, y1: f32| {
        let (a, b) = (y0 + t * 0.55 + g, y1 - t * 0.55 - g);
        pb.move_to(xx, a - t * 0.5);
        pb.line_to(xx + t * 0.5, a);
        pb.line_to(xx + t * 0.5, b);
        pb.line_to(xx, b + t * 0.5);
        pb.line_to(xx - t * 0.5, b);
        pb.line_to(xx - t * 0.5, a);
        pb.close();
    };
    let ym = y + h * 0.5;
    let (xl, xr) = (x + t * 0.5, x + w - t * 0.5);
    match i {
        0 => hor(&mut pb, y + t * 0.5),
        1 => ver(&mut pb, xr, y, ym),
        2 => ver(&mut pb, xr, ym, y + h),
        3 => hor(&mut pb, y + h - t * 0.5),
        4 => ver(&mut pb, xl, ym, y + h),
        5 => ver(&mut pb, xl, y, ym),
        _ => hor(&mut pb, ym),
    }
    pb.finish().unwrap()
}

const EL_ON: (u8, u8, u8) = (150, 255, 160);

fn draw_digit(c: &mut Ctx, ch: u8, x: f32, y: f32, w: f32, h: f32, lit: bool) {
    let t = w * 0.19;
    let mask = if lit { seg_mask(ch) } else { 0 };
    // „sklo“ displeje: neaktivní segmenty jsou téměř neviditelné
    for i in 0..7 {
        let poly = seg_poly(i, x, y, w, h, t);
        if mask & (1 << i) != 0 {
            // záře
            let mut glow = Paint::default();
            glow.set_color(col(EL_ON.0, EL_ON.1, EL_ON.2, 26));
            glow.anti_alias = true;
            let st = Stroke { width: t * 1.0, line_join: LineJoin::Round, ..Stroke::default() };
            let tf = c.tf();
            c.pm.stroke_path(&poly, &glow, &st, tf, None);
            c.fill(&poly, col(EL_ON.0, EL_ON.1, EL_ON.2, 255));
        } else {
            c.fill(&poly, col(18, 36, 22, 255));
        }
    }
}

fn draw_sign(c: &mut Ctx, plus: bool, minus: bool, x: f32, y: f32, w: f32, h: f32) {
    let lit = col(EL_ON.0, EL_ON.1, EL_ON.2, 255);
    let off = col(18, 36, 22, 255);
    let t = w * 0.19;
    let ym = y + h * 0.5;
    let hbar = rrect(x + w * 0.12, ym - t * 0.5, w * 0.76, t, t * 0.2);
    c.fill(&hbar, if plus || minus { lit } else { off });
    let vbar = rrect(x + w * 0.5 - t * 0.5, ym - w * 0.38, t, w * 0.76, t * 0.2);
    c.fill(&vbar, if plus { lit } else { off });
}

// -------------------------------------------------------------------- lampy

fn lamp(c: &mut Ctx, x: f32, y: f32, w: f32, h: f32, text: &str, lit: bool, amber: bool) {
    let (bg, fg) = if lit {
        if amber {
            (col(255, 190, 40, 255), col(40, 22, 0, 255))
        } else {
            (col(250, 246, 226, 255), col(30, 30, 30, 255))
        }
    } else {
        (col(26, 28, 30, 255), col(62, 66, 70, 255))
    };
    if lit {
        let halo = rrect(x - 6.0, y - 6.0, w + 12.0, h + 12.0, 10.0);
        let hc = if amber { col(255, 180, 40, 40) } else { col(255, 250, 220, 40) };
        c.fill(&halo, hc);
    }
    // vnitřní okraj lampy
    let frame = rrect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 7.0);
    c.fill(&frame, col(8, 8, 9, 255));
    let body = rrect(x, y, w, h, 5.0);
    if lit {
        let (a, b) = (bg, if amber { col(235, 150, 20, 255) } else { col(226, 222, 200, 255) });
        c.fill_grad(&body, y, y + h, a, b);
    } else {
        c.fill_grad(&body, y, y + h, col(32, 34, 37, 255), col(21, 23, 25, 255));
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let size = if lines.len() == 1 { 25.0 } else { 23.0 };
    let n = lines.len() as f32;
    for (i, l) in lines.iter().enumerate() {
        let cy = y + h * 0.5 + (i as f32 - (n - 1.0) * 0.5) * (size + 4.0);
        c.text(l, x + w * 0.5, cy, size, fg, true, 1.2);
    }
}

// -------------------------------------------------------------------- klávesy

fn draw_key(c: &mut Ctx, k: Key, col_i: usize, row_i: usize, pressed: bool) {
    let (x, y, w, h) = key_rect(col_i, row_i);
    let off = if pressed { 4.0 } else { 0.0 };
    // stín / mezera v panelu
    c.rect(x - 4.0, y - 4.0, w + 8.0, h + 8.0, 12.0, col(0, 0, 0, 255));
    let body = rrect(x, y + off, w, h - off, 9.0);
    if pressed {
        c.fill_grad(&body, y, y + h, col(22, 22, 24, 255), col(14, 14, 15, 255));
    } else {
        c.fill_grad(&body, y, y + h, col(58, 58, 62, 255), col(26, 26, 28, 255));
    }
    // horní hrana (odlesk)
    if !pressed {
        let hl = rrect(x + 3.0, y + 3.0, w - 6.0, 5.0, 2.5);
        c.fill(&hl, col(255, 255, 255, 38));
    }
    let label = k.label();
    let fg = col(238, 238, 232, 255);
    let cy = y + off + (h - off) * 0.5;
    match k {
        Key::Digit(_) | Key::Plus | Key::Minus => {
            c.text(&label, x + w * 0.5, cy, 58.0, fg, false, 0.0);
        }
        Key::KeyRel => {
            c.text("KEY", x + w * 0.5, cy - 15.0, 27.0, fg, true, 1.0);
            c.text("REL", x + w * 0.5, cy + 15.0, 27.0, fg, true, 1.0);
        }
        _ => c.text(&label, x + w * 0.5, cy, 30.0, fg, true, 1.5),
    }
}

// -------------------------------------------------------------------- panel

/// Nakreslí celý panel do obrazu o šířce `width` pixelů.
pub fn render(st: &PanelState, width: u32) -> Pixmap {
    let s = width as f32 / DESIGN_W;
    let height = (DESIGN_H * s).round() as u32;
    let mut c = Ctx {
        pm: Pixmap::new(width, height).unwrap(),
        s,
        bold: Font::from_bytes(FONT_BOLD, fontdue::FontSettings::default()).unwrap(),
        narrow: Font::from_bytes(FONT_NARROW, fontdue::FontSettings::default()).unwrap(),
    };
    let d = st.dsky;
    let lt = st.light_test;

    // pozadí panelu: broušený šedý hliník
    let outer = rrect(0.0, 0.0, DESIGN_W, DESIGN_H, 28.0);
    c.fill_grad(&outer, 0.0, DESIGN_H, col(92, 94, 96, 255), col(62, 64, 66, 255));
    let inner = rrect(14.0, 14.0, DESIGN_W - 28.0, DESIGN_H - 28.0, 20.0);
    c.fill_grad(&inner, 14.0, DESIGN_H, col(54, 56, 58, 255), col(40, 42, 44, 255));
    let edge = rrect(14.0, 14.0, DESIGN_W - 28.0, DESIGN_H - 28.0, 20.0);
    c.stroke(&edge, col(120, 122, 124, 160), 2.0);
    // šrouby
    for (sx, sy) in [(40.0, 40.0), (DESIGN_W - 40.0, 40.0), (40.0, DESIGN_H - 40.0), (DESIGN_W - 40.0, DESIGN_H - 40.0)] {
        let mut pb = PathBuilder::new();
        pb.push_circle(sx, sy, 11.0);
        let p = pb.finish().unwrap();
        c.fill(&p, col(20, 20, 22, 255));
        let mut pb = PathBuilder::new();
        pb.push_circle(sx, sy, 8.5);
        let p = pb.finish().unwrap();
        c.fill_grad(&p, sy - 9.0, sy + 9.0, col(150, 152, 154, 255), col(80, 82, 84, 255));
        let mut pb = PathBuilder::new();
        pb.move_to(sx - 6.0, sy + 1.0);
        pb.line_to(sx + 6.0, sy - 1.0);
        let p = pb.finish().unwrap();
        c.stroke(&p, col(30, 30, 32, 255), 2.2);
    }

    // černá vsazená plocha s displejem a lampami
    c.rect(48.0, 56.0, DESIGN_W - 96.0, 700.0, 14.0, col(6, 7, 7, 255));

    // ---- lampy (2 sloupce × 7 řad) ---------------------------------------
    let l11 = d.lamps11;
    let l12 = d.lamps12;
    let rows: [(&str, bool, bool, &str, bool, bool); 7] = [
        ("UPLINK\nACTY", l11 & 0o4 != 0, false, "TEMP", l11 & 0o10 != 0, true),
        ("NO ATT", l12 & 0o10 != 0, false, "GIMBAL\nLOCK", l12 & 0o40 != 0, true),
        ("STBY", st.standby, false, "PROG", l12 & 0o400 != 0, true),
        ("KEY\nREL", l11 & 0o20 != 0, false, "RESTART", st.restart, false),
        ("OPR\nERR", l11 & 0o100 != 0, false, "TRACKER", l12 & 0o200 != 0, false),
        ("PRIO\nDISP", l12 & 0o1 != 0, false, "ALT", l12 & 0o20 != 0, true),
        ("NO\nDAP", l12 & 0o2 != 0, false, "VEL", l12 & 0o4 != 0, true),
    ];
    for (i, (a, al, aa, b, bl, ba)) in rows.iter().enumerate() {
        let y = 76.0 + i as f32 * 90.0;
        lamp(&mut c, 76.0, y, 168.0, 72.0, a, *al || lt, *aa);
        lamp(&mut c, 262.0, y, 168.0, 72.0, b, *bl || lt, *ba);
    }

    // ---- displeje -----------------------------------------------------------
    let green_label = |c: &mut Ctx, text: &str, cx: f32, cy: f32, w: f32| {
        c.rect(cx - w * 0.5, cy - 17.0, w, 34.0, 4.0, col(110, 215, 125, 255));
        c.text(text, cx, cy, 25.0, col(8, 28, 12, 255), true, 2.0);
    };
    // COMP ACTY
    {
        let on = d.comp_acty() || lt;
        let (x, y, w, h) = (480.0, 76.0, 150.0, 106.0);
        c.rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 7.0, col(8, 8, 9, 255));
        let body = rrect(x, y, w, h, 5.0);
        if on {
            c.fill_grad(&body, y, y + h, col(120, 240, 130, 255), col(70, 190, 90, 255));
        } else {
            c.fill_grad(&body, y, y + h, col(22, 36, 24, 255), col(14, 24, 16, 255));
        }
        let fg = if on { col(8, 40, 14, 255) } else { col(48, 76, 52, 255) };
        c.text("COMP", x + w * 0.5, y + h * 0.5 - 17.0, 27.0, fg, true, 1.5);
        c.text("ACTY", x + w * 0.5, y + h * 0.5 + 17.0, 27.0, fg, true, 1.5);
    }
    // PROG
    green_label(&mut c, "PROG", 820.0, 90.0, 120.0);
    let (dw, dh) = (54.0, 94.0);
    for i in 0..2 {
        draw_digit(&mut c, d.prog[i], 770.0 + i as f32 * 68.0, 118.0, dw, dh, true);
    }
    // VERB / NOUN (blikání ~ 1,28 s: 0,64 s svítí / 0,32 s zhasne)
    let flash_off = d.vn_flash() && ((st.time / 0.64) as i64 % 2 == 0);
    green_label(&mut c, "VERB", 560.0, 268.0, 130.0);
    green_label(&mut c, "NOUN", 810.0, 268.0, 130.0);
    for i in 0..2 {
        draw_digit(&mut c, d.verb[i], 500.0 + i as f32 * 68.0, 296.0, dw, dh, !flash_off);
        draw_digit(&mut c, d.noun[i], 750.0 + i as f32 * 68.0, 296.0, dw, dh, !flash_off);
    }
    // oddělovací zelená čára
    c.rect(470.0, 410.0, 460.0, 4.0, 2.0, col(110, 215, 125, 255));
    // R1, R2, R3
    let regs = [(&d.r1, 0usize, 428.0f32), (&d.r2, 1, 540.0), (&d.r3, 2, 652.0)];
    for (digits, si, y) in regs {
        let sg = d.sign[si];
        draw_sign(&mut c, sg & 2 != 0, sg & 1 != 0, 470.0, y, 46.0, 84.0);
        for (i, ch) in digits.iter().enumerate() {
            let on = if lt { b'8' } else { *ch };
            draw_digit(&mut c, on, 526.0 + i as f32 * 80.0, y, 56.0, 84.0, true);
        }
        if si < 2 {
            c.rect(470.0, y + 97.0, 460.0, 2.5, 1.0, col(110, 215, 125, 120));
        }
    }

    // ---- klávesnice ---------------------------------------------------------
    c.rect(52.0, 772.0, DESIGN_W - 104.0, 340.0, 14.0, col(12, 12, 13, 255));
    for (k, cc, rr) in KEY_LAYOUT {
        draw_key(&mut c, k, cc, rr, st.pressed == Some(k));
    }
    c.pm
}

/// Uloží obraz jako PNG.
pub fn save_png(pm: &Pixmap, path: &str) -> std::io::Result<()> {
    pm.save_png(path).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}
