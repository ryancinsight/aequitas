//! Canonical arbitrary-width binary magnitudes.
//!
//! Bits are stored least-significant first. Arithmetic recurses over bits, so
//! its type depth is proportional to bit width rather than numeric value.

use core::marker::PhantomData;

use super::DimensionExponent;

/// The canonical zero magnitude.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Zero;

/// A zero low bit followed by a nonzero higher magnitude.
///
/// Invalid leading-zero forms do not implement [`DimensionExponent`].
///
/// ```compile_fail
/// use aequitas::dimension::{Bit0, DimensionExponent, Zero};
/// fn require_exponent<T: DimensionExponent>() {}
/// require_exponent::<Bit0<Zero>>();
/// ```
pub struct Bit0<N>(PhantomData<N>);

/// A one low bit followed by a canonical higher magnitude.
pub struct Bit1<N>(PhantomData<N>);

impl<N> Copy for Bit0<N> {}
impl<N> Clone for Bit0<N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Default for Bit0<N> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<N> core::fmt::Debug for Bit0<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Bit0")
    }
}
impl<N> PartialEq for Bit0<N> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl<N> Eq for Bit0<N> {}
impl<N> core::hash::Hash for Bit0<N> {
    fn hash<H: core::hash::Hasher>(&self, _state: &mut H) {}
}

impl<N> Copy for Bit1<N> {}
impl<N> Clone for Bit1<N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Default for Bit1<N> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<N> core::fmt::Debug for Bit1<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Bit1")
    }
}
impl<N> PartialEq for Bit1<N> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl<N> Eq for Bit1<N> {}
impl<N> core::hash::Hash for Bit1<N> {
    fn hash<H: core::hash::Hasher>(&self, _state: &mut H) {}
}

#[doc(hidden)]
pub trait Canonical: DimensionExponent {}
#[doc(hidden)]
pub trait NonZero: Canonical {}

impl Canonical for Zero {}
impl<N: NonZero> Canonical for Bit0<N> {}
impl<N: Canonical> Canonical for Bit1<N> {}
impl<N: NonZero> NonZero for Bit0<N> {}
impl<N: Canonical> NonZero for Bit1<N> {}

impl super::sealed::Sealed for Zero {}
impl DimensionExponent for Zero {
    const SIGN: i8 = 0;
    fn magnitude_bits(_: &mut impl FnMut(bool)) {}
}

impl<N: NonZero + DimensionExponent> super::sealed::Sealed for Bit0<N> {}
impl<N: NonZero + DimensionExponent> DimensionExponent for Bit0<N> {
    const SIGN: i8 = 1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        N::magnitude_bits(visitor);
        visitor(false);
    }
}

impl<N: Canonical + DimensionExponent> super::sealed::Sealed for Bit1<N> {}
impl<N: Canonical + DimensionExponent> DimensionExponent for Bit1<N> {
    const SIGN: i8 = 1;
    fn magnitude_bits(visitor: &mut impl FnMut(bool)) {
        N::magnitude_bits(visitor);
        visitor(true);
    }
}

#[doc(hidden)]
pub struct Carry0;
#[doc(hidden)]
pub struct Carry1;

#[doc(hidden)]
pub trait LowZero {
    type Output: Canonical;
}
impl LowZero for Zero {
    type Output = Zero;
}
impl<N: NonZero> LowZero for Bit0<N> {
    type Output = Bit0<Bit0<N>>;
}
impl<N: Canonical> LowZero for Bit1<N> {
    type Output = Bit0<Bit1<N>>;
}

#[doc(hidden)]
pub trait LowOne {
    type Output: NonZero;
}
impl LowOne for Zero {
    type Output = Bit1<Zero>;
}
impl<N: NonZero> LowOne for Bit0<N> {
    type Output = Bit1<Bit0<N>>;
}
impl<N: Canonical> LowOne for Bit1<N> {
    type Output = Bit1<Bit1<N>>;
}

