//! Vygeneruje skript událostí (vstupy, zápisy do paměti, klávesy) pro porovnání s yaAGC.
use agc::*;
use lander::{init::*, scenario};
use std::fmt::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out_path = &args[1];
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    let mut cyc: u64 = 0;
    let mut script = String::new();
    let mut run = |m: &mut Agc, d: &mut Dsky, secs: f64, cyc: &mut u64| {
        let n = (secs * MCT_PER_SECOND) as u64;
        for _ in 0..n { m.step(); *cyc += 1; while let Some(o) = m.outputs.pop_front() { d.feed(o); } }
    };
    let v = m.get_input(0o30) & !0o400;
    m.set_input(0o30, v);
    writeln!(script, "I 0 24 {}", v).unwrap();
    run(&mut m, &mut d, 20.0, &mut cyc);
    let before = m.erasable;
    let sc = scenario::build(agc_cs(&m) + 200.0);
    load_p63_state(&mut m, &sc);
    load_padload(&mut m);
    for b in 0..8 { for o in 0..256 {
        if before[b][o] != m.erasable[b][o] { writeln!(script, "P {} {} {}", cyc, b * 256 + o, m.erasable[b][o]).unwrap(); }
    } }
    let mut key = |m: &mut Agc, d: &mut Dsky, k: u16, cyc: &mut u64, script: &mut String| {
        writeln!(script, "K {} {}", cyc, k).unwrap();
        m.press_key(k);
        run(m, d, 0.3, cyc);
    };
    for k in [keys::VERB, 3, 7, keys::ENTR] { key(&mut m, &mut d, k, &mut cyc, &mut script); }
    run(&mut m, &mut d, 1.0, &mut cyc);
    for k in [keys::digit(6), keys::digit(3), keys::ENTR] { key(&mut m, &mut d, k, &mut cyc, &mut script); }
    run(&mut m, &mut d, 300.0, &mut cyc);
    std::fs::write(out_path, script).unwrap();
    println!("{}", cyc);
}
