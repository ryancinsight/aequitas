//! Bounded dimension identity for the existing protocol-v1 exponent range.

use typenum::{B1, Integer, IsGreaterOrEqual, IsLessOrEqual, N128, P127};

use super::{Dimension, SemanticTag, TaggedSemantics};

/// Static reflection of a dimension into the signed-byte wire range.
///
/// This is an identity contract, not the exact runtime dimension algebra.
/// Dimensions outside the signed-byte range deliberately do not implement it.
///
/// ```compile_fail
/// use aequitas::dimension::{Dimension, WireDimension};
/// use typenum::{P256, Z0};
/// type OutsideWireRange = Dimension<P256, Z0, Z0, Z0, Z0, Z0, Z0>;
/// let _ = <OutsideWireRange as WireDimension>::EXPONENTS;
/// ```
///
/// ```compile_fail
/// use aequitas::dimension::{Dimension, WireDimension};
/// use typenum::{N129, Z0};
/// type OutsideWireRange = Dimension<Z0, Z0, Z0, Z0, Z0, N129, Z0>;
/// let _ = <OutsideWireRange as WireDimension>::EXPONENTS;
/// ```
pub trait WireDimension {
    /// SI exponents in length, mass, time, current, temperature, amount and luminosity order.
    const EXPONENTS: [i8; 7];
    /// Provider-owned stable semantic identity.
    const SEMANTICS: SemanticTag;
}

trait WireExponent: Integer {}
impl<T> WireExponent for T where
    T: Integer + IsGreaterOrEqual<N128, Output = B1> + IsLessOrEqual<P127, Output = B1>
{
}

impl<Length, Mass, Time, Current, Temperature, Amount, Luminosity, Semantics> WireDimension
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
    const EXPONENTS: [i8; 7] = [
        Length::I8,
        Mass::I8,
        Time::I8,
        Current::I8,
        Temperature::I8,
        Amount::I8,
        Luminosity::I8,
    ];
    const SEMANTICS: SemanticTag = Semantics::TAG;
}
