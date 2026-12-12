//! Převody mezi fyzikálními veličinami a slovy AGC (jednoduchá a dvojitá přesnost).

/// 28bitové celé číslo se znaménkem -> dvojslovo AGC (1's complement, horní a dolní slovo).
pub fn dp_pack(v: i64) -> (u16, u16) {
    let mag = v.unsigned_abs().min((1 << 28) - 1);
    let mut hi = ((mag >> 14) & 0o37777) as u16;
    let mut lo = (mag & 0o37777) as u16;
    if v < 0 {
        hi = !hi & 0o77777;
        lo = !lo & 0o77777;
    }
    (hi, lo)
}

/// Dvojslovo AGC -> 28bitové celé číslo se znaménkem.
pub fn dp_unpack(hi: u16, lo: u16) -> i64 {
    // znaménko podle horního slova (bit 15); slova jsou v 1's complement
    let neg = hi & 0o40000 != 0;
    let (h, l) = if neg { (!hi & 0o37777, !lo & 0o37777) } else { (hi & 0o37777, lo & 0o37777) };
    let m = ((h as i64) << 14) | l as i64;
    if neg { -m } else { m }
}

/// Zlomek (-1..1) -> dvojslovo.
pub fn dp_frac(f: f64) -> (u16, u16) {
    dp_pack((f * (1u64 << 28) as f64).round() as i64)
}

pub fn frac_of_dp(hi: u16, lo: u16) -> f64 {
    dp_unpack(hi, lo) as f64 / (1u64 << 28) as f64
}

/// Jednoslovová hodnota -> zlomek.
pub fn sp_to_frac(w: u16) -> f64 {
    let neg = w & 0o40000 != 0;
    let m = if neg { !w & 0o37777 } else { w & 0o37777 } as f64 / 16384.0;
    if neg { -m } else { m }
}

pub fn frac_to_sp(f: f64) -> u16 {
    let m = (f.abs() * 16384.0).round().min(16383.0) as u16;
    if f < 0.0 { !m & 0o77777 } else { m }
}
