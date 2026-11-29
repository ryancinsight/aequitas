//! Canonical arbitrary-width binary signed exponents.
//!
//! Bits are stored least-significant first. A [`Bit0`] always has a nonzero
//! higher part, so zero and every nonzero integer each have one representation.
//! Arithmetic recurses over bits, not over the represented numeric value.

use core::marker::PhantomData;

/// The zero magnitude and canonical signed zero.
pub struct Zero;
/// A zero low bit followed by a nonzero higher magnitude.
pub struct Bit0<N>(PhantomData<N>);
/// A one low bit followed by a higher magnitude.
pub struct Bit1<N>(PhantomData<N>);

/// A canonical binary magnitude.
pub trait Magnitude {}
/// A canonical nonzero binary magnitude.
pub trait NonZeroMagnitude: Magnitude {}

impl Magnitude for Zero {}
impl<N: NonZeroMagnitude> Magnitude for Bit0<N> {}
impl<N: Magnitude> Magnitude for Bit1<N> {}
impl<N: NonZeroMagnitude> NonZeroMagnitude for Bit0<N> {}
impl<N: Magnitude> NonZeroMagnitude for Bit1<N> {}

/// A positive signed exponent.
pub struct Positive<N>(PhantomData<N>);
/// A negative signed exponent.
pub struct Negative<N>(PhantomData<N>);

/// A canonical signed exponent.
pub trait SignedExponent {}
impl SignedExponent for Zero {}
impl<N: NonZeroMagnitude> SignedExponent for Positive<N> {}
impl<N: NonZeroMagnitude> SignedExponent for Negative<N> {}

/// Less-than comparison result.
pub struct Less;
/// Equality comparison result.
pub struct Equal;
/// Greater-than comparison result.
pub struct Greater;

#[doc(hidden)]
pub struct C0;
#[doc(hidden)]
pub struct C1;

#[doc(hidden)]
pub trait LowZero {
    #[doc(hidden)]
    type Output: Magnitude;
}
impl LowZero for Zero {
    type Output = Zero;
}
impl<N: NonZeroMagnitude> LowZero for Bit0<N> {
    type Output = Bit0<Bit0<N>>;
}
impl<N: Magnitude> LowZero for Bit1<N> {
    type Output = Bit0<Bit1<N>>;
}

#[doc(hidden)]
pub trait LowOne {
    #[doc(hidden)]
    type Output: NonZeroMagnitude;
}
impl LowOne for Zero {
    type Output = Bit1<Zero>;
}
impl<N: NonZeroMagnitude> LowOne for Bit0<N> {
    type Output = Bit1<Bit0<N>>;
}
impl<N: Magnitude> LowOne for Bit1<N> {
    type Output = Bit1<Bit1<N>>;
}

#[doc(hidden)]
pub trait AddCarry<Rhs, Carry> {
    #[doc(hidden)]
    type Output: Magnitude;
}
impl AddCarry<Zero, C0> for Zero {
    type Output = Zero;
}
impl AddCarry<Zero, C1> for Zero {
    type Output = Bit1<Zero>;
}
impl<N: NonZeroMagnitude> AddCarry<Zero, C0> for Bit0<N> {
    type Output = Bit0<N>;
}
impl<N: Magnitude> AddCarry<Zero, C0> for Bit1<N> {
    type Output = Bit1<N>;
}
impl<N> AddCarry<Zero, C1> for Bit0<N>
where
    N: NonZeroMagnitude + AddCarry<Zero, C0>,
{
    type Output = Bit1<<N as AddCarry<Zero, C0>>::Output>;
}
impl<N> AddCarry<Zero, C1> for Bit1<N>
where
    N: Magnitude + AddCarry<Zero, C1>,
    <N as AddCarry<Zero, C1>>::Output: NonZeroMagnitude,
{
    type Output = Bit0<<N as AddCarry<Zero, C1>>::Output>;
}
impl<N: NonZeroMagnitude> AddCarry<Bit0<N>, C0> for Zero {
    type Output = Bit0<N>;
}
impl<N: Magnitude> AddCarry<Bit1<N>, C0> for Zero {
    type Output = Bit1<N>;
}
impl<N> AddCarry<Bit0<N>, C1> for Zero
where
    N: NonZeroMagnitude + AddCarry<Zero, C0>,
{
    type Output = Bit1<<N as AddCarry<Zero, C0>>::Output>;
}
impl<N> AddCarry<Bit1<N>, C1> for Zero
where
    N: Magnitude + AddCarry<Zero, C1>,
    <N as AddCarry<Zero, C1>>::Output: NonZeroMagnitude,
{
    type Output = Bit0<<N as AddCarry<Zero, C1>>::Output>;
}

