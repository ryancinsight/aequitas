//! Derivation of a runtime tag from a type-level Aequitas dimension.

use aequitas::dimension::Dimension;
use typenum::{B1, Integer, IsGreaterOrEqual, IsLessOrEqual, N128, P127};

use super::model::DimensionTag;
use super::semantics::TaggedSemantics;

/// A type-level dimension with a runtime image.
///
/// Protocol v1 carries signed-byte exponents. Only dimensions whose seven
/// axes fit that range implement this trait; narrowing an arbitrary integer
/// through `I8` would silently identify distinct dimensions.
///
/// ```compile_fail
/// use _pyaequitas::tag::TaggedDimension;
/// use aequitas::dimension::Dimension;
/// use typenum::{P256, Z0};
/// type OutsideWireRange = Dimension<P256, Z0, Z0, Z0, Z0, Z0, Z0>;
/// let _ = <OutsideWireRange as TaggedDimension>::TAG;
/// ```
///
/// ```compile_fail
/// use _pyaequitas::tag::TaggedDimension;
/// use aequitas::dimension::Dimension;
/// use typenum::{N129, Z0};
/// type OutsideWireRange = Dimension<Z0, N129, Z0, Z0, Z0, Z0, Z0>;
/// let _ = <OutsideWireRange as TaggedDimension>::TAG;
/// ```
pub trait TaggedDimension {
    /// Runtime image of this dimension.
    const TAG: DimensionTag;
}

// Compare full type-level integers before reading their signed-byte image.
trait WireExponent: Integer {}
impl<T> WireExponent for T where
    T: Integer + IsGreaterOrEqual<N128, Output = B1> + IsLessOrEqual<P127, Output = B1>
{
}

impl<Length, Mass, Time, Current, Temperature, Amount, Luminosity, Semantics> TaggedDimension
    for Dimension<Length, Mass, Time, Current, Temperature, Amount, Luminosity, Semantics>
where
    Length: WireExponent,
    Mass: WireExponent,
    Time: WireExponent,
    Current: WireExponent,
    Temperature: WireExponent,
    Amount: WireExponent,
    Luminosity: WireExponent,
    Semantics: TaggedSemantics,
{
    const TAG: DimensionTag = DimensionTag::new(
        [
            Length::I8,
            Mass::I8,
            Time::I8,
            Current::I8,
            Temperature::I8,
            Amount::I8,
            Luminosity::I8,
        ],
        Semantics::TAG,
    );
}
