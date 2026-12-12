use agc::*;
use lander::{fixed::*, init::*, scenario};

fn run(m: &mut Agc, d: &mut Dsky, secs: f64) {
    let n = (secs * MCT_PER_SECOND) as u64;
    for _ in 0..n { m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); } }
}
fn key(m: &mut Agc, d: &mut Dsky, k: u16) { m.press_key(k); run(m, d, 0.3); }
fn status(m: &Agc, d: &Dsky, tag: &str) {
    let f = sym("FAILREG");
    println!("[{}] t={:.0}s lamps12={:o} FAIL={:o} {:o} {:o}\n{}\n", tag, agc_cs(m) / 100.0, d.lamps12, m.peek(f), m.peek(f + 1), m.peek(f + 2), d.text());
}
fn main() {
    let rom = std::fs::read("rom/Luminary099.bin").unwrap();
    let mut m = Agc::new(&rom);
    let mut d = Dsky::default();
    m.set_input(0o30, m.get_input(0o30) & !0o400);
    run(&mut m, &mut d, 20.0);
    let sc = scenario::build(agc_cs(&m) + 200.0);
    load_p63_state(&mut m, &sc);
    load_padload(&mut m);
    println!("r0={:?} |r|={:.0} |v|={:.1}", sc.r0, sc.r0.norm(), sc.v0.norm());
    println!("X pre FAIL={:o}", m.peek(sym("FAILREG")));
    for k in [keys::VERB, 3, 7, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 1.0);
    for k in [keys::digit(6), keys::digit(3), keys::ENTR] { key(&mut m, &mut d, k); }
    let dpv = |m: &Agc, n: &str, k: usize, scale: f64| { let b = sym(n) + 2*k; frac_of_dp(m.peek(b), m.peek(b+1)) * scale };
    println!("FLAGWRD8={:o} FLAGWRD3={:o} FLAGWRD9={:o} PBODY={:o}", m.peek(sym("FLAGWRD8")), m.peek(sym("FLAGWRD3")), m.peek(sym("FLAGWRD9")), m.peek(sym("PBODY")));
    let n_steps = (60.0 * MCT_PER_SECOND) as u64;
    let rd = |m: &Agc, n: &str| dp_unpack(m.peek(sym(n)), m.peek(sym(n)+1)) as f64 / 100.0;
    let vecs = |m: &Agc, n: &str, sc: f64| -> Vec<f64> { (0..3).map(|k| frac_of_dp(m.peek(sym(n)+2*k), m.peek(sym(n)+2*k+1)) * sc).collect() };
    let fv = |m: &Agc, n: &str, k: usize| frac_of_dp(m.peek(sym(n)+2*k), m.peek(sym(n)+2*k+1));
    let mut cnt = 0;
    for _ in 0..(1.0*MCT_PER_SECOND) as u64 {
        m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); }
        if m.reg(REG_Z) == 1899 && ((m.reg(REG_BB) >> 10) & 0o37) == 0o31 {
            cnt += 1;
            if cnt < 0 {
                let g = |n: &str| (0..3).map(|k| fv(&m, n, k)).collect::<Vec<_>>();
                println!("X ROOTPSRS t={:.1} R*2^24={:.0?} LAND*2^24={:.0?} V={:.5?} RGU={:.5?} VGU={:.5?} RDG={:.5?} VDG={:.5?} TTF8={:.6} TABLTTF={:.6?}", agc_cs(&m)/100.0,
                    g("R").iter().map(|x| x*16777216.0).collect::<Vec<_>>(), g("LAND").iter().map(|x| x*16777216.0).collect::<Vec<_>>(), g("V"), g("RGU"), g("VGU"), g("RDG"), g("VDG"), fv(&m,"TTF/8",0), (0..4).map(|k| fv(&m,"TABLTTF",k)).collect::<Vec<_>>());
            }
        }
    }
    for i in 0..30 { run(&mut m, &mut d, 10.0);
        let tig = dp_unpack(m.peek(sym("TIG")), m.peek(sym("TIG")+1)) as f64 / 100.0;
        let f = sym("FAILREG");
        println!("X t={:.0} TIG={:.1} NIGN={} FAIL={:o} TDEC1={:.1}", agc_cs(&m)/100.0, tig, m.peek(sym("NIGNLOOP")), m.peek(f+1), rd(&m,"TDEC1"));
        if i % 5 == 4 { println!("X {}", d.text().replace('\n', " | ")); }
    }
}
