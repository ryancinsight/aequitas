//! Type-level arbitrary integer powers of physical dimensions.
//!
//! [`PowDimension`] multiplies every SI base exponent by a type-level integer
//! `P`, so `powi::<P2>()` squares a dimension and `powi::<N1>()` takes the
//! reciprocal. Unlike `uom`, whose `powi` only scales the *value* at runtime
//! and hardcodes a per-quantity dimension, Aequitas raises the dimension
//! itself at the type level — `Length::powi::<P2>()` is an `Area`, and
//! `Time::powi::<N1>()` is a `ReciprocalTime`. This is a strict capability
//! extension over `uom`'s integer-exponent model.
//!
//! The semantics marker is normalized to [`BaseSemantics`], matching
//! [`MultiplyDimension`] / [`DivideDimension`] and the root traits.
//! Non-normalizing semantic markers (affine coordinates and index-space types)
//! opt out through `NormalizingSemantics`.

use core::ops::Mul;

use typenum::{Integer, Prod};

use super::{
    BaseSemantics, Dimension, DimensionExponent, Negative, NormalizingSemantics, Positive, Zero,
};

/// Type-level integer power of a physical dimension.
#[diagnostic::on_unimplemented(
    message = "this Aequitas dimension cannot be raised to the requested power",
    note = "PowDimension requires type-level integer exponents throughout"
)]
pub trait PowDimension<P> {
    /// Dimension produced by raising to the `P`-th power.
    type Output;
}

impl<L, M, T, I, Th, N, J, Semantics, P> PowDimension<P>
    for Dimension<L, M, T, I, Th, N, J, Semantics>
where
    L: Integer + Mul<P>,
    M: Integer + Mul<P>,
    T: Integer + Mul<P>,
    I: Integer + Mul<P>,
    Th: Integer + Mul<P>,
    N: Integer + Mul<P>,
    J: Integer + Mul<P>,
    P: Integer,
    Prod<L, P>: Integer,
    Prod<M, P>: Integer,
    Prod<T, P>: Integer,
    Prod<I, P>: Integer,
    Prod<Th, P>: Integer,
    Prod<N, P>: Integer,
    Prod<J, P>: Integer,
    Semantics: NormalizingSemantics,
{
    type Output = Dimension<
        Prod<L, P>,
        Prod<M, P>,
        Prod<T, P>,
        Prod<I, P>,
        Prod<Th, P>,
        Prod<N, P>,
        Prod<J, P>,
        BaseSemantics,
    >;
}

macro_rules! native_power {
    ($power:ty $(, $parameter:ident)?) => {
        impl<L, M, T, I, Th, N, J, Semantics $(, $parameter)?> PowDimension<$power>
            for Dimension<L, M, T, I, Th, N, J, Semantics>
        where
            L: DimensionExponent + Mul<$power>,
            M: DimensionExponent + Mul<$power>,
            T: DimensionExponent + Mul<$power>,
            I: DimensionExponent + Mul<$power>,
            Th: DimensionExponent + Mul<$power>,
            N: DimensionExponent + Mul<$power>,
            J: DimensionExponent + Mul<$power>,
            $power: DimensionExponent,
            <L as Mul<$power>>::Output: DimensionExponent,
            <M as Mul<$power>>::Output: DimensionExponent,
            <T as Mul<$power>>::Output: DimensionExponent,
            <I as Mul<$power>>::Output: DimensionExponent,
            <Th as Mul<$power>>::Output: DimensionExponent,
            <N as Mul<$power>>::Output: DimensionExponent,
            <J as Mul<$power>>::Output: DimensionExponent,
            Semantics: NormalizingSemantics,
        {
            type Output = Dimension<
                <L as Mul<$power>>::Output,
                <M as Mul<$power>>::Output,
                <T as Mul<$power>>::Output,
                <I as Mul<$power>>::Output,
                <Th as Mul<$power>>::Output,
                <N as Mul<$power>>::Output,
                <J as Mul<$power>>::Output,
                BaseSemantics,
            >;
        }
    };
}

native_power!(Zero);
native_power!(Positive<P>, P);
native_power!(Negative<P>, P);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimension::{Bit0, Bit1};
    use typenum::P2;

    trait Same<T> {}
    impl<T> Same<T> for T {}

    type One = Bit1<Zero>;
    type Two = Bit0<One>;
    type Length = Dimension<Positive<One>, Zero, Zero, Zero, Zero, Zero, Zero>;
    type Area = Dimension<Positive<Two>, Zero, Zero, Zero, Zero, Zero, Zero>;

    #[test]
    fn native_exponents_drive_dimension_power() {
        fn same<A: Same<B>, B>() {}
        same::<<Length as PowDimension<Positive<Two>>>::Output, Area>();
    }

    #[test]
    fn generic_typenum_bounds_still_imply_dimension_power() {
        fn consumer<E, P>()
        where
            E: Integer + Mul<P>,
            P: Integer,
            <E as Mul<P>>::Output: Integer,
        {
            fn require<D: PowDimension<P>, P>() {}
            require::<Dimension<E, E, E, E, E, E, E>, P>();
        }

        consumer::<P2, P2>();
    }
}
