//! Exact integer construction for unit scales that are positive integers.
//!
//! `UnitScalar` is a floating conversion. Byte counts and other integer
//! budgets must not round through `f64`: `2^53 + 1` is not a binary64 value.
//! These constructors multiply and divide by the unit's scale with checked
//! integer arithmetic, and they reject a scale that is not an integer.

use core::fmt;

use eunomia::FloatElement;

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
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "truncation equality and the 2^64 bound make this an exact u64"
    )]
    Ok(truncated as u64)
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