macro_rules! add_bits {
    ($left:ident, $right:ident, $carry:ty, $prepend:ident, $next:ty) => {
        impl<A, B> AddCarry<$right<B>, $carry> for $left<A>
        where
            A: Magnitude + AddCarry<B, $next>,
            B: Magnitude,
            <A as AddCarry<B, $next>>::Output: $prepend,
        {
            type Output = <<A as AddCarry<B, $next>>::Output as $prepend>::Output;
        }
    };
}
add_bits!(Bit0, Bit0, C0, LowZero, C0);
add_bits!(Bit0, Bit1, C0, LowOne, C0);
add_bits!(Bit1, Bit0, C0, LowOne, C0);
add_bits!(Bit1, Bit1, C0, LowZero, C1);
add_bits!(Bit0, Bit0, C1, LowOne, C0);
add_bits!(Bit0, Bit1, C1, LowZero, C1);
add_bits!(Bit1, Bit0, C1, LowZero, C1);
add_bits!(Bit1, Bit1, C1, LowOne, C1);

/// Adds two binary magnitudes.
pub trait AddMagnitude<Rhs: Magnitude> {
    /// Canonical sum.
    type Output: Magnitude;
}
impl<Lhs, Rhs> AddMagnitude<Rhs> for Lhs
where
    Lhs: Magnitude + AddCarry<Rhs, C0>,
    Rhs: Magnitude,
{
    type Output = <Lhs as AddCarry<Rhs, C0>>::Output;
}

#[doc(hidden)]
pub trait ResolveComparison<Low> {
    #[doc(hidden)]
    type Output;
}
impl<Low> ResolveComparison<Low> for Less {
    type Output = Less;
}
impl<Low> ResolveComparison<Low> for Greater {
    type Output = Greater;
}
impl<Low> ResolveComparison<Low> for Equal {
    type Output = Low;
}

#[doc(hidden)]
pub trait CompareBits<Rhs> {
    #[doc(hidden)]
    type Output;
}
impl CompareBits<Zero> for Zero {
    type Output = Equal;
}
impl<N: NonZeroMagnitude> CompareBits<Bit0<N>> for Zero {
    type Output = Less;
}
impl<N: Magnitude> CompareBits<Bit1<N>> for Zero {
    type Output = Less;
}
impl<N: NonZeroMagnitude> CompareBits<Zero> for Bit0<N> {
    type Output = Greater;
}
impl<N: Magnitude> CompareBits<Zero> for Bit1<N> {
    type Output = Greater;
}
macro_rules! compare_bits {
    ($left:ident, $right:ident, $low:ty) => {
        impl<A, B> CompareBits<$right<B>> for $left<A>
        where
            A: Magnitude + CompareBits<B>,
            B: Magnitude,
            <A as CompareBits<B>>::Output: ResolveComparison<$low>,
        {
            type Output = <<A as CompareBits<B>>::Output as ResolveComparison<$low>>::Output;
        }
    };
}
compare_bits!(Bit0, Bit0, Equal);
compare_bits!(Bit0, Bit1, Less);
compare_bits!(Bit1, Bit0, Greater);
compare_bits!(Bit1, Bit1, Equal);

