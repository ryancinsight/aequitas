//! Body-mass-normalised dose rate.
//!
//! `MassFlowRate / Mass` is an untagged reciprocal time. The clinical quantity
//! is that quotient with its own marker, so a dose rate is not a frequency.

use eunomia::FloatElement;

use super::super::quantities::{BodyMassSpecificDoseRate, Mass, MassFlowRate};

impl<T: FloatElement> MassFlowRate<T> {
    /// Dose rate `ṁ / m` for a patient of mass `mass`.
    #[inline]
    #[must_use]
    pub fn per_body_mass(self, mass: Mass<T>) -> BodyMassSpecificDoseRate<T> {
        BodyMassSpecificDoseRate::from_base(self.into_base() / mass.into_base())
    }
}

impl<T: FloatElement> BodyMassSpecificDoseRate<T> {
    /// Drug mass flow `rate · m`.
    #[inline]
    #[must_use]
    pub fn mass_flow(self, mass: Mass<T>) -> MassFlowRate<T> {
        MassFlowRate::from_base(self.into_base() * mass.into_base())
    }
}
