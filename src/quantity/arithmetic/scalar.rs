use core::ops::{Div, DivAssign, Mul, MulAssign};

use eunomia::{Complex, FloatElement, RealField};

use crate::dimension::{Dimension, ScalableSemantics};
use crate::quantity::Quantity;

impl<T, L, M, Ti, I, Th, N, J, S> Mul<T> for Quantity<T, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: FloatElement,
    S: ScalableSemantics,
{
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self::from_base(self.value * rhs)
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> Div<T> for Quantity<T, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: FloatElement,
    S: ScalableSemantics,
{
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self::from_base(self.value / rhs)
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> MulAssign<T> for Quantity<T, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: FloatElement + MulAssign,
    S: ScalableSemantics,
{
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.value *= rhs;
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> DivAssign<T> for Quantity<T, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: FloatElement + DivAssign,
    S: ScalableSemantics,
{
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.value /= rhs;
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> Mul<T>
    for Quantity<Complex<T>, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: RealField,
    S: ScalableSemantics,
{
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self::Output {
        Self::from_base(self.value.scale(rhs))
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> Div<T>
    for Quantity<Complex<T>, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: RealField,
    S: ScalableSemantics,
{
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self::Output {
        Self::from_base(Complex::new(self.value.re / rhs, self.value.im / rhs))
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> MulAssign<T>
    for Quantity<Complex<T>, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: RealField,
    S: ScalableSemantics,
{
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        self.value = self.value.scale(rhs);
    }
}

impl<T, L, M, Ti, I, Th, N, J, S> DivAssign<T>
    for Quantity<Complex<T>, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: RealField,
    S: ScalableSemantics,
{
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        self.value = Complex::new(self.value.re / rhs, self.value.im / rhs);
    }
}

// Commutative scalar multiplication (`scalar * quantity`) cannot be written as a
// blanket `impl<T, D> Mul<Quantity<T, D>> for T` because that violates the orphan
// rule (an uncovered type parameter precedes the first local type). Provide the
// impls for the concrete primitive scalars instead, mirroring `Quantity * scalar`.
macro_rules! impl_scalar_mul_quantity {
    ($($t:ty),+ $(,)?) => {$(
        impl<L, M, Ti, I, Th, N, J, S> Mul<Quantity<$t, Dimension<L, M, Ti, I, Th, N, J, S>>> for $t
        where
            S: ScalableSemantics,
        {
            type Output = Quantity<$t, Dimension<L, M, Ti, I, Th, N, J, S>>;

            #[inline]
            fn mul(self, rhs: Quantity<$t, Dimension<L, M, Ti, I, Th, N, J, S>>) -> Self::Output {
                Quantity::from_base(self * rhs.value)
            }
        }

        impl<L, M, Ti, I, Th, N, J, S> Mul<Quantity<Complex<$t>, Dimension<L, M, Ti, I, Th, N, J, S>>>
            for $t
        where
            S: ScalableSemantics,
        {
            type Output = Quantity<Complex<$t>, Dimension<L, M, Ti, I, Th, N, J, S>>;

            #[inline]
            fn mul(
                self,
                rhs: Quantity<Complex<$t>, Dimension<L, M, Ti, I, Th, N, J, S>>,
            ) -> Self::Output {
                Quantity::from_base(rhs.value.scale(self))
            }
        }
    )+};
}

impl_scalar_mul_quantity!(f32, f64);
