//! Rotation kinematics: the cycle/phase-rate bridge.
//!
//! One cycle advances the phase by exactly 2π radians (SI Brochure §2.3.4),
//! so [`AngularVelocity::from_frequency`] multiplies by τ and
//! [`AngularVelocity::frequency`] divides by it. The cycle frequency
//! (`Frequency`, Hz) and the phase rate (`AngularVelocity`, rad/s) are
//! distinct semantic dimensions; this bridge is the only typed conversion
//! between them.

use eunomia::{FloatElement, UnitScalar};

use super::super::quantities::{
    AngularAcceleration, AngularMomentum, AngularVelocity, Energy, Frequency, MomentOfInertia,
    Torque,
};

impl<T: UnitScalar> AngularVelocity<T> {
    /// Angular frequency of a periodic phenomenon. One cycle advances its
    /// phase by exactly 2π radians (SI Brochure §2.3.4).
    ///
    /// ```compile_fail,E0277
    /// use aequitas::systems::si::{quantities::AngularFrequency, units::Hertz};
    /// let invalid = AngularFrequency::from_unit::<Hertz>(1.0_f64);
    /// ```
    #[inline]
    #[must_use]
    pub fn from_frequency(frequency: Frequency<T>) -> Self {
        Self::from_base(
            frequency
                .into_base()
                .scale_by_factor(core::f64::consts::TAU),
        )
    }

    /// Frequency in cycles per unit time for this phase rate.
    #[inline]
    #[must_use]
    pub fn frequency(self) -> Frequency<T> {
        Frequency::from_base(self.into_base().divide_by_factor(core::f64::consts::TAU))
    }
}

impl<T: FloatElement> MomentOfInertia<T> {
    /// Angular momentum `L = I * omega` for rotation about a fixed axis.
    #[inline]
    #[must_use]
    pub fn angular_momentum(self, angular_velocity: AngularVelocity<T>) -> AngularMomentum<T> {
        AngularMomentum::from_base(self.into_base() * angular_velocity.into_base())
    }

    /// Torque `tau = I * alpha` for rotation about a fixed axis.
    #[inline]
    #[must_use]
    pub fn torque(self, angular_acceleration: AngularAcceleration<T>) -> Torque<T> {
        Torque::from_base(self.into_base() * angular_acceleration.into_base())
    }

    /// Rotational kinetic energy `E = I * omega^2 / 2`.
    #[inline]
    #[must_use]
    pub fn rotational_kinetic_energy(self, angular_velocity: AngularVelocity<T>) -> Energy<T> {
        let w = angular_velocity.into_base();
        Energy::from_base(self.into_base() * w * w / T::from_f64(2.0))
    }
}

impl<T: FloatElement> AngularMomentum<T> {
    /// Angular velocity `omega = L / I` for rotation about a fixed axis.
    #[inline]
    #[must_use]
    pub fn angular_velocity(self, moment_of_inertia: MomentOfInertia<T>) -> AngularVelocity<T> {
        AngularVelocity::from_base(self.into_base() / moment_of_inertia.into_base())
    }
}
