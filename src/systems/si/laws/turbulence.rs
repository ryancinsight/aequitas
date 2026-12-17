//! Turbulent kinetic energy, kinematic pressure, dissipation, and energy density.
//!
//! Each shares an exponent vector with a radiation or pressure quantity and
//! is a different marker. The bridges are lossless and explicit. Products
//! that the dimension algebra would land on an untagged neighbour are named
//! here so the result keeps the fluid marker.

use eunomia::FloatElement;

use super::super::quantities::{
    AbsorbedDoseRate, EnergyDensity, KinematicPressure, KinematicViscosity, MassDensity, Pressure,
    ShearRate, SpecificEnergy, TurbulentDissipationRate, TurbulentKineticEnergy,
};

impl<T> TurbulentKineticEnergy<T> {
    /// The turbulent kinetic energy with the value of a specific energy.
    #[inline]
    #[must_use]
    pub fn from_specific_energy(energy: SpecificEnergy<T>) -> Self {
        Self::from_base(energy.into_base())
    }

    /// This turbulent kinetic energy as a specific energy.
    #[inline]
    #[must_use]
    pub fn specific_energy(self) -> SpecificEnergy<T> {
        SpecificEnergy::from_base(self.into_base())
    }
}

impl<T: FloatElement> TurbulentKineticEnergy<T> {
    /// `k / ν`, which has the dimension of a shear rate.
    #[inline]
    #[must_use]
    pub fn per_viscosity(self, viscosity: KinematicViscosity<T>) -> ShearRate<T> {
        ShearRate::from_base(self.into_base() / viscosity.into_base())
    }

    /// `k² / ε`, a kinematic-viscosity scale of the turbulence.
    #[inline]
    #[must_use]
    pub fn viscosity_scale(
        self,
        dissipation: TurbulentDissipationRate<T>,
    ) -> KinematicViscosity<T> {
        let kinetic = self.into_base();
        KinematicViscosity::from_base(kinetic * kinetic / dissipation.into_base())
    }
}

impl<T> KinematicPressure<T> {
    /// Kinematic pressure with the value of a specific energy.
    #[inline]
    #[must_use]
    pub fn from_specific_energy(energy: SpecificEnergy<T>) -> Self {
        Self::from_base(energy.into_base())
    }

    /// This kinematic pressure as a specific energy.
    #[inline]
    #[must_use]
    pub fn specific_energy(self) -> SpecificEnergy<T> {
        SpecificEnergy::from_base(self.into_base())
    }
}

impl<T: FloatElement> KinematicPressure<T> {
    /// `p = (p/ρ) ρ`.
    #[inline]
    #[must_use]
    pub fn pressure(self, density: MassDensity<T>) -> Pressure<T> {
        Pressure::from_base(self.into_base() * density.into_base())
    }
}

impl<T: FloatElement> Pressure<T> {
    /// Kinematic pressure `p/ρ`.
    #[inline]
    #[must_use]
    pub fn kinematic(self, density: MassDensity<T>) -> KinematicPressure<T> {
        KinematicPressure::from_base(self.into_base() / density.into_base())
    }
}

impl<T> TurbulentDissipationRate<T> {
    /// Dissipation with the value of an absorbed dose rate.
    #[inline]
    #[must_use]
    pub fn from_dose_rate(rate: AbsorbedDoseRate<T>) -> Self {
        Self::from_base(rate.into_base())
    }

    /// This dissipation as an absorbed dose rate.
    #[inline]
    #[must_use]
    pub fn dose_rate(self) -> AbsorbedDoseRate<T> {
        AbsorbedDoseRate::from_base(self.into_base())
    }
}

impl<T: FloatElement> TurbulentDissipationRate<T> {
    /// `ε / k`, a reciprocal time with the shear-rate marker.
    #[inline]
    #[must_use]
    pub fn per_energy(self, energy: TurbulentKineticEnergy<T>) -> ShearRate<T> {
        ShearRate::from_base(self.into_base() / energy.into_base())
    }
}

impl<T> EnergyDensity<T> {
    /// Energy density with the value of a pressure.
    ///
    /// One pascal equals one joule per cubic metre. The marker still changes:
    /// this is the explicit identification.
    #[inline]
    #[must_use]
    pub fn from_pressure(pressure: Pressure<T>) -> Self {
        Self::from_base(pressure.into_base())
    }

    /// This energy density as a pressure.
    #[inline]
    #[must_use]
    pub fn pressure(self) -> Pressure<T> {
        Pressure::from_base(self.into_base())
    }
}
