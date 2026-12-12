//! Emulátor Apollo Guidance Computeru (Block II) – vlastní implementace.
//!
//! Slovo paměti je 15 bitů (+ sudá parita, kterou nesimulujeme). Registry
//! A, L, Q mají 16 bitů (bit 16 je přetečení), ostatní 15 bitů.
//! Jedna volání `step()` odpovídá jednomu strojovému cyklu (MCT, 11,72 µs).

use std::collections::VecDeque;

pub const MCT_PER_SECOND: f64 = 85333.333; // 1 024 000 / 12

// Čísla registrů v adresách 0..0o60 (erasable bank 0).
pub const REG_A: usize = 0;
pub const REG_L: usize = 1;
pub const REG_Q: usize = 2;
pub const REG_EB: usize = 3;
pub const REG_FB: usize = 4;
pub const REG_Z: usize = 5;
pub const REG_BB: usize = 6;
pub const REG_ZERO: usize = 7;
pub const REG_ARUPT: usize = 0o10;
pub const REG_LRUPT: usize = 0o11;
pub const REG_QRUPT: usize = 0o12;
pub const REG_ZRUPT: usize = 0o15;
pub const REG_BBRUPT: usize = 0o16;
pub const REG_BRUPT: usize = 0o17;
pub const REG_CYR: usize = 0o20;
pub const REG_SR: usize = 0o21;
pub const REG_CYL: usize = 0o22;
pub const REG_EDOP: usize = 0o23;
pub const REG_TIME2: usize = 0o24;
pub const REG_TIME1: usize = 0o25;
pub const REG_TIME3: usize = 0o26;
pub const REG_TIME4: usize = 0o27;
pub const REG_TIME5: usize = 0o30;
pub const REG_TIME6: usize = 0o31;

const REG16: usize = 3; // adresy < 3 jsou 16bitové (A, L, Q)

const P0: u16 = 0;
const M0: u16 = 0o77777;
const P1: u16 = 1;
const M1: u16 = 0o77776;

/// Doba trvání instrukcí minus 1 (podle horních 5 bitů instrukce).
const TIMING: [u8; 32] = [
    0, 0, 0, 0, 1, 0, 0, 0, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
const TIMING_EXTRA: [u8; 32] = [
    1, 1, 1, 1, 5, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 2, 2, 2, 2,
];

#[inline]
fn sign_extend(w: u16) -> u16 {
    (w & 0o77777) | ((w << 1) & 0o100000)
}
#[inline]
fn overflow_corrected(v: u16) -> u16 {
    (v & 0o37777) | ((v >> 1) & 0o40000)
}
/// +1, -1 nebo +0 podle přetečení 16bitové hodnoty.
#[inline]
fn overflow_of(v: u16) -> u16 {
    match v & 0o140000 {
        0o40000 => P1,
        0o100000 => M1,
        _ => P0,
    }
}
#[inline]
fn add_sp16(a: u16, b: u16) -> u16 {
    let mut s = a as u32 + b as u32;
    if s & 0o200000 != 0 {
        s += 1;
        s &= 0o177777;
    }
    s as u16
}
#[inline]
fn abs_sp(v: u16) -> u16 {
    if v & 0o40000 != 0 {
        !v & 0o77777
    } else {
        v
    }
}
#[inline]
fn negate_sp(v: u16) -> u16 {
    !v & 0o77777
}
fn agc2cpu(v: u16) -> i32 {
    let v = v as i32;
    if v & 0o40000 != 0 {
        -(0o37777 & !v)
    } else {
        v & 0o37777
    }
}
fn cpu2agc(v: i32) -> u16 {
    if v < 0 {
        (0o77777 & !(-v)) as u16
    } else {
        (0o77777 & v) as u16
    }
}
fn agc2cpu2(v: i64) -> i64 {
    if v & 0o2000000000 != 0 {
        -(0o1777777777 & !v)
    } else {
        v & 0o1777777777
    }
}
fn cpu2agc2(v: i64) -> i64 {
    if v < 0 {
        0o3777777777 & !(0o1777777777 & (-v))
    } else {
        0o1777777777 & v
    }
}

/// Dvojslovo (MSW, LSW) -> 29bitová hodnota se znaménkovým rozšířením.
fn sp_to_decent(msb: u16, lsb: u16) -> i64 {
    let (mut msb, mut lsb) = (msb, lsb);
    if msb == P0 || msb == M0 {
        let mut v = sign_extend(lsb) as i64;
        if v & 0o100000 != 0 {
            v |= !0o177777i64;
        }
        return 0o7777777777 & v;
    }
    if (0o40000 & lsb) != (0o40000 & msb) {
        if lsb == P0 || lsb == M0 {
            lsb = if 0o40000 & msb == 0 { P0 } else { M0 };
        } else {
            let complement = 0o40000 & msb != 0;
            if complement {
                msb = !msb & 0o77777;
                lsb = !lsb & 0o77777;
            }
            msb -= 1;
            lsb = (lsb + 0o40000 + P1) & 0o77777;
            if complement {
                msb = !msb & 0o77777;
                lsb = !lsb & 0o77777;
            }
        }
    }
    let mut v = (0o3777740000i64 & ((msb as i64) << 14)) | (0o37777 & lsb as i64);
    if 0o2000000000 & v != 0 {
        v |= 0o4000000000;
    }
    v
}
fn decent_to_sp(d: i64) -> (u16, u16) {
    let sign = d & 0o4000000000 != 0;
    let mut lsb = (0o37777 & d) as u16;
    if sign {
        lsb |= 0o40000;
    }
    let msb = overflow_corrected((0o177777 & (d >> 14)) as u16);
    (msb, lsb)
}

/// Obraz kanálu ven (výstupní kanály CPU).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Output {
    pub channel: u16,
    pub value: u16,
}

pub struct Agc {
    pub erasable: [[u16; 256]; 8],
    pub fixed: Vec<[u16; 1024]>,
    pub input: [u16; 512],
    pub out10: [u16; 16],
    out7: u16,
    pub outputs: VecDeque<Output>,

    pub cycles: u64,
    next_z: u16,
    extra_code: bool,
    index_value: u16,
    substitute: bool,
    pub in_isr: bool,
    pub allow_interrupt: bool,
    pub interrupt_requests: [bool; 11],
    pend_flag: bool,
    pend_delay: u8,
    extra_delay: u8,
    scaler: u32,
    scaler1: u16,
    scaler2: u16,
    downlink: u8,
    downrupt_time: Option<u64>,
    pub restart_light: bool,
}