/// Compares two binary magnitudes.
pub trait CompareMagnitude<Rhs: Magnitude> {
    /// [`Less`], [`Equal`], or [`Greater`].
    type Output;
}
impl<Lhs, Rhs> CompareMagnitude<Rhs> for Lhs
where
    Lhs: Magnitude + CompareBits<Rhs>,
    Rhs: Magnitude,
{
    type Output = <Lhs as CompareBits<Rhs>>::Output;
}

#[doc(hidden)]
pub trait SubBorrow<Rhs, Borrow> {
    #[doc(hidden)]
    type Output: Magnitude;
}
impl SubBorrow<Zero, C0> for Zero {
    type Output = Zero;
}
macro_rules! subtract_bits {
    ($left:ident, $right:ident, $borrow:ty, $prepend:ident, $next:ty) => {
        impl<A, B> SubBorrow<$right<B>, $borrow> for $left<A>
        where
            A: Magnitude + SubBorrow<B, $next>,
            B: Magnitude,
            <A as SubBorrow<B, $next>>::Output: $prepend,
        {
            type Output = <<A as SubBorrow<B, $next>>::Output as $prepend>::Output;
        }
    };
}
subtract_bits!(Bit0, Bit0, C0, LowZero, C0);
subtract_bits!(Bit0, Bit1, C0, LowOne, C1);
subtract_bits!(Bit1, Bit0, C0, LowOne, C0);
subtract_bits!(Bit1, Bit1, C0, LowZero, C0);
subtract_bits!(Bit0, Bit0, C1, LowOne, C1);
subtract_bits!(Bit0, Bit1, C1, LowZero, C1);
subtract_bits!(Bit1, Bit0, C1, LowZero, C0);
subtract_bits!(Bit1, Bit1, C1, LowOne, C1);
impl<A: NonZeroMagnitude> SubBorrow<Zero, C0> for Bit0<A> {
    type Output = Bit0<A>;
}
impl<A: Magnitude> SubBorrow<Zero, C0> for Bit1<A> {
    type Output = Bit1<A>;
}
impl<A> SubBorrow<Zero, C1> for Bit0<A>
where
    A: NonZeroMagnitude + SubBorrow<Zero, C1>,
    <A as SubBorrow<Zero, C1>>::Output: LowOne,
{
    type Output = <<A as SubBorrow<Zero, C1>>::Output as LowOne>::Output;
}
impl<A> SubBorrow<Zero, C1> for Bit1<A>
where
    A: Magnitude + SubBorrow<Zero, C0>,
    <A as SubBorrow<Zero, C0>>::Output: LowZero,
{
    type Output = <<A as SubBorrow<Zero, C0>>::Output as LowZero>::Output;
}
impl<B> SubBorrow<Bit0<B>, C0> for Zero
where
    B: NonZeroMagnitude,
    Zero: SubBorrow<B, C0>,
    <Zero as SubBorrow<B, C0>>::Output: LowZero,
{
    type Output = <<Zero as SubBorrow<B, C0>>::Output as LowZero>::Output;
}
impl<B> SubBorrow<Bit1<B>, C0> for Zero
where
    B: Magnitude,
    Zero: SubBorrow<B, C1>,
    <Zero as SubBorrow<B, C1>>::Output: LowOne,
{
    type Output = <<Zero as SubBorrow<B, C1>>::Output as LowOne>::Output;
}
impl<B> SubBorrow<Bit0<B>, C1> for Zero
where
    B: NonZeroMagnitude,
    Zero: SubBorrow<B, C1>,
    <Zero as SubBorrow<B, C1>>::Output: LowOne,
{
    type Output = <<Zero as SubBorrow<B, C1>>::Output as LowOne>::Output;
}
impl<B> SubBorrow<Bit1<B>, C1> for Zero
where
    B: Magnitude,
    Zero: SubBorrow<B, C1>,
    <Zero as SubBorrow<B, C1>>::Output: LowZero,
{
    type Output = <<Zero as SubBorrow<B, C1>>::Output as LowZero>::Output;
}

