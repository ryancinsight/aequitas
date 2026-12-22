//! Canonical signed exponents over binary magnitudes.

use core::{marker::PhantomData, ops::Mul};
use typenum::{P2, P3, PartialDiv};

use super::DimensionExponent;
use super::binary::{
    AddMagnitude, Bit0, Bit1, CompareMagnitude, Equal, Greater, Less, MulMagnitude, NonZero,
    SubMagnitude, Zero,
};
use super::division::DivExact;

/// A positive nonzero exponent.
///
/// Zero has its own canonical representation, so signed zero wrappers do not
/// implement [`DimensionExponent`].
///
/// ```compile_fail
/// use aequitas::dimension::{DimensionExponent, Positive, Zero};
/// fn require_exponent<T: DimensionExponent>() {}
/// require_exponent::<Positive<Zero>>();
/// ```
pub struct Positive<N>(PhantomData<N>);

/// A negative nonzero exponent.
///
/// ```compile_fail
/// use aequitas::dimension::{DimensionExponent, Negative, Zero};
/// fn require_exponent<T: DimensionExponent>() {}
/// require_exponent::<Negative<Zero>>();
/// ```
pub struct Negative<N>(PhantomData<N>);

impl<N> Copy for Positive<N> {}
impl<N> Clone for Positive<N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Default for Positive<N> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<N> core::fmt::Debug for Positive<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Positive")
    }
}
impl<N> PartialEq for Positive<N> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl<N> Eq for Positive<N> {}
impl<N> core::hash::Hash for Positive<N> {
    fn hash<H: core::hash::Hasher>(&self, _state: &mut H) {}
}

impl<N> Copy for Negative<N> {}
impl<N> Clone for Negative<N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Default for Negative<N> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<N> core::fmt::Debug for Negative<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Negative")
    }
}
impl<N> PartialEq for Negative<N> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl<N> Eq for Negative<N> {}
impl<N> core::hash::Hash for Negative<N> {
    fn hash<H: core::hash::Hasher>(&self, _state: &mut H) {}
}

#[doc(hidden)]
pub trait CanonicalSigned: DimensionExponent {}

impl CanonicalSigned for Zero {}

impl<N: NonZero> super::sealed::Sealed for Positive<N> {}
impl<N: NonZero> DimensionExponent for Positive<N> {
    const SIGN: i8 = 1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        N::magnitude_bits(visitor);
    }
}
impl<N: NonZero> CanonicalSigned for Positive<N> {}

impl<N: NonZero> super::sealed::Sealed for Negative<N> {}
impl<N: NonZero> DimensionExponent for Negative<N> {
    const SIGN: i8 = -1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        N::magnitude_bits(visitor);
    }
}
impl<N: NonZero> CanonicalSigned for Negative<N> {}

/// Negates a canonical signed exponent.
pub trait NegateExponent: DimensionExponent {
    /// Canonical negated exponent.
    type Output: DimensionExponent;
}
impl NegateExponent for Zero {
    type Output = Zero;
}
impl<N: NonZero> NegateExponent for Positive<N> {
    type Output = Negative<N>;
}
impl<N: NonZero> NegateExponent for Negative<N> {
    type Output = Positive<N>;
}

#[doc(hidden)]
pub trait ResolveDifference<A: NonZero, B: NonZero> {
    type Output: DimensionExponent;
}
impl<A: NonZero, B: NonZero> ResolveDifference<A, B> for Equal {
    type Output = Zero;
}
impl<A, B> ResolveDifference<A, B> for Greater
where
    A: NonZero + SubMagnitude<B>,
    B: NonZero,
    <A as SubMagnitude<B>>::Output: NonZero,
{
    type Output = Positive<<A as SubMagnitude<B>>::Output>;
}
impl<A, B> ResolveDifference<A, B> for Less
where
    A: NonZero,
    B: NonZero + SubMagnitude<A>,
    <B as SubMagnitude<A>>::Output: NonZero,
{
    type Output = Negative<<B as SubMagnitude<A>>::Output>;
}

