//! Orientace Měsíce přesně podle Luminary 099 (MOONMX, PLANETARY_INERTIAL_ORIENTATION).

pub const MU_MOON: f64 = 4.902778e12;
pub const OMEGA_MOON: f64 = 2.6724041e-6; // rad/s (FDOT)

// Konstanty z CONTROLLED_CONSTANTS (v obrátkách, resp. obrátkách na centisekundu).
const NODDOT: f64 = -0.457335121e-2 / 268435456.0; // revs/cs  (B+28)
const FDOT: f64 = 0.570863327 / 134217728.0; // revs/cs  (B+27)
const BDOT: f64 = -3.07500686e-8 / 268435456.0;
const NODIO: f64 = 0.986209434;
const FSUBO: f64 = 0.829090536;
const BSUBO: f64 = 0.0651201393;
const COSI: f64 = 0.99964173;
const SINI: f64 = 0.02676579;

type V3 = [f64; 3];

fn scale(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }

/// Matice M (řádky M0,M1,M2): rp(Měsíc) = M · r(ref). Čas v centisekundách od TEPHEM.
pub fn moon_matrix(t_cs: f64) -> [V3; 3] {
    let tau = std::f64::consts::TAU;
    let b = (BSUBO + BDOT * t_cs) * tau;
    let f = (FSUBO + FDOT * t_cs) * tau;
    let nod = (NODIO + NODDOT * t_cs) * tau;
    let (cob, sob) = (b.cos(), b.sin());
    let a = [nod.cos(), cob * nod.sin(), sob * nod.sin()];
    let bv = [-nod.sin(), cob * nod.cos(), sob * nod.cos()];
    let c = [0.0, -sob, cob];
    let m2 = add(scale(bv, SINI), scale(c, COSI));
    let d = sub(scale(bv, COSI), scale(c, SINI));
    let m1 = sub(scale(a, f.sin()), scale(d, f.cos()));
    let m0 = scale(add(scale(a, f.cos()), scale(d, f.sin())), -1.0);
    [m0, m1, m2]
}

/// Vektor v souřadnicích fixovaných k Měsíci -> referenční (inerciální) soustava.
pub fn moon_to_ref(m: &[V3; 3], rp: V3) -> V3 {
    add(add(scale(m[0], rp[0]), scale(m[1], rp[1])), scale(m[2], rp[2]))
}

pub fn site_vector(radius: f64, lat_deg: f64, lon_deg: f64) -> V3 {
    let (la, lo) = (lat_deg.to_radians(), lon_deg.to_radians());
    [radius * la.cos() * lo.cos(), radius * la.cos() * lo.sin(), radius * la.sin()]
}