/// Subtracts magnitudes when the left operand is at least the right operand.
pub trait SubMagnitude<Rhs: Magnitude> {
    /// Canonical difference.
    type Output: Magnitude;
}
impl<Lhs, Rhs> SubMagnitude<Rhs> for Lhs
where
    Lhs: Magnitude + SubBorrow<Rhs, C0>,
    Rhs: Magnitude,
{
    type Output = <Lhs as SubBorrow<Rhs, C0>>::Output;
}

/// Doubles a magnitude in one bit-level step.
pub trait DoubleMagnitude {
    /// Canonical doubled magnitude.
    type Output: Magnitude;
}
impl DoubleMagnitude for Zero {
    type Output = Zero;
}
impl<N: NonZeroMagnitude> DoubleMagnitude for Bit0<N> {
    type Output = Bit0<Bit0<N>>;
}
impl<N: Magnitude> DoubleMagnitude for Bit1<N> {
    type Output = Bit0<Bit1<N>>;
}

/// Multiplies two binary magnitudes.
pub trait MulMagnitude<Rhs: Magnitude> {
    /// Canonical product.
    type Output: Magnitude;
}
impl<Rhs: Magnitude> MulMagnitude<Rhs> for Zero {
    type Output = Zero;
}
impl<N, Rhs> MulMagnitude<Rhs> for Bit0<N>
where
    N: NonZeroMagnitude + MulMagnitude<Rhs>,
    Rhs: Magnitude,
    <N as MulMagnitude<Rhs>>::Output: DoubleMagnitude,
{
    type Output = <<N as MulMagnitude<Rhs>>::Output as DoubleMagnitude>::Output;
}
impl<N, Rhs> MulMagnitude<Rhs> for Bit1<N>
where
    N: Magnitude + MulMagnitude<Rhs>,
    Rhs: Magnitude + AddMagnitude<<<N as MulMagnitude<Rhs>>::Output as DoubleMagnitude>::Output>,
    <N as MulMagnitude<Rhs>>::Output: DoubleMagnitude,
{
    type Output = <Rhs as AddMagnitude<
        <<N as MulMagnitude<Rhs>>::Output as DoubleMagnitude>::Output,
    >>::Output;
}

#[doc(hidden)]
pub trait DivideDigit<Shifted: Magnitude, Divisor: NonZeroMagnitude, High: Magnitude> {
    #[doc(hidden)]
    type Quotient: Magnitude;
    #[doc(hidden)]
    type Remainder: Magnitude;
}
impl<S, D, Q> DivideDigit<S, D, Q> for Less
where
    S: Magnitude,
    D: NonZeroMagnitude,
    Q: Magnitude + LowZero,
{
    type Quotient = <Q as LowZero>::Output;
    type Remainder = S;
}
impl<S, D, Q> DivideDigit<S, D, Q> for Equal
where
    S: Magnitude,
    D: NonZeroMagnitude,
    Q: Magnitude + LowOne,
{
    type Quotient = <Q as LowOne>::Output;
    type Remainder = Zero;
}
impl<S, D, Q> DivideDigit<S, D, Q> for Greater
where
    S: Magnitude + SubMagnitude<D>,
    D: NonZeroMagnitude,
    Q: Magnitude + LowOne,
{
    type Quotient = <Q as LowOne>::Output;
    type Remainder = <S as SubMagnitude<D>>::Output;
}

