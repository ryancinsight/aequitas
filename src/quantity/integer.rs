//! Exact integer construction for unit scales that are positive integers.
//!
//! `UnitScalar` is a floating conversion. Byte counts and other integer
//! budgets must not round through `f64`: `2^53 + 1` is not a binary64 value.
//! These constructors multiply and divide by the unit's scale with checked
//! integer arithmetic, and they reject a scale that is not an integer.

use core::fmt;

use eunomia::{FloatElement, convert::IntegerTarget};

use crate::unit::Unit;

use super::Quantity;

/// An integer count could not be converted at a unit's scale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntegerUnitError {
    /// The scale is not a positive integer in `1..=u64::MAX`.
    NonIntegerScale,
    /// The count times the scale does not fit in the storage integer.
    Overflow,
    /// The canonical value is not a whole number of this unit.
    NotDivisible,
}

impl fmt::Display for IntegerUnitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonIntegerScale => "unit scale is not a positive integer",
            Self::Overflow => "integer unit conversion overflowed",
            Self::NotDivisible => "canonical value is not a whole number of the unit",
        })
    }
}

impl core::error::Error for IntegerUnitError {}

/// `2^64`, the smallest positive binary64 value that is not a `u64`.
const TWO_POW_64: f64 = 18_446_744_073_709_551_616.0;

fn positive_integer_scale(scale: f64) -> Result<u64, IntegerUnitError> {
    if !scale.is_finite() || scale < 1.0 {
        return Err(IntegerUnitError::NonIntegerScale);
    }
    let truncated = FloatElement::trunc(scale);
    if truncated.to_bits() != scale.to_bits() || truncated >= TWO_POW_64 {
        return Err(IntegerUnitError::NonIntegerScale);
    }
    Ok(u64::from_truncated(truncated))
}

impl<D> Quantity<u64, D> {
    /// Construct from a whole number of unit `U`.
    ///
    /// The scale multiplies in `u64`. A non-integer scale, and a product that
    /// does not fit, are errors rather than a rounded value.
    ///
    /// # Errors
    ///
    /// Returns [`IntegerUnitError::NonIntegerScale`] when `U::SCALE` is not a
    /// positive integer in range, and [`IntegerUnitError::Overflow`] when the
    /// product does not fit in `u64`.
    #[inline]
    pub fn try_from_unit<U: Unit<D>>(value: u64) -> Result<Self, IntegerUnitError> {
        let scale = positive_integer_scale(U::SCALE)?;
        value
            .checked_mul(scale)
            .map(Self::from_base)
            .ok_or(IntegerUnitError::Overflow)
    }

    /// The canonical value as a whole number of unit `U`.
    ///
    /// # Errors
    ///
    /// Returns [`IntegerUnitError::NonIntegerScale`] when the scale is not a
    /// positive integer in range, and [`IntegerUnitError::NotDivisible`] when
    /// the canonical value is not a multiple of that scale.
    #[inline]
    pub fn try_in_unit<U: Unit<D>>(self) -> Result<u64, IntegerUnitError> {
        let scale = positive_integer_scale(U::SCALE)?;
        if self.value.is_multiple_of(scale) {
            Ok(self.value / scale)
        } else {
            Err(IntegerUnitError::NotDivisible)
        }
    }
}

impl<D> Quantity<usize, D> {
    /// Construct from a whole number of unit `U`, with the same contract as
    /// [`Quantity::<u64, D>::try_from_unit`](Quantity::try_from_unit).
    ///
    /// # Errors
    ///
    /// Returns [`IntegerUnitError::NonIntegerScale`] when the scale is not a
    /// positive integer that fits in `usize`, and [`IntegerUnitError::Overflow`]
    /// when the product does not fit in `usize`.
    #[inline]
    pub fn try_from_unit<U: Unit<D>>(value: usize) -> Result<Self, IntegerUnitError> {
        let scale = positive_integer_scale(U::SCALE)?;
        let scale = usize::try_from(scale).map_err(|_| IntegerUnitError::NonIntegerScale)?;
        value
            .checked_mul(scale)
            .map(Self::from_base)
            .ok_or(IntegerUnitError::Overflow)
    }

    /// The canonical value as a whole number of unit `U`.
    ///
    /// # Errors
    ///
    /// Returns [`IntegerUnitError::NonIntegerScale`] when the scale does not
    /// fit the integer contract, and [`IntegerUnitError::NotDivisible`] when
    /// the canonical value is not a multiple of that scale.
    #[inline]
    pub fn try_in_unit<U: Unit<D>>(self) -> Result<usize, IntegerUnitError> {
        let scale = positive_integer_scale(U::SCALE)?;
        let scale = usize::try_from(scale).map_err(|_| IntegerUnitError::NonIntegerScale)?;
        if self.value.is_multiple_of(scale) {
            Ok(self.value / scale)
        } else {
            Err(IntegerUnitError::NotDivisible)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{IntegerUnitError, TWO_POW_64, positive_integer_scale};
    use tracing::info_span;
    use tracing_subscriber::fmt::format::FmtSpan;

    #[test]
    fn whole_unsigned_scale_acceptance_at_integer_boundaries() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_span_events(FmtSpan::FULL)
                .with_test_writer()
                .finish(),
        );
        let arrange = info_span!("arrange").entered();
        let accepted = [
            (1.0, 1),
            (9_007_199_254_740_992.0, 1_u64 << 53),
            // The spacing immediately below 2^64 is 2^11.
            (f64::from_bits(0x43ef_ffff_ffff_ffff), u64::MAX - 2047),
        ];
        let rejected = [
            f64::NEG_INFINITY,
            -1.0,
            -0.0,
            0.0,
            0.5,
            1.5,
            TWO_POW_64,
            f64::from_bits(0x43f0_0000_0000_0001),
            f64::INFINITY,
            f64::NAN,
        ];
        drop(arrange);
        let act = info_span!("act").entered();
        let whole = accepted.map(|(scale, _)| positive_integer_scale(scale));
        let others = rejected.map(positive_integer_scale);
        drop(act);
        let _assert = info_span!("assert").entered();
        assert_eq!(whole, accepted.map(|(_, expected)| Ok(expected)));
        assert_eq!(others, [Err(IntegerUnitError::NonIntegerScale); 10]);
    }
}
