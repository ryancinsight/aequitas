//! Runtime scale and offset from a stored count to a quantity.
//!
//! NWB `conversion`/`offset`, CF `scale_factor`/`add_offset` and FITS
//! `BSCALE`/`BZERO` are the same affine map `physical = stored * scale + offset`.
//! The scale and offset are file values, so they are runtime numbers. They are
//! stored in the coherent SI unit of `D`.

use core::fmt;
use core::marker::PhantomData;

use eunomia::{RealField, UnitScalar};

use crate::quantity::Quantity;
use crate::unit::Unit;

use super::exact::exact_f64_integer;

/// A stored count could not be mapped to a finite quantity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalibrationError {
    /// A coefficient or result is NaN or infinite.
    NonFinite,
    /// Inversion divided by a zero scale.
    ZeroScale,
    /// An integer count is outside the exact binary64 range.
    InexactCount,
}

impl fmt::Display for CalibrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "calibration coefficient or result is not finite",
            Self::ZeroScale => "calibration scale is zero",
            Self::InexactCount => "stored count is not an exact binary64 integer",
        })
    }
}

impl core::error::Error for CalibrationError {}

/// `physical = stored * scale + offset`, with both coefficients in the coherent unit of `D`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calibration<T, D> {
    scale: T,
    offset: T,
    dimension: PhantomData<D>,
}

impl<T: RealField, D> Calibration<T, D> {
    /// Coefficients already expressed in the coherent SI unit of `D`.
    ///
    /// # Errors
    ///
    /// Returns [`CalibrationError::NonFinite`] when either coefficient is NaN
    /// or infinite.
    #[inline]
    pub fn try_new(scale: T, offset: T) -> Result<Self, CalibrationError> {
        if scale.is_finite() && offset.is_finite() {
            Ok(Self {
                scale,
                offset,
                dimension: PhantomData,
            })
        } else {
            Err(CalibrationError::NonFinite)
        }
    }

    /// Scale applied to one stored count.
    #[inline]
    #[must_use]
    pub const fn scale(&self) -> &T {
        &self.scale
    }

    /// Value added after scaling.
    #[inline]
    #[must_use]
    pub const fn offset(&self) -> &T {
        &self.offset
    }

    /// `stored * scale + offset`, rejecting a non-finite result.
    ///
    /// # Errors
    ///
    /// Returns [`CalibrationError::NonFinite`] when the stored count or the
    /// physical result is NaN or infinite.
    #[inline]
    pub fn apply(self, stored: T) -> Result<Quantity<T, D>, CalibrationError> {
        if !stored.is_finite() {
            return Err(CalibrationError::NonFinite);
        }
        let physical = stored * self.scale + self.offset;
        if physical.is_finite() {
            Ok(Quantity::from_base(physical))
        } else {
            Err(CalibrationError::NonFinite)
        }
    }

    /// [`apply`](Self::apply) for an integer stored count that binary64 holds exactly.
    ///
    /// # Errors
    ///
    /// Returns [`CalibrationError::InexactCount`] when `stored` is outside
    /// `[-2^53, 2^53]`, and [`CalibrationError::NonFinite`] when the physical
    /// result is not finite.
    #[inline]
    pub fn apply_count(self, stored: i64) -> Result<Quantity<T, D>, CalibrationError> {
        let exact = exact_f64_integer(i128::from(stored)).ok_or(CalibrationError::InexactCount)?;
        self.apply(T::from_f64(exact))
    }

    /// Stored count recovering `physical`, `(physical − offset) / scale`.
    ///
    /// # Errors
    ///
    /// Returns [`CalibrationError::ZeroScale`] when the scale is zero and
    /// [`CalibrationError::NonFinite`] when the result is not finite.
    #[inline]
    pub fn invert(self, physical: Quantity<T, D>) -> Result<T, CalibrationError> {
        if self.scale == T::ZERO {
            return Err(CalibrationError::ZeroScale);
        }
        let stored = (physical.into_base() - self.offset) / self.scale;
        if stored.is_finite() {
            Ok(stored)
        } else {
            Err(CalibrationError::NonFinite)
        }
    }
}

impl<T, D> Calibration<T, D>
where
    T: RealField + UnitScalar,
{
    /// Scale and offset expressed in linear unit `U`, converted into the coherent unit.
    ///
    /// # Errors
    ///
    /// Returns [`CalibrationError::NonFinite`] when a converted coefficient is
    /// not finite.
    #[inline]
    pub fn try_from_unit<U: Unit<D>>(scale: T, offset: T) -> Result<Self, CalibrationError> {
        Self::try_new(
            scale.scale_by_factor(U::SCALE),
            offset.scale_by_factor(U::SCALE),
        )
    }
}
