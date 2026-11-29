//! First-party type-level signed exponents.

use core::marker::PhantomData;

/// Type-level zero magnitude.
pub struct Zero;
/// Type-level successor magnitude.
pub struct Succ<N>(PhantomData<N>);
/// Positive signed magnitude.
pub struct Positive<N>(PhantomData<N>);
/// Negative signed magnitude.
pub struct Negative<N>(PhantomData<N>);

/// Type-level natural-number addition.
pub trait AddMagnitude<Rhs> {
    type Output;
}
impl<Rhs> AddMagnitude<Rhs> for Zero {
    type Output = Rhs;
}
impl<N, Rhs> AddMagnitude<Rhs> for Succ<N>
where
    N: AddMagnitude<Rhs>,
{
    type Output = Succ<<N as AddMagnitude<Rhs>>::Output>;
}

/// Type-level natural-number multiplication.
pub trait MulMagnitude<Rhs> {
    type Output;
}
impl<Rhs> MulMagnitude<Rhs> for Zero {
    type Output = Zero;
}
impl<N, Rhs> MulMagnitude<Rhs> for Succ<N>
where
    N: MulMagnitude<Rhs>,
    Rhs: AddMagnitude<<N as MulMagnitude<Rhs>>::Output>,
{
    type Output = <Rhs as AddMagnitude<<N as MulMagnitude<Rhs>>::Output>>::Output;
}

/// Type-level natural-number comparison.
pub trait CompareMagnitude<Rhs> {
    type Output;
}
/// Less-than comparison result.
pub struct Less;
/// Equality comparison result.
pub struct Equal;
/// Greater-than comparison result.
pub struct Greater;
impl CompareMagnitude<Zero> for Zero {
    type Output = Equal;
}
impl<N> CompareMagnitude<Succ<N>> for Zero {
    type Output = Less;
}
impl<N> CompareMagnitude<Zero> for Succ<N> {
    type Output = Greater;
}
impl<N, M> CompareMagnitude<Succ<M>> for Succ<N>
where
    N: CompareMagnitude<M>,
{
    type Output = <N as CompareMagnitude<M>>::Output;
}

/// Type-level subtraction, available when the left magnitude is at least the right.
pub trait SubMagnitude<Rhs> {
    type Output;
}
impl<N> SubMagnitude<Zero> for N {
    type Output = N;
}
impl<N, M> SubMagnitude<Succ<M>> for Succ<N>
where
    N: SubMagnitude<M>,
{
    type Output = <N as SubMagnitude<M>>::Output;
}

/// Exact natural-number division. No implementation exists when a remainder is present.
pub trait DivExact<Rhs> {
    type Output;
}
impl<Rhs> DivExact<Succ<Rhs>> for Zero {
    type Output = Zero;
}
/// Internal division decision selected by magnitude comparison.
pub trait DivideStep<N, D> {
    type Output;
}
impl<N, D> DivideStep<N, D> for Equal {
    type Output = Succ<Zero>;
}
impl<N, D> DivideStep<N, D> for Greater
where
    N: SubMagnitude<D>,
    <N as SubMagnitude<D>>::Output: DivExact<D>,
{
    type Output = Succ<<<N as SubMagnitude<D>>::Output as DivExact<D>>::Output>;
}
impl<N, D> DivExact<D> for Succ<N>
where
    D: SuccMagnitude,
    Succ<N>: CompareMagnitude<D>,
    <Succ<N> as CompareMagnitude<D>>::Output: DivideStep<Succ<N>, D>,
{
    type Output = <<Succ<N> as CompareMagnitude<D>>::Output as DivideStep<Succ<N>, D>>::Output;
}

/// Marker for non-zero magnitudes.
pub trait SuccMagnitude {}
impl<N> SuccMagnitude for Succ<N> {}
impl<N, D> DivExact<Positive<D>> for Positive<N>
where
    N: DivExact<D>,
{
    type Output = Positive<<N as DivExact<D>>::Output>;
}
impl<N, D> DivExact<Positive<D>> for Negative<N>
where
    N: DivExact<D>,
{
    type Output = Negative<<N as DivExact<D>>::Output>;
}

