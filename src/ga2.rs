use std::{
    fmt::Debug,
    ops::{Add, Mul, Neg, Sub},
};
#[allow(non_upper_case_globals)]
pub const e: usize = 0;
#[allow(non_upper_case_globals)]
pub const e0: usize = 1;
#[allow(non_upper_case_globals)]
pub const e1: usize = 2;
#[allow(non_upper_case_globals)]
pub const e2: usize = 3;
#[allow(non_upper_case_globals)]
pub const e01: usize = 4;
#[allow(non_upper_case_globals)]
pub const e20: usize = 5;
#[allow(non_upper_case_globals)]
pub const e12: usize = 6;
#[allow(non_upper_case_globals)]
pub const e012: usize = 7;

#[derive(Clone, Copy, PartialEq)]
pub struct MVec {
    pub items: [f32; 8],
}

impl Default for MVec {
    fn default() -> Self {
        Self { items: [0.0; 8] }
    }
}

impl Debug for MVec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "MVec(")?;
        writeln!(f, "e:   {:?}", self.items[e])?;
        writeln!(f, "e0:  {:?}", self.items[e0])?;
        writeln!(f, "e1:  {:?}", self.items[e1])?;
        writeln!(f, "e2:  {:?}", self.items[e2])?;
        writeln!(f, "e01: {:?}", self.items[e01])?;
        writeln!(f, "e20: {:?}", self.items[e20])?;
        writeln!(f, "e12: {:?}", self.items[e12])?;
        writeln!(f, "e012:{:?}", self.items[e012])?;
        writeln!(f, ")")
    }
}

impl MVec {
    /// In the form on ax + by + c = 0
    pub fn point([x, y]: [f32; 2]) -> Self {
        let mut items = [0.0; 8];
        items[e01] = x;
        items[e20] = y;
        items[e12] = 1.0;
        Self { items }
    }
}

impl MVec {
    /// In the form of ax + by + c = 0
    pub fn line([a, b, c]: [f32; 3]) -> Self {
        let mut items = [0.0; 8];
        items[e1] = a;
        items[e2] = b;
        items[e0] = c;
        MVec { items }
    }
}

impl MVec {
    /// Create a scalar
    pub const fn scalar(value: f32) -> Self {
        let mut items = [0.0; 8];
        items[e] = value;
        MVec { items }
    }
}

impl MVec {
    /// Create a pseudoscalar
    pub const fn pseudoscalar(value: f32) -> Self {
        let mut items = [0.0; 8];
        items[e012] = value;
        MVec { items }
    }
}
impl MVec {
    /// Create a new multivector from components
    pub fn new(items: [f32; 8]) -> Self {
        MVec { items }
    }

    pub fn zero() -> Self {
        MVec::new([0.0; 8])
    }

    pub fn e() -> Self {
        let mut k = Self::zero();
        k.items[e] = 1.0;
        k
    }

    pub fn e1() -> Self {
        let mut k = Self::zero();
        k.items[e1] = 1.0;
        k
    }

    pub fn e2() -> Self {
        let mut k = Self::zero();
        k.items[e2] = 1.0;
        k
    }

    pub fn e0() -> Self {
        let mut k = Self::zero();
        k.items[e0] = 1.0;
        k
    }
    pub fn e12() -> Self {
        let mut k = Self::zero();
        k.items[e12] = 1.0;
        k
    }
    pub fn e01() -> Self {
        let mut k = Self::zero();
        k.items[e01] = 1.0;
        k
    }
    pub fn e20() -> Self {
        let mut k = Self::zero();
        k.items[e20] = 1.0;
        k
    }
    pub fn e012() -> Self {
        let mut k = Self::zero();
        k.items[e012] = 1.0;
        k
    }
}
impl MVec {
    /// Compute the dual of this multivector
    pub fn dual(&self) -> MVec {
        let mut items = [0.0; 8];
        items[e] = self.items[e012];
        items[e0] = self.items[e12];
        items[e1] = self.items[e20];
        items[e2] = self.items[e01];
        items[e12] = self.items[e0];
        items[e01] = self.items[e2];
        items[e20] = self.items[e1];
        items[e012] = self.items[e];
        MVec { items }
    }

    pub fn rehomogenize(&self) -> Self {
        let mut v = (*self).clone();
        for i in 0..8 {
            v.items[i] = self.items[i] / self.items[e0];
        }
        v
    }
}

impl Add for MVec {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = self.items[i] + other.items[i];
        }
        MVec { items }
    }
}

impl Neg for MVec {
    type Output = Self;

    fn neg(self) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = -self.items[i];
        }
        MVec { items }
    }
}

impl Sub for MVec {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        self + (-other)
    }
}

impl Mul<f32> for MVec {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = self.items[i] * scalar;
        }
        MVec { items }
    }
}

impl Mul for MVec {
    type Output = Self;

