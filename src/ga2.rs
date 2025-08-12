use std::{
    fmt::Debug,
    marker::PhantomData,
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
pub struct MVec<TypeHint> {
    pub items: [f32; 8],
    type_hint: PhantomData<TypeHint>,
}

impl Default for MVec<MultiVector> {
    fn default() -> Self {
        Self {
            items: [0.0; 8],
            type_hint: PhantomData,
        }
    }
}

impl<TypeHint> Debug for MVec<TypeHint> {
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

/// Only used for compile time type hints. Not used at runtime
pub trait Dual {
    type Output;
}

/// Only used for compile time type hints. Not used at runtime
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point;
/// Only used for compile time type hints. Not used at runtime
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line;
/// Only used for compile time type hints. Not used at runtime
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scalar;
/// Only used for compile time type hints. Not used at runtime
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pseudoscalar;
/// Only used for compile time type hints. Not used at runtime
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiVector;

impl Dual for Point {
    type Output = Line;
}

impl Dual for Line {
    type Output = Point;
}

impl Dual for Scalar {
    type Output = Pseudoscalar;
}

impl Dual for Pseudoscalar {
    type Output = Scalar;
}

impl Dual for MultiVector {
    type Output = MultiVector;
}

impl MVec<Point> {
    /// In the form on ax + by + c = 0
    pub fn point([x, y]: [f32; 2]) -> Self {
        let mut items = [0.0; 8];
        items[e01] = x;
        items[e20] = y;
        items[e12] = 1.0;
        Self {
            items,
            type_hint: PhantomData::<Point>,
        }
    }
}

impl MVec<Line> {
    /// In the form of ax + by + c = 0
    pub fn line([a, b, c]: [f32; 3]) -> Self {
        let mut items = [0.0; 8];
        items[e1] = a;
        items[e2] = b;
        items[e0] = c;
        MVec {
            items,
            type_hint: PhantomData::<Line>,
        }
    }
}

impl MVec<Scalar> {
    pub const fn scalar(value: f32) -> Self {
        let mut items = [0.0; 8];
        items[e] = value;
        MVec {
            items,
            type_hint: PhantomData::<Scalar>,
        }
    }
}

impl MVec<Pseudoscalar> {
    pub const fn pseudoscalar(value: f32) -> Self {
        let mut items = [0.0; 8];
        items[e012] = value;
        MVec {
            items,
            type_hint: PhantomData::<Pseudoscalar>,
        }
    }
}
impl MVec<MultiVector> {
    pub fn new(items: [f32; 8]) -> Self {
        MVec {
            items,
            type_hint: PhantomData::<MultiVector>,
        }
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
impl<D, T: Dual<Output = D> + Clone> MVec<T> {
    pub fn dual(&self) -> MVec<D> {
        let mut items = [0.0; 8];
        items[e] = self.items[e012];
        items[e0] = self.items[e12];
        items[e1] = self.items[e20];
        items[e2] = self.items[e01];
        items[e12] = self.items[e0];
        items[e01] = self.items[e2];
        items[e20] = self.items[e1];
        items[e012] = self.items[e];
        MVec {
            items,
            type_hint: PhantomData::<D>,
        }
    }

    pub const fn as_multi(&self) -> MVec<MultiVector> {
        MVec {
            items: self.items,
            type_hint: PhantomData::<MultiVector>,
        }
    }

    pub fn rehomogenize(&self) -> Self {
        let mut v = (*self).clone();
        for i in 0..8 {
            v.items[i] = self.items[i] / self.items[e0];
        }
        v
    }
}

impl<T> Add for MVec<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = self.items[i] + other.items[i];
        }
        MVec {
            items,
            type_hint: self.type_hint,
        }
    }
}

impl<T> Neg for MVec<T> {
    type Output = Self;

    fn neg(self) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = -self.items[i];
        }
        MVec {
            items,
            type_hint: self.type_hint,
        }
    }
}

impl<T> Sub for MVec<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        self + (-other)
    }
}

impl<T> Mul<f32> for MVec<T> {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        let mut items = [0.0; 8];
        for i in 0..8 {
            items[i] = self.items[i] * scalar;
        }
        MVec {
            items,
            type_hint: self.type_hint,
        }
    }
}

impl<T, U> Mul<MVec<U>> for MVec<T> {
    type Output = MVec<MultiVector>;

    fn mul(self, rhs: MVec<U>) -> Self::Output {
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

        MVec {
            items,
            type_hint: PhantomData::<MultiVector>,
        }
    }
}

impl<'a> Mul<&'a MVec<MultiVector>> for &'a MVec<MultiVector> {
    type Output = MVec<MultiVector>;

    fn mul(self, rhs: &'a MVec<MultiVector>) -> Self::Output {
        self.clone() * rhs.clone()
    }
}

impl crate::multivector::MultiVector for MVec<MultiVector> {
    const N_BASIS_VECTORS: usize = 3;

    const SCALAR: Self = MVec::scalar(1.0).as_multi();

    const PSEUDOSCALAR: Self = MVec::pseudoscalar(1.0).as_multi();

    fn select_grade(self, grade: usize) -> Self {
        match grade {
            0 => Self {
                items: [self.items[0], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                type_hint: PhantomData::<MultiVector>,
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
                type_hint: PhantomData::<MultiVector>,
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
                type_hint: PhantomData::<MultiVector>,
            },
            3 => Self {
                items: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, self.items[e012]],
                type_hint: PhantomData::<MultiVector>,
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
        MVec {
            items,
            type_hint: PhantomData::<MultiVector>,
        }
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

        assert_eq!(actual, MVec::point([-1.0, -1.0]).as_multi());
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
            let expected = MVec::scalar(1.0).as_multi();
            assert_eq!(actual, expected);
        }
    }
}
