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
    for k in [keys::VERB, 3, 7, keys::ENTR] { key(&mut m, &mut d, k); }
    run(&mut m, &mut d, 1.0);
    for k in [keys::digit(6), keys::digit(3), keys::ENTR] { key(&mut m, &mut d, k); }
    let dpv = |m: &Agc, n: &str, k: usize, scale: f64| { let b = sym(n) + 2*k; frac_of_dp(m.peek(b), m.peek(b+1)) * scale };
    let n_steps = (400.0 * MCT_PER_SECOND) as u64;
    let mut hits = 0;
    for _ in 0..n_steps {
        m.step(); while let Some(o) = m.outputs.pop_front() { d.feed(o); }
        if m.reg(REG_Z) == 0o3102 && (m.reg(REG_BB) >> 10) & 0o37 == 0o32 {
            hits += 1;
            let rgu: Vec<f64> = (0..3).map(|k| dpv(&m, "RGU", k, 16777216.0)).collect();
            let vgu: Vec<f64> = (0..3).map(|k| dpv(&m, "VGU", k, 102400.0)).collect();
            let b = 301usize;
            let td = dp_unpack(m.peek(b + 32), m.peek(b + 33)) as f64 / 100.0;
            let tat = dp_unpack(m.peek(b + 12), m.peek(b + 13)) as f64 / 100.0;
            let rr: Vec<f64> = (0..3).map(|k| frac_of_dp(m.peek(b + 14 + 2*k), m.peek(b + 15 + 2*k)) * 134217728.0).collect();
            let vv: Vec<f64> = (0..3).map(|k| frac_of_dp(m.peek(b + 20 + 2*k), m.peek(b + 21 + 2*k)) * 3200.0).collect();
            let rn: Vec<f64> = (0..3).map(|k| frac_of_dp(m.peek(sym("RN") + 2*k), m.peek(sym("RN") + 2*k+1)) * 134217728.0).collect();
            println!("   RATT1={:.0?} VATT1={:.1?} RN={:.0?} PIPTIME={:.1}", rr, vv, rn, dp_unpack(m.peek(sym("PIPTIME")), m.peek(sym("PIPTIME")+1)) as f64/100.0);
            if hits <= 1 { let w: Vec<String> = (0..46).map(|k| format!("{:o}", m.peek(b + k))).collect(); println!("   VACDUMP {}", w.join(" ")); }
            println!("   PD: TDEC1={:.2} TAT={:.2} PUSHLOC={:o}", td, tat, m.peek(sym("PUSHLOC")));
            println!("DDUMCALC #{} t={:.1} A={:o} TDEC1={:.2} PIPT1={:.2} RGU={:.0?} VGU={:.1?}", hits, agc_cs(&m)/100.0, m.reg(REG_A),
                dp_unpack(m.peek(sym("TDEC1")), m.peek(sym("TDEC1")+1)) as f64/100.0,
                dp_unpack(m.peek(sym("PIPTIME1")), m.peek(sym("PIPTIME1")+1)) as f64/100.0, rgu, vgu);
        }
    }
}
