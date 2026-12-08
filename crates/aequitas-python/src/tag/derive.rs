//! Derivation of a runtime tag from a type-level Aequitas dimension.

use aequitas::dimension::WireDimension;

use super::model::DimensionTag;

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

impl<D: WireDimension> TaggedDimension for D {
    const TAG: DimensionTag = DimensionTag::new(D::EXPONENTS, D::SEMANTICS);
}
