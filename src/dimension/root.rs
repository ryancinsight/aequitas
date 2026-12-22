//! Type-level rational powers of physical dimensions.
//!
//! [`SqrtDimension`] halves every SI base exponent (the square root of a
//! squared quantity), and [`CbrtDimension`] thirds them (the cube root of a
//! cubed quantity). These let `Quantity::sqrt()` and `Quantity::cbrt()` carry
//! the correct half/third dimension at the type level — e.g. `sqrt(area)` is a
//! length and `cbrt(volume)` is a length. The general `uom` crate cannot
//! express fractional dimensions, so this is a strict capability extension.
//!
//! Both traits are implemented once over every exponent that supports exact
//! division. Each base exponent is divided through [`typenum::PartialDiv`],
//! which is defined only when the division leaves no remainder. A dimension
//! with any exponent that is odd (for `sqrt`) or not a multiple of three (for
//! `cbrt`) therefore has no impl, and trait resolution rejects it for every
//! shape, not only the shapes the SI inventory ships. Plain `typenum::Div` is
//! not used because it truncates: `P1 / P2` would be zero, which would admit
//! `sqrt(length)` silently.
//!
//! A rejected dimension is reported through typenum's `Rem` requirement, not
//! through the `on_unimplemented` message below. The generic impl matches
//! every shape by its head, so rustc reports the nested exponent obligation
//! and never the trait-level message. That message appears only when no impl
//! matches at all: a non-dimension type shows it on a direct trait bound
//! (E0277), but not through a method call, which reports only the unmet
//! `SqrtDimension` bound.
//!
//! The root output normalizes the semantic marker to `BaseSemantics`, matching
//! `MultiplyDimension` / `DivideDimension`. `Angle` has all exponents zero, so
//! it roots to dimensionless under both traits, matching the Python `Angle`
//! surface. `ReciprocalVolume` roots through `CbrtDimension` to a reciprocal
//! length.

use typenum::{P2, P3, PartialDiv};

use super::{BaseSemantics, Dimension, NormalizingSemantics};

/// Type-level square root of a physical dimension.
///
/// An inexact native root has no implementation.
///
/// ```compile_fail
/// use aequitas::dimension::{Bit1, Dimension, Positive, SqrtDimension, Zero};
/// type One = Bit1<Zero>;
/// type Length = Dimension<Positive<One>, Zero, Zero, Zero, Zero, Zero, Zero>;
/// fn require<D: SqrtDimension>() {}
/// require::<Length>();
/// ```
#[diagnostic::on_unimplemented(
    message = "this type has no even-exponent square root",
    note = "SqrtDimension requires every SI exponent to be divisible by two"
)]
pub trait SqrtDimension {
    /// Dimension produced by the square root.
    type Output;
}

/// Type-level cube root of a physical dimension.
///
/// ```compile_fail
/// use aequitas::dimension::{Bit0, Bit1, CbrtDimension, Dimension, Positive, Zero};
/// type Two = Bit0<Bit1<Zero>>;
/// type SquaredLength = Dimension<Positive<Two>, Zero, Zero, Zero, Zero, Zero, Zero>;
/// fn require<D: CbrtDimension>() {}
/// require::<SquaredLength>();
/// ```
#[diagnostic::on_unimplemented(
    message = "this type has no third-exponent cube root",
    note = "CbrtDimension requires every SI exponent to be divisible by three"
)]
pub trait CbrtDimension {
    /// Dimension produced by the cube root.
    type Output;
}

impl<L, M, T, I, Th, N, J, Semantics> SqrtDimension for Dimension<L, M, T, I, Th, N, J, Semantics>
where
    L: PartialDiv<P2>,
    M: PartialDiv<P2>,
    T: PartialDiv<P2>,
    I: PartialDiv<P2>,
    Th: PartialDiv<P2>,
    N: PartialDiv<P2>,
    J: PartialDiv<P2>,
    Semantics: NormalizingSemantics,
{
    type Output = Dimension<
        <L as PartialDiv<P2>>::Output,
        <M as PartialDiv<P2>>::Output,
        <T as PartialDiv<P2>>::Output,
        <I as PartialDiv<P2>>::Output,
        <Th as PartialDiv<P2>>::Output,
        <N as PartialDiv<P2>>::Output,
        <J as PartialDiv<P2>>::Output,
        BaseSemantics,
    >;
}

