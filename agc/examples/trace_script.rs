use agc::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(&a[1]).unwrap();
    let script = std::fs::read_to_string(&a[2]).unwrap();
    let n: u64 = a[3].parse().unwrap();
    let stride: u64 = a[4].parse().unwrap();
    let mut ev: Vec<(u64, char, i64, i64)> = Vec::new();
    for l in script.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let c: u64 = p[1].parse().unwrap();
        let x: i64 = p[2].parse().unwrap();
        let y: i64 = if p.len() > 3 { p[3].parse().unwrap() } else { 0 };
        ev.push((c, p[0].chars().next().unwrap(), x, y));
    }
    let mut m = Agc::new(&rom);
    let mut k = 0;
    let mut out = String::new();
    for i in 0..n {
        while k < ev.len() && ev[k].0 == i {
            match ev[k].1 {
                'P' => m.poke(ev[k].2 as usize, ev[k].3 as u16),
                'I' => m.set_input(ev[k].2 as u16, ev[k].3 as u16),
                'K' => m.press_key(ev[k].2 as u16),
                _ => {}
            }
            k += 1;
        }
        m.step();
        if i % stride == 0 || i == n - 1 {
            out.push_str(&format!("{} {:o} {:o} {:o} {:o} {:o} {:o} {:o} {:o}\n", i,
                m.reg(REG_A) & 0o177777, m.reg(REG_L) & 0o177777, m.reg(REG_Q) & 0o177777,
                m.reg(REG_Z), m.reg(REG_EB), m.reg(REG_FB), m.reg(REG_BB), m.reg(REG_TIME1)));
        }
        if out.len() > 1 << 20 { print!("{}", out); out.clear(); }
    }
    print!("{}", out);
}
