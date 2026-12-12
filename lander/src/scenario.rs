//! Počáteční podmínky: sestupová dráha LM k místu přistání Apollo 11.

use crate::moon::*;
use crate::vec3::*;

pub const SITE_LAT: f64 = 0.67408;
pub const SITE_LON: f64 = 23.47297;
/// Poloměr místa přistání (m) a okolního „moře“.
pub const R_SITE: f64 = 1_735_000.0;

pub struct Scenario {
    pub t0_cs: f64,   // čas AGC v okamžiku platnosti stavového vektoru
    pub tland_cs: f64, // předpokládaný čas přistání
    pub r0: V3,        // poloha v referenční soustavě (m)
    pub v0: V3,        // rychlost (m/s)
    pub rls_moon: V3,  // místo přistání v souřadnicích Měsíce (m)
}

/// Keplerova rovnice: střední anomálie -> excentrická.
fn kepler(m: f64, e: f64) -> f64 {
    let mut ea = m;
    for _ in 0..50 { ea -= (ea - e * ea.sin() - m) / (1.0 - e * ea.cos()); }
    ea
}

pub fn build(t_now_cs: f64) -> Scenario {
    let rls_moon = V3::from_arr(site_vector(R_SITE, SITE_LAT, SITE_LON));
    // čas přistání: ~5,5 min do zážehu + ~11 min brzdění a přiblížení
    let tland_cs = t_now_cs + (330.0 + 700.0) * 100.0;
    let m = moon_matrix(tland_cs);
    let r_s = V3::from_arr(moon_to_ref(&m, rls_moon.arr()));
    let north = V3::from_arr(m[2]);
    let up = r_s.unit();
    let east = north.cross(up).unit();
    // sestupová dráha: perilunium 15,2 km nad místem, apolunium ~111 km
    let rp = R_SITE + 15_200.0;
    let ra = R_SITE + 111_000.0;
    let a = 0.5 * (rp + ra);
    let e = (ra - rp) / (ra + rp);
    let n = (MU_MOON / (a * a * a)).sqrt();
    let theta0 = 15.5f64.to_radians(); // úhlová vzdálenost perilunia před místem přistání
    // chceme začít 330 s před periluniem
    let ma = -n * 330.0;
    let ea = kepler(ma, e);
    let nu = 2.0 * (((1.0 + e) / (1.0 - e)).sqrt() * (ea / 2.0).tan()).atan();
    let r = a * (1.0 - e * ea.cos());
    let h = (MU_MOON * a * (1.0 - e * e)).sqrt();
    // úhel v rovině dráhy, měřený od místa přistání (východně kladně)
    let phi = -theta0 + nu;
    let rhat = up * phi.cos() + east * phi.sin();
    let that = up * (-phi.sin()) + east * phi.cos();
    let vr = (MU_MOON / h) * e * nu.sin();
    let vt = h / r;
    Scenario {
        t0_cs: t_now_cs,
        tland_cs,
        r0: rhat * r,
        v0: rhat * vr + that * vt,
        rls_moon,
    }
}
