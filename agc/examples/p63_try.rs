use agc::*;
fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    let n = (secs * MCT_PER_SECOND) as u64;
    for _ in 0..n { m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); } }
}
fn key(m: &mut Agc, d: &mut Dsky, k: u16) { m.press_key(k); run(m, d, 0.3); }
fn main() {
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    println!("ch30={:o} ch33={:o}", m.get_input(0o30), m.get_input(0o33));
    m.set_input(0o30, m.get_input(0o30) & !0o400);
    run(&mut m, &mut d, 5.0);
    let f3 = symbol("FLAGWRD3").unwrap(); let v = m.peek(f3); m.poke(f3, v | 0o10000);
    let f2 = symbol("FLAGWRD2").unwrap();
    for t in 0..8 { run(&mut m, &mut d, 5.0); println!("t={}s FLAGWRD2={:o} IMODES30={:o} FAIL={:o}", 5*(t+1), m.peek(f2), m.peek(symbol("IMODES30").unwrap()), m.peek(symbol("FAILREG").unwrap()+1)); }
    for k in [keys::VERB, 3, 7, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 1.0);
    for k in [keys::digit(6), keys::digit(3), keys::ENTR] { key(&mut m, &mut d, k); }
    for i in 0..6 { run(&mut m, &mut d, 1.0);
        let f = symbol("FAILREG").unwrap();
        println!("t={} lamps12={:o} FAIL={:o} {:o} {:o} MODREG={:o}\n{}\n", i, d.lamps12, m.peek(f), m.peek(f+1), m.peek(f+2), m.peek(symbol("MODREG").unwrap()), d.text()); }
}
