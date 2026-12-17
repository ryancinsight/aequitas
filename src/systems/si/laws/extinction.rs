//! Decadic and napierian molar attenuation.
//!
//! The Beer–Lambert law in common logarithms is `A = ε c ℓ`. The napierian
//! coefficient in `exp(−μ_a ℓ)` is `κ = ln(10) · ε`. The two markers do not
//! add. Multiplying the napierian coefficient by a molar concentration yields
//! a reciprocal length.

use core::f64::consts::LN_10;

use eunomia::FloatElement;

use super::super::quantities::{
    DecadicMolarAttenuationCoefficient, MolarConcentration, NapierianMolarAttenuationCoefficient,
    ReciprocalLength,
};

impl<T: FloatElement> DecadicMolarAttenuationCoefficient<T> {
    /// `κ = ln(10) · ε`.
    #[inline]
    #[must_use]
    pub fn napierian(self) -> NapierianMolarAttenuationCoefficient<T> {
        NapierianMolarAttenuationCoefficient::from_base(self.into_base() * T::from_f64(LN_10))
    }

    /// Decadic absorbance per length `ε c`.
    ///
    /// This is `A/ℓ`, not the exponent of `exp(−μ_a ℓ)`.
    #[inline]
    #[must_use]
    pub fn absorbance_per_length(
        self,
        concentration: MolarConcentration<T>,
    ) -> ReciprocalLength<T> {
        ReciprocalLength::from_base(self.into_base() * concentration.into_base())
    }

    /// Napierian absorption coefficient `μ_a = ln(10) · ε · c`.
    #[inline]
    #[must_use]
    pub fn napierian_absorption(self, concentration: MolarConcentration<T>) -> ReciprocalLength<T> {
        self.napierian().absorption(concentration)
    }
}

impl<T: FloatElement> NapierianMolarAttenuationCoefficient<T> {
    /// `ε = κ / ln(10)`.
    #[inline]
    #[must_use]
    pub fn decadic(self) -> DecadicMolarAttenuationCoefficient<T> {
        DecadicMolarAttenuationCoefficient::from_base(self.into_base() / T::from_f64(LN_10))
    }

    /// `μ_a = κ c`.
    #[inline]
    #[must_use]
    pub fn absorption(self, concentration: MolarConcentration<T>) -> ReciprocalLength<T> {
        ReciprocalLength::from_base(self.into_base() * concentration.into_base())
    }
}
