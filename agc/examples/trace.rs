use agc::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(&a[1]).unwrap();
    let n: u64 = a[2].parse().unwrap();
    let mut m = Agc::new(&rom);
    let mut out = String::new();
    for i in 0..n {
        m.step();
        out.push_str(&format!("{} {:o} {:o} {:o} {:o} {:o} {:o} {:o} {:o}\n", i,
            m.reg(REG_A) & 0o177777, m.reg(REG_L) & 0o177777, m.reg(REG_Q) & 0o177777,
            m.reg(REG_Z), m.reg(REG_EB), m.reg(REG_FB), m.reg(REG_BB), m.reg(REG_TIME1)));
        if out.len() > 1 << 20 { print!("{}", out); out.clear(); }
    }
    print!("{}", out);
}
