//! Nuclear decay laws over typed quantities.
//!
//! The exponential decay law, the half-life/mean-life relations, activity
//! `A = λN`, and the two-step Bateman daughter population. The decay
//! constant (`DecayConstant`, 1/s) is a per-nucleus probability rate —
//! neither a cycle frequency nor a counted activity — so it carries its
//! own semantic marker; this leaf is the only typed bridge between λ, the
//! half-life, and the becquerel. The first-order kernels are shared with
//! [`FirstOrderRateConstant`](super::super::quantities::FirstOrderRateConstant)
//! in [`first_order`](super::first_order).

use eunomia::{FloatElement, scaled_exp};

use super::super::quantities::{Activity, DecayConstant, Dimensionless, Time};
use super::first_order::{ln2_over, log_survival, mean_life, surviving_fraction};

impl<T: FloatElement> DecayConstant<T> {
    /// Decay constant `λ = ln 2 / t½` from the half-life.
    #[inline]
    #[must_use]
    pub fn from_half_life(half_life: Time<T>) -> Self {
        Self::from_base(ln2_over(half_life.into_base()))
    }

    /// Half-life `t½ = ln 2 / λ`.
    #[inline]
    #[must_use]
    pub fn half_life(self) -> Time<T> {
        Time::from_base(ln2_over(self.into_base()))
    }

    /// Mean life `τ = 1 / λ`.
    #[inline]
    #[must_use]
    pub fn mean_life(self) -> Time<T> {
        Time::from_base(mean_life(self.into_base()))
    }

    /// Surviving fraction `N/N₀ = e^(−λt)` after `elapsed`; 1 for a stable
    /// nuclide (`λ = 0`), at infinite time too.
    #[inline]
    #[must_use]
    pub fn remaining_fraction(self, elapsed: Time<T>) -> Dimensionless<T> {
        Dimensionless::from_base(surviving_fraction(self.into_base(), elapsed.into_base()))
    }

    /// Activity `A = λN` of `nuclei` undecayed nuclei.
    #[inline]
    #[must_use]
    pub fn activity(self, nuclei: Dimensionless<T>) -> Activity<T> {
        Activity::from_base(self.into_base() * nuclei.into_base())
    }

    /// Daughter population of a two-step chain (Bateman solution).
    ///
    /// Starting from `initial` parent nuclei and no daughter at `t = 0`,
    /// `N₂ = N₀·λ₁/(λ₂−λ₁)·(e^(−λ₁t) − e^(−λ₂t))` where `self` is the
    /// parent constant and `daughter` the daughter's.
    ///
    /// Evaluated as `N₀·e^(−λ_min·t)·λ₁t·(−expm1(−x)/x)` with
    /// `x = |λ₂−λ₁|·t`, which is the same value without the cancellation of
    /// the difference of exponentials for near-equal constants (#260). The
    /// factor tends to one as `x → 0`, so equal constants return the limit
    /// `N₀·λt·e^(−λt)` rather than `0/0`, and anchoring the exponential on
    /// the smaller constant keeps it from overflowing. That exponential is
    /// applied to the rest of the product with [`scaled_exp`], so a population
    /// keeps its tail down to the smallest representable value.
    ///
    /// A stable daughter (`λ₂ = 0`) accumulates `N₀·(1 − e^(−λ₁t))`, all of
    /// `N₀` at infinite time, and a stable parent (`λ₁ = 0`) has no daughter
    /// at any time. Rates and the elapsed time are nonnegative; the elapsed
    /// time may be infinite.
    #[inline]
    #[must_use]
    pub fn daughter_number(
        self,
        initial: Dimensionless<T>,
        daughter: DecayConstant<T>,
        elapsed: Time<T>,
    ) -> Dimensionless<T> {
        let parent_rate = self.into_base();
        let daughter_rate = daughter.into_base();
        let time = elapsed.into_base();
        let slower = if daughter_rate < parent_rate {
            daughter_rate
        } else {
            parent_rate
        };
        let survival = log_survival(slower, time);
        let gap = (daughter_rate - parent_rate).abs();
        // λ₁·(1 − e^(−|Δ|t))/|Δ|, which is λ₁t at Δ = 0.
        let growth = if gap == T::ZERO {
            T::ZERO - log_survival(parent_rate, time)
        } else {
            parent_rate * (T::ZERO - log_survival(gap, time).exp_m1()) / gap
        };
        let grown = initial.into_base() * growth;
        Dimensionless::from_base(if grown.is_finite() {
            // The exponential is applied last, to the whole scale, so nothing
            // representable underflows on the way.
            scaled_exp(grown, survival)
        } else {
            // N₀·growth left the range: a huge population, or λ₁t at infinite
            // time, where no survivor is left to grow. Half the exponent on each
            // side of the growth keeps the product in range on the way up and a
            // subnormal result on the way down.
            let half = survival / (T::ONE + T::ONE);
            let survivors = scaled_exp(initial.into_base(), half);
            if survivors == T::ZERO && !growth.is_nan() {
                T::ZERO
            } else {
                scaled_exp(survivors * growth, half)
            }
        })
    }
}
