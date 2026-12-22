use core::ops::Neg;

use crate::{
    dimension::{AdditiveSemantics, Dimension},
    quantity::Quantity,
};

impl<T, L, M, Ti, I, Th, N, J, S> Neg for Quantity<T, Dimension<L, M, Ti, I, Th, N, J, S>>
where
    T: Neg<Output = T>,
    S: AdditiveSemantics,
{
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::from_base(-self.value)
    }
}