impl<L, M, T, I, Th, N, J, Semantics> CbrtDimension for Dimension<L, M, T, I, Th, N, J, Semantics>
where
    L: PartialDiv<P3>,
    M: PartialDiv<P3>,
    T: PartialDiv<P3>,
    I: PartialDiv<P3>,
    Th: PartialDiv<P3>,
    N: PartialDiv<P3>,
    J: PartialDiv<P3>,
    Semantics: NormalizingSemantics,
{
    type Output = Dimension<
        <L as PartialDiv<P3>>::Output,
        <M as PartialDiv<P3>>::Output,
        <T as PartialDiv<P3>>::Output,
        <I as PartialDiv<P3>>::Output,
        <Th as PartialDiv<P3>>::Output,
        <N as PartialDiv<P3>>::Output,
        <J as PartialDiv<P3>>::Output,
        BaseSemantics,
    >;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimension::{Bit0, Bit1, Negative, Positive, Zero};
    use typenum::Integer;

    trait Same<T> {}
    impl<T> Same<T> for T {}
    fn same<A: Same<B>, B>() {}

    type One = Bit1<Zero>;
    type Two = Bit0<One>;
    type Three = Bit1<One>;
    type Four = Bit0<Two>;
    type Six = Bit0<Three>;
    type Nine = Bit1<Four>;
    type Z1<N> = Bit0<N>;
    type Z2<N> = Z1<Z1<N>>;
    type Z4<N> = Z2<Z2<N>>;
    type Z8<N> = Z4<Z4<N>>;
    type Z16<N> = Z8<Z8<N>>;
    type Z32<N> = Z16<Z16<N>>;
    type Z64<N> = Z32<Z32<N>>;
    type Z128<N> = Z64<Z64<N>>;

    type Square = Dimension<
        Positive<Two>,
        Negative<Two>,
        Zero,
        Positive<Four>,
        Negative<Four>,
        Positive<Six>,
        Negative<Six>,
    >;
    type SquareRoot = Dimension<
        Positive<One>,
        Negative<One>,
        Zero,
        Positive<Two>,
        Negative<Two>,
        Positive<Three>,
        Negative<Three>,
    >;
    type Cube = Dimension<
        Positive<Three>,
        Negative<Three>,
        Zero,
        Positive<Six>,
        Negative<Six>,
        Positive<Nine>,
        Negative<Nine>,
    >;

    #[test]
    fn native_roots_cover_zero_sign_and_every_axis() {
        same::<<Square as SqrtDimension>::Output, SquareRoot>();
        same::<<Cube as CbrtDimension>::Output, SquareRoot>();
    }

    #[test]
    fn exact_roots_cross_a_wide_boundary() {
        type WideSquare =
            Dimension<Positive<Z128<Two>>, Negative<Z128<Two>>, Zero, Zero, Zero, Zero, Zero>;
        type WideCube =
            Dimension<Positive<Z128<Three>>, Negative<Z128<Three>>, Zero, Zero, Zero, Zero, Zero>;
        type WideRoot =
            Dimension<Positive<Z128<One>>, Negative<Z128<One>>, Zero, Zero, Zero, Zero, Zero>;
        same::<<WideSquare as SqrtDimension>::Output, WideRoot>();
        same::<<WideCube as CbrtDimension>::Output, WideRoot>();
    }

    #[test]
    fn generic_typenum_bounds_still_imply_exact_roots() {
        fn square<E>()
        where
            E: Integer + PartialDiv<P2>,
            <E as PartialDiv<P2>>::Output: Integer,
        {
            fn require<D: SqrtDimension>() {}
            require::<Dimension<E, E, E, E, E, E, E>>();
        }
        fn cube<E>()
        where
            E: Integer + PartialDiv<P3>,
            <E as PartialDiv<P3>>::Output: Integer,
        {
            fn require<D: CbrtDimension>() {}
            require::<Dimension<E, E, E, E, E, E, E>>();
        }

        square::<typenum::P2>();
        cube::<typenum::P3>();
    }
}
