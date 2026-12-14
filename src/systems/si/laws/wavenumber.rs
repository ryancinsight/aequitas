//! Spatial cycle/phase-rate bridge.
//!
//! One cycle advances the phase by exactly 2π radians, so
//! [`AngularWavenumber::from_wavenumber`] multiplies by τ and
//! [`AngularWavenumber::wavenumber`] divides by it, as
//! [`AngularVelocity::from_frequency`](super::super::quantities::AngularVelocity::from_frequency)
//! and `frequency` do in time. The inverse wavelength (`Wavenumber`, m⁻¹)
//! and the phase rate (`AngularWavenumber`, rad/m) are distinct semantic
//! dimensions; this bridge is the only typed conversion between them.

use core::f64::consts::TAU;

use eunomia::{FloatElement, UnitScalar};

use super::super::quantities::{Angle, AngularWavenumber, Length, Wavenumber};

impl<T: UnitScalar> AngularWavenumber<T> {
    /// Angular wavenumber `k = 2π·σ` of a wavenumber `σ = 1/λ`.
    #[inline]
    #[must_use]
    pub fn from_wavenumber(wavenumber: Wavenumber<T>) -> Self {
        Self::from_base(wavenumber.into_base().scale_by_factor(TAU))
    }

    /// Wavenumber `σ = k / 2π` in cycles per unit length.
    #[inline]
    #[must_use]
    pub fn wavenumber(self) -> Wavenumber<T> {
        Wavenumber::from_base(self.into_base().divide_by_factor(TAU))
    }
}

/// `2π / x`: the angular wavenumber of a wavelength and its inverse.
#[inline]
fn tau_over<T: FloatElement>(x: T) -> T {
    T::from_f64(TAU) / x
}

impl<T: FloatElement> AngularWavenumber<T> {
    /// Angular wavenumber `k = 2π / λ` of a wavelength.
    #[inline]
    #[must_use]
    pub fn from_wavelength(wavelength: Length<T>) -> Self {
        Self::from_base(tau_over(wavelength.into_base()))
    }

    /// Wavelength `λ = 2π / k`.
    #[inline]
    #[must_use]
    pub fn wavelength(self) -> Length<T> {
        Length::from_base(tau_over(self.into_base()))
    }

    /// Phase `k·x` accumulated over `distance`, as an [`Angle`].
    #[inline]
    #[must_use]
    pub fn phase(self, distance: Length<T>) -> Angle<T> {
        Angle::from_base(self.into_base() * distance.into_base())
    }
}