    fn mul(self, rhs: MVec) -> Self::Output {
        let mut items = [0.0; 8];
        items[e] = self.items[e1] * rhs.items[e1] + self.items[e2] * rhs.items[e2]
            - self.items[e12] * rhs.items[e12]
            + self.items[e] * rhs.items[e];
        items[e0] = self.items[e2] * rhs.items[e20] + self.items[e01] * rhs.items[e1]
            - self.items[e1] * rhs.items[e01]
            - self.items[e20] * rhs.items[e2]
            - self.items[e12] * rhs.items[e012]
            - self.items[e012] * rhs.items[e12]
            + self.items[e] * rhs.items[e0]
            + self.items[e0] * rhs.items[e];
        items[e1] = -self.items[e2] * rhs.items[e12]
            + self.items[e12] * rhs.items[e2]
            + self.items[e] * rhs.items[e1]
            + self.items[e1] * rhs.items[e];
        items[e2] = self.items[e1] * rhs.items[e12] - self.items[e12] * rhs.items[e1]
            + self.items[e] * rhs.items[e2]
            + self.items[e2] * rhs.items[e];
        items[e12] = self.items[e1] * rhs.items[e2] - self.items[e2] * rhs.items[e1]
            + self.items[e] * rhs.items[e12]
            + self.items[e12] * rhs.items[e];
        items[e20] = self.items[e2] * rhs.items[e0] - self.items[e0] * rhs.items[e2]
            + self.items[e12] * rhs.items[e01]
            - self.items[e01] * rhs.items[e12]
            + self.items[e1] * rhs.items[e012]
            + self.items[e012] * rhs.items[e1]
            + self.items[e] * rhs.items[e20]
            + self.items[e20] * rhs.items[e];
        items[e01] = self.items[e0] * rhs.items[e1]
            - self.items[e1] * rhs.items[e0]
            - self.items[e12] * rhs.items[e20]
            + self.items[e20] * rhs.items[e12]
            + self.items[e2] * rhs.items[e012]
            + self.items[e012] * rhs.items[e2]
            + self.items[e] * rhs.items[e01]
            + self.items[e01] * rhs.items[e];
        items[e012] = self.items[e01] * rhs.items[e2]
            + self.items[e20] * rhs.items[e1]
            + self.items[e12] * rhs.items[e0]
            + self.items[e1] * rhs.items[e20]
            + self.items[e2] * rhs.items[e01]
            + self.items[e0] * rhs.items[e12]
            + self.items[e] * rhs.items[e012]
            + self.items[e012] * rhs.items[e];

        MVec { items }
    }
}

impl<'a> Mul<&'a MVec> for &'a MVec {
    type Output = MVec;

    fn mul(self, rhs: &'a MVec) -> Self::Output {
        *self * *rhs
    }
}

impl crate::multivector::MultiVector for MVec {
    const N_BASIS_VECTORS: usize = 3;

    const SCALAR: Self = MVec::scalar(1.0);

    const PSEUDOSCALAR: Self = MVec::pseudoscalar(1.0);

    fn select_grade(self, grade: usize) -> Self {
        match grade {
            0 => Self {
                items: [self.items[0], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            },
            1 => Self {
                items: [
                    0.0,
                    self.items[e0],
                    self.items[e1],
                    self.items[e2],
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ],
            },
            2 => Self {
                items: [
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    self.items[e01],
                    self.items[e20],
                    self.items[e12],
                    0.0,
                ],
            },
            3 => Self {
                items: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, self.items[e012]],
            },
            _ => panic!("Invalid grade selection"),
        }
    }

