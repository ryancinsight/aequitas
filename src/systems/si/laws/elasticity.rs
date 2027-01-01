//! Elastic modulus: pressure bridges and Hooke's law.
//!
//! A modulus carries pressure units but is a material property, so
//! [`ElasticModulus`] is a distinct semantic dimension. [`from_pressure`](ElasticModulus::from_pressure)
//! and [`pressure`](ElasticModulus::pressure) are the only typed conversions
//! between it and [`Pressure`]; both are lossless and change only the semantic
//! marker.
//!
//! Hooke's law (`σ = E ε` and `ε = σ / E`) lands directly on [`Stress`] via
//! [`ElasticModulus::stress_from_strain`] and its inverse
//! [`Stress::strain_from_modulus`], avoiding manual re-tagging through
//! [`Pressure`] while keeping untagged multiplication from silently yielding a
//! [`Stress`]:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Dimensionless, ElasticModulus, Stress};
//! let modulus = ElasticModulus::from_base(200.0e9_f64);
//! let strain = Dimensionless::from_base(1.0e-3);
//! let _stress: Stress<f64> = modulus * strain;
//! ```

use core::ops::{Div, Mul};

use eunomia::FloatElement;

use super::super::quantities::{
    BeamFlexuralRigidity, Dimensionless, ElasticCompliance, ElasticModulus, Pressure,
    SecondMomentOfArea, Stress,
};

impl<T> ElasticModulus<T> {
    /// The modulus with the value of `pressure`, such as a bulk modulus
    /// quoted as `K = −V·dp/dV`.
    #[inline]
    #[must_use]
    pub fn from_pressure(pressure: Pressure<T>) -> Self {
        Self::from_base(pressure.into_base())
    }

    /// This modulus as a pressure, for a law that takes one, such as
    /// [`MassDensity::sound_speed`](super::super::quantities::MassDensity::sound_speed).
    #[inline]
    #[must_use]
    pub fn pressure(self) -> Pressure<T> {
        Pressure::from_base(self.into_base())
    }
}

impl<T: Mul<Output = T>> ElasticModulus<T> {
    /// Hooke's law: `σ = E ε`.
    ///
    /// Returns a [`Stress`] directly without going through untagged
    /// [`Pressure`].
    #[inline]
    #[must_use]
    pub fn stress_from_strain(self, strain: Dimensionless<T>) -> Stress<T> {
        Stress::from_base(self.into_base() * strain.into_base())
    }

    /// Beam flexural rigidity `EI` for a cross-section with second moment of
    /// area `second_moment`.
    #[inline]
    #[must_use]
    pub fn beam_flexural_rigidity(
        self,
        second_moment: SecondMomentOfArea<T>,
    ) -> BeamFlexuralRigidity<T> {
        BeamFlexuralRigidity::from_base(self.into_base() * second_moment.into_base())
    }
}

impl<T: Div<Output = T>> Stress<T> {
    /// Inverse Hooke's law: `ε = σ / E`.
    #[inline]
    #[must_use]
    pub fn strain_from_modulus(self, modulus: ElasticModulus<T>) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base() / modulus.into_base())
    }
}

impl<T: FloatElement> ElasticModulus<T> {
    /// Reciprocal elastic compliance `s = 1 / c` (`Pa⁻¹`).
    #[inline]
    #[must_use]
    pub fn compliance(self) -> ElasticCompliance<T> {
        ElasticCompliance::from_base(T::ONE / self.into_base())
    }
}

impl<T: FloatElement> ElasticCompliance<T> {
    /// Reciprocal elastic modulus `c = 1 / s` (`Pa`).
    #[inline]
    #[must_use]
    pub fn modulus(self) -> ElasticModulus<T> {
        ElasticModulus::from_base(T::ONE / self.into_base())
    }
}

impl<T: Mul<Output = T>> ElasticCompliance<T> {
    /// Linear elastic strain `ε = s · σ` from stress.
    #[inline]
    #[must_use]
    pub fn strain_from_stress(self, stress: Stress<T>) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base() * stress.into_base())
    }
}