#[doc(hidden)]
pub trait AddCarry<Rhs, Carry> {
    type Output: Canonical;
}
impl AddCarry<Zero, Carry0> for Zero {
    type Output = Zero;
}
impl AddCarry<Zero, Carry1> for Zero {
    type Output = Bit1<Zero>;
}
impl<N: NonZero> AddCarry<Zero, Carry0> for Bit0<N> {
    type Output = Bit0<N>;
}
impl<N: Canonical> AddCarry<Zero, Carry0> for Bit1<N> {
    type Output = Bit1<N>;
}
impl<N> AddCarry<Zero, Carry1> for Bit0<N>
where
    N: NonZero + AddCarry<Zero, Carry0>,
{
    type Output = Bit1<<N as AddCarry<Zero, Carry0>>::Output>;
}
impl<N> AddCarry<Zero, Carry1> for Bit1<N>
where
    N: Canonical + AddCarry<Zero, Carry1>,
    <N as AddCarry<Zero, Carry1>>::Output: NonZero,
{
    type Output = Bit0<<N as AddCarry<Zero, Carry1>>::Output>;
}
impl<N: NonZero> AddCarry<Bit0<N>, Carry0> for Zero {
    type Output = Bit0<N>;
}
impl<N: Canonical> AddCarry<Bit1<N>, Carry0> for Zero {
    type Output = Bit1<N>;
}
impl<N> AddCarry<Bit0<N>, Carry1> for Zero
where
    N: NonZero + AddCarry<Zero, Carry0>,
{
    type Output = Bit1<<N as AddCarry<Zero, Carry0>>::Output>;
}
impl<N> AddCarry<Bit1<N>, Carry1> for Zero
where
    N: Canonical + AddCarry<Zero, Carry1>,
    <N as AddCarry<Zero, Carry1>>::Output: NonZero,
{
    type Output = Bit0<<N as AddCarry<Zero, Carry1>>::Output>;
}

macro_rules! add_bits {
    ($left:ident, $right:ident, $carry:ty, $prepend:ident, $next:ty) => {
        impl<A, B> AddCarry<$right<B>, $carry> for $left<A>
        where
            A: Canonical + AddCarry<B, $next>,
            B: Canonical,
            <A as AddCarry<B, $next>>::Output: $prepend,
        {
            type Output = <<A as AddCarry<B, $next>>::Output as $prepend>::Output;
        }
    };
}
add_bits!(Bit0, Bit0, Carry0, LowZero, Carry0);
add_bits!(Bit0, Bit1, Carry0, LowOne, Carry0);
add_bits!(Bit1, Bit0, Carry0, LowOne, Carry0);
add_bits!(Bit1, Bit1, Carry0, LowZero, Carry1);
add_bits!(Bit0, Bit0, Carry1, LowOne, Carry0);
add_bits!(Bit0, Bit1, Carry1, LowZero, Carry1);
add_bits!(Bit1, Bit0, Carry1, LowZero, Carry1);
add_bits!(Bit1, Bit1, Carry1, LowOne, Carry1);

/// Adds two canonical binary magnitudes.
pub trait AddMagnitude<Rhs>: DimensionExponent {
    /// Canonical sum.
    type Output: DimensionExponent;
}

impl<Lhs, Rhs> AddMagnitude<Rhs> for Lhs
where
    Lhs: Canonical + AddCarry<Rhs, Carry0>,
    Rhs: Canonical,
{
    type Output = <Lhs as AddCarry<Rhs, Carry0>>::Output;
}

/// Multiplies canonical binary magnitudes.
pub trait MulMagnitude<Rhs>: DimensionExponent {
    /// Canonical product magnitude.
    type Output: DimensionExponent;
}

impl<Rhs: Canonical> MulMagnitude<Rhs> for Zero {
    type Output = Zero;
}

impl<N, Rhs> MulMagnitude<Rhs> for Bit0<N>
where
    N: NonZero + MulMagnitude<Rhs>,
    Rhs: Canonical,
    <N as MulMagnitude<Rhs>>::Output: LowZero,
{
    type Output = <<N as MulMagnitude<Rhs>>::Output as LowZero>::Output;
}

impl<N, Rhs> MulMagnitude<Rhs> for Bit1<N>
where
    N: Canonical + MulMagnitude<Rhs>,
    Rhs: Canonical + AddMagnitude<<<N as MulMagnitude<Rhs>>::Output as LowZero>::Output>,
    <N as MulMagnitude<Rhs>>::Output: LowZero,
    <Rhs as AddMagnitude<<<N as MulMagnitude<Rhs>>::Output as LowZero>::Output>>::Output: Canonical,
{
    type Output =
        <Rhs as AddMagnitude<<<N as MulMagnitude<Rhs>>::Output as LowZero>::Output>>::Output;
}

