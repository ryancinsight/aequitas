//! Absolute and gauge pressure.
//!
//! Untagged [`Pressure`] stays available for generic and stress-like use.
//! Once a value is an [`AbsolutePressure`], only a pressure difference moves
//! it, and the difference of two absolute pressures is that gauge interval.
//! The reference that turns gauge into absolute is an argument, never a
//! magnitude test.

use core::ops::{Add, Sub};

use super::super::quantities::{AbsolutePressure, Pressure, PressureDifference};

impl<T> AbsolutePressure<T> {
    /// Assert that an untagged pressure is absolute.
    ///
    /// This changes only the marker. It does not consult the value.
    #[inline]
    #[must_use]
    pub fn from_pressure(pressure: Pressure<T>) -> Self {
        Self::from_base(pressure.into_base())
    }

    /// This absolute pressure as the untagged pressure quantity.
    #[inline]
    #[must_use]
    pub fn pressure(self) -> Pressure<T> {
        Pressure::from_base(self.into_base())
    }
}

impl<T> AbsolutePressure<T>
where
    T: Sub<Output = T>,
{
    /// Gauge pressure of `self` relative to `reference`: `p − p_ref`.
    #[inline]
    #[must_use]
    pub fn to_gauge(self, reference: Self) -> PressureDifference<T> {
        self - reference
    }
}

impl<T> PressureDifference<T> {
    /// Assert that an untagged pressure is a difference or a gauge reading.
    #[inline]
    #[must_use]
    pub fn from_pressure(pressure: Pressure<T>) -> Self {
        Self::from_base(pressure.into_base())
    }

    /// This difference as the untagged pressure quantity.
    #[inline]
    #[must_use]
    pub fn pressure(self) -> Pressure<T> {
        Pressure::from_base(self.into_base())
    }
}

impl<T> PressureDifference<T>
where
    T: Add<Output = T>,
{
    /// Absolute pressure `reference + self`.
    ///
    /// `reference` is the absolute pressure at which this gauge reads zero.
    #[inline]
    #[must_use]
    pub fn to_absolute(self, reference: AbsolutePressure<T>) -> AbsolutePressure<T> {
        reference + self
    }
}