impl Agc {
    /// Vytvoří počítač a nahraje ROM (big-endian 16bitová slova, bity 15..1 data).
    pub fn new(rom: &[u8]) -> Agc {
        let banks = rom.len() / 2048;
        let mut fixed = vec![[0u16; 1024]; banks.max(36)];
        for (i, ch) in rom.chunks_exact(2).enumerate() {
            let raw = ((ch[0] as u16) << 8) | ch[1] as u16;
            // V souboru jsou banky seřazeny 2, 3, 0, 1, 4, 5, ... 35.
            let fb = i / 1024;
            let bank = match fb {
                0 => 2,
                1 => 3,
                2 => 0,
                3 => 1,
                n => n,
            };
            fixed[bank][i % 1024] = raw >> 1;
        }
        let mut a = Agc {
            erasable: [[0; 256]; 8],
            fixed,
            input: [0; 512],
            out10: [0; 16],
            out7: 0,
            outputs: VecDeque::new(),
            cycles: 0,
            next_z: 0,
            extra_code: false,
            index_value: 0,
            substitute: false,
            in_isr: false,
            allow_interrupt: true,
            interrupt_requests: [false; 11],
            pend_flag: false,
            pend_delay: 0,
            extra_delay: 0,
            scaler: 0,
            scaler1: 0,
            scaler2: 0,
            downlink: 0,
            downrupt_time: Some(0),
            restart_light: false,
        };
        a.reset();
        a
    }

    /// Stav po zapnutí (GOJAM): Z = 04000.
    pub fn reset(&mut self) {
        self.erasable = [[0; 256]; 8];
        self.erasable[0][REG_Z] = 0o4000;
        self.input = [0; 512];
        self.input[0o30] = 0o37777;
        self.input[0o31] = 0o77777;
        self.input[0o32] = 0o77777;
        self.input[0o33] = 0o77777;
        self.cycles = 0;
        self.allow_interrupt = true;
        self.in_isr = false;
        self.interrupt_requests = [false; 11];
        self.extra_code = false;
        self.index_value = 0;
        self.substitute = false;
        self.pend_flag = false;
        self.pend_delay = 0;
        self.extra_delay = 0;
        self.downrupt_time = Some(0);
        self.downlink = 0;
        self.restart_light = true;
    }

    #[inline]
    fn c(&self, r: usize) -> u16 {
        self.erasable[0][r]
    }
    #[inline]
    fn set_c(&mut self, r: usize, v: u16) {
        self.erasable[0][r] = v;
    }

    pub fn reg(&self, r: usize) -> u16 {
        self.erasable[0][r]
    }

    // ---------------------------------------------------------------- paměť

    /// Přeloží 12bitovou adresu na (je_erasable, banka, offset).
    fn locate(&self, addr: u16) -> (bool, usize, usize) {
        let a = (addr & 0o7777) as usize;
        if a < 0o400 {
            (true, 0, a & 0o377)
        } else if a < 0o1000 {
            (true, 1, a & 0o377)
        } else if a < 0o1400 {
            (true, 2, a & 0o377)
        } else if a < 0o2000 {
            (true, ((self.c(REG_EB) >> 8) & 7) as usize, a & 0o377)
        } else if a < 0o4000 {
            let mut fb = ((self.c(REG_FB) >> 10) & 0o37) as usize;
            if fb & 0o30 == 0o30 && (self.out7 & 0o100) != 0 {
                fb += 0o10;
            }
            (false, fb, a & 0o1777)
        } else if a < 0o6000 {
            (false, 2, a & 0o1777)
        } else {
            (false, 3, a & 0o1777)
        }
    }

    /// Hodnota slova na dané adrese tak, jak je uložena (registry 16bitové).
    fn rd(&self, addr: u16) -> u16 {
        let (er, b, o) = self.locate(addr);
        if er {
            self.erasable[b][o]
        } else {
            self.fixed[b][o]
        }
    }

    /// Zápis do erasable s „editačními“ registry (CYR, SR, CYL, EDOP).
    fn assign(&mut self, addr: u16, value: u16) {
        let (er, b, o) = self.locate(addr);
        if !er {
            return;
        }
        if b == 0 {
            let mut v = value;
            match o {
                REG_Z => self.next_z = value,
                REG_CYR => {
                    v &= 0o77777;
                    v = if v & 1 != 0 { (v >> 1) | 0o40000 } else { v >> 1 };
                }
                REG_SR => {
                    v &= 0o77777;
                    v = if v & 0o40000 != 0 { (v >> 1) | 0o40000 } else { v >> 1 };
                }
                REG_CYL => {
                    v &= 0o77777;
                    v = if v & 0o40000 != 0 { (v << 1) + 1 } else { v << 1 };
                }
                REG_EDOP => {
                    v &= 0o77777;
                    v = (v >> 7) & 0o177;
                }
                REG_ZERO => v = P0,
                _ => {}
            }
            if o >= REG16 || (0o20..=0o23).contains(&o) {
                self.erasable[0][o] = v & 0o77777;
            } else {
                self.erasable[0][o] = v & 0o177777;
            }
        } else {
            self.erasable[b][o] = value & 0o77777;
        }
    }

    /// 16bitová hodnota operandu: registry A/L/Q celé, ostatní rozšířeně o znaménko.
    fn operand16(&self, addr: u16) -> u16 {
        if (addr as usize) < REG16 {
            self.c(addr as usize)
        } else {
            sign_extend(self.rd(addr))
        }
    }

    // ------------------------------------------------------------ kanály I/O

    fn read_io(&self, ch: u16) -> u16 {
        if ch > 0o777 {
            return 0;
        }
        if ch == REG_L as u16 || ch == REG_Q as u16 {
            return self.c(ch as usize);
        }
        self.input[ch as usize]
    }

    fn write_io(&mut self, ch: u16, mut value: u16) {
        value &= 0o77777;
        if ch > 0o777 {
            return;
        }
        if ch == REG_L as u16 || ch == REG_Q as u16 {
            self.set_c(ch as usize, value);
        }
        if ch == 0o10 {
            self.out10[((value >> 11) & 0o17) as usize] = value;
        } else if ch == 0o33 {
            value = (self.input[0o33] & 0o76000) | (value & 0o1777);
        }
        if ch == 7 {
            self.out7 = value & 0o160;
            value = self.out7;
        }
        self.input[ch as usize] = value;
    }