#[doc(hidden)]
pub trait DivideBit<D: NonZeroMagnitude, Bit> {
    #[doc(hidden)]
    type Quotient: Magnitude;
    #[doc(hidden)]
    type Remainder: Magnitude;
}
macro_rules! divide_bit {
    ($bit:ty, $prepend:ident) => {
        impl<D, Q, R> DivideBit<D, $bit> for (Q, R)
        where
            D: NonZeroMagnitude,
            Q: Magnitude,
            R: Magnitude + $prepend,
            <R as $prepend>::Output: CompareMagnitude<D>,
            <<R as $prepend>::Output as CompareMagnitude<D>>::Output:
                DivideDigit<<R as $prepend>::Output, D, Q>,
        {
            type Quotient =
                <<<R as $prepend>::Output as CompareMagnitude<D>>::Output as DivideDigit<
                    <R as $prepend>::Output,
                    D,
                    Q,
                >>::Quotient;
            type Remainder =
                <<<R as $prepend>::Output as CompareMagnitude<D>>::Output as DivideDigit<
                    <R as $prepend>::Output,
                    D,
                    Q,
                >>::Remainder;
        }
    };
}
divide_bit!(C0, LowZero);
divide_bit!(C1, LowOne);

#[doc(hidden)]
pub trait DivRem<D: NonZeroMagnitude> {
    #[doc(hidden)]
    type Quotient: Magnitude;
    #[doc(hidden)]
    type Remainder: Magnitude;
}

#[doc(hidden)]
pub type DivisionState<N, D> = (<N as DivRem<D>>::Quotient, <N as DivRem<D>>::Remainder);

impl<D: NonZeroMagnitude> DivRem<D> for Zero {
    type Quotient = Zero;
    type Remainder = Zero;
}
macro_rules! div_rem {
    ($number:ident, $bit:ty) => {
        impl<N, D> DivRem<D> for $number<N>
        where
            N: Magnitude + DivRem<D>,
            D: NonZeroMagnitude,
            DivisionState<N, D>: DivideBit<D, $bit>,
        {
            type Quotient = <DivisionState<N, D> as DivideBit<D, $bit>>::Quotient;
            type Remainder = <DivisionState<N, D> as DivideBit<D, $bit>>::Remainder;
        }
    };
}
div_rem!(Bit0, C0);
div_rem!(Bit1, C1);

/// Performs exact binary long division.
///
/// No implementation exists for zero divisors or nonzero remainders.
pub trait DivExact<Rhs> {
    /// Exact quotient.
    type Output;
}
impl<N, D> DivExact<D> for N
where
    N: Magnitude + DivRem<D, Remainder = Zero>,
    D: NonZeroMagnitude,
{
    type Output = <N as DivRem<D>>::Quotient;
}

/// Negates a signed exponent.
pub trait NegateExponent {
    /// Canonical negated exponent.
    type Output: SignedExponent;
}
impl NegateExponent for Zero {
    type Output = Zero;
}
impl<N: NonZeroMagnitude> NegateExponent for Positive<N> {
    type Output = Negative<N>;
}
impl<N: NonZeroMagnitude> NegateExponent for Negative<N> {
    type Output = Positive<N>;
}

#[doc(hidden)]
pub trait ResolveDifference<A: NonZeroMagnitude, B: NonZeroMagnitude> {
    #[doc(hidden)]
    type Output: SignedExponent;
}
impl<A: NonZeroMagnitude, B: NonZeroMagnitude> ResolveDifference<A, B> for Equal {
    type Output = Zero;
}
impl<A, B> ResolveDifference<A, B> for Greater
where
    A: NonZeroMagnitude + SubMagnitude<B>,
    B: NonZeroMagnitude,
    <A as SubMagnitude<B>>::Output: NonZeroMagnitude,
{
    type Output = Positive<<A as SubMagnitude<B>>::Output>;
}
impl<A, B> ResolveDifference<A, B> for Less
where
    A: NonZeroMagnitude,
    B: NonZeroMagnitude + SubMagnitude<A>,
    <B as SubMagnitude<A>>::Output: NonZeroMagnitude,
{
    type Output = Negative<<B as SubMagnitude<A>>::Output>;
}

