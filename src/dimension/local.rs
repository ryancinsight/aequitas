//! Dimensions counted in a unit that only the running program knows.
//!
//! [`Local`] marks the dimension; [`LocalUnit`](crate::unit::LocalUnit) is the
//! unit. ADR 0025 records why the marker exists and what it does not catch.

use core::marker::PhantomData;

use typenum::{NInt, NonZero, PInt, Unsigned, Z0};

use super::{
    CbrtDimension, Dimension, DivideDimension, MultiplyDimension, Negative, Positive, PowDimension,
    SqrtDimension, Zero,
};

/// `D`, counted in a unit that the owner of the number states at run time,
/// instead of in the coherent SI unit.
///
/// The vertices of a mesh file are lengths, but whether `2.5` means millimetres
/// or inches is written in the file. `Quantity<T, Local<Length>>` holds the
/// `2.5` as it was read. It has the arithmetic of a length, and it is not a
/// [`Length`](crate::systems::si::quantities::Length) until the mesh's
/// [`LocalUnit`](crate::unit::LocalUnit) has converted it:
///
/// ```
/// use aequitas::{
///     Quantity,
///     dimension::Local,
///     systems::si::{dimensions, quantities::Area, units::{Millimeter, SquareMillimeter}},
///     unit::LocalUnit,
/// };
///
/// type MeshLength = Quantity<f64, Local<dimensions::Length>>;
/// type MeshArea = Quantity<f64, Local<dimensions::Area>>;
///
/// let (width, height) = (MeshLength::from_base(3.0), MeshLength::from_base(4.0));
/// let area: MeshArea = width * height;
/// let diagonal: MeshLength = (width * width + height * height).sqrt();
/// assert_eq!(diagonal, MeshLength::from_base(5.0));
///
/// let unit = LocalUnit::<dimensions::Length>::of::<Millimeter>();
/// let area: Area = unit.to_si(area);
/// assert_eq!(area, Area::from_unit::<SquareMillimeter>(12.0));
/// ```
///
/// # Rules
///
/// - `Local<A>` and `Local<B>` multiply and divide to `Local` of what `A` and
///   `B` give. A result whose exponents are all zero, such as the ratio of two
///   lengths, is a plain dimensionless quantity. Powers, roots and reciprocals
///   follow the same rule.
/// - Two local quantities add, subtract and compare if their dimensions agree
///   and `D` allows it.
/// - A local quantity scales by a number or by a dimensionless quantity. It
///   does not meet any other SI quantity; convert one of the two first.
/// - It has no [`Unit`](crate::unit::Unit) and no
///   [`WireDimension`](super::WireDimension), so nothing prints it with a unit
///   symbol or records it as SI.
///
/// # What the type does not catch
///
/// The marker says that the unit is stated elsewhere, not where. Two meshes in
/// different units have coordinates of one type, and combining them is a check
/// for the running program.
///
/// Counts of different dimensions fit together only if their units do. A speed
/// in kilometres per hour times a time in seconds over a length in millimetres
/// has no exponent left and comes out as a plain number, but the units have not
/// cancelled. Count the speed in millimetres per second, or convert first.
///
/// # What does not compile
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _metres: Length = edge;
/// ```
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = edge + Length::from_base(1.0);
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = edge < Length::from_base(1.0);
/// ```
///
/// A squared distance is not a distance:
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::dimensions};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = edge * edge < edge;
/// ```
///
/// Pascals times square millimetres are not newtons:
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Pressure}};
/// let area = Quantity::<f64, Local<dimensions::Area>>::from_base(2.0);
/// let _ = Pressure::from_base(1.0) * area;
/// ```
///
/// A unit symbol cannot be claimed for it:
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, units::Meter}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = format!("{}", edge.display(Meter));
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Local<D>(PhantomData<D>);

