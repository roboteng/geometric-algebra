use std::{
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MVec<TypeHint> {
    pub items: [f32; 8],
    type_hint: PhantomData<TypeHint>,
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
    pub fn point([x, y]: [f32; 2]) -> Self {
        MVec::line([x, y, 1.0]).dual()
    }
}

impl MVec<Line> {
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
    pub fn scalar(value: f32) -> Self {
        let mut items = [0.0; 8];
        items[e] = value;
        MVec {
            items,
            type_hint: PhantomData::<Scalar>,
        }
    }
}

impl MVec<Pseudoscalar> {
    pub fn pseudoscalar(value: f32) -> Self {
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
        items[e] = self.items[e12];
        items[e0] = self.items[e012];
        items[e1] = self.items[e2];
        items[e2] = self.items[e1];
        items[e12] = self.items[e];
        items[e01] = -self.items[e20];
        items[e20] = -self.items[e01];
        items[e012] = self.items[e0];
        MVec {
            items,
            type_hint: PhantomData::<D>,
        }
    }

    pub fn as_multi(&self) -> MVec<MultiVector> {
        MVec {
            items: self.items.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn dual_points() {
        let p1 = MVec::point([1.0, 1.0]);
        let actual = p1.dual().dual();

        assert_eq!(actual, p1);
    }

    #[test]
    #[ignore = "later"]
    fn meet_lines() {
        let l1 = MVec::line([1.0, 0.0, 1.0]);
        let l2 = MVec::line([0.0, 1.0, 1.0]);
        let actual = (l1 * l2 + -l2 * l1) * 0.5;

        assert_eq!(actual, MVec::point([1.0, 1.0]).as_multi());
    }

    #[test]
    fn multiply_basis() {
        let cases = [
            // basis squared
            (MVec::e0(), MVec::e0(), MVec::zero()),
            (MVec::e1(), MVec::e1(), MVec::scalar(1.0).as_multi()),
            (MVec::e2(), MVec::e2(), MVec::scalar(1.0).as_multi()),
            // basis * basis
            (MVec::e1(), MVec::e2(), MVec::e12()),
            (MVec::e2(), MVec::e0(), MVec::e20()),
            (MVec::e0(), MVec::e1(), MVec::e01()),
            (MVec::e0(), MVec::e2(), MVec::e20().neg()),
            (MVec::e1(), MVec::e0(), MVec::e01().neg()),
            (MVec::e2(), MVec::e1(), MVec::e12().neg()),
            // basis * bivector - unique
            (MVec::e01(), MVec::e2(), MVec::pseudoscalar(1.0).as_multi()),
            (MVec::e20(), MVec::e1(), MVec::pseudoscalar(1.0).as_multi()),
            (MVec::e12(), MVec::e0(), MVec::pseudoscalar(1.0).as_multi()),
            (MVec::e1(), MVec::e20(), MVec::pseudoscalar(1.0).as_multi()),
            (MVec::e2(), MVec::e01(), MVec::pseudoscalar(1.0).as_multi()),
            (MVec::e0(), MVec::e12(), MVec::pseudoscalar(1.0).as_multi()),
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
            (MVec::e12(), MVec::e12(), MVec::scalar(1.0).neg().as_multi()),
            (MVec::e20(), MVec::e20(), MVec::zero()),
            (MVec::e01(), MVec::e01(), MVec::zero()),
            (MVec::e12(), MVec::e20(), MVec::e01().neg()),
            (MVec::e12(), MVec::e01(), MVec::e20()),
            (MVec::e01(), MVec::e12(), MVec::e20().neg()),
            (MVec::e01(), MVec::e20(), MVec::zero()),
            (MVec::e20(), MVec::e12(), MVec::e01()),
            (MVec::e20(), MVec::e01(), MVec::zero()),
            // pseudoscalar
            (MVec::e0(), MVec::pseudoscalar(1.0).as_multi(), MVec::zero()),
            (MVec::e1(), MVec::pseudoscalar(1.0).as_multi(), MVec::e20()),
            (MVec::e2(), MVec::pseudoscalar(1.0).as_multi(), MVec::e01()),
            (
                MVec::e01(),
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::zero(),
            ),
            (
                MVec::e20(),
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::zero(),
            ),
            (
                MVec::e12(),
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::e0().neg(),
            ),
            (MVec::pseudoscalar(1.0).as_multi(), MVec::e0(), MVec::zero()),
            (MVec::pseudoscalar(1.0).as_multi(), MVec::e1(), MVec::e20()),
            (MVec::pseudoscalar(1.0).as_multi(), MVec::e2(), MVec::e01()),
            (
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::e01(),
                MVec::zero(),
            ),
            (
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::e20(),
                MVec::zero(),
            ),
            (
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::e12(),
                MVec::e0().neg(),
            ),
            (
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::pseudoscalar(1.0).as_multi(),
                MVec::zero(),
            ),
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
            let actual = MVec::scalar(1.0).as_multi() * vec;
            assert_eq!(actual, vec);

            let actual = vec * MVec::scalar(1.0).as_multi();
            assert_eq!(actual, vec);
        }
    }

    #[test]
    fn scalar_mult_scalar() {
        let s1 = MVec::scalar(1.0).as_multi();
        assert_eq!(s1 * s1, s1);
    }
}
