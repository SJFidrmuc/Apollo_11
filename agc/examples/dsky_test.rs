use agc::*;
fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    let n = (secs * MCT_PER_SECOND) as u64;
    for _ in 0..n {
        m.step();
        while let Some(o) = m.outputs.pop_front() { d.feed(o); }
    }
}
fn key(m: &mut Agc, d: &mut Dsky, k: u16) { m.press_key(k); run(m, d, 0.3); }
fn main() {
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    run(&mut m, &mut d, 5.0);
    println!("po startu:\n{}\n", d.text());
    // V 37 E 00 E (P00)
    for k in [keys::VERB, 3, 7, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 1.0);
    for k in [keys::digit(0), keys::digit(0), keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 2.0);
    println!("po V37E00E:\n{}\n", d.text());
    // V 16 N 36 E : hodiny (TIME)
    for k in [keys::VERB, 1, 6, keys::NOUN, 3, 6, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 1.0);
    println!("V16N36 (čas):\n{}", d.text());
    run(&mut m, &mut d, 3.0);
    println!("o 3 s později:\n{}", d.text());
}