    fn cpu_write_io(&mut self, ch: u16, mut value: u16) {
        if ch == 0o13 {
            value &= 0o43777;
        }
        if ch == 0o33 {
            self.input[0o33] |= 0o76000;
            value = self.input[0o33];
        } else if ch == 0o77 {
            value = 0;
        } else if ch == 0o11 && value & 0o1000 != 0 {
            self.restart_light = false;
        }
        self.write_io(ch, value);
        self.outputs.push_back(Output { channel: ch, value: value & 0o77777 });
        if ch == 0o34 {
            self.downlink |= 1;
        } else if ch == 0o35 {
            self.downlink |= 2;
        }
        if self.downlink == 3 {
            self.downrupt_time = Some(self.cycles + (MCT_PER_SECOND / 50.0) as u64);
            self.downlink = 0;
        }
    }

    /// Hostitel nastaví vstupní kanál (např. DSKY klávesu nebo diskrétní signály).
    pub fn set_input(&mut self, ch: u16, value: u16) {
        self.input[ch as usize & 0o777] = value & 0o77777;
    }
    pub fn get_input(&self, ch: u16) -> u16 {
        self.input[ch as usize & 0o777]
    }

    /// Stisk klávesy DSKY: kód do kanálu 015 a KEYRUPT1.
    pub fn press_key(&mut self, code: u16) {
        self.input[0o15] = code & 0o37;
        self.interrupt_requests[5] = true;
    }

    /// PRO (kanál 032 bit 14, aktivní v nule).
    pub fn set_pro(&mut self, pressed: bool) {
        if pressed {
            self.input[0o32] &= !0o20000;
        } else {
            self.input[0o32] |= 0o20000;
        }
    }

    pub fn request_interrupt(&mut self, n: usize) {
        if (1..=10).contains(&n) {
            self.interrupt_requests[n] = true;
        }
    }

    // --------------------------------------------------- vstupní čítače (host)

    fn pinc(&mut self, r: usize) -> bool {
        let i = self.c(r);
        if i == 0o37777 {
            self.set_c(r, P0);
            true
        } else {
            let mut n = (i + 1) & 0o77777;
            if n == M0 {
                n = P1; // přechod -0 -> +1
            }
            self.set_c(r, n);
            false
        }
    }
    fn minc(&mut self, r: usize) -> bool {
        let i = self.c(r);
        if i == 0o40000 {
            self.set_c(r, M0);
            true
        } else {
            let mut n = (i.wrapping_sub(1)) & 0o77777;
            if n == M0 {
                n = M1; // přechod +0 -> -1
            }
            self.set_c(r, n);
            false
        }
    }
    fn pcdu(&mut self, r: usize) -> bool {
        let i = self.c(r);
        self.set_c(r, i.wrapping_add(1) & 0o77777);
        i == 0o77777
    }
    fn mcdu(&mut self, r: usize) -> bool {
        let i = self.c(r);
        self.set_c(r, i.wrapping_sub(1) & 0o77777);
        i == 0
    }
    /// DINC: vrací (zero_out, výstupní puls 'P'/'M'/'Z').
    fn dinc(&mut self, r: usize) -> bool {
        let i = self.c(r);
        if i == P0 || i == M0 {
            true
        } else if i & 0o40000 != 0 {
            self.set_c(r, add_sp16(sign_extend(i), sign_extend(P1)) & 0o77777);
            false
        } else {
            self.set_c(r, add_sp16(sign_extend(i), sign_extend(M1)) & 0o77777);
            false
        }
    }

    /// Připočte puls čítači z vnějšku (PIPA, CDU, radar...). `kind`:
    /// 0 PINC, 1 PCDU, 2 MINC, 3 MCDU.
    pub fn count(&mut self, reg: usize, kind: u8) {
        match kind {
            0 => {
                self.pinc(reg);
            }
            1 => {
                self.pcdu(reg);
            }
            2 => {
                self.minc(reg);
            }
            _ => {
                self.mcdu(reg);
            }
        }
    }

    // ------------------------------------------------------------- DV (hrubá)

    fn simulate_dv(&mut self, divisor: u16) {
        let mut a = self.c(REG_A);
        let mut l = self.c(REG_L);
        let mut divisor = divisor;
        let mut dividend_sign = a & 0o100000;
        if dividend_sign == 0 {
            a = !a;
        }
        if a == 0o177777 {
            dividend_sign = l & 0o100000;
        }
        if dividend_sign != 0 {
            l = !l;
        }
        l = add_sp16(l, 0o40000);
        if overflow_of(l) != P1 {
            a = add_sp16(a, 1);
        }
        let mut remainder = a;
        let divisor_sign = divisor & 0o100000;
        if divisor_sign != 0 {
            divisor = !divisor;
        }
        let quotient_sign = l & 0o100000;
        let mut quotient: u16 = quotient_sign | ((l & 0o37777) << 1) | (quotient_sign >> 15);
        for _ in 0..14 {
            quotient <<= 1;
            let rs = remainder & 0o100000;
            remainder = rs | ((remainder & 0o37777) << 1);
            if quotient & 0o100000 == 0 {
                remainder |= rs >> 15;
            }
            let sum = add_sp16(remainder, divisor);
            if sum & 0o100000 != 0 {
                quotient |= 1;
                remainder = sum;
            }
        }
        let a_out = quotient_sign | (quotient & 0o77777);
        self.set_c(REG_A, if dividend_sign != divisor_sign { !a_out } else { a_out });
        self.set_c(REG_L, if dividend_sign != 0 { remainder } else { !remainder });
    }

    // ------------------------------------------------------------ jeden cyklus

