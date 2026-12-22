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

use eunomia::FloatElement;

use super::super::quantities::{Activity, DecayConstant, Dimensionless, Time};
use super::first_order::{ln2_over, mean_life, surviving_fraction};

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

    /// Surviving fraction `N/N₀ = e^(−λt)` after `elapsed`.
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
    /// the smaller constant keeps it from overflowing.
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
        let gap = (daughter_rate - parent_rate).abs();
        // λ₁·(1 − e^(−|Δ|t))/|Δ|, which is λ₁t at Δ = 0. Kept finite so the
        // decaying exponential, applied last, takes t → ∞ to 0 rather than ∞·0.
        if gap == T::ZERO {
            let x = parent_rate * time;
            let decay = (T::ZERO - x).exp();
            let factor = if decay == T::ZERO && x > T::ZERO {
                T::ZERO
            } else {
                decay * x
            };
            return Dimensionless::from_base(initial.into_base() * factor);
        }
        let growth = parent_rate * (T::ZERO - (T::ZERO - gap * time).exp_m1()) / gap;
        Dimensionless::from_base(initial.into_base() * (T::ZERO - slower * time).exp() * growth)
    }
}
