use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V3(pub f64, pub f64, pub f64);

impl V3 {
    pub fn dot(self, o: V3) -> f64 { self.0 * o.0 + self.1 * o.1 + self.2 * o.2 }
    pub fn cross(self, o: V3) -> V3 {
        V3(self.1 * o.2 - self.2 * o.1, self.2 * o.0 - self.0 * o.2, self.0 * o.1 - self.1 * o.0)
    }
    pub fn norm(self) -> f64 { self.dot(self).sqrt() }
    pub fn unit(self) -> V3 { let n = self.norm(); if n > 0.0 { self * (1.0 / n) } else { self } }
    pub fn arr(self) -> [f64; 3] { [self.0, self.1, self.2] }
    pub fn from_arr(a: [f64; 3]) -> V3 { V3(a[0], a[1], a[2]) }
}
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { V3(self.0 + o.0, self.1 + o.1, self.2 + o.2) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { V3(self.0 - o.0, self.1 - o.1, self.2 - o.2) } }
impl Mul<f64> for V3 { type Output = V3; fn mul(self, s: f64) -> V3 { V3(self.0 * s, self.1 * s, self.2 * s) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { V3(-self.0, -self.1, -self.2) } }

/// Matice 3×3 po řádcích.
#[derive(Clone, Copy, Debug)]
pub struct M3(pub [V3; 3]);
impl M3 {
    pub fn identity() -> M3 { M3([V3(1.0, 0.0, 0.0), V3(0.0, 1.0, 0.0), V3(0.0, 0.0, 1.0)]) }
    pub fn mul_v(&self, v: V3) -> V3 { V3(self.0[0].dot(v), self.0[1].dot(v), self.0[2].dot(v)) }
    pub fn transpose(&self) -> M3 {
        let r = &self.0;
        M3([V3(r[0].0, r[1].0, r[2].0), V3(r[0].1, r[1].1, r[2].1), V3(r[0].2, r[1].2, r[2].2)])
    }
    pub fn mul(&self, o: &M3) -> M3 {
        let t = o.transpose();
        let row = |r: V3| V3(r.dot(t.0[0]), r.dot(t.0[1]), r.dot(t.0[2]));
        M3([row(self.0[0]), row(self.0[1]), row(self.0[2])])
    }
}
