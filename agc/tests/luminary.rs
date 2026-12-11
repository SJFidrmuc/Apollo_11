use agc::*;

fn rom() -> Vec<u8> {
    std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../rom/Luminary099.bin")).unwrap()
}
fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    for _ in 0..(secs * MCT_PER_SECOND) as u64 {
        m.step();
        while let Some(o) = m.outputs.pop_front() {
            d.feed(o);
        }
    }
}
fn key(m: &mut Agc, d: &mut Dsky, k: u16) {
    m.press_key(k);
    run(m, d, 0.3);
}

#[test]
fn rom_has_36_banks() {
    assert_eq!(rom().len(), 36 * 2048);
}

#[test]
fn boots_and_shows_program_00() {
    let mut m = Agc::new(&rom());
    let mut d = Dsky::default();
    run(&mut m, &mut d, 5.0);
    for k in [keys::VERB, 3, 7, keys::ENTR] {
        key(&mut m, &mut d, k);
    }
    run(&mut m, &mut d, 1.0);
    for k in [0, 0, keys::ENTR] {
        key(&mut m, &mut d, keys::digit(k));
    }
    run(&mut m, &mut d, 2.0);
    assert_eq!(&d.prog, b"00");
}

#[test]
fn clock_display_counts_in_real_time() {
    let mut m = Agc::new(&rom());
    let mut d = Dsky::default();
    run(&mut m, &mut d, 5.0);
    for k in [keys::VERB, 1, 6, keys::NOUN, 3, 6, keys::ENTR] {
        key(&mut m, &mut d, k);
    }
    run(&mut m, &mut d, 1.0);
    let read = |d: &Dsky| String::from_utf8_lossy(&d.r3).trim().parse::<i32>().unwrap();
    let a = read(&d);
    run(&mut m, &mut d, 3.0);
    let b = read(&d);
    // R3 jsou setiny sekundy; za 3 s přibude ~300.
    assert!((b - a - 300).abs() <= 25, "a={a} b={b}");
}
