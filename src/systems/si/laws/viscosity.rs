//! Kinematic viscosity and shear rate.
//!
//! The bare quotient `DynamicViscosity / MassDensity` is area per time, the
//! untagged dimension shared with thermal diffusivity. The methods here are
//! the semantic laws: kinematic viscosity, shear stress, and the lossless
//! bridge to thermal diffusivity.

use eunomia::FloatElement;

use super::super::quantities::{
    DynamicViscosity, KinematicViscosity, Length, MassDensity, ShearRate, Stress,
    ThermalDiffusivity, Velocity,
};

impl<T> KinematicViscosity<T> {
    /// The kinematic viscosity with the numerical value of a thermal diffusivity.
    ///
    /// Prandtl and Schmidt numbers divide the two on purpose; this bridge is
    /// the explicit identification, not an assignment.
    #[inline]
    #[must_use]
    pub fn from_diffusivity(diffusivity: ThermalDiffusivity<T>) -> Self {
        Self::from_base(diffusivity.into_base())
    }

    /// This kinematic viscosity as a thermal diffusivity.
    #[inline]
    #[must_use]
    pub fn into_diffusivity(self) -> ThermalDiffusivity<T> {
        ThermalDiffusivity::from_base(self.into_base())
    }
}

impl<T: FloatElement> KinematicViscosity<T> {
    /// `ν = μ / ρ`.
    #[inline]
    #[must_use]
    pub fn from_dynamic(viscosity: DynamicViscosity<T>, density: MassDensity<T>) -> Self {
        viscosity.kinematic_viscosity(density)
    }

    /// Viscous length `δ_v = ν / u_τ`.
    #[inline]
    #[must_use]
    pub fn viscous_length(self, friction_velocity: Velocity<T>) -> Length<T> {
        Length::from_base(self.into_base() / friction_velocity.into_base())
    }
}

impl<T: FloatElement> DynamicViscosity<T> {
    /// `ν = μ / ρ`.
    #[inline]
    #[must_use]
    pub fn kinematic_viscosity(self, density: MassDensity<T>) -> KinematicViscosity<T> {
        KinematicViscosity::from_base(self.into_base() / density.into_base())
    }

    /// Newtonian shear stress `τ = μ γ̇`.
    #[inline]
    #[must_use]
    pub fn shear_stress(self, rate: ShearRate<T>) -> Stress<T> {
        Stress::from_base(self.into_base() * rate.into_base())
    }
}