    fn grade(self) -> Option<usize> {
        match self.items {
            [_, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] => Some(0),
            [0.0, _, _, _, 0.0, 0.0, 0.0, 0.0] => Some(1),
            [0.0, 0.0, 0.0, 0.0, _, _, _, 0.0] => Some(2),
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, _] => Some(3),
            _ => None,
        }
    }

    fn dual(self) -> Self {
        let mut items = [0.0; 8];
        items[e] = self.items[e012];
        items[e0] = self.items[e12];
        items[e1] = self.items[e20];
        items[e2] = self.items[e01];
        items[e12] = self.items[e0];
        items[e01] = self.items[e2];
        items[e20] = self.items[e1];
        items[e012] = self.items[e];
        MVec { items }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multivector::MultiVector;
    use pretty_assertions::assert_eq;

    #[test]
    fn dual_points() {
        let p1 = MVec::point([1.0, 1.0]);
        let actual = p1.dual().dual();

        assert_eq!(actual, p1);
    }

    #[test]
    fn meet_lines() {
        let l1 = MVec::line([1.0, 0.0, 1.0]);
        let l2 = MVec::line([0.0, 1.0, 1.0]);
        let actual = (l1 * l2 - l2 * l1) * 0.5;

        assert_eq!(actual, MVec::point([-1.0, -1.0]));
    }

    #[test]
    fn multiply_basis() {
        let cases = [
            // basis squared
            (MVec::e0(), MVec::e0(), MVec::zero()),
            (MVec::e1(), MVec::e1(), MVec::e()),
            (MVec::e2(), MVec::e2(), MVec::e()),
            // basis * basis
            (MVec::e1(), MVec::e2(), MVec::e12()),
            (MVec::e2(), MVec::e0(), MVec::e20()),
            (MVec::e0(), MVec::e1(), MVec::e01()),
            (MVec::e0(), MVec::e2(), MVec::e20().neg()),
            (MVec::e1(), MVec::e0(), MVec::e01().neg()),
            (MVec::e2(), MVec::e1(), MVec::e12().neg()),
            // basis * bivector - unique
            (MVec::e01(), MVec::e2(), MVec::e012()),
            (MVec::e20(), MVec::e1(), MVec::e012()),
            (MVec::e12(), MVec::e0(), MVec::e012()),
            (MVec::e1(), MVec::e20(), MVec::e012()),
            (MVec::e2(), MVec::e01(), MVec::e012()),
            (MVec::e0(), MVec::e12(), MVec::e012()),
            // basis * bivector - repeat
            (MVec::e0(), MVec::e01(), MVec::zero()),
            (MVec::e0(), MVec::e20(), MVec::zero()),
            (MVec::e1(), MVec::e01(), MVec::e0().neg()),
            (MVec::e1(), MVec::e12(), MVec::e2()),
            (MVec::e2(), MVec::e20(), MVec::e0()),
            (MVec::e2(), MVec::e12(), MVec::e1().neg()),
            (MVec::e01(), MVec::e0(), MVec::zero()),
            (MVec::e01(), MVec::e1(), MVec::e0()),
            (MVec::e20(), MVec::e0(), MVec::zero()),
            (MVec::e20(), MVec::e2(), MVec::e0().neg()),
            (MVec::e12(), MVec::e1(), MVec::e2().neg()),
            (MVec::e12(), MVec::e2(), MVec::e1()),
            // bivector * bivector
            (MVec::e12(), MVec::e12(), MVec::e().neg()),
            (MVec::e20(), MVec::e20(), MVec::zero()),
            (MVec::e01(), MVec::e01(), MVec::zero()),
            (MVec::e12(), MVec::e20(), MVec::e01().neg()),
            (MVec::e12(), MVec::e01(), MVec::e20()),
            (MVec::e01(), MVec::e12(), MVec::e20().neg()),
            (MVec::e01(), MVec::e20(), MVec::zero()),
            (MVec::e20(), MVec::e12(), MVec::e01()),
            (MVec::e20(), MVec::e01(), MVec::zero()),
            // pseudoscalar
            (MVec::e0(), MVec::e012(), MVec::zero()),
            (MVec::e1(), MVec::e012(), MVec::e20()),
            (MVec::e2(), MVec::e012(), MVec::e01()),
            (MVec::e01(), MVec::e012(), MVec::zero()),
            (MVec::e20(), MVec::e012(), MVec::zero()),
            (MVec::e12(), MVec::e012(), MVec::e0().neg()),
            (MVec::e012(), MVec::e0(), MVec::zero()),
            (MVec::e012(), MVec::e1(), MVec::e20()),
            (MVec::e012(), MVec::e2(), MVec::e01()),
            (MVec::e012(), MVec::e01(), MVec::zero()),
            (MVec::e012(), MVec::e20(), MVec::zero()),
            (MVec::e012(), MVec::e12(), MVec::e0().neg()),
            (MVec::e012(), MVec::e012(), MVec::zero()),
        ];
        assert_eq!(cases.len(), 49);
        for case in cases {
            let (lhs, rhs, expected) = case;
            let actual = lhs * rhs;
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn scalar_mult() {
        let vecs = [
            MVec::e0(),
            MVec::e1(),
            MVec::e2(),
            MVec::e01(),
            MVec::e20(),
            MVec::e12(),
            MVec::e012(),
        ];
        for vec in vecs {
            let actual = MVec::e() * vec;
            assert_eq!(actual, vec);

            let actual = vec * MVec::e();
            assert_eq!(actual, vec);
        }
    }

    #[test]
    fn scalar_mult_scalar() {
        let s1 = MVec::e();
        assert_eq!(s1 * s1, s1);
    }

    #[test]
    fn reverse() {
        let cases = [MVec::e1(), MVec::e2(), MVec::e12()];
        for case in cases {
            let actual = case * case.reverse();
            let expected = MVec::scalar(1.0);
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn select_grade() {
        let cases = [MVec::point([2.0, 3.0])];
        for case in cases {
            let actual = case.select_grade(2);
            let expected = case;
            assert_eq!(actual, expected);
        }
    }
}
