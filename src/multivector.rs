use std::ops::{Add, Mul, Neg};
pub trait MultiVector: Sized + Clone + Copy + Default
where
    Self: Mul<Self, Output = Self>
        + Mul<f32, Output = Self>
        + Add<Self, Output = Self>
        + Neg<Output = Self>,
{
    /// For R(3,0,1) this would be 4
    const N_BASIS_VECTORS: usize;
    const SCALAR: Self;
    const PSEUDOSCALAR: Self;

    fn select_grade(self, grade: usize) -> Self;
    fn grade(self) -> Option<usize>;
    fn dual(self) -> Self;
    fn reverse(self) -> Self {
        let mut result = Self::default();
        for grade in 1..Self::N_BASIS_VECTORS {
            if (grade / 2) % 2 == 0 {
                result = result + self.select_grade(grade);
            } else {
                result = result + self.select_grade(grade).neg();
            }
        }

        result
    }
    fn wedge(self, other: Self) -> Option<Self> {
        Some((self * other).select_grade(self.grade()? + other.grade()?))
    }
    fn vee(self, other: Self) -> Option<Self> {
        Some(
            (self.dual() * other.dual())
                .select_grade(self.grade()? + other.grade()?)
                .dual(),
        )
    }
    fn inner(self, other: Self) -> Option<Self> {
        let grade_a = self.grade()?;
        let grade_b = other.grade()?;
        let final_grade = grade_a.max(grade_b) - grade_a.min(grade_b);
        Some(
            (self.dual() * other.dual())
                .select_grade(final_grade)
                .dual(),
        )
    }
    fn commutator(self, other: Self) -> Self {
        ((self * other) + (-other * self)) * 0.5
    }
    fn sandwich(self, other: Self) -> Self {
        (self * other) * self
    }
}