/// Adds signed exponents.
pub trait AddExponent<Rhs: SignedExponent> {
    /// Canonical signed sum.
    type Output: SignedExponent;
}
impl<Rhs: SignedExponent> AddExponent<Rhs> for Zero {
    type Output = Rhs;
}
impl<N: NonZeroMagnitude> AddExponent<Zero> for Positive<N> {
    type Output = Positive<N>;
}
impl<N: NonZeroMagnitude> AddExponent<Zero> for Negative<N> {
    type Output = Negative<N>;
}
impl<A, B> AddExponent<Positive<B>> for Positive<A>
where
    A: NonZeroMagnitude + AddMagnitude<B>,
    B: NonZeroMagnitude,
    <A as AddMagnitude<B>>::Output: NonZeroMagnitude,
{
    type Output = Positive<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Negative<A>
where
    A: NonZeroMagnitude + AddMagnitude<B>,
    B: NonZeroMagnitude,
    <A as AddMagnitude<B>>::Output: NonZeroMagnitude,
{
    type Output = Negative<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Positive<A>
where
    A: NonZeroMagnitude + CompareMagnitude<B>,
    B: NonZeroMagnitude,
    <A as CompareMagnitude<B>>::Output: ResolveDifference<A, B>,
{
    type Output = <<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output;
}
impl<A, B> AddExponent<Positive<B>> for Negative<A>
where
    A: NonZeroMagnitude + CompareMagnitude<B>,
    B: NonZeroMagnitude,
    <A as CompareMagnitude<B>>::Output: ResolveDifference<A, B>,
    <<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output: NegateExponent,
{
    type Output = <<<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output as NegateExponent>::Output;
}

/// Subtracts signed exponents.
pub trait SubExponent<Rhs: SignedExponent> {
    /// Canonical signed difference.
    type Output: SignedExponent;
}
impl<Lhs, Rhs> SubExponent<Rhs> for Lhs
where
    Lhs: SignedExponent + AddExponent<<Rhs as NegateExponent>::Output>,
    Rhs: SignedExponent + NegateExponent,
{
    type Output = <Lhs as AddExponent<<Rhs as NegateExponent>::Output>>::Output;
}

/// Doubles a signed exponent.
pub trait DoubleExponent {
    /// Canonical doubled exponent.
    type Output: SignedExponent;
}
impl DoubleExponent for Zero {
    type Output = Zero;
}
impl<N> DoubleExponent for Positive<N>
where
    N: NonZeroMagnitude + DoubleMagnitude,
    <N as DoubleMagnitude>::Output: NonZeroMagnitude,
{
    type Output = Positive<<N as DoubleMagnitude>::Output>;
}
impl<N> DoubleExponent for Negative<N>
where
    N: NonZeroMagnitude + DoubleMagnitude,
    <N as DoubleMagnitude>::Output: NonZeroMagnitude,
{
    type Output = Negative<<N as DoubleMagnitude>::Output>;
}

/// Multiplies signed exponents.
pub trait MulExponent<Rhs: SignedExponent> {
    /// Canonical signed product.
    type Output: SignedExponent;
}
impl<Rhs: SignedExponent> MulExponent<Rhs> for Zero {
    type Output = Zero;
}
impl<N: NonZeroMagnitude> MulExponent<Zero> for Positive<N> {
    type Output = Zero;
}
impl<N: NonZeroMagnitude> MulExponent<Zero> for Negative<N> {
    type Output = Zero;
}
macro_rules! multiply_signed {
    ($left:ident, $right:ident, $output:ident) => {
        impl<A, B> MulExponent<$right<B>> for $left<A>
        where
            A: NonZeroMagnitude + MulMagnitude<B>,
            B: NonZeroMagnitude,
            <A as MulMagnitude<B>>::Output: NonZeroMagnitude,
        {
            type Output = $output<<A as MulMagnitude<B>>::Output>;
        }
    };
}
multiply_signed!(Positive, Positive, Positive);
multiply_signed!(Positive, Negative, Negative);
multiply_signed!(Negative, Positive, Negative);
multiply_signed!(Negative, Negative, Positive);

impl<N, D> DivExact<Positive<D>> for Positive<N>
where
    N: NonZeroMagnitude + DivExact<D>,
    D: NonZeroMagnitude,
    <N as DivExact<D>>::Output: NonZeroMagnitude,
{
    type Output = Positive<<N as DivExact<D>>::Output>;
}
impl<N, D> DivExact<Positive<D>> for Negative<N>
where
    N: NonZeroMagnitude + DivExact<D>,
    D: NonZeroMagnitude,
    <N as DivExact<D>>::Output: NonZeroMagnitude,
{
    type Output = Negative<<N as DivExact<D>>::Output>;
}
impl<D: NonZeroMagnitude> DivExact<Positive<D>> for Zero {
    type Output = Zero;
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Same<T> {}
    impl<T> Same<T> for T {}
    fn assert_same<A: Same<B>, B>() {}

    type M1 = Bit1<Zero>;
    type M2 = Bit0<M1>;
    type M3 = Bit1<M1>;
    type M4 = Bit0<M2>;
    type M6 = Bit0<M3>;
    type M7 = Bit1<M3>;
    type M8 = Bit0<Bit0<M2>>;
    type M9 = Bit1<M4>;
    type M12 = Bit0<M6>;
    type P1 = Positive<M1>;
    type P2 = Positive<M2>;
    type P3 = Positive<M3>;
    type P7 = Positive<M7>;
    type P8 = Positive<M8>;
    type N1 = Negative<M1>;
    type N2 = Negative<M2>;
    type N3 = Negative<M3>;

    type D1<N> = Bit0<N>;
    type D2<N> = D1<D1<N>>;
    type D4<N> = D2<D2<N>>;
    type D8<N> = D4<D4<N>>;
    type D16<N> = D8<D8<N>>;
    type D32<N> = D16<D16<N>>;
    type D64<N> = D32<D32<N>>;
    type D128<N> = D64<D64<N>>;
    type TwoTo32 = D32<M1>;
    type TwoTo128 = D128<M1>;

    #[test]
    fn carries_and_borrows_cross_bit_boundaries() {
        assert_same::<<P7 as AddExponent<P1>>::Output, P8>();
        assert_same::<<P8 as SubExponent<P1>>::Output, P7>();
        assert_same::<<P3 as MulExponent<P2>>::Output, Positive<Bit0<M3>>>();
        assert_same::<<P8 as DivExact<P2>>::Output, Positive<Bit0<M2>>>();
        assert_same::<<Positive<M9> as DivExact<P3>>::Output, P3>();
        assert_same::<<Negative<M12> as DivExact<P3>>::Output, Negative<M4>>();
    }

    #[test]
    fn mixed_signs_and_zero_are_canonical() {
        assert_same::<<P2 as AddExponent<N3>>::Output, N1>();
        assert_same::<<N2 as AddExponent<P3>>::Output, P1>();
        assert_same::<<P3 as AddExponent<N3>>::Output, Zero>();
        assert_same::<<N1 as NegateExponent>::Output, P1>();
        assert_same::<<N2 as DoubleExponent>::Output, Negative<Bit0<M2>>>();
    }

    #[test]
    fn large_powers_remain_bit_bounded() {
        assert_same::<<Positive<TwoTo32> as DoubleExponent>::Output, Positive<Bit0<TwoTo32>>>();
        assert_same::<<Negative<TwoTo32> as DoubleExponent>::Output, Negative<Bit0<TwoTo32>>>();
        assert_same::<<Negative<TwoTo128> as NegateExponent>::Output, Positive<TwoTo128>>();
    }
}
