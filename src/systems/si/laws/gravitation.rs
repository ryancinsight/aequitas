//! Newtonian gravitation laws over typed quantities.
//!
//! Escape and orbital velocities, Kepler's third law, surface gravity,
//! the Schwarzschild radius and the Hill sphere. Scalar transcendence runs
//! through [`eunomia::FloatElement`]; the only empirical input is the
//! [`GRAVITATIONAL_CONSTANT`](super::super::constants::GRAVITATIONAL_CONSTANT)
//! central value, and the exact vacuum light speed for the relativistic radius.

use eunomia::FloatElement;

use super::super::constants::{GRAVITATIONAL_CONSTANT, SPEED_OF_LIGHT};
use super::super::quantities::{
    Acceleration, Dimensionless, Length, Mass, MassDensity, StandardGravitationalParameter, Time,
    Velocity,
};

impl<T: FloatElement> Mass<T> {
    /// Standard gravitational parameter `μ = GM` of this mass.
    #[inline]
    #[must_use]
    pub fn gravitational_parameter(self) -> StandardGravitationalParameter<T> {
        StandardGravitationalParameter::from_base(
            GRAVITATIONAL_CONSTANT.cast::<T>().into_base() * self.into_base(),
        )
    }

    /// Surface gravity `g = GM/r²` at distance `radius` from the centre.
    #[inline]
    #[must_use]
    pub fn surface_gravity(self, radius: Length<T>) -> Acceleration<T> {
        Acceleration::from_base(
            self.gravitational_parameter().into_base() / (radius.into_base() * radius.into_base()),
        )
    }

    /// Schwarzschild radius `r_s = 2GM/c²`.
    ///
    /// Uses the exact vacuum light speed.
    #[inline]
    #[must_use]
    pub fn schwarzschild_radius(self) -> Length<T> {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        Length::from_base(
            T::from_f64(2.0) * self.gravitational_parameter().into_base() / (light * light),
        )
    }
}

impl<T: FloatElement> StandardGravitationalParameter<T> {
    /// Escape velocity `v_e = sqrt(2μ/r)` from `radius`.
    #[inline]
    #[must_use]
    pub fn escape_velocity(self, radius: Length<T>) -> Velocity<T> {
        Velocity::from_base((T::from_f64(2.0) * self.into_base() / radius.into_base()).sqrt())
    }

    /// Circular orbital velocity `v = sqrt(μ/r)` at `radius`.
    #[inline]
    #[must_use]
    pub fn circular_orbit_velocity(self, radius: Length<T>) -> Velocity<T> {
        Velocity::from_base((self.into_base() / radius.into_base()).sqrt())
    }

    /// Keplerian orbital period `T = 2π·sqrt(r³/μ)` at `radius`.
    #[inline]
    #[must_use]
    pub fn orbital_period(self, radius: Length<T>) -> Time<T> {
        Time::from_base(
            T::from_f64(2.0 * core::f64::consts::PI)
                * (radius.into_base() * radius.into_base() * radius.into_base() / self.into_base())
                    .sqrt(),
        )
    }
}

impl<T: FloatElement> Length<T> {
    /// Hill-sphere radius `r ≈ a·(m/3M)^{1/3}`.
    ///
    /// `self` is the semi-major axis of the secondary's orbit, `secondary`
    /// the orbiting body's mass and `primary` the central mass.
    #[inline]
    #[must_use]
    pub fn hill_radius(self, secondary: Mass<T>, primary: Mass<T>) -> Self {
        Self::from_base(
            self.into_base()
                * (secondary.into_base() / (T::from_f64(3.0) * primary.into_base())).cbrt(),
        )
    }

    /// Roche limit for a rigid satellite `d = R_M·(2ρ_M/ρ_m)^{1/3}`.
    ///
    /// `self` is the primary's radius `R_M`, `primary_density` its mean
    /// density and `satellite_density` the satellite's; inside this distance
    /// tides shred a strengthless rigid body. The primary radius pairs with a
    /// density ratio: with masses the same limit reads `R_m·(2M/m)^{1/3}`
    /// with the satellite's radius, so densities make the pairing
    /// impossible to mix up.
    #[inline]
    #[must_use]
    pub fn roche_limit(
        self,
        primary_density: MassDensity<T>,
        satellite_density: MassDensity<T>,
    ) -> Self {
        Self::from_base(
            self.into_base()
                * (T::from_f64(2.0) * primary_density.into_base() / satellite_density.into_base())
                    .cbrt(),
        )
    }
}

/// Free-fall time from rest is not a closed-form elementary quantity of the
/// inputs alone without the starting separation, so it lives with the
/// two-body energy integral rather than here: `t_ff = (π/2)·sqrt(r³/2μ)`.
impl<T: FloatElement> StandardGravitationalParameter<T> {
    /// Free-fall time `t = (π/2)·sqrt(r³/2μ)` from rest at `radius`.
    #[inline]
    #[must_use]
    pub fn free_fall_time(self, radius: Length<T>) -> Time<T> {
        Time::from_base(
            T::from_f64(core::f64::consts::FRAC_PI_2)
                * (radius.into_base() * radius.into_base() * radius.into_base()
                    / (T::from_f64(2.0) * self.into_base()))
                .sqrt(),
        )
    }
}

/// Dimensionless sanity bridge: `v_esc/v_circ = sqrt(2)` exactly.
impl<T: FloatElement> Dimensionless<T> {
    /// Ratio of escape to circular-orbit velocity at any one radius.
    ///
    /// An associated function: the ratio is a pure number, so no receiver
    /// value enters.
    #[inline]
    #[must_use]
    pub fn escape_to_circular_ratio() -> Self {
        Self::from_base(T::from_f64(core::f64::consts::SQRT_2))
    }
}
