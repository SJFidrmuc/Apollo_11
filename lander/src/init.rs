//! Nastavení paměti řídicího počítače před programem P63.

use crate::fixed::*;
use crate::scenario::Scenario;
use agc::{symbol, Agc};

pub fn sym(name: &str) -> usize {
    symbol(name).unwrap_or_else(|| panic!("neznámý symbol {name}"))
}

pub fn agc_cs(a: &Agc) -> f64 {
    let t = ((a.peek(sym("TIME2")) as u64) << 14) | (a.peek(sym("TIME1")) as u64 & 0o37777);
    t as f64
}

fn poke_vec(a: &mut Agc, name: &str, v: [f64; 3], div: f64) {
    let base = sym(name);
    for (i, x) in v.iter().enumerate() {
        let (hi, lo) = dp_frac(x / div);
        a.poke_dp(base + 2 * i, hi, lo);
    }
}

pub fn set_flag(a: &mut Agc, word: &str, mask: u16, on: bool) {
    let i = sym(word);
    let v = a.peek(i);
    a.poke(i, if on { v | mask } else { v & !mask });
}

/// Nastaví stavový vektor, místo přistání, čas přistání a REFSMMAT = jednotková matice.
pub fn load_p63_state(a: &mut Agc, sc: &Scenario) {
    poke_vec(a, "RN", sc.r0.arr(), (1u64 << 27) as f64);
    poke_vec(a, "VN", sc.v0.arr(), 3200.0);
    // Encke: po rektifikaci je kónický stav RCV/VCV roven RRECT/VRECT (DELTAV, NUV, TC, XKEP = 0).
    poke_vec(a, "RCVLEM", sc.r0.arr(), (1u64 << 27) as f64);
    poke_vec(a, "VCVLEM", sc.v0.arr(), 3200.0);
    let (h, l) = dp_pack(sc.t0_cs as i64);
    a.poke_dp(sym("PIPTIME"), h, l);
    poke_vec(a, "RLS", sc.rls_moon.arr(), (1u64 << 27) as f64);
    let (h, l) = dp_pack(sc.tland_cs as i64);
    a.poke_dp(sym("TLAND"), h, l);
    // REFSMMAT: soustava přistávacího místa (X = nahoru v místě přistání, Z = po dráze, Y = Z × X), prvky B-1.
    let mm = crate::moon::moon_matrix(sc.tland_cs);
    let up = crate::vec3::V3::from_arr(crate::moon::moon_to_ref(&mm, sc.rls_moon.arr())).unit();
    let h = sc.r0.cross(sc.v0).unit();
    let fwd = h.cross(up).unit();
    let yy = fwd.cross(up).unit();
    let rows = [up, yy, fwd];
    let base = sym("REFSMMAT");
    for (i, row) in rows.iter().enumerate() {
        for (j, x) in [row.0, row.1, row.2].iter().enumerate() {
            let (hi, lo) = dp_frac(x / 2.0);
            a.poke_dp(base + 2 * (3 * i + j), hi, lo);
        }
    }
    // Trvalý stavový vektor LM pro integraci (RRECTLEM, VRECTLEM, TETLEM) a příznak „LM je v poli Měsíce“.
    poke_vec(a, "RRECTHIS", sc.r0.arr(), (1u64 << 27) as f64);
    poke_vec(a, "VRECTLEM", sc.v0.arr(), 3200.0);
    let (h, l) = dp_pack(sc.t0_cs as i64);
    a.poke_dp(sym("TETTHIS"), h, l);
    set_flag(a, "FLAGWRD8", 0o2000, true); // LMOONFLG
    set_flag(a, "FLAGWRD3", 0o10000, true); // REFSMFLG
}

fn poke_dp_scaled(a: &mut Agc, name: &str, offset: usize, val: f64, bexp: i32) {
    let (hi, lo) = dp_frac(val * 2f64.powi(bexp));
    a.poke_dp(sym(name) + offset, hi, lo);
}

fn poke_vec_scaled(a: &mut Agc, name: &str, v: [f64; 3], bexp: i32) {
    for (i, x) in v.iter().enumerate() {
        poke_dp_scaled(a, name, 2 * i, *x, bexp);
    }
}

/// Cílové parametry přistání a další „pad load“ (hodnoty podle padloadu Luminary 069 pro přistání).
pub fn load_padload(a: &mut Agc) {
    poke_vec_scaled(a, "RBRFG", [2923.62643, 0.0, -10083.9629], -24);
    poke_vec_scaled(a, "VBRFG", [-0.483907728, 0.0, 1.71785605], -10);
    poke_vec_scaled(a, "ABRFG", [-5.22722473e-5, 0.0, -2.86621213e-4], 4);
    poke_dp_scaled(a, "VBRFG*", 0, 3.86517612, -10);
    poke_dp_scaled(a, "ABRFG*", 0, -1.71972727e-3, 4);
    poke_dp_scaled(a, "JBRFG*", 0, -2.90216724e-8, 18);
    poke_vec_scaled(a, "RAPFG", [23.5092239, 0.0, -0.528319999], -24);
    poke_vec_scaled(a, "VAPFG", [-9.44879999e-3, 0.0, 3.96239999e-3], -10);
    poke_vec_scaled(a, "AAPFG", [1.52399999e-6, 0.0, -1.98119999e-5], 4);
    poke_dp_scaled(a, "VAPFG*", 0, 8.91539999e-3, -10);
    poke_dp_scaled(a, "AAPFG*", 0, -1.18871999e-4, 4);
    poke_dp_scaled(a, "JAPFG*", 0, 8.37249023e-8, 18);
    poke_dp_scaled(a, "VIGN", 0, 16.9952182, -10);
    poke_dp_scaled(a, "RIGNX", 0, -40943.2231, -24);
    poke_dp_scaled(a, "RIGNZ", 0, -440014.934, -24);
    let (h, l) = dp_frac(-0.022499999);
    a.poke_dp(sym("KIGNX/B4"), h, l);
    let (h, l) = dp_frac(-0.174716605);
    a.poke_dp(sym("KIGNY/B8"), h, l);
    let (h, l) = dp_frac(-0.165939331);
    a.poke_dp(sym("KIGNV/B4"), h, l);
    a.poke(sym("LOWCRIT"), 0o4251);
    a.poke(sym("HIGHCRIT"), 0o4622);
    a.poke(sym("TENDAPPR"), 125); // 10 s
    a.poke(sym("TENDBRAK"), 250); // 20 s
    a.poke(sym("RPCRTIME"), 62); // 5 s
    a.poke(sym("RPCRTQSW"), 0);
    a.poke(sym("ROLLTIME"), 3000);
    a.poke(sym("PITTIME"), 3000);
    a.poke(sym("ZOOMTIME"), 2600);
}
