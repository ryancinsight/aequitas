use super::{Exponent, RuntimeDimension};
use aequitas::dimension::{Dimension, DimensionExponent, MagnitudeBitVisitor};
use num_bigint::BigInt;
use num_rational::BigRational;

fn exponent_value<T: DimensionExponent>() -> BigInt {
    struct Fold(BigInt);
    impl MagnitudeBitVisitor for Fold {
        fn visit(&mut self, bit: bool) {
            self.0 <<= 1_u8;
            if bit {
                self.0 += 1_u8;
            }
        }
    }
    let mut fold = Fold(BigInt::from(0_u8));
    T::magnitude_bits(&mut fold);
    let magnitude = fold.0;
    match T::SIGN {
        -1 => -magnitude,
        0 | 1 => magnitude,
        _ => unreachable!("invariant: DimensionExponent::SIGN is restricted to -1, 0, or 1"),
    }
}

/// Reflection of a static dimension's SI powers. Static semantic markers do
/// not participate in multiplicative dimensional algebra.
pub trait StaticDimension {
    /// Construct the exact runtime exponent vector.
    fn runtime_dimension() -> RuntimeDimension;
}

impl<L, M, T, I, K, N, J, S> StaticDimension for Dimension<L, M, T, I, K, N, J, S>
where
    L: DimensionExponent,
    M: DimensionExponent,
    T: DimensionExponent,
    I: DimensionExponent,
    K: DimensionExponent,
    N: DimensionExponent,
    J: DimensionExponent,
{
    fn runtime_dimension() -> RuntimeDimension {
        RuntimeDimension::new(
            [
                exponent_value::<L>(),
                exponent_value::<M>(),
                exponent_value::<T>(),
                exponent_value::<I>(),
                exponent_value::<K>(),
                exponent_value::<N>(),
                exponent_value::<J>(),
            ]
            .map(|x| Exponent(BigRational::from_integer(x))),
        )
    }
}
