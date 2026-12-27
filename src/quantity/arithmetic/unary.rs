use core::ops::Neg;

use super::additive::AdditiveDimension;
use crate::quantity::Quantity;

impl<T, D> Neg for Quantity<T, D>
where
    T: Neg<Output = T>,
    D: AdditiveDimension,
{
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::from_base(-self.value)
    }
}
