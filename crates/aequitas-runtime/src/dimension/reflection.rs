use super::{Exponent, RuntimeDimension};
use aequitas::dimension::{Dimension, DimensionExponent};
use num_bigint::BigInt;
use num_rational::BigRational;

// Read the full type-level integer through Aequitas's own `DimensionExponent`
// trait so both typenum and native arbitrary-width exponents reflect identically
// without narrowing to a machine integer.
fn exponent_value<E: DimensionExponent>() -> BigInt {
    if E::SIGN == 0 {
        return BigInt::from(0);
    }
    let mut magnitude = BigInt::from(0);
    // `magnitude_bits` visits bits from most-significant to least-significant.
    E::magnitude_bits(&mut |bit| {
        magnitude <<= 1;
        magnitude += u8::from(bit);
    });
    if E::SIGN < 0 { -magnitude } else { magnitude }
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
