use core::ops::{Add, Sub};
use typenum::{Diff, Integer, Sum};

use super::{
    AddExponent, BaseSemantics, Dimension, Negative, NormalizingSemantics, Positive, SubExponent,
    Zero,
};

trait AddAxis<Rhs> {
    type Output;
}

impl<Lhs, Rhs> AddAxis<Rhs> for Lhs
where
    Lhs: Integer + Add<Rhs>,
    Rhs: Integer,
    Sum<Lhs, Rhs>: Integer,
{
    type Output = Sum<Lhs, Rhs>;
}

trait SubtractAxis<Rhs> {
    type Output;
}

impl<Lhs, Rhs> SubtractAxis<Rhs> for Lhs
where
    Lhs: Integer + Sub<Rhs>,
    Rhs: Integer,
    Diff<Lhs, Rhs>: Integer,
{
    type Output = Diff<Lhs, Rhs>;
}

macro_rules! signed_axis_operation {
    ($axis:ident, $operation:ident) => {
        impl<Rhs> $axis<Rhs> for Zero
        where
            Zero: $operation<Rhs>,
        {
            type Output = <Zero as $operation<Rhs>>::Output;
        }

        impl<Magnitude, Rhs> $axis<Rhs> for Positive<Magnitude>
        where
            Positive<Magnitude>: $operation<Rhs>,
        {
            type Output = <Positive<Magnitude> as $operation<Rhs>>::Output;
        }

        impl<Magnitude, Rhs> $axis<Rhs> for Negative<Magnitude>
        where
            Negative<Magnitude>: $operation<Rhs>,
        {
            type Output = <Negative<Magnitude> as $operation<Rhs>>::Output;
        }
    };
}

signed_axis_operation!(AddAxis, AddExponent);
signed_axis_operation!(SubtractAxis, SubExponent);

/// Type-level multiplication of physical dimensions.
///
/// Multiplication adds the corresponding SI base exponents.
#[diagnostic::on_unimplemented(
    message = "these Aequitas dimensions cannot be multiplied",
    note = "use Dimension<...> with supported canonical integer exponents",
    note = "a `Local` dimension meets only another `Local` one or a pure number: convert with `LocalUnit` first"
)]
pub trait MultiplyDimension<Rhs> {
    /// Dimension produced by multiplication.
    type Output;
}

/// Type-level division of physical dimensions.
///
/// Division subtracts the right-hand SI base exponents from the left-hand
/// exponents.
#[diagnostic::on_unimplemented(
    message = "these Aequitas dimensions cannot be divided",
    note = "use Dimension<...> with supported canonical integer exponents",
    note = "a `Local` dimension meets only another `Local` one or a pure number: convert with `LocalUnit` first"
)]
pub trait DivideDimension<Rhs> {
    /// Dimension produced by division.
    type Output;
}

impl<
    Ll,
    Ml,
    Tl,
    Il,
    Thl,
    Nl,
    Jl,
    LhsSemantics,
    Lr,
    Mr,
    Tr,
    Ir,
    Thr,
    Nr,
    Jr,
    RhsSemantics,
    Lo,
    Mo,
    To,
    Io,
    Tho,
    No,
    Jo,
> MultiplyDimension<Dimension<Lr, Mr, Tr, Ir, Thr, Nr, Jr, RhsSemantics>>
    for Dimension<Ll, Ml, Tl, Il, Thl, Nl, Jl, LhsSemantics>
where
    LhsSemantics: NormalizingSemantics,
    RhsSemantics: NormalizingSemantics,
    Ll: AddAxis<Lr, Output = Lo>,
    Ml: AddAxis<Mr, Output = Mo>,
    Tl: AddAxis<Tr, Output = To>,
    Il: AddAxis<Ir, Output = Io>,
    Thl: AddAxis<Thr, Output = Tho>,
    Nl: AddAxis<Nr, Output = No>,
    Jl: AddAxis<Jr, Output = Jo>,
{
    type Output = Dimension<Lo, Mo, To, Io, Tho, No, Jo, BaseSemantics>;
}

impl<
    Ll,
    Ml,
    Tl,
    Il,
    Thl,
    Nl,
    Jl,
    LhsSemantics,
    Lr,
    Mr,
    Tr,
    Ir,
    Thr,
    Nr,
    Jr,
    RhsSemantics,
    Lo,
    Mo,
    To,
    Io,
    Tho,
    No,
    Jo,
> DivideDimension<Dimension<Lr, Mr, Tr, Ir, Thr, Nr, Jr, RhsSemantics>>
    for Dimension<Ll, Ml, Tl, Il, Thl, Nl, Jl, LhsSemantics>
where
    LhsSemantics: NormalizingSemantics,
    RhsSemantics: NormalizingSemantics,
    Ll: SubtractAxis<Lr, Output = Lo>,
    Ml: SubtractAxis<Mr, Output = Mo>,
    Tl: SubtractAxis<Tr, Output = To>,
    Il: SubtractAxis<Ir, Output = Io>,
    Thl: SubtractAxis<Thr, Output = Tho>,
    Nl: SubtractAxis<Nr, Output = No>,
    Jl: SubtractAxis<Jr, Output = Jo>,
{
    type Output = Dimension<Lo, Mo, To, Io, Tho, No, Jo, BaseSemantics>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Quantity,
        dimension::{Bit0, Bit1},
    };

    type One = Bit1<Zero>;
    type Two = Bit0<One>;
    type Length = Dimension<Positive<One>, Zero, Zero, Zero, Zero, Zero, Zero>;
    type Area = Dimension<Positive<Two>, Zero, Zero, Zero, Zero, Zero, Zero>;
    type Time = Dimension<Zero, Zero, Positive<One>, Zero, Zero, Zero, Zero>;
    type Velocity = Dimension<Positive<One>, Zero, Negative<One>, Zero, Zero, Zero, Zero>;

    #[test]
    fn sealed_exponents_drive_quantity_products_and_quotients() {
        let velocity = Quantity::<i32, Velocity>::from_base(3);
        let time = Quantity::<i32, Time>::from_base(2);
        let length: Quantity<i32, Length> = velocity * time;
        assert_eq!(*length.as_base(), 6);

        let side = Quantity::<i32, Length>::from_base(4);
        let area: Quantity<i32, Area> = side * side;
        assert_eq!(*area.as_base(), 16);

        let time = Quantity::<i32, Time>::from_base(2);
        let recovered: Quantity<i32, Velocity> = length / time;
        assert_eq!(*recovered.as_base(), 3);

        let length = Quantity::<i32, Length>::from_base(6);
        let velocity = Quantity::<i32, Velocity>::from_base(3);
        let elapsed: Quantity<i32, Time> = length / velocity;
        assert_eq!(*elapsed.as_base(), 2);
    }

    #[test]
    fn generic_typenum_bounds_still_imply_dimension_algebra() {
        fn product<E, P>()
        where
            E: Integer + Add<P>,
            P: Integer,
            Sum<E, P>: Integer,
        {
            fn require<L: MultiplyDimension<R>, R>() {}
            require::<Dimension<E, E, E, E, E, E, E>, Dimension<P, P, P, P, P, P, P>>();
        }

        fn quotient<E, P>()
        where
            E: Integer + Sub<P>,
            P: Integer,
            Diff<E, P>: Integer,
        {
            fn require<L: DivideDimension<R>, R>() {}
            require::<Dimension<E, E, E, E, E, E, E>, Dimension<P, P, P, P, P, P, P>>();
        }

        product::<typenum::P2, typenum::N1>();
        quotient::<typenum::P2, typenum::N1>();
    }
}
