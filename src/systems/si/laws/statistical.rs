//! Statistical-mechanics laws over typed quantities.
//!
//! Maxwell–Boltzmann molecular speeds, equipartition, and the Boltzmann
//! factor. Scalar transcendence runs through
//! [`eunomia::FloatElement`]; the exact constants come from the
//! [`super::super::constants`] module, so no empirical value enters any
//! identity.

use eunomia::FloatElement;

use super::super::constants::{BOLTZMANN_CONSTANT, ELEMENTARY_CHARGE};
use super::super::quantities::{
    Dimensionless, ElectricPotential, Energy, Mass, ReciprocalVelocity, ThermodynamicTemperature,
    Velocity,
};

impl<T: FloatElement> Mass<T> {
    /// Maxwell–Boltzmann most-probable speed `v_p = sqrt(2kT/m)`.
    ///
    /// `self` is the molecular mass; the temperature is the gas temperature.
    #[inline]
    #[must_use]
    pub fn maxwell_most_probable_speed(
        self,
        temperature: ThermodynamicTemperature<T>,
    ) -> Velocity<T> {
        Velocity::from_base(
            (T::from_f64(2.0)
                * BOLTZMANN_CONSTANT.cast::<T>().into_base()
                * temperature.into_base()
                / self.into_base())
            .powf(T::from_f64(0.5)),
        )
    }

    /// Maxwell–Boltzmann mean speed `v̄ = sqrt(8kT/πm)`.
    #[inline]
    #[must_use]
    pub fn maxwell_mean_speed(self, temperature: ThermodynamicTemperature<T>) -> Velocity<T> {
        Velocity::from_base(
            (T::from_f64(8.0)
                * BOLTZMANN_CONSTANT.cast::<T>().into_base()
                * temperature.into_base()
                / (T::from_f64(core::f64::consts::PI) * self.into_base()))
            .powf(T::from_f64(0.5)),
        )
    }

    /// Maxwell–Boltzmann rms speed `v_rms = sqrt(3kT/m)`.
    #[inline]
    #[must_use]
    pub fn maxwell_rms_speed(self, temperature: ThermodynamicTemperature<T>) -> Velocity<T> {
        Velocity::from_base(
            (T::from_f64(3.0)
                * BOLTZMANN_CONSTANT.cast::<T>().into_base()
                * temperature.into_base()
                / self.into_base())
            .powf(T::from_f64(0.5)),
        )
    }

    /// Equipartition energy `(f/2)·kT` for `degrees` quadratic degrees of freedom.
    ///
    /// `self` is unused as a value; the method groups the thermal-energy
    /// scale with the mass that carries it (a monatomic gas has `f = 3`).
    #[inline]
    #[must_use]
    pub fn equipartition_energy(
        self,
        temperature: ThermodynamicTemperature<T>,
        degrees: Dimensionless<T>,
    ) -> Energy<T> {
        Energy::from_base(
            degrees.into_base() / T::from_f64(2.0)
                * BOLTZMANN_CONSTANT.cast::<T>().into_base()
                * temperature.into_base(),
        )
    }
}

impl<T: FloatElement> Energy<T> {
    /// Boltzmann factor `exp(−E/kT)`: relative occupation of an energy level.
    #[inline]
    #[must_use]
    pub fn boltzmann_factor(self, temperature: ThermodynamicTemperature<T>) -> Dimensionless<T> {
        Dimensionless::from_base(
            (T::ZERO
                - self.into_base()
                    / (BOLTZMANN_CONSTANT.cast::<T>().into_base() * temperature.into_base()))
            .exp(),
        )
    }
}

impl<T: FloatElement> ElectricPotential<T> {
    /// Thermal voltage `V_T = kT/e`: the electric-potential scale of temperature.
    ///
    /// An associated function on the potential it produces: the scale is
    /// fixed by the exact constants, so no receiver value enters.
    #[inline]
    #[must_use]
    pub fn thermal_voltage(temperature: ThermodynamicTemperature<T>) -> Self {
        Self::from_base(
            BOLTZMANN_CONSTANT.cast::<T>().into_base() * temperature.into_base()
                / ELEMENTARY_CHARGE.cast::<T>().into_base(),
        )
    }
}

impl<T: FloatElement> Velocity<T> {
    /// Maxwell–Boltzmann speed-distribution density at `self`.
    ///
    /// `f(v) = 4π (m/2πkT)^{3/2} v² exp(−mv²/2kT)`: the probability density
    /// per unit speed for molecules of mass `mass` at `temperature`.
    /// Integrates to unity over all speeds.
    #[inline]
    #[must_use]
    pub fn maxwell_density(
        self,
        mass: Mass<T>,
        temperature: ThermodynamicTemperature<T>,
    ) -> super::super::quantities::ReciprocalVelocity<T> {
        let k = BOLTZMANN_CONSTANT.cast::<T>().into_base();
        let m = mass.into_base();
        let t = temperature.into_base();
        let v = self.into_base();
        let coefficient = T::from_f64(4.0)
            * T::from_f64(core::f64::consts::PI)
            * (m / (T::from_f64(2.0) * T::from_f64(core::f64::consts::PI) * k * t))
                .powf(T::from_f64(1.5));
        ReciprocalVelocity::from_base(
            coefficient * v * v * (T::ZERO - m * v * v / (T::from_f64(2.0) * k * t)).exp(),
        )
    }
}