    /// Provede jeden strojový cyklus.
    pub fn step(&mut self) {
        if let Some(t) = self.downrupt_time {
            if self.cycles >= t {
                self.interrupt_requests[8] = true;
                self.downrupt_time = None;
            }
        }
        if self.cycles == 0 {
            self.restart_light = true;
        }
        self.cycles += 1;
        self.scaler += 3;

        if self.extra_delay > 0 {
            self.extra_delay -= 1;
            return;
        }
        if self.pend_flag && self.pend_delay > 0 {
            self.pend_delay -= 1;
            return;
        }

        // Časovače: základ 1/3200 s = 80/3 cyklu.
        while self.scaler >= 80 {
            self.scaler -= 80;
            self.scaler1 = (self.scaler1 + 1) & 0o37777;
            if self.scaler1 == 0 {
                self.scaler2 = (self.scaler2 + 1) & 0o37777;
            }
            let ph = self.scaler1 & 0o37;
            if ph == 0o20 {
                self.extra_delay += 1;
                if self.pinc(REG_TIME1) {
                    self.extra_delay += 1;
                    self.pinc(REG_TIME2);
                }
                self.extra_delay += 1;
                if self.pinc(REG_TIME3) {
                    self.interrupt_requests[3] = true;
                }
            }
            if ph == 0 {
                self.extra_delay += 1;
                if self.pinc(REG_TIME5) {
                    self.interrupt_requests[2] = true;
                }
            }
            if ph == 0o10 {
                self.extra_delay += 1;
                if self.pinc(REG_TIME4) {
                    self.interrupt_requests[4] = true;
                }
            }
            if self.input[0o13] & 0o40000 != 0 && self.scaler1 & 1 == 1 {
                self.extra_delay += 1;
                if self.dinc(REG_TIME6) {
                    self.interrupt_requests[1] = true;
                    let v = self.input[0o13] & 0o37777;
                    self.cpu_write_io(0o13, v);
                }
            }
            if self.extra_delay > 0 {
                self.extra_delay -= 1;
                return;
            }
        }

        let cur_eb = self.c(REG_EB);
        let cur_fb = self.c(REG_FB);
        let cur_bb = self.c(REG_BB);
        let acc = self.c(REG_A) & 0o177777;
        let overflow = overflow_of(acc) != P0;

        let pc = self.c(REG_Z) & 0o7777;
        let word = self.rd(pc);
        let instr_raw = if self.substitute {
            self.c(REG_BRUPT)
        } else {
            overflow_corrected(add_sp16(sign_extend(self.index_value), sign_extend(word)))
        };
        let instr = instr_raw & 0o77777;
        let extra = self.extra_code;
        let mut xop = instr >> 9;
        if extra {
            xop |= 0o100;
        }
        let quarter = instr & !0o1777;
        let a12 = instr & 0o7777;
        let a10 = instr & 0o1777;
        let a9 = instr & 0o777;

        // ---- přerušení
        if (self.allow_interrupt
            && !self.in_isr
            && !self.extra_code
            && !self.pend_flag
            && !overflow
            && instr != 3
            && instr != 4
            && instr != 6)
            || xop == 0o107
        {
            let mut taken = false;
            for i in 1..=10usize {
                if self.interrupt_requests[i] {
                    self.interrupt_requests[i] = false;
                    self.next_z = 0o4000 + 4 * i as u16;
                    taken = true;
                    break;
                }
            }
            if !taken && xop == 0o107 {
                self.next_z = 0;
                taken = true;
            }
            if taken {
                self.set_c(REG_ZRUPT, pc.wrapping_add(1));
                self.set_c(REG_BRUPT, instr);
                self.extra_code = false;
                self.index_value = P0;
                self.substitute = false;
                self.in_isr = true;
                self.extra_delay += 1;
                self.finish(cur_eb, cur_fb, cur_bb, false);
                return;
            }
        }

        // ---- vícecyklové instrukce
        if !self.pend_flag {
            let idx = (quarter >> 10) as usize;
            let t = if self.extra_code { TIMING_EXTRA[idx] } else { TIMING[idx] };
            if t > 0 {
                self.pend_flag = true;
                self.pend_delay = t - 1;
                return;
            }
        } else {
            self.pend_flag = false;
        }

        self.index_value = P0;
        self.substitute = false;
        self.next_z = self.c(REG_Z).wrapping_add(1);
        self.set_c(REG_Z, self.next_z);

        let mut keep_extra = false;
        let acc16 = acc;

        match xop {
            0o000..=0o007 => {
                // TC
                match a12 {
                    3 => self.allow_interrupt = true,
                    4 => self.allow_interrupt = false,
                    6 => {
                        self.extra_code = true;
                        keep_extra = true;
                    }
                    _ => {
                        if a12 as usize != REG_Q {
                            let nz = self.next_z;
                            self.set_c(REG_Q, nz);
                        }
                        self.next_z = a12;
                    }
                }
            }
            0o010 | 0o011 => {
                // CCS
                let op16: u16;
                let mut val_ov = P0;
                if (a10 as usize) < REG16 {
                    let v = self.c(a10 as usize) & 0o177777;
                    op16 = overflow_corrected(v);
                    val_ov = overflow_of(v);
                    // diminished absolute value 16 bit
                    let mut x = v;
                    if x & 0o100000 != 0 {
                        x = !x & 0o177777;
                    }
                    let d = if x > 1 { x - 1 } else { P0 };
                    self.set_c(REG_A, d);
                } else {
                    let w = self.rd(a10) & 0o77777;
                    op16 = w;
                    let mut x = w;
                    if x & 0o40000 != 0 {
                        x = !x & 0o37777;
                    }
                    let d = if x > 1 { x - 1 } else { P0 };
                    self.set_c(REG_A, d);
                    self.assign(a10, w);
                }
                if (a10 as usize) < REG16 && val_ov == P1 {
                    self.next_z += 0;
                } else if (a10 as usize) < REG16 && val_ov == M1 {
                    self.next_z += 2;
                } else if op16 == P0 {
                    self.next_z += 1;
                } else if op16 == M0 {
                    self.next_z += 3;
                } else if op16 & 0o40000 != 0 {
                    self.next_z += 2;
                }
            }
            0o012..=0o017 => {
                // TCF
                self.next_z = a12;
            }
            0o020 | 0o021 => {
                // DAS
                if a10 as usize == REG_L {
                    // DDOUBL
                    let l16 = self.c(REG_L) & 0o177777;
                    let mut lsw = add_sp16(l16, l16);
                    let mut msw = add_sp16(acc16, acc16);
                    if lsw & 0o140000 == 0o40000 {
                        msw = add_sp16(msw, P1);
                    } else if lsw & 0o140000 == 0o100000 {
                        msw = add_sp16(msw, sign_extend(M1));
                    }
                    lsw = overflow_corrected(lsw);
                    self.set_c(REG_A, msw & 0o177777);
                    self.set_c(REG_L, sign_extend(lsw) & 0o177777);
                } else {
                    let l16 = self.c(REG_L) & 0o177777;
                    let mut lsw = add_sp16(l16, self.operand16(a10));
                    let hi_addr = a10.wrapping_sub(1);
                    let mut msw = add_sp16(acc16, self.operand16(hi_addr));
                    if lsw & 0o140000 == 0o40000 {
                        msw = add_sp16(msw, P1);
                    } else if lsw & 0o140000 == 0o100000 {
                        msw = add_sp16(msw, sign_extend(M1));
                    }
                    lsw = overflow_corrected(lsw);
                    let a_new = match msw & 0o140000 {
                        0o100000 => sign_extend(M1),
                        0o40000 => P1,
                        _ => P0,
                    };
                    self.set_c(REG_A, a_new);
                    self.set_c(REG_L, P0);
                    if (a10 as usize) < REG16 {
                        self.set_c(a10 as usize, sign_extend(lsw));
                    } else {
                        self.assign(a10, lsw);
                    }
                    if a10 == 0 {
                    } else if (a10 as usize) < REG16 + 1 {
                        self.set_c(a10 as usize - 1, msw);
                    } else {
                        self.assign(hi_addr, overflow_corrected(msw));
                    }
                }
            }
            0o022 | 0o023 => {
                // LXCH
                if a10 as usize == REG_L {
                } else if a10 as usize == REG_ZERO {
                    self.set_c(REG_L, P0);
                } else if (a10 as usize) < REG16 {
                    // nedosažitelné (A, Q)
                    let l = self.c(REG_L);
                    let v = self.c(a10 as usize);
                    self.set_c(REG_L, v);
                    self.set_c(a10 as usize, l);
                } else if (a10 as usize) < 0o40 {
                    // registry 3..0o37 jsou v bance 0 – stejně jako běžné slovo, ale s editací
                    let l = self.c(REG_L);
                    let w = self.rd(a10);
                    self.assign(a10, overflow_corrected(l));
                    self.set_c(REG_L, sign_extend(w));
                    if a10 as usize == REG_Z {
                        // Z byl zapsán přes assign (next_z)
                    }
                } else {
                    let w = self.rd(a10);
                    let l = self.c(REG_L);
                    self.assign(a10, overflow_corrected(l));
                    self.set_c(REG_L, sign_extend(w));
                }
            }
            0o024 | 0o025 => {
                // INCR
                if (a10 as usize) < REG16 {
                    let v = add_sp16(P1, self.c(a10 as usize) & 0o177777);
                    self.set_c(a10 as usize, v);
                } else {
                    let sum = add_sp16(P1, sign_extend(self.rd(a10)));
                    self.assign(a10, overflow_corrected(sum));
                    self.incr_interrupt(a10, sum);
                }
            }
            0o026 | 0o027 => {
                // ADS
                let s = if a10 as usize == REG_A {
                    add_sp16(acc16, acc16)
                } else {
                    add_sp16(acc16, self.operand16(a10))
                };
                self.set_c(REG_A, s);
                if a10 as usize == REG_A {
                } else if (a10 as usize) < REG16 {
                    self.set_c(a10 as usize, s);
                } else {
                    self.assign(a10, overflow_corrected(s));
                }
            }
            0o030..=0o037 => {
                // CA
                if a12 as usize == REG_A {
                } else if (a12 as usize) < REG16 {
                    let v = self.c(a12 as usize);
                    self.set_c(REG_A, v);
                } else {
                    let w = self.rd(a12);
                    self.set_c(REG_A, sign_extend(w));
                    self.assign(a12, w);
                }
            }
            0o040..=0o047 => {
                // CS
                if a12 as usize == REG_A {
                    self.set_c(REG_A, !acc16);
                } else if (a12 as usize) < REG16 {
                    let v = !self.c(a12 as usize);
                    self.set_c(REG_A, v);
                } else {
                    let w = self.rd(a12);
                    self.set_c(REG_A, sign_extend(negate_sp(w)));
                    self.assign(a12, w);
                }
            }
            0o050 | 0o051 | 0o150..=0o157 => {
                if (xop == 0o050 || xop == 0o051) && a10 == 0o17 {
                    self.resume();
                } else if (0o150..=0o157).contains(&xop) && a12 == (0o17 << 1) {
                    self.resume();
                } else {
                    let ad = if xop < 0o100 { a10 } else { a12 };
                    if (ad as usize) < REG16 {
                        self.index_value = overflow_corrected(self.c(ad as usize));
                    } else {
                        self.index_value = self.rd(ad);
                    }
                    if xop >= 0o100 {
                        keep_extra = true;
                    }
                }
            }
            0o052 | 0o053 => {
                // DXCH
                if a10 as usize == REG_L {
                    let l = self.c(REG_L);
                    self.set_c(REG_L, sign_extend(overflow_corrected(l)));
                } else {
                    let lo = self.operand16(a10);
                    let l = self.c(REG_L);
                    if (a10 as usize) < REG16 {
                        self.set_c(a10 as usize, l);
                    } else {
                        self.assign(a10, overflow_corrected(l));
                    }
                    self.set_c(REG_L, lo);
                    let l2 = self.c(REG_L);
                    self.set_c(REG_L, sign_extend(overflow_corrected(l2)));
                    let hi_addr = a10.wrapping_sub(1);
                    let hi = self.operand16(hi_addr);
                    let a = self.c(REG_A);
                    if (a10 as usize) < REG16 + 1 {
                        self.set_c(a10 as usize - 1, a);
                    } else {
                        self.assign(hi_addr, overflow_corrected(a));
                    }
                    self.set_c(REG_A, hi);
                }
            }
            0o054 | 0o055 => {
                // TS
                if a10 as usize == REG_A {
                    if overflow {
                        self.next_z = self.next_z.wrapping_add(1);
                    }
                } else if a10 as usize == REG_Z {
                    self.next_z = 0o77777 & acc16;
                    if overflow {
                        self.set_c(REG_A, sign_extend(overflow_of(acc16)));
                    }
                } else {
                    if (a10 as usize) < REG16 {
                        self.set_c(a10 as usize, acc16);
                    } else {
                        self.assign(a10, overflow_corrected(acc16));
                    }
                    if overflow {
                        self.set_c(REG_A, sign_extend(overflow_of(acc16)));
                        self.next_z = self.next_z.wrapping_add(1);
                    }
                }
            }
            0o056 | 0o057 => {
                // XCH
                if a10 as usize == REG_A {
                } else if (a10 as usize) < REG16 {
                    let v = self.c(a10 as usize);
                    self.set_c(REG_A, v);
                    self.set_c(a10 as usize, acc16);
                } else {
                    let w = self.rd(a10);
                    self.set_c(REG_A, sign_extend(w));
                    self.assign(a10, overflow_corrected(acc16));
                }
            }
            0o060..=0o067 => {
                // AD
                let s = if a12 as usize == REG_A {
                    add_sp16(acc16, acc16)
                } else if (a12 as usize) < REG16 {
                    add_sp16(acc16, self.c(a12 as usize) & 0o177777)
                } else {
                    let w = self.rd(a12);
                    let s = add_sp16(acc16, sign_extend(w));
                    self.assign(a12, w);
                    s
                };
                self.set_c(REG_A, s);
            }
            0o070..=0o077 => {
                // MASK
                if (a12 as usize) < REG16 {
                    let v = acc16 & self.c(a12 as usize);
                    self.set_c(REG_A, v);
                } else {
                    let w = self.rd(a12);
                    let v = overflow_corrected(acc16) & w;
                    self.set_c(REG_A, sign_extend(v));
                }
            }
            // ------------------------------------------------ extracode
            0o100 => {
                // READ
                let v = if a9 as usize == REG_L || a9 as usize == REG_Q {
                    self.c(a9 as usize)
                } else {
                    sign_extend(self.read_io(a9))
                };
                self.set_c(REG_A, v);
            }
            0o101 => {
                // WRITE
                if a9 as usize == REG_L || a9 as usize == REG_Q {
                    self.set_c(a9 as usize, acc16);
                } else {
                    self.cpu_write_io(a9, overflow_corrected(acc16));
                }
            }
            0o102..=0o106 => {
                // RAND WAND ROR WOR RXOR
                let (op, write) = match xop {
                    0o102 => (0, false),
                    0o103 => (0, true),
                    0o104 => (1, false),
                    0o105 => (1, true),
                    _ => (2, false),
                };
                let f = |a: u16, b: u16| match op {
                    0 => a & b,
                    1 => a | b,
                    _ => a ^ b,
                };
                if a9 as usize == REG_L || a9 as usize == REG_Q {
                    let r = f(acc16, self.c(a9 as usize));
                    self.set_c(REG_A, r);
                    if write {
                        self.set_c(a9 as usize, r);
                    }
                } else {
                    let r = f(overflow_corrected(acc16), self.read_io(a9));
                    if write {
                        self.cpu_write_io(a9, r);
                    }
                    self.set_c(REG_A, sign_extend(r));
                }
            }
            0o107 => {}
            0o110 | 0o111 => self.exec_dv(a10, acc16),
            0o112..=0o117 => {
                // BZF
                if acc16 == 0 || acc16 == 0o177777 {
                    self.next_z = a12;
                }
            }
            0o120 | 0o121 => {
                // MSU
                let (ui, uj): (u32, u32);
                if (a10 as usize) < REG16 {
                    ui = acc16 as u32;
                    uj = (0o177777 & !self.c(a10 as usize)) as u32;
                } else {
                    ui = (0o77777 & overflow_corrected(acc16)) as u32;
                    uj = (0o77777 & !self.rd(a10)) as u32;
                }
                let mut diff = ui + uj + 1;
                if diff & 0o40000 != 0 {
                    diff |= 0o100000;
                    diff -= 1;
                }
                if a10 as usize == REG_Q {
                    self.set_c(REG_A, (diff & 0o177777) as u16);
                } else {
                    self.set_c(REG_A, sign_extend((diff & 0o77777) as u16));
                }
                if (0o20..=0o23).contains(&a10) {
                    let w = self.rd(a10);
                    self.assign(a10, w);
                }
            }
            0o122 | 0o123 => {
                // QXCH
                if a10 as usize == REG_Q {
                } else if a10 as usize == REG_ZERO {
                    self.set_c(REG_Q, P0);
                } else if (a10 as usize) < REG16 {
                    let q = self.c(REG_Q);
                    let v = self.c(a10 as usize);
                    self.set_c(REG_Q, v);
                    self.set_c(a10 as usize, q);
                } else {
                    let w = self.rd(a10);
                    let q = overflow_corrected(self.c(REG_Q));
                    self.set_c(REG_Q, sign_extend(w));
                    self.assign(a10, q);
                }
            }
            0o124 | 0o125 | 0o126 | 0o127 => {
                // AUG / DIM
                let aug = xop < 0o126;
                let op = self.operand16(a10) & 0o177777;
                if !aug && (op == P0 || op == 0o177777) {
                } else {
                    let inc = if aug {
                        if op & 0o100000 == 0 { P1 } else { sign_extend(M1) }
                    } else if op & 0o100000 == 0 {
                        sign_extend(M1)
                    } else {
                        P1
                    };
                    let sum = add_sp16(inc, op);
                    if (a10 as usize) < REG16 {
                        self.set_c(a10 as usize, sum);
                    } else {
                        self.assign(a10, overflow_corrected(sum));
                        if aug {
                            self.incr_interrupt(a10, sum);
                        }
                    }
                }
            }
            0o130..=0o137 => {
                // DCA
                if a12 as usize == REG_L {
                    let l = self.c(REG_L);
                    self.set_c(REG_L, sign_extend(overflow_corrected(l)));
                } else {
                    let lo = self.operand16(a12);
                    self.set_c(REG_L, sign_extend(overflow_corrected(lo)));
                    let hi = self.operand16(a12.wrapping_sub(1));
                    self.set_c(REG_A, hi);
                    if (0o20..=0o23).contains(&a12) {
                        let w = self.rd(a12);
                        self.assign(a12, w);
                    }
                    if (0o21..=0o24).contains(&a12) {
                        let w = self.rd(a12 - 1);
                        self.assign(a12 - 1, w);
                    }
                }
            }
            0o140..=0o147 => {
                // DCS
                if a12 as usize == REG_L {
                    self.set_c(REG_A, !acc16);
                    let l = !self.c(REG_L);
                    self.set_c(REG_L, sign_extend(overflow_corrected(l)));
                } else {
                    let lo = !self.operand16(a12);
                    self.set_c(REG_L, sign_extend(overflow_corrected(lo)));
                    let hi = !self.operand16(a12.wrapping_sub(1));
                    self.set_c(REG_A, hi);
                    if (0o20..=0o23).contains(&a12) {
                        let w = self.rd(a12);
                        self.assign(a12, w);
                    }
                    if (0o21..=0o24).contains(&a12) {
                        let w = self.rd(a12 - 1);
                        self.assign(a12 - 1, w);
                    }
                }
            }
            0o160 | 0o161 => {
                // SU
                let s = if a10 as usize == REG_A {
                    sign_extend(M0)
                } else if (a10 as usize) < REG16 {
                    add_sp16(acc16, 0o177777 & !self.c(a10 as usize))
                } else {
                    let w = self.rd(a10);
                    let s = add_sp16(acc16, sign_extend(negate_sp(w)));
                    self.assign(a10, w);
                    s
                };
                self.set_c(REG_A, s);
            }
            0o162..=0o167 => {
                // BZMF
                if acc16 == 0 || acc16 & 0o100000 != 0 {
                    self.next_z = a12;
                }
            }
            0o170..=0o177 => {
                // MP
                let op = overflow_corrected(acc16);
                let other = if (a12 as usize) < REG16 {
                    overflow_corrected(self.c(a12 as usize))
                } else {
                    self.rd(a12)
                };
                let (ms, ls): (u16, u16);
                if other == P0 || other == M0 {
                    ms = P0;
                    ls = P0;
                } else if op == P0 || op == M0 {
                    if (op == P0 && other & 0o40000 != 0) || (op == M0 && other & 0o40000 == 0) {
                        ms = M0;
                        ls = M0;
                    } else {
                        ms = P0;
                        ls = P0;
                    }
                } else {
                    let prod = agc2cpu(op) as i64 * agc2cpu(other) as i64;
                    let mut p = cpu2agc2(prod);
                    if p & 0o2000000000 != 0 {
                        p |= 0o4000000000;
                    }
                    let (m, l) = decent_to_sp(p);
                    ms = m;
                    ls = l;
                }
                self.set_c(REG_A, sign_extend(ms));
                self.set_c(REG_L, sign_extend(ls));
            }
            _ => {}
        }

        self.finish(cur_eb, cur_fb, cur_bb, keep_extra);
    }