#[doc(hidden)]
pub struct Less;
#[doc(hidden)]
pub struct Equal;
#[doc(hidden)]
pub struct Greater;

#[doc(hidden)]
pub trait ResolveComparison<Low> {
    type Output;
}
impl<Low> ResolveComparison<Low> for Less {
    type Output = Less;
}
impl<Low> ResolveComparison<Low> for Equal {
    type Output = Low;
}
impl<Low> ResolveComparison<Low> for Greater {
    type Output = Greater;
}

#[doc(hidden)]
pub trait CompareBits<Rhs> {
    type Output;
}
impl CompareBits<Zero> for Zero {
    type Output = Equal;
}
impl<N: NonZero> CompareBits<Bit0<N>> for Zero {
    type Output = Less;
}
impl<N: Canonical> CompareBits<Bit1<N>> for Zero {
    type Output = Less;
}
impl<N: NonZero> CompareBits<Zero> for Bit0<N> {
    type Output = Greater;
}
impl<N: Canonical> CompareBits<Zero> for Bit1<N> {
    type Output = Greater;
}

macro_rules! compare_bits {
    ($left:ident, $right:ident, $low:ty) => {
        impl<A, B> CompareBits<$right<B>> for $left<A>
        where
            A: Canonical + CompareBits<B>,
            B: Canonical,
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

#[doc(hidden)]
pub trait CompareMagnitude<Rhs>: DimensionExponent {
    type Output;
}
impl<Lhs, Rhs> CompareMagnitude<Rhs> for Lhs
where
    Lhs: Canonical + CompareBits<Rhs>,
    Rhs: Canonical,
{
    type Output = <Lhs as CompareBits<Rhs>>::Output;
}

#[doc(hidden)]
pub trait SubBorrow<Rhs, Borrow> {
    type Output: Canonical;
}
impl SubBorrow<Zero, Carry0> for Zero {
    type Output = Zero;
}

macro_rules! subtract_bits {
    ($left:ident, $right:ident, $borrow:ty, $prepend:ident, $next:ty) => {
        impl<A, B> SubBorrow<$right<B>, $borrow> for $left<A>
        where
            A: Canonical + SubBorrow<B, $next>,
            B: Canonical,
            <A as SubBorrow<B, $next>>::Output: $prepend,
        {
            type Output = <<A as SubBorrow<B, $next>>::Output as $prepend>::Output;
        }
    };
}
subtract_bits!(Bit0, Bit0, Carry0, LowZero, Carry0);
subtract_bits!(Bit0, Bit1, Carry0, LowOne, Carry1);
subtract_bits!(Bit1, Bit0, Carry0, LowOne, Carry0);
subtract_bits!(Bit1, Bit1, Carry0, LowZero, Carry0);
subtract_bits!(Bit0, Bit0, Carry1, LowOne, Carry1);
subtract_bits!(Bit0, Bit1, Carry1, LowZero, Carry1);
subtract_bits!(Bit1, Bit0, Carry1, LowZero, Carry0);
subtract_bits!(Bit1, Bit1, Carry1, LowOne, Carry1);

impl<A: NonZero> SubBorrow<Zero, Carry0> for Bit0<A> {
    type Output = Bit0<A>;
}
impl<A: Canonical> SubBorrow<Zero, Carry0> for Bit1<A> {
    type Output = Bit1<A>;
}
impl<A> SubBorrow<Zero, Carry1> for Bit0<A>
where
    A: NonZero + SubBorrow<Zero, Carry1>,
    <A as SubBorrow<Zero, Carry1>>::Output: LowOne,
{
    type Output = <<A as SubBorrow<Zero, Carry1>>::Output as LowOne>::Output;
}
impl<A> SubBorrow<Zero, Carry1> for Bit1<A>
where
    A: Canonical + SubBorrow<Zero, Carry0>,
    <A as SubBorrow<Zero, Carry0>>::Output: LowZero,
{
    type Output = <<A as SubBorrow<Zero, Carry0>>::Output as LowZero>::Output;
}
impl<B> SubBorrow<Bit0<B>, Carry0> for Zero
where
    B: NonZero,
    Zero: SubBorrow<B, Carry0>,
    <Zero as SubBorrow<B, Carry0>>::Output: LowZero,
{
    type Output = <<Zero as SubBorrow<B, Carry0>>::Output as LowZero>::Output;
}
impl<B> SubBorrow<Bit1<B>, Carry0> for Zero
where
    B: Canonical,
    Zero: SubBorrow<B, Carry1>,
    <Zero as SubBorrow<B, Carry1>>::Output: LowOne,
{
    type Output = <<Zero as SubBorrow<B, Carry1>>::Output as LowOne>::Output;
}
impl<B> SubBorrow<Bit0<B>, Carry1> for Zero
where
    B: NonZero,
    Zero: SubBorrow<B, Carry1>,
    <Zero as SubBorrow<B, Carry1>>::Output: LowOne,
{
    type Output = <<Zero as SubBorrow<B, Carry1>>::Output as LowOne>::Output;
}
impl<B> SubBorrow<Bit1<B>, Carry1> for Zero
where
    B: Canonical,
    Zero: SubBorrow<B, Carry1>,
    <Zero as SubBorrow<B, Carry1>>::Output: LowZero,
{
    type Output = <<Zero as SubBorrow<B, Carry1>>::Output as LowZero>::Output;
}

/// Subtracts canonical magnitudes when the left operand is not smaller.
///
/// The result stays canonical for a valid subtraction.
///
/// ```
/// use aequitas::dimension::{Bit0, Bit1, DimensionExponent, SubMagnitude, Zero};
/// type One = Bit1<Zero>;
/// type Two = Bit0<One>;
/// type Difference = <Two as SubMagnitude<One>>::Output;
/// let mut bits = [false; 1];
/// Difference::magnitude_bits(&mut |bit| bits[0] = bit);
/// assert_eq!(bits, [true]);
/// ```
///
/// Underflow has no implementation, so it cannot produce an invalid magnitude.
///
/// ```compile_fail
/// use aequitas::dimension::{Bit0, Bit1, SubMagnitude, Zero};
/// type One = Bit1<Zero>;
/// type Two = Bit0<One>;
/// type Underflow = <One as SubMagnitude<Two>>::Output;
/// fn require_type<T>() {}
/// require_type::<Underflow>();
/// ```
pub trait SubMagnitude<Rhs>: DimensionExponent {
    /// Canonical difference.
    type Output: DimensionExponent;
}
impl<Lhs, Rhs> SubMagnitude<Rhs> for Lhs
where
    Lhs: Canonical + SubBorrow<Rhs, Carry0>,
    Rhs: Canonical,
{
    type Output = <Lhs as SubBorrow<Rhs, Carry0>>::Output;
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Same<T> {}
    impl<T> Same<T> for T {}
    fn assert_same<A: Same<B>, B>() {}

    type One = Bit1<Zero>;
    type Z1<N> = Bit0<N>;
    type Z2<N> = Z1<Z1<N>>;
    type Z4<N> = Z2<Z2<N>>;
    type Z8<N> = Z4<Z4<N>>;
    type Z16<N> = Z8<Z8<N>>;
    type Z32<N> = Z16<Z16<N>>;
    type Z64<N> = Z32<Z32<N>>;
    type Z128<N> = Z64<Z64<N>>;
    type O1<N> = Bit1<N>;
    type O2<N> = O1<O1<N>>;
    type O4<N> = O2<O2<N>>;
    type O8<N> = O4<O4<N>>;
    type O16<N> = O8<O8<N>>;
    type O32<N> = O16<O16<N>>;
    type O64<N> = O32<O32<N>>;
    type O128<N> = O64<O64<N>>;

    #[test]
    fn carry_and_borrow_cross_large_bit_boundaries() {
        assert_same::<<O32<Zero> as AddMagnitude<One>>::Output, Z32<One>>();
        assert_same::<<Z32<One> as SubMagnitude<One>>::Output, O32<Zero>>();
        assert_same::<<O128<Zero> as AddMagnitude<One>>::Output, Z128<One>>();
        assert_same::<<Z128<One> as SubMagnitude<One>>::Output, O128<Zero>>();
    }

    #[test]
    fn reflection_uses_canonical_bits() {
        let mut bits = [false; 129];
        let mut len = 0;
        <Z128<One>>::magnitude_bits(&mut |bit| {
            bits[len] = bit;
            len += 1;
        });
        assert_eq!(len, 129);
        assert!(bits[0]);
        assert!(bits[1..].iter().all(|bit| !bit));
    }
}
