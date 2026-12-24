//! First-order kinetics `dA/dt = −k·A` over typed quantities.
//!
//! The half-life, mean life and surviving fraction of a first-order
//! process. [`FirstOrderRateConstant`] (pharmacokinetic absorption and
//! elimination, first-order chemistry) and the nuclear
//! [`DecayConstant`] obey the same law but are distinct semantic
//! dimensions. Both delegate to the scalar kernels below, which are
//! generic over the scalar alone, so the law is written once and each
//! scalar type instantiates it once whichever quantity calls it.
//! [`FirstOrderRateConstant::from_decay_constant`] and
//! [`FirstOrderRateConstant::decay_constant`] are the explicit, lossless
//! bridges between the two.

use core::f64::consts::LN_2;

use eunomia::FloatElement;

use super::super::quantities::{DecayConstant, Dimensionless, FirstOrderRateConstant, Time};

/// `ln 2 / x`: the rate from a half-life, or the half-life from a rate.
#[inline]
pub(super) fn ln2_over<T: FloatElement>(x: T) -> T {
    T::from_f64(LN_2) / x
}

/// `1 / k`: the mean life `τ` of a first-order process.
#[inline]
pub(super) fn mean_life<T: FloatElement>(rate: T) -> T {
    T::from_f64(1.0) / rate
}

/// `−k·t`, the logarithm of the fraction surviving after `elapsed`. Beer–Lambert
/// attenuation is the same law in distance.
///
/// Zero when either factor is zero: a stable species (`k = 0`) never decays,
/// however long the time, where the bare product of zero and infinity is NaN.
/// A NaN factor still gives NaN.
#[inline]
pub(super) fn log_survival<T: FloatElement>(rate: T, elapsed: T) -> T {
    if (rate == T::ZERO && !elapsed.is_nan()) || (elapsed == T::ZERO && !rate.is_nan()) {
        T::ZERO
    } else {
        T::ZERO - rate * elapsed
    }
}

/// `e^(−k·t)`: the fraction surviving after `elapsed`.
#[inline]
pub(super) fn surviving_fraction<T: FloatElement>(rate: T, elapsed: T) -> T {
    log_survival(rate, elapsed).exp()
}

impl<T: FloatElement> FirstOrderRateConstant<T> {
    /// Rate constant `k = ln 2 / t½` from the half-life.
    #[inline]
    #[must_use]
    pub fn from_half_life(half_life: Time<T>) -> Self {
        Self::from_base(ln2_over(half_life.into_base()))
    }

    /// Half-life `t½ = ln 2 / k`.
    #[inline]
    #[must_use]
    pub fn half_life(self) -> Time<T> {
        Time::from_base(ln2_over(self.into_base()))
    }

    /// Mean life `τ = 1 / k`.
    #[inline]
    #[must_use]
    pub fn mean_life(self) -> Time<T> {
        Time::from_base(mean_life(self.into_base()))
    }

    /// Remaining fraction `A/A₀ = e^(−k·t)` after `elapsed`; 1 for `k = 0`,
    /// at infinite time too.
    #[inline]
    #[must_use]
    pub fn remaining_fraction(self, elapsed: Time<T>) -> Dimensionless<T> {
        Dimensionless::from_base(surviving_fraction(self.into_base(), elapsed.into_base()))
    }

    /// The first-order rate constant with the value of a nuclear decay
    /// constant. Lossless: only the semantic marker changes.
    #[inline]
    #[must_use]
    pub fn from_decay_constant(decay_constant: DecayConstant<T>) -> Self {
        Self::from_base(decay_constant.into_base())
    }

    /// This rate constant as a nuclear decay constant. Lossless: only the
    /// semantic marker changes.
    #[inline]
    #[must_use]
    pub fn decay_constant(self) -> DecayConstant<T> {
        DecayConstant::from_base(self.into_base())
    }
}