/// Mixes that must not compile and that the documentation of [`Local`] leaves
/// out.
///
/// A length in metres is not a local one:
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// fn weld(_distance: Quantity<f64, Local<dimensions::Length>>) {}
/// weld(Length::from_base(1.0e-7));
/// ```
///
/// Nor is a local area an SI one:
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Area}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _: Area = edge * edge;
/// ```
///
/// Millimetres per second are not metres per second:
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Time}};
/// let path = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = path / Time::from_base(1.0);
/// ```
///
/// Subtraction in place, and the SI operand on the left:
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let mut edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// edge -= Length::from_base(1.0);
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let edge = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0);
/// let _ = Length::from_base(1.0) - edge;
/// ```
///
/// A unit type states metres and cannot state a local length:
///
/// ```compile_fail,E0277
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, units::Millimeter}};
/// let _ = Quantity::<f64, Local<dimensions::Length>>::from_unit::<Millimeter>(2.0);
/// ```
///
/// The record of a coordinate states SI exponents and a scale:
///
/// ```compile_fail,E0277
/// use aequitas::{dimension::{Local, WireDimension}, systems::si::dimensions};
/// let _ = <Local<dimensions::Length> as WireDimension>::EXPONENTS;
/// ```
///
/// Positions do not add, do not scale, and do not move by an SI length:
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::dimensions};
/// let height = Quantity::<f64, Local<dimensions::Position>>::from_base(2.0);
/// let _ = height + height;
/// ```
///
/// ```compile_fail,E0369
/// use aequitas::{Quantity, dimension::Local, systems::si::dimensions};
/// let height = Quantity::<f64, Local<dimensions::Position>>::from_base(2.0);
/// let _ = height * 2.0;
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::{Quantity, dimension::Local, systems::si::{dimensions, quantities::Length}};
/// let height = Quantity::<f64, Local<dimensions::Position>>::from_base(2.0);
/// let _ = height + Length::from_base(1.0);
/// ```
///
/// A local length has no square root:
///
/// ```compile_fail,E0599
/// use aequitas::{Quantity, dimension::Local, systems::si::dimensions};
/// let _ = Quantity::<f64, Local<dimensions::Length>>::from_base(2.0).sqrt();
/// ```
#[cfg(doctest)]
struct ForbiddenMixes;

/// The marker of a dimension that arithmetic on local quantities produced:
/// `Local<Self>`, or `Self` if every exponent is zero.
pub(crate) trait Localize {
    type Output;
}

/// Results of [`Localize`] that still count a power of some unit.
pub(crate) trait Counted {}
impl<D> Counted for Local<D> {}

/// One axis of [`Localize`]: `Marked` if the exponent `Self` is not zero,
/// else whatever the axes before it chose.
trait LocalizeAxis<Chosen, Marked> {
    type Output;
}

impl<Chosen, Marked> LocalizeAxis<Chosen, Marked> for Z0 {
    type Output = Chosen;
}
impl<U: Unsigned + NonZero, Chosen, Marked> LocalizeAxis<Chosen, Marked> for PInt<U> {
    type Output = Marked;
}
impl<U: Unsigned + NonZero, Chosen, Marked> LocalizeAxis<Chosen, Marked> for NInt<U> {
    type Output = Marked;
}
impl<Chosen, Marked> LocalizeAxis<Chosen, Marked> for Zero {
    type Output = Chosen;
}
impl<Magnitude, Chosen, Marked> LocalizeAxis<Chosen, Marked> for Positive<Magnitude> {
    type Output = Marked;
}
impl<Magnitude, Chosen, Marked> LocalizeAxis<Chosen, Marked> for Negative<Magnitude> {
    type Output = Marked;
}

impl<L, M, T, I, Th, N, J, S, AfterL, AfterM, AfterT, AfterI, AfterTh, AfterN, AfterJ> Localize
    for Dimension<L, M, T, I, Th, N, J, S>
where
    L: LocalizeAxis<Self, Local<Self>, Output = AfterL>,
    M: LocalizeAxis<AfterL, Local<Self>, Output = AfterM>,
    T: LocalizeAxis<AfterM, Local<Self>, Output = AfterT>,
    I: LocalizeAxis<AfterT, Local<Self>, Output = AfterI>,
    Th: LocalizeAxis<AfterI, Local<Self>, Output = AfterTh>,
    N: LocalizeAxis<AfterTh, Local<Self>, Output = AfterN>,
    J: LocalizeAxis<AfterN, Local<Self>, Output = AfterJ>,
{
    type Output = AfterJ;
}

// Every law defers to the one of `D`, so a semantic marker keeps its own rules
// inside `Local`, and only the marker of the result is decided here.
//
// The operand beside a `Local` one is spelled out as a `Dimension` with seven
// zero exponents, never as a type parameter with a bound. An impl of
// `MultiplyDimension<Local<B>>` for a parameter would be a candidate for every
// SI dimension, and `length * x` with `x` still to be inferred would recurse
// through `Local<Local<..>>` without end.
macro_rules! local_law {
    ($law:ident) => {
        impl<A, B, Out> $law<Local<B>> for Local<A>
        where
            A: $law<B>,
            A::Output: Localize<Output = Out>,
        {
            type Output = Out;
        }

        local_law!(@unitless $law, Z0);
        local_law!(@unitless $law, Zero);
    };
    (@unitless $law:ident, $zero:ty) => {
        impl<D, S, Out> $law<Dimension<$zero, $zero, $zero, $zero, $zero, $zero, $zero, S>>
            for Local<D>
        where
            D: $law<Dimension<$zero, $zero, $zero, $zero, $zero, $zero, $zero, S>>,
            D::Output: Localize<Output = Out>,
        {
            type Output = Out;
        }

        impl<S, L, M, T, I, Th, N, J, R, Out> $law<Local<Dimension<L, M, T, I, Th, N, J, R>>>
            for Dimension<$zero, $zero, $zero, $zero, $zero, $zero, $zero, S>
        where
            Self: $law<Dimension<L, M, T, I, Th, N, J, R>>,
            <Self as $law<Dimension<L, M, T, I, Th, N, J, R>>>::Output: Localize<Output = Out>,
        {
            type Output = Out;
        }
    };
}