    fn resume(&mut self) {
        self.next_z = self.c(REG_ZRUPT).wrapping_sub(1);
        self.in_isr = false;
        self.substitute = true;
    }

    fn incr_interrupt(&mut self, a10: u16, sum: u16) {
        if overflow_of(sum) == P0 {
            return;
        }
        match a10 as usize {
            REG_TIME1 => {
                self.pinc(REG_TIME2);
            }
            REG_TIME5 => self.interrupt_requests[2] = true,
            REG_TIME3 => self.interrupt_requests[3] = true,
            REG_TIME4 => self.interrupt_requests[4] = true,
            _ => {}
        }
    }

    fn exec_dv(&mut self, a10: u16, acc16: u16) {
        let acc_pair0 = overflow_corrected(acc16);
        let l = self.c(REG_L);
        let dividend = sp_to_decent(acc_pair0, l);
        let (p0, p1) = decent_to_sp(dividend);
        let abs_a = abs_sp(p0);
        let abs_l = abs_sp(p1);
        let a = a10 as usize;
        let div16: u16;
        if a == REG_A {
            let mut d = self.c(REG_A);
            if d & 0o100000 == 0 {
                d = 0o177777 & !d;
            }
            div16 = d;
        } else if a == REG_L {
            let mut d = self.c(REG_L);
            if (abs_a == 0 && self.c(REG_L) & 0o100000 != 0) || (abs_a != 0 && self.c(REG_A) & 0o100000 != 0) {
                d = 0o177777 & !d;
            }
            div16 = sign_extend(overflow_corrected(add_sp16(d, 0o40000)));
        } else if a == REG_Z {
            let mut d = self.c(REG_Z);
            if (abs_a == 0 && self.c(REG_L) & 0o100000 != 0) || (abs_a != 0 && self.c(REG_A) & 0o100000 != 0) {
                d |= 0o100000;
            }
            div16 = d;
        } else if a < REG16 {
            div16 = self.c(a);
        } else {
            div16 = sign_extend(self.rd(a10));
        }
        let abs_k = abs_sp(overflow_corrected(div16));
        if abs_a > abs_k || (abs_a == abs_k && abs_l != P0) || overflow_of(div16) != P0 {
            self.simulate_dv(div16);
        } else if abs_a == 0 && abs_l == 0 {
            let op = if (0o40000 & self.c(REG_L)) == (0o40000 & overflow_corrected(div16)) {
                if abs_k == 0 { 0o37777 } else { P0 }
            } else if abs_k == 0 {
                0o77777 & !0o37777
            } else {
                M0
            };
            self.set_c(REG_A, sign_extend(op));
        } else if abs_a == abs_k && abs_l == P0 {
            let op = if acc_pair0 == overflow_corrected(div16) { 0o37777 } else { 0o77777 & !0o37777 };
            self.set_c(REG_L, sign_extend(acc_pair0));
            self.set_c(REG_A, sign_extend(op));
        } else {
            let dvd = agc2cpu2(dividend);
            let dvs = agc2cpu(overflow_corrected(div16)) as i64;
            let q = dvd / dvs;
            let r = dvd % dvs;
            self.set_c(REG_A, sign_extend(cpu2agc(q as i32)));
            if r == 0 {
                self.set_c(REG_L, if dvd >= 0 { P0 } else { sign_extend(M0) });
            } else {
                self.set_c(REG_L, sign_extend(cpu2agc(r as i32)));
            }
        }
    }

