use agc::*;
use panel::*;
fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    for _ in 0..(secs * MCT_PER_SECOND) as u64 { m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); } }
}
fn main() {
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    run(&mut m, &mut d, 5.0);
    for k in [keys::VERB, 3, 7, keys::ENTR] { m.press_key(k); run(&mut m, &mut d, 0.3); }
    run(&mut m, &mut d, 1.0);
    for k in [0, 0, 0] { m.press_key(if k==0 {keys::D0} else {k}); run(&mut m, &mut d, 0.3); }
    m.press_key(keys::ENTR); run(&mut m, &mut d, 2.0);
    for k in [keys::VERB, 1, 6, keys::NOUN, 3, 6, keys::ENTR] { m.press_key(k); run(&mut m, &mut d, 0.3); }
    run(&mut m, &mut d, 1.0);
    let st = PanelState { dsky: &d, restart: m.restart_light, standby: false, pressed: Some(Key::Entr), time: 0.1, light_test: false };
    save_png(&render(&st, 1000), "/tmp/dsky.png").unwrap();
    let mut d2 = d.clone(); d2.lamps12 = 0o777; d2.lamps11 = 0o176;
    let st = PanelState { dsky: &d2, restart: true, standby: true, pressed: None, time: 0.1, light_test: false };
    save_png(&render(&st, 1000), "/tmp/dsky_lamps.png").unwrap();
}
