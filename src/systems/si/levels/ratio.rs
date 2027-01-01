use core::marker::PhantomData;

use eunomia::{FloatElement, RealField, UnitScalar};

use crate::Quantity;
use crate::systems::si::quantities::Dimensionless;

use super::{AmplitudeRatio, LogarithmicUnit, PowerRatio};

/// Logarithmic amplitude ratio, conventionally measured in nepers.
pub type AmplitudeLevel<T = f64> = LogRatio<T, AmplitudeRatio>;

/// Logarithmic power ratio, conventionally measured in bels or decibels.
pub type PowerLevel<T = f64> = LogRatio<T, PowerRatio>;

/// Receiver or amplifier noise figure in decibels (`NF = 10 log₁₀ F`),
/// aliasing [`PowerLevel`].
pub type NoiseFigure<T = f64> = PowerLevel<T>;

/// Logarithmic level stored as the natural logarithm of a ratio.
///
/// The kind parameter distinguishes amplitude and power references.
///
/// ```compile_fail
/// use aequitas::systems::si::levels::{AmplitudeLevel, Decibel, Neper};
/// let amplitude = AmplitudeLevel::from_unit::<Neper>(1.0_f64);
/// let invalid = amplitude.in_unit::<Decibel>();
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct LogRatio<T, Kind> {
    pub(super) log: T,
    kind: PhantomData<Kind>,
}

impl<T: PartialEq, Kind> PartialEq for LogRatio<T, Kind> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.log == other.log
    }
}

impl<T: PartialOrd, Kind> PartialOrd for LogRatio<T, Kind> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.log.partial_cmp(&other.log)
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize, Kind> serde::Serialize for LogRatio<T, Kind> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.log.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, Kind> serde::Deserialize<'de> for LogRatio<T, Kind> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::from_natural_log)
    }
}

impl<T, Kind> LogRatio<T, Kind> {
    #[inline]
    pub(super) const fn from_natural_log(log: T) -> Self {
        Self {
            log,
            kind: PhantomData,
        }
    }

    /// Borrow the stored natural logarithm of the kind's ratio.
    #[inline]
    #[must_use]
    pub const fn as_natural_log(&self) -> &T {
        &self.log
    }

    /// Consume this level and return the stored natural logarithm.
    #[inline]
    #[must_use]
    pub fn into_natural_log(self) -> T {
        self.log
    }
}

impl<T: core::ops::Neg<Output = T>, Kind> core::ops::Neg for LogRatio<T, Kind> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::from_natural_log(-self.log)
    }
}

impl<T: core::ops::Add<Output = T>, Kind> core::ops::Add for LogRatio<T, Kind> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::from_natural_log(self.log + rhs.log)
    }
}

impl<T: core::ops::Sub<Output = T>, Kind> core::ops::Sub for LogRatio<T, Kind> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::from_natural_log(self.log - rhs.log)
    }
}

impl<T: UnitScalar + RealField, Kind> LogRatio<T, Kind> {
    /// Construct a level from a reading in unit `U` of this ratio kind.
    #[inline]
    #[must_use]
    pub fn from_unit<U: LogarithmicUnit<Kind = Kind>>(value: T) -> Self {
        Self::from_natural_log(value.scale_by_factor(U::FACTOR))
    }

    /// Return the reading in unit `U` of this ratio kind.
    #[inline]
    #[must_use]
    pub fn in_unit<U: LogarithmicUnit<Kind = Kind>>(&self) -> T {
        self.log.divide_by_factor(U::FACTOR)
    }

    /// Compute the level of a positive measurement relative to a reference
    /// of the same dimension. The caller selects the kind of ratio and a
    /// reference appropriate to the measurement being reported.
    ///
    /// Returns `None` if either value is nonpositive or nonfinite. Logging
    /// the two values separately handles any overflow of the intermediate
    /// ratio. Around unity, `ln_1p` preserves small nonzero level changes.
    #[inline]
    #[must_use]
    pub fn from_ratio<D>(value: Quantity<T, D>, reference: Quantity<T, D>) -> Option<Self> {
        let value = value.into_base();
        let reference = reference.into_base();
        if !(value.is_finite() && reference.is_finite() && value > T::ZERO && reference > T::ZERO) {
            return None;
        }

        let log = if value >= reference {
            positive_log_ratio(value, reference)
        } else {
            -positive_log_ratio(reference, value)
        };
        Some(Self::from_natural_log(log))
    }