    /// Závěr instrukce: Z, banky, ZERO, opravy přetečení L.
    fn finish(&mut self, cur_eb: u16, cur_fb: u16, cur_bb: u16, keep_extra: bool) {
        if self.pend_flag {
            return;
        }
        self.set_c(REG_ZERO, P0);
        let mut z = self.next_z;
        if !self.substitute {
            z &= 0o7777;
        }
        self.set_c(REG_Z, z);
        if !keep_extra {
            self.extra_code = false;
        }
        let (eb, fb, bb) = (self.c(REG_EB), self.c(REG_FB), self.c(REG_BB));
        if cur_bb != bb {
            self.set_c(REG_FB, bb & 0o76000);
            self.set_c(REG_EB, (bb & 7) << 8);
        } else if cur_eb != eb || cur_fb != fb {
            let nb = (fb & 0o76000) | ((eb & 0o3400) >> 8);
            self.set_c(REG_BB, nb);
        }
        let v = self.c(REG_EB) & 0o3400;
        self.set_c(REG_EB, v);
        let v = self.c(REG_FB) & 0o76000;
        self.set_c(REG_FB, v);
        let v = self.c(REG_BB) & 0o76007;
        self.set_c(REG_BB, v);
        let l = self.c(REG_L);
        self.set_c(REG_L, sign_extend(overflow_corrected(l)));
    }

