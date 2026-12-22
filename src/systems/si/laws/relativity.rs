//! Special-relativity laws over typed quantities.
//!
//! Lorentz kinematics and mass–energy equivalence. Scalar transcendence runs
//! through [`eunomia::FloatElement`]; the exact vacuum speed comes from
//! [`SPEED_OF_LIGHT`](super::super::constants::SPEED_OF_LIGHT).

use eunomia::FloatElement;

use super::super::constants::SPEED_OF_LIGHT;
use super::super::quantities::{Dimensionless, Energy, Length, Mass, Momentum, Time, Velocity};

impl<T: FloatElement> Velocity<T> {
    /// Lorentz factor `γ = 1/sqrt(1 − v²/c²)`.
    ///
    /// Uses the exact vacuum speed. The receiver is the relative speed;
    /// superluminal arguments have no real factor.
    ///
    /// # Domain
    ///
    /// Returns `+∞` at `|v| = c`, where the factor diverges, and NaN for
    /// `|v| > c`, where no real factor exists. Both propagate through
    /// time dilation, length contraction and the relativistic momentum.
    #[inline]
    #[must_use]
    pub fn lorentz_factor(self) -> Dimensionless<T> {
        let beta = (self.into_base() / SPEED_OF_LIGHT.cast::<T>().into_base()).abs();
        Dimensionless::from_base(T::ONE / ((T::ONE - beta) * (T::ONE + beta)).sqrt())
    }

    /// Einstein velocity addition `(u + v)/(1 + uv/c²)`.
    ///
    /// The collinear composition of `self` with `other`, both measured in the
    /// same inertial frame. Reduces to the Galilean sum when both speeds are
    /// negligible beside `c`, and never reaches `c` from subluminal inputs.
    #[inline]
    #[must_use]
    pub fn relativistic_sum(self, other: Self) -> Self {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        let combined = (self.into_base() + other.into_base())
            / (T::ONE + self.into_base() * other.into_base() / (light * light));
        Self::from_base(combined)
    }
}

impl<T: FloatElement> Time<T> {
    /// Dilated interval `Δt' = γ·Δt` for motion at `velocity`.
    ///
    /// `self` is the proper time; the result is the interval measured in the
    /// frame where the clock moves at `velocity`.
    #[inline]
    #[must_use]
    pub fn dilated(self, velocity: Velocity<T>) -> Self {
        Self::from_base(self.into_base() * velocity.lorentz_factor().into_base())
    }
}

impl<T: FloatElement> Length<T> {
    /// Contracted length `L' = L/γ` for motion at `velocity`.
    ///
    /// `self` is the proper length; the result is measured in the frame where
    /// the rod moves at `velocity` along its own axis.
    #[inline]
    #[must_use]
    pub fn contracted(self, velocity: Velocity<T>) -> Self {
        Self::from_base(self.into_base() / velocity.lorentz_factor().into_base())
    }
}

impl<T: FloatElement> Mass<T> {
    /// Rest energy `E₀ = mc²`.
    #[inline]
    #[must_use]
    pub fn rest_energy(self) -> Energy<T> {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        Energy::from_base(self.into_base() * light * light)
    }

    /// Total relativistic energy `E = γmc²` at `velocity`.
    #[inline]
    #[must_use]
    pub fn relativistic_energy(self, velocity: Velocity<T>) -> Energy<T> {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        Energy::from_base(self.into_base() * light * light * velocity.lorentz_factor().into_base())
    }

    /// Relativistic momentum `p = γmv` at `velocity`.
    #[inline]
    #[must_use]
    pub fn relativistic_momentum(self, velocity: Velocity<T>) -> Momentum<T> {
        Momentum::from_base(
            self.into_base() * velocity.into_base() * velocity.lorentz_factor().into_base(),
        )
    }
}

impl<T: FloatElement> Energy<T> {
    /// Invariant mass from the energy–momentum relation
    /// `m = sqrt(E² − (pc)²)/c²`.
    ///
    /// Recovers the rest mass from a particle's total energy and momentum
    /// magnitude. Requires `E ≥ pc`; a tachyonic pair has no real mass.
    ///
    /// # Domain
    ///
    /// Returns NaN when `(pc)² > E²`: no real invariant mass exists.
    #[inline]
    #[must_use]
    pub fn invariant_mass(self, momentum: Momentum<T>) -> Mass<T> {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        let m_e = self.into_base() / (light * light);
        let m_p = momentum.into_base() / light;
        if m_e == T::ZERO {
            return Mass::from_base((T::ZERO - m_p.abs()).sqrt());
        }
        let ratio = m_p / m_e;
        Mass::from_base(m_e.abs() * ((T::ONE - ratio) * (T::ONE + ratio)).sqrt())
    }
}