    /// Recover the underlying ratio with the scalar's native exponential.
    /// The result can overflow or underflow when the ratio is outside the
    /// scalar's representable range.
    #[inline]
    #[must_use]
    pub fn ratio(&self) -> T {
        FloatElement::exp(self.log)
    }
}

impl<T: UnitScalar + RealField> AmplitudeLevel<T> {
    /// Convert to a power level when signal and reference powers are
    /// proportional to squared amplitudes with the same coefficient.
    ///
    /// Since `ln((A/A₀)²) = 2 ln(A/A₀)`, no intermediate square is required.
    #[inline]
    #[must_use]
    pub fn square_law_power(self) -> PowerLevel<T> {
        LogRatio::from_natural_log(self.log.scale_by_factor(2.0))
    }
}

impl<T: UnitScalar + RealField> PowerLevel<T> {
    /// Recover an amplitude level under the same square-law assumption as
    /// [`AmplitudeLevel::square_law_power`].
    #[inline]
    #[must_use]
    pub fn square_law_amplitude(self) -> AmplitudeLevel<T> {
        LogRatio::from_natural_log(self.log.scale_by_factor(0.5))
    }

    /// Construct a power level from a positive linear power ratio (`10 log₁₀ r`).
    ///
    /// Returns `None` if `ratio` is nonpositive or nonfinite.
    #[inline]
    #[must_use]
    pub fn from_linear_power_ratio(ratio: Dimensionless<T>) -> Option<Self> {
        Self::from_ratio(ratio, Dimensionless::from_base(T::ONE))
    }

    /// Recover the linear power ratio `10^(dB / 10)` as a [`Dimensionless`] factor.
    #[inline]
    #[must_use]
    pub fn linear_power_ratio(&self) -> Dimensionless<T> {
        Dimensionless::from_base(self.ratio())
    }

    /// Construct a power level from a positive linear amplitude ratio (`20 log₁₀ r`).
    ///
    /// Returns `None` if `ratio` is nonpositive or nonfinite.
    #[inline]
    #[must_use]
    pub fn from_linear_amplitude_ratio(ratio: Dimensionless<T>) -> Option<Self> {
        AmplitudeLevel::from_ratio(ratio, Dimensionless::from_base(T::ONE))
            .map(AmplitudeLevel::square_law_power)
    }

    /// Recover the linear amplitude ratio `10^(dB / 20)` as a [`Dimensionless`] factor.
    #[inline]
    #[must_use]
    pub fn linear_amplitude_ratio(&self) -> Dimensionless<T> {
        Dimensionless::from_base(self.square_law_amplitude().ratio())
    }

    /// Construct a noise figure from a linear noise factor `F ≥ 1` (`NF = 10 log₁₀ F`).
    ///
    /// Returns `None` if `factor` is less than `1` or nonfinite.
    #[inline]
    #[must_use]
    pub fn from_noise_factor(factor: Dimensionless<T>) -> Option<Self> {
        let f = factor.into_base();
        if !(f.is_finite() && f >= T::ONE) {
            return None;
        }
        Self::from_linear_power_ratio(Dimensionless::from_base(f))
    }

    /// Recover the linear noise factor `F = 10^(NF / 10)` as a [`Dimensionless`] factor.
    #[inline]
    #[must_use]
    pub fn noise_factor(&self) -> Dimensionless<T> {
        self.linear_power_ratio()
    }
}

#[inline]
pub(super) fn positive_log_ratio<T: RealField>(larger: T, smaller: T) -> T {
    let difference = larger - smaller;
    if difference <= smaller {
        // Sterbenz's lemma makes subtraction exact within a factor of two.
        FloatElement::ln_1p(difference / smaller)
    } else {
        let quotient = larger / smaller;
        if quotient.is_finite() {
            FloatElement::ln(quotient)
        } else {
            FloatElement::ln(larger) - FloatElement::ln(smaller)
        }
    }
}