    pub fn debug_index(&self) -> u16 { self.index_value }
    pub fn debug_extra(&self) -> bool { self.extra_code }

    /// Čas v sekundách od zapnutí.
    pub fn seconds(&self) -> f64 {
        self.cycles as f64 / MCT_PER_SECOND
    }
}

// ----------------------------------------------------------------- DSKY

/// Stav displeje DSKY dekódovaný z kanálu 010 a 011.
#[derive(Clone, Debug, Default)]
pub struct Dsky {
    pub prog: [u8; 2],
    pub verb: [u8; 2],
    pub noun: [u8; 2],
    pub r1: [u8; 5],
    pub r2: [u8; 5],
    pub r3: [u8; 5],
    pub sign: [u8; 3], // bit 1 = +, bit 0 = −
    pub lamps11: u16,
    /// Relé 12 kanálu 010: lampy NO ATT, GIMBAL LOCK, PROG, TRACKER, ALT, VEL, PRIO DISP, NO DAP.
    pub lamps12: u16,
}

/// 7segmentový kód (5 bitů) -> znak ('0'..'9' nebo ' ').
pub fn seg_char(code: u16) -> u8 {
    match code & 0o37 {
        0o25 => b'0',
        0o03 => b'1',
        0o31 => b'2',
        0o33 => b'3',
        0o17 => b'4',
        0o36 => b'5',
        0o34 => b'6',
        0o23 => b'7',
        0o35 => b'8',
        0o37 => b'9',
        _ => b' ',
    }
}

