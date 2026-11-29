//! Exact sign and magnitude reflection for type-level integer exponents.

use typenum::{Bit, Integer, NInt, NonZero, PInt, UInt, UTerm, Unsigned, Z0};

/// Receives one magnitude bit at a time, from most-significant to least.
pub trait MagnitudeBitVisitor {
    /// Consume the next significant bit.
    fn visit(&mut self, bit: bool);
}

/// Exposes a type-level integer without narrowing it to a machine integer.
pub trait DimensionExponent {
    /// Sign of the exponent, `-1`, `0`, or `1`.
    const SIGN: i8;

    /// Visits each significant magnitude bit from most-significant to least.
    fn magnitude_bits<V: MagnitudeBitVisitor>(visitor: &mut V);
}

impl DimensionExponent for UTerm {
    const SIGN: i8 = 0;
    fn magnitude_bits<V: MagnitudeBitVisitor>(_: &mut V) {}
}

impl DimensionExponent for Z0 {
    const SIGN: i8 = 0;
    fn magnitude_bits<V: MagnitudeBitVisitor>(_: &mut V) {}
}

impl<U, B> DimensionExponent for UInt<U, B>
where
    U: DimensionExponent,
    B: Bit,
{
    const SIGN: i8 = 1;

    fn magnitude_bits<V: MagnitudeBitVisitor>(visitor: &mut V) {
        U::magnitude_bits(visitor);
        visitor.visit(B::BOOL);
    }
}

impl<U> DimensionExponent for PInt<U>
where
    U: DimensionExponent + Unsigned + NonZero,
{
    const SIGN: i8 = 1;
    fn magnitude_bits<V: MagnitudeBitVisitor>(visitor: &mut V) {
        U::magnitude_bits(visitor);
    }
}

impl<U> DimensionExponent for NInt<U>
where
    U: DimensionExponent + Unsigned + NonZero,
{
    const SIGN: i8 = -1;
    fn magnitude_bits<V: MagnitudeBitVisitor>(visitor: &mut V) {
        U::magnitude_bits(visitor);
    }
}

const _: () = {
    fn assert_integer<T: Integer + DimensionExponent>() {}
    let _ = assert_integer::<typenum::Z0>;
};

#[cfg(test)]
mod tests {
    use super::{DimensionExponent, MagnitudeBitVisitor};
    use typenum::{B1, UInt, UTerm, Z0};

    struct Bits([bool; 1], usize);
    impl MagnitudeBitVisitor for Bits {
        fn visit(&mut self, bit: bool) {
            self.0[self.1] = bit;
            self.1 += 1;
        }
    }

    #[test]
    fn unsigned_and_zero_values_have_explicit_reflection() {
        assert_eq!(<UTerm as DimensionExponent>::SIGN, 0);
        assert_eq!(<Z0 as DimensionExponent>::SIGN, 0);
        let mut bits = Bits([false], 0);
        <UInt<UTerm, B1>>::magnitude_bits(&mut bits);
        assert_eq!(<UInt<UTerm, B1> as DimensionExponent>::SIGN, 1);
        assert_eq!(bits.0, [true]);
        assert_eq!(bits.1, 1);
    }
}