/// Resolves a positive-minus-negative magnitude comparison.
pub trait ResolveDifference<A, B> {
    type Output;
}
impl<A, B> ResolveDifference<A, B> for Equal {
    type Output = Zero;
}
impl<A, B> ResolveDifference<A, B> for Greater
where
    A: SubMagnitude<B>,
{
    type Output = Positive<<A as SubMagnitude<B>>::Output>;
}
impl<A, B> ResolveDifference<A, B> for Less
where
    B: SubMagnitude<A>,
{
    type Output = Negative<<B as SubMagnitude<A>>::Output>;
}
/// Resolves a negative-plus-positive magnitude comparison.
pub trait ResolveNegativePositive<A, B> {
    type Output;
}
impl<A, B> ResolveNegativePositive<A, B> for Equal {
    type Output = Zero;
}
impl<A, B> ResolveNegativePositive<A, B> for Greater
where
    A: SubMagnitude<B>,
{
    type Output = Negative<<A as SubMagnitude<B>>::Output>;
}
impl<A, B> ResolveNegativePositive<A, B> for Less
where
    B: SubMagnitude<A>,
{
    type Output = Positive<<B as SubMagnitude<A>>::Output>;
}

/// Type-level signed-exponent addition.
pub trait AddExponent<Rhs> {
    /// Resulting signed exponent.
    type Output;
}
impl<A, B> AddExponent<Positive<B>> for Positive<A>
where
    A: AddMagnitude<B>,
{
    type Output = Positive<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Negative<A>
where
    A: AddMagnitude<B>,
{
    type Output = Negative<<A as AddMagnitude<B>>::Output>;
}
impl<A, B> AddExponent<Negative<B>> for Positive<A>
where
    A: CompareMagnitude<B>,
    <A as CompareMagnitude<B>>::Output: ResolveDifference<A, B>,
{
    type Output = <<A as CompareMagnitude<B>>::Output as ResolveDifference<A, B>>::Output;
}
impl<A, B> AddExponent<Positive<B>> for Negative<A>
where
    A: CompareMagnitude<B>,
    <A as CompareMagnitude<B>>::Output: ResolveNegativePositive<A, B>,
{
    type Output = <<A as CompareMagnitude<B>>::Output as ResolveNegativePositive<A, B>>::Output;
}
impl AddExponent<Zero> for Zero {
    type Output = Zero;
}

/// Type-level signed-exponent subtraction.
pub trait SubExponent<Rhs> {
    /// Resulting signed exponent.
    type Output;
}
impl<A, B> SubExponent<Positive<B>> for Positive<A>
where
    Positive<A>: AddExponent<Negative<B>>,
{
    type Output = <Positive<A> as AddExponent<Negative<B>>>::Output;
}
impl<A, B> SubExponent<Negative<B>> for Positive<A>
where
    Positive<A>: AddExponent<Positive<B>>,
{
    type Output = <Positive<A> as AddExponent<Positive<B>>>::Output;
}
impl<A, B> SubExponent<Positive<B>> for Negative<A>
where
    Negative<A>: AddExponent<Negative<B>>,
{
    type Output = <Negative<A> as AddExponent<Negative<B>>>::Output;
}
impl<A, B> SubExponent<Negative<B>> for Negative<A>
where
    Negative<A>: AddExponent<Positive<B>>,
{
    type Output = <Negative<A> as AddExponent<Positive<B>>>::Output;
}

/// Type-level signed-exponent multiplication.
pub trait MulExponent<Rhs> {
    /// Resulting signed exponent.
    type Output;
}
impl<A, B> MulExponent<Positive<B>> for Positive<A>
where
    A: MulMagnitude<B>,
{
    type Output = Positive<<A as MulMagnitude<B>>::Output>;
}
impl<A, B> MulExponent<Positive<B>> for Negative<A>
where
    A: MulMagnitude<B>,
{
    type Output = Negative<<A as MulMagnitude<B>>::Output>;
}
impl<A, B> MulExponent<Negative<B>> for Positive<A>
where
    A: MulMagnitude<B>,
{
    type Output = Negative<<A as MulMagnitude<B>>::Output>;
}
impl<A, B> MulExponent<Negative<B>> for Negative<A>
where
    A: MulMagnitude<B>,
{
    type Output = Positive<<A as MulMagnitude<B>>::Output>;
}

#[cfg(test)]
mod tests {
    use super::*;
    type One = Positive<Succ<Zero>>;
    type Two = Positive<Succ<Succ<Zero>>>;
    type Three = Positive<Succ<Succ<Succ<Zero>>>>;
    type NegOne = Negative<Succ<Zero>>;
    type NegTwo = Negative<Succ<Succ<Zero>>>;
    type Four = Positive<Succ<Succ<Succ<Succ<Zero>>>>>;

    fn assert_type<T>() {}

    #[test]
    fn signed_add_subtract_and_multiply_are_exact() {
        assert_type::<<One as AddExponent<Two>>::Output>();
        assert_type::<<Two as SubExponent<One>>::Output>();
        assert_type::<<Two as AddExponent<NegOne>>::Output>();
        assert_type::<<NegTwo as AddExponent<One>>::Output>();
        assert_type::<<Two as MulExponent<Three>>::Output>();
        assert_type::<<Four as DivExact<Two>>::Output>();
    }
}