impl Dsky {
    /// Zpracuje výstup do kanálu 010 (relé) a 011 (lampy).
    pub fn feed(&mut self, o: Output) {
        match o.channel {
            0o10 => {
                let v = o.value;
                let l = seg_char(v >> 5);
                let r = seg_char(v);
                let plus = v & 0o2000 != 0;
                match (v >> 11) & 0o17 {
                    11 => self.prog = [l, r],
                    10 => self.verb = [l, r],
                    9 => self.noun = [l, r],
                    8 => self.r1[0] = r,
                    7 => {
                        self.r1[1] = l;
                        self.r1[2] = r;
                        set_sign(&mut self.sign[0], 2, plus);
                    }
                    6 => {
                        self.r1[3] = l;
                        self.r1[4] = r;
                        set_sign(&mut self.sign[0], 1, plus);
                    }
                    5 => {
                        self.r2[0] = l;
                        self.r2[1] = r;
                        set_sign(&mut self.sign[1], 2, plus);
                    }
                    4 => {
                        self.r2[2] = l;
                        self.r2[3] = r;
                        set_sign(&mut self.sign[1], 1, plus);
                    }
                    3 => {
                        self.r2[4] = l;
                        self.r3[0] = r;
                    }
                    2 => {
                        self.r3[1] = l;
                        self.r3[2] = r;
                        set_sign(&mut self.sign[2], 2, plus);
                    }
                    1 => {
                        self.r3[3] = l;
                        self.r3[4] = r;
                        set_sign(&mut self.sign[2], 1, plus);
                    }
                    12 => self.lamps12 = v & 0o3777,
                    _ => {}
                }
            }
            0o11 => self.lamps11 = o.value,
            _ => {}
        }
    }

    pub fn sign_char(&self, i: usize) -> char {
        if self.sign[i] & 2 != 0 {
            '+'
        } else if self.sign[i] & 1 != 0 {
            '-'
        } else {
            ' '
        }
    }

    pub fn comp_acty(&self) -> bool {
        self.lamps11 & 0o2 != 0
    }
    pub fn key_rel(&self) -> bool {
        self.lamps11 & 0o20 != 0
    }
    pub fn vn_flash(&self) -> bool {
        self.lamps11 & 0o40 != 0
    }
    pub fn oper_err(&self) -> bool {
        self.lamps11 & 0o100 != 0
    }
    pub fn text(&self) -> String {
        let s = |a: &[u8]| String::from_utf8_lossy(a).to_string();
        format!(
            "PROG {}  VERB {}  NOUN {}\n R1 {}{}\n R2 {}{}\n R3 {}{}",
            s(&self.prog),
            s(&self.verb),
            s(&self.noun),
            self.sign_char(0),
            s(&self.r1),
            self.sign_char(1),
            s(&self.r2),
            self.sign_char(2),
            s(&self.r3)
        )
    }
}

fn set_sign(s: &mut u8, bit: u8, on: bool) {
    if on {
        *s |= bit;
    } else {
        *s &= !bit;
    }
}

/// Kódy kláves DSKY.
pub mod keys {
    pub const D0: u16 = 16;
    pub const VERB: u16 = 17;
    pub const RSET: u16 = 18;
    pub const KEY_REL: u16 = 25;
    pub const PLUS: u16 = 26;
    pub const MINUS: u16 = 27;
    pub const ENTR: u16 = 28;
    pub const CLR: u16 = 30;
    pub const NOUN: u16 = 31;
    pub fn digit(d: u16) -> u16 {
        if d == 0 { D0 } else { d }
    }
}

/// Tabulka erasable symbolů Luminary 099 (jméno -> plochý index 0..2047),
/// vygenerovaná z výstupu yaYUL (`MAIN.agc.symtab`).
static SYMBOLS: &str = include_str!("../symbols_erasable.txt");

/// Plochý index erasable proměnné podle jména (např. "RN", "REFSMMAT").
pub fn symbol(name: &str) -> Option<usize> {
    SYMBOLS.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        (it.next()? == name).then(|| it.next()?.parse().ok()).flatten()
    })
}

impl Agc {
    /// Přečte 15bitové slovo z erasable (plochý index).
    pub fn peek(&self, flat: usize) -> u16 { self.erasable[flat / 256][flat % 256] }
    pub fn poke(&mut self, flat: usize, v: u16) { self.erasable[flat / 256][flat % 256] = v & 0o77777; }
    /// Dvojslovo (DP) – vyšší slovo na `flat`, nižší na `flat+1`.
    pub fn peek_dp(&self, flat: usize) -> (u16, u16) { (self.peek(flat), self.peek(flat + 1)) }
    pub fn poke_dp(&mut self, flat: usize, hi: u16, lo: u16) { self.poke(flat, hi); self.poke(flat + 1, lo); }
}