/// Adds canonical signed exponents.
pub trait AddExponent<Rhs>: DimensionExponent {
    /// Canonical signed sum.
    type Output: DimensionExponent;
}
impl<Rhs: CanonicalSigned> AddExponent<Rhs> for Zero {
    type Output = Rhs;
}
impl<N: NonZero> AddExponent<Zero> for Positive<N> {
    type Output = Positive<N>;
}
impl<N: NonZero> AddExponent<Zero> for Negative<N> {
    type Output = Negative<N>;
}
impl<A, B> AddExponent<Positive<B>> for Positive<A>
where
    A: NonZero + AddMagnitude<B>,
    B: NonZero,
    <A as AddMagnitude<B>>::Output: NonZero,
{
    type Output = Positive<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Negative<A>
where
    A: NonZero + AddMagnitude<B>,
    B: NonZero,
    <A as AddMagnitude<B>>::Output: NonZero,
{
    type Output = Negative<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Positive<A>
where
    A: NonZero + CompareMagnitude<B>,
    B: NonZero,
    <A as CompareMagnitude<B>>::Output: ResolveDifference<A, B>,
{
    type Output = <<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output;
}
impl<A, B> AddExponent<Positive<B>> for Negative<A>
where
    A: NonZero + CompareMagnitude<B>,
    B: NonZero,
    <A as CompareMagnitude<B>>::Output: ResolveDifference<A, B>,
    <<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output: NegateExponent,
{
    type Output = <<<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output as NegateExponent>::Output;
}

/// Subtracts canonical signed exponents.
pub trait SubExponent<Rhs>: DimensionExponent {
    /// Canonical signed difference.
    type Output: DimensionExponent;
}
impl<Lhs, Rhs> SubExponent<Rhs> for Lhs
where
    Lhs: CanonicalSigned + AddExponent<<Rhs as NegateExponent>::Output>,
    Rhs: CanonicalSigned + NegateExponent,
{
    type Output = <Lhs as AddExponent<<Rhs as NegateExponent>::Output>>::Output;
}

impl<Rhs: CanonicalSigned> Mul<Rhs> for Zero {
    type Output = Zero;

    fn mul(self, _: Rhs) -> Self::Output {
        Zero
    }
}

impl<N: NonZero> Mul<Zero> for Positive<N> {
    type Output = Zero;

    fn mul(self, _: Zero) -> Self::Output {
        Zero
    }
}

impl<N: NonZero> Mul<Zero> for Negative<N> {
    type Output = Zero;

    fn mul(self, _: Zero) -> Self::Output {
        Zero
    }
}

macro_rules! multiply_signed {
    ($left:ident, $right:ident, $output:ident) => {
        impl<A, B> Mul<$right<B>> for $left<A>
        where
            A: NonZero + MulMagnitude<B>,
            B: NonZero,
            <A as MulMagnitude<B>>::Output: NonZero,
        {
            type Output = $output<<A as MulMagnitude<B>>::Output>;

            fn mul(self, _: $right<B>) -> Self::Output {
                $output(PhantomData)
            }
        }
    };
}

multiply_signed!(Positive, Positive, Positive);
multiply_signed!(Positive, Negative, Negative);
multiply_signed!(Negative, Positive, Negative);
multiply_signed!(Negative, Negative, Positive);

macro_rules! exact_signed_division {
    ($divisor:ty, $magnitude:ty) => {
        impl PartialDiv<$divisor> for Zero {
            type Output = Zero;

            fn partial_div(self, _: $divisor) -> Self::Output {
                Zero
            }
        }

        impl<N, Quotient> PartialDiv<$divisor> for Positive<N>
        where
            N: NonZero + DivExact<$magnitude, Output = Quotient>,
            Quotient: NonZero,
        {
            type Output = Positive<Quotient>;

            fn partial_div(self, _: $divisor) -> Self::Output {
                Positive(PhantomData)
            }
        }

        impl<N, Quotient> PartialDiv<$divisor> for Negative<N>
        where
            N: NonZero + DivExact<$magnitude, Output = Quotient>,
            Quotient: NonZero,
        {
            type Output = Negative<Quotient>;

            fn partial_div(self, _: $divisor) -> Self::Output {
                Negative(PhantomData)
            }
        }
    };
}

exact_signed_division!(P2, Bit0<Bit1<Zero>>);
exact_signed_division!(P3, Bit1<Bit1<Zero>>);

#[cfg(test)]
mod tests {
    use super::super::binary::{Bit0, Bit1};
    use super::*;

    trait Same<T> {}
    impl<T> Same<T> for T {}
    fn assert_same<A: Same<B>, B>() {}

    type One = Bit1<Zero>;
    type Two = Bit0<One>;
    type Z1<N> = Bit0<N>;
    type Z2<N> = Z1<Z1<N>>;
    type Z4<N> = Z2<Z2<N>>;
    type Z8<N> = Z4<Z4<N>>;
    type Z16<N> = Z8<Z8<N>>;
    type Z32<N> = Z16<Z16<N>>;
    type Z64<N> = Z32<Z32<N>>;
    type Z128<N> = Z64<Z64<N>>;
    type Z127<N> = Z64<Z32<Z16<Z8<Z4<Z2<Z1<N>>>>>>>;
    type O1<N> = Bit1<N>;
    type O2<N> = O1<O1<N>>;
    type O4<N> = O2<O2<N>>;
    type O8<N> = O4<O4<N>>;
    type O16<N> = O8<O8<N>>;
    type O32<N> = O16<O16<N>>;
    type O64<N> = O32<O32<N>>;
    type O128<N> = O64<O64<N>>;

    #[test]
    fn mixed_signs_cancel_and_negate_canonically() {
        type NegativeDifference = <Positive<One> as AddExponent<Negative<Two>>>::Output;
        type PositiveDifference = <Negative<One> as AddExponent<Positive<Two>>>::Output;

        assert_same::<<Positive<One> as AddExponent<Negative<One>>>::Output, Zero>();
        assert_same::<<Positive<One> as AddExponent<Negative<Two>>>::Output, Negative<One>>();
        assert_same::<<Negative<One> as AddExponent<Positive<Two>>>::Output, Positive<One>>();
        assert_same::<<Positive<One> as AddExponent<Positive<One>>>::Output, Positive<Two>>();
        assert_same::<<Negative<One> as AddExponent<Negative<One>>>::Output, Negative<Two>>();
        assert_same::<<Zero as AddExponent<Positive<One>>>::Output, Positive<One>>();
        assert_same::<<Positive<One> as AddExponent<Zero>>::Output, Positive<One>>();
        assert_same::<<Zero as AddExponent<Negative<One>>>::Output, Negative<One>>();
        assert_same::<<Negative<One> as AddExponent<Zero>>::Output, Negative<One>>();
        assert_same::<<Negative<One> as NegateExponent>::Output, Positive<One>>();
        assert_same::<<Zero as NegateExponent>::Output, Zero>();

        let mut negative_bit = false;
        let mut positive_bit = false;
        NegativeDifference::magnitude_bits(&mut |bit| negative_bit = bit);
        PositiveDifference::magnitude_bits(&mut |bit| positive_bit = bit);
        assert_eq!(NegativeDifference::SIGN, -1);
        assert_eq!(PositiveDifference::SIGN, 1);
        assert!(negative_bit);
        assert!(positive_bit);
    }

    #[test]
    fn signed_carry_and_borrow_cross_large_boundaries() {
        assert_same::<
            <Positive<Z127<One>> as AddExponent<Positive<Z127<One>>>>::Output,
            Positive<Z128<One>>,
        >();
        assert_same::<
            <Negative<Z127<One>> as AddExponent<Negative<Z127<One>>>>::Output,
            Negative<Z128<One>>,
        >();
        assert_same::<
            <Positive<O32<Zero>> as AddExponent<Positive<One>>>::Output,
            Positive<Z32<One>>,
        >();
        assert_same::<
            <Negative<O32<Zero>> as AddExponent<Negative<One>>>::Output,
            Negative<Z32<One>>,
        >();
        assert_same::<
            <Positive<Z32<One>> as AddExponent<Negative<One>>>::Output,
            Positive<O32<Zero>>,
        >();
        assert_same::<
            <Negative<Z32<One>> as AddExponent<Positive<One>>>::Output,
            Negative<O32<Zero>>,
        >();
        assert_same::<
            <Positive<O128<Zero>> as AddExponent<Positive<One>>>::Output,
            Positive<Z128<One>>,
        >();
        assert_same::<
            <Negative<O128<Zero>> as AddExponent<Negative<One>>>::Output,
            Negative<Z128<One>>,
        >();
        assert_same::<
            <Positive<Z128<One>> as SubExponent<Positive<One>>>::Output,
            Positive<O128<Zero>>,
        >();
        assert_same::<
            <Negative<Z128<One>> as SubExponent<Negative<One>>>::Output,
            Negative<O128<Zero>>,
        >();
    }

    #[test]
    fn signed_reflection_preserves_large_magnitude() {
        let mut bits = [false; 129];
        let mut len = 0;
        <Negative<Z128<One>>>::magnitude_bits(&mut |bit| {
            bits[len] = bit;
            len += 1;
        });
        assert_eq!(<Negative<Z128<One>> as DimensionExponent>::SIGN, -1);
        assert_eq!(len, 129);
        assert!(bits[0]);
        assert!(bits[1..].iter().all(|bit| !bit));
    }

    #[test]
    fn multiplication_preserves_zero_one_sign_and_nontrivial_products() {
        type Three = Bit1<One>;
        type Six = Bit0<Three>;
        type Eighteen = Bit0<Bit1<Bit0<Bit0<Bit1<Zero>>>>>;

        assert_same::<<Zero as Mul<Positive<Three>>>::Output, Zero>();
        assert_same::<<Negative<Three> as Mul<Zero>>::Output, Zero>();
        assert_same::<<Positive<One> as Mul<Negative<Six>>>::Output, Negative<Six>>();
        assert_same::<<Positive<Three> as Mul<Positive<Six>>>::Output, Positive<Eighteen>>();
        assert_same::<<Positive<Three> as Mul<Negative<Six>>>::Output, Negative<Eighteen>>();
        assert_same::<<Negative<Three> as Mul<Positive<Six>>>::Output, Negative<Eighteen>>();
        assert_same::<<Negative<Three> as Mul<Negative<Six>>>::Output, Positive<Eighteen>>();
    }

    #[test]
    fn multiplication_carries_across_wide_operands() {
        type Z63<N> = Z32<Z16<Z8<Z4<Z2<Z1<N>>>>>>;
        type TwoTo64PlusOne = Bit1<Z63<One>>;

        assert_same::<
            <Positive<TwoTo64PlusOne> as Mul<Positive<O64<Zero>>>>::Output,
            Positive<O128<Zero>>,
        >();
    }
}
