//! Exact sign and magnitude reflection for type-level integer exponents.

use typenum::{Bit, NInt, NonZero, PInt, UInt, UTerm, Unsigned, Z0};

mod sealed {
    pub trait Sealed {}
}

/// Exposes a type-level integer without narrowing it to a machine integer.
pub trait DimensionExponent: sealed::Sealed {
    /// Sign of the exponent, `-1`, `0`, or `1`.
    const SIGN: i8;

    /// Visits each significant magnitude bit from most-significant to least.
    fn magnitude_bits(visitor: &mut impl FnMut(bool));
}

impl sealed::Sealed for UTerm {}
impl DimensionExponent for UTerm {
    const SIGN: i8 = 0;
    fn magnitude_bits(_: &mut impl FnMut(bool)) {}
}

impl sealed::Sealed for Z0 {}
impl DimensionExponent for Z0 {
    const SIGN: i8 = 0;
    fn magnitude_bits(_: &mut impl FnMut(bool)) {}
}

impl<U, B> DimensionExponent for UInt<U, B>
where
    U: DimensionExponent,
    B: Bit,
{
    const SIGN: i8 = 1;

    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        U::magnitude_bits(visitor);
        visitor(B::BOOL);
    }
}

impl<U, B> sealed::Sealed for UInt<U, B>
where
    U: DimensionExponent,
    B: Bit,
{
}

impl<U> DimensionExponent for PInt<U>
where
    U: DimensionExponent + Unsigned + NonZero,
{
    const SIGN: i8 = 1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        U::magnitude_bits(visitor);
    }
}

impl<U> sealed::Sealed for PInt<U> where U: DimensionExponent + Unsigned + NonZero {}

impl<U> DimensionExponent for NInt<U>
where
    U: DimensionExponent + Unsigned + NonZero,
{
    const SIGN: i8 = -1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        U::magnitude_bits(visitor);
    }
}

impl<U> sealed::Sealed for NInt<U> where U: DimensionExponent + Unsigned + NonZero {}

#[cfg(test)]
mod tests {
    use super::DimensionExponent;
    use typenum::{B0, B1, NInt, PInt, UInt, UTerm, Z0};

    type TwoTo128 = UInt<
        UInt<
            UInt<
                UInt<
                    UInt<
                        UInt<
                            UInt<
                                UInt<
                                    UInt<
                                        UInt<
                                            UInt<
                                                UInt<
                                                    UInt<
                                                        UInt<
                                                            UInt<
                                                                UInt<
                                                                    UInt<
                                                                        UInt<
                                                                            UInt<
                                                                                UInt<
                                                                                    UInt<
                                                                                        UInt<
                                                                                            UInt<
                                                                                                UTerm,
                                                                                                B1,
                                                                                            >,
                                                                                            B0,
                                                                                        >,
                                                                                        B0,
                                                                                    >,
                                                                                    B0,
                                                                                >,
                                                                                B0,
                                                                            >,
                                                                            B0,
                                                                        >,
                                                                        B0,
                                                                    >,
                                                                    B0,
                                                                >,
                                                                B0,
                                                            >,
                                                            B0,
                                                        >,
                                                        B0,
                                                    >,
                                                    B0,
                                                >,
                                                B0,
                                            >,
                                            B0,
                                        >,
                                        B0,
                                    >,
                                    B0,
                                >,
                                B0,
                            >,
                            B0,
                        >,
                        B0,
                    >,
                    B0,
                >,
                B0,
            >,
            B0,
        >,
        B0,
    >;

    #[test]
    fn unsigned_and_zero_values_have_explicit_reflection() {
        assert_eq!(<UTerm as DimensionExponent>::SIGN, 0);
        assert_eq!(<Z0 as DimensionExponent>::SIGN, 0);
        let mut bit = false;
        <UInt<UTerm, B1>>::magnitude_bits(&mut |value| bit = value);
        assert_eq!(<UInt<UTerm, B1> as DimensionExponent>::SIGN, 1);
        assert!(bit);
    }

    #[test]
    fn large_positive_and_negative_signs_preserve_all_bits() {
        let mut positive = [false; 129];
        let mut positive_len = 0;
        <PInt<TwoTo128>>::magnitude_bits(&mut |bit| {
            positive[positive_len] = bit;
            positive_len += 1;
        });
        assert_eq!(<PInt<TwoTo128> as DimensionExponent>::SIGN, 1);
        assert_eq!(positive_len, 129);
        assert!(positive[0]);
        assert!(positive[1..].iter().all(|bit| !bit));

        let mut negative = [false; 129];
        let mut negative_len = 0;
        <NInt<TwoTo128>>::magnitude_bits(&mut |bit| {
            negative[negative_len] = bit;
            negative_len += 1;
        });
        assert_eq!(<NInt<TwoTo128> as DimensionExponent>::SIGN, -1);
        assert_eq!(negative, positive);
    }
}
