use agc::*;
use lander::{init::*, scenario};
fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    let n = (secs * MCT_PER_SECOND) as u64;
    for _ in 0..n { m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); } }
}
fn key(m: &mut Agc, d: &mut Dsky, k: u16) { m.press_key(k); run(m, d, 0.3); }
fn main() {
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    m.set_input(0o30, m.get_input(0o30) & !0o400);
    run(&mut m, &mut d, 20.0);
    let sc = scenario::build(agc_cs(&m) + 200.0);
    load_p63_state(&mut m, &sc);
    load_padload(&mut m);
    for k in [keys::VERB, 8, 2, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 2.0);
    key(&mut m, &mut d, keys::ENTR);
    for _i in 0..6 { run(&mut m, &mut d, 3.0); println!("{}\n", d.text()); }
}