local_law!(MultiplyDimension);
local_law!(DivideDimension);

impl<D, P, Out> PowDimension<P> for Local<D>
where
    D: PowDimension<P>,
    D::Output: Localize<Output = Out>,
{
    type Output = Out;
}

impl<D, Out> SqrtDimension for Local<D>
where
    D: SqrtDimension,
    D::Output: Localize<Output = Out>,
{
    type Output = Out;
}

impl<D, Out> CbrtDimension for Local<D>
where
    D: CbrtDimension,
    D::Output: Localize<Output = Out>,
{
    type Output = Out;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dimension::{Bit0, Bit1},
        systems::si::dimensions as si,
    };
    use typenum::{N1, N2, P1, P2, P3};

    trait Same<T> {}
    impl<T> Same<T> for T {}
    fn same<A: Same<B>, B>() {}

    type Product<A, B> = <A as MultiplyDimension<B>>::Output;
    type Quotient<A, B> = <A as DivideDimension<B>>::Output;
    type Raised<A, P> = <A as PowDimension<P>>::Output;

    type Length = Local<si::Length>;
    type Area = Local<si::Area>;
    type Volume = Local<si::Volume>;

    #[test]
    fn local_dimensions_keep_the_marker_while_a_power_of_a_unit_is_left() {
        same::<Product<Length, Length>, Area>();
        same::<Product<Area, Length>, Volume>();
        same::<Quotient<Volume, Area>, Length>();
        same::<Quotient<Length, Area>, Local<si::ReciprocalLength>>();
        same::<Quotient<Length, Length>, si::Dimensionless>();
        same::<Raised<Length, P3>, Volume>();
        same::<Raised<Length, N1>, Local<si::ReciprocalLength>>();
        same::<Raised<Length, Z0>, si::Dimensionless>();
        same::<<Area as SqrtDimension>::Output, Length>();
        same::<<Volume as CbrtDimension>::Output, Length>();
    }

    /// Each axis alone must keep the marker: a local velocity over a local
    /// length still counts the unit of time.
    #[test]
    fn any_single_axis_keeps_the_marker() {
        macro_rules! single_axes {
            ($($axis:ty),+) => {$(
                same::<<$axis as Localize>::Output, Local<$axis>>();
            )+};
        }
        single_axes!(
            Dimension<P1, Z0, Z0, Z0, Z0, Z0, Z0>,
            Dimension<Z0, N1, Z0, Z0, Z0, Z0, Z0>,
            Dimension<Z0, Z0, P2, Z0, Z0, Z0, Z0>,
            Dimension<Z0, Z0, Z0, N2, Z0, Z0, Z0>,
            Dimension<Z0, Z0, Z0, Z0, P1, Z0, Z0>,
            Dimension<Z0, Z0, Z0, Z0, Z0, N1, Z0>,
            Dimension<Z0, Z0, Z0, Z0, Z0, Z0, P1>
        );
        same::<Quotient<Local<si::Velocity>, Length>, Local<si::Frequency>>();
        same::<Quotient<Local<si::Pressure>, Local<si::Pressure>>, si::Dimensionless>();
    }

    #[test]
    fn a_unitless_factor_acts_as_it_does_on_the_plain_dimension() {
        same::<Product<Length, si::Dimensionless>, Length>();
        same::<Product<si::Dimensionless, Length>, Length>();
        same::<Quotient<Length, si::Dimensionless>, Length>();
        same::<Quotient<si::Dimensionless, Length>, Local<si::ReciprocalLength>>();
        same::<Product<si::Angle, Length>, Length>();
        same::<Product<Local<si::GridSpacing>, si::IndexOffset>, Length>();
        same::<Quotient<Length, Local<si::GridSpacing>>, si::IndexOffset>();
        same::<Quotient<Length, si::IndexOffset>, Local<si::GridSpacing>>();
    }

    #[test]
    fn native_exponents_follow_the_same_rules() {
        type One = Bit1<Zero>;
        type NativeLength = Dimension<Positive<One>, Zero, Zero, Zero, Zero, Zero, Zero>;
        type NativeArea = Dimension<Positive<Bit0<One>>, Zero, Zero, Zero, Zero, Zero, Zero>;
        type NativeInverse = Dimension<Negative<One>, Zero, Zero, Zero, Zero, Zero, Zero>;
        type NativeOne = Dimension<Zero, Zero, Zero, Zero, Zero, Zero, Zero>;

        same::<Product<Local<NativeLength>, Local<NativeLength>>, Local<NativeArea>>();
        same::<Quotient<Local<NativeLength>, Local<NativeLength>>, NativeOne>();
        same::<Quotient<NativeOne, Local<NativeLength>>, Local<NativeInverse>>();
    }
}
