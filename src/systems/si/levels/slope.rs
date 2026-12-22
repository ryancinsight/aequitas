//! Linear attenuation slope: a logarithmic level per length per frequency.
//!
//! Tissue attenuation is commonly reported as a slope `α₀` in `dB/(cm·MHz)` or
//! `Np/(m·Hz)`. Storage is the natural logarithm of the kind's ratio per metre
//! per hertz. Amplitude and power kinds stay distinct, matching
//! [`LogRatioPerLength`]; convert between them explicitly with
//! [`LogRatioPerLengthPerFrequency::square_law_amplitude`] or
//! [`LogRatioPerLengthPerFrequency::square_law_power`]. Non-integer power-law
//! frequency exponents `y != 1` stay in the consumer.

use core::f64::consts::LN_10;
use core::marker::PhantomData;
use core::ops::{Div, Mul};

use eunomia::{RealField, UnitScalar};

use crate::systems::si::quantities::Frequency;
use crate::unit::private::Sealed;

use super::{AmplitudeRatio, LogRatioPerLength, PowerRatio};

/// Level per length per frequency, stored as the kind's natural logarithm per metre per hertz.
///
/// The kind parameter keeps amplitude and power slope units separate:
///
/// ```compile_fail
/// use aequitas::systems::si::levels::{
///     AttenuationSlope, DecibelPerCentimeterMegahertz, NeperPerMeterHertz,
/// };
/// let slope = AttenuationSlope::from_unit::<NeperPerMeterHertz>(1.0_f64);
/// let _ = slope.in_unit::<DecibelPerCentimeterMegahertz>();
/// ```
///
/// ```compile_fail
/// use aequitas::systems::si::levels::{
///     AttenuationSlope, DecibelPerCentimeterMegahertz, NeperPerMeterHertz, PowerRatio,
/// };
/// let slope = AttenuationSlope::<f64, PowerRatio>::from_unit::<DecibelPerCentimeterMegahertz>(0.5);
/// let _ = slope.in_unit::<NeperPerMeterHertz>();
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct LogRatioPerLengthPerFrequency<T, Kind> {
    per_metre_hertz: T,
    kind: PhantomData<Kind>,
}

impl<T: PartialEq, Kind> PartialEq for LogRatioPerLengthPerFrequency<T, Kind> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.per_metre_hertz == other.per_metre_hertz
    }
}

impl<T: PartialOrd, Kind> PartialOrd for LogRatioPerLengthPerFrequency<T, Kind> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.per_metre_hertz.partial_cmp(&other.per_metre_hertz)
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize, Kind> serde::Serialize for LogRatioPerLengthPerFrequency<T, Kind> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.per_metre_hertz.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, Kind> serde::Deserialize<'de>
    for LogRatioPerLengthPerFrequency<T, Kind>
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::from_per_metre_hertz)
    }
}

impl<T: core::ops::Neg<Output = T>, Kind> core::ops::Neg
    for LogRatioPerLengthPerFrequency<T, Kind>
{
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::from_per_metre_hertz(-self.per_metre_hertz)
    }
}

impl<T: core::ops::Add<Output = T>, Kind> core::ops::Add
    for LogRatioPerLengthPerFrequency<T, Kind>
{
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::from_per_metre_hertz(self.per_metre_hertz + rhs.per_metre_hertz)
    }
}

impl<T: core::ops::Sub<Output = T>, Kind> core::ops::Sub
    for LogRatioPerLengthPerFrequency<T, Kind>
{
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::from_per_metre_hertz(self.per_metre_hertz - rhs.per_metre_hertz)
    }
}

/// Linear attenuation slope. The same type as [`LogRatioPerLengthPerFrequency`].
pub type AttenuationSlope<T = f64, Kind = AmplitudeRatio> = LogRatioPerLengthPerFrequency<T, Kind>;

/// Unit of a linear logarithmic level per length per frequency.
pub trait LogarithmicSlopeUnit: Sealed {
    /// Amplitude or power ratio.
    type Kind;

    /// Unit symbol.
    const SYMBOL: &'static str;

    /// Natural logarithm of this kind's ratio, per metre per hertz, for a reading of one.
    const PER_METRE_HERTZ: f64;
}

macro_rules! slope_unit {
    ($(#[$doc:meta])* $name:ident, $kind:ident, $symbol:literal, $per_metre_hertz:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name;

        impl Sealed for $name {}
        impl LogarithmicSlopeUnit for $name {
            type Kind = $kind;
            const SYMBOL: &'static str = $symbol;
            const PER_METRE_HERTZ: f64 = $per_metre_hertz;
        }
    };
}

slope_unit!(
    /// Neper per metre per hertz, the coherent amplitude attenuation slope unit.
    NeperPerMeterHertz,
    AmplitudeRatio,
    "Np/(m·Hz)",
    1.0
);
slope_unit!(
    /// Decibel per metre per megahertz, a power attenuation slope.
    DecibelPerMeterMegahertz,
    PowerRatio,
    "dB/(m·MHz)",
    LN_10 / 10.0 / 1.0e6
);
slope_unit!(
    /// Decibel per centimetre per megahertz, a common tissue power attenuation slope.
    ///
    /// One `dB/(cm·MHz)` equals one hundred `dB/(m·MHz)`.
    DecibelPerCentimeterMegahertz,
    PowerRatio,
    "dB/(cm·MHz)",
    LN_10 / 10.0 * 100.0 / 1.0e6
);

impl<T, Kind> LogRatioPerLengthPerFrequency<T, Kind> {
    #[inline]
    pub(super) const fn from_per_metre_hertz(per_metre_hertz: T) -> Self {
        Self {
            per_metre_hertz,
            kind: PhantomData,
        }
    }

    /// Natural logarithm of the kind's ratio per metre per hertz.
    #[inline]
    #[must_use]
    pub const fn per_metre_hertz(&self) -> &T {
        &self.per_metre_hertz
    }
}

impl<T: UnitScalar + RealField, Kind> LogRatioPerLengthPerFrequency<T, Kind> {
    /// A reading in slope unit `U` of this kind.
    #[inline]
    #[must_use]
    pub fn from_unit<U: LogarithmicSlopeUnit<Kind = Kind>>(value: T) -> Self {
        Self::from_per_metre_hertz(value.scale_by_factor(U::PER_METRE_HERTZ))
    }

    /// The reading in slope unit `U` of this kind.
    #[inline]
    #[must_use]
    pub fn in_unit<U: LogarithmicSlopeUnit<Kind = Kind>>(&self) -> T {
        self.per_metre_hertz.divide_by_factor(U::PER_METRE_HERTZ)
    }

    /// Evaluates the linear attenuation coefficient at `frequency`: `slope * frequency`.
    #[inline]
    #[must_use]
    pub fn at_frequency(self, frequency: Frequency<T>) -> LogRatioPerLength<T, Kind>
    where
        T: Mul<Output = T>,
    {
        LogRatioPerLength::from_per_metre(self.per_metre_hertz * frequency.into_base())
    }
}

impl<T: UnitScalar + RealField> LogRatioPerLengthPerFrequency<T, AmplitudeRatio> {
    /// Power attenuation slope under the square-law `ln(power) = 2 ln(amplitude)`.
    #[inline]
    #[must_use]
    pub fn square_law_power(self) -> LogRatioPerLengthPerFrequency<T, PowerRatio> {
        LogRatioPerLengthPerFrequency::from_per_metre_hertz(
            self.per_metre_hertz.scale_by_factor(2.0),
        )
    }
}

impl<T: UnitScalar + RealField> LogRatioPerLengthPerFrequency<T, PowerRatio> {
    /// Amplitude attenuation slope under the square-law `ln(amplitude) = ½ ln(power)`.
    #[inline]
    #[must_use]
    pub fn square_law_amplitude(self) -> LogRatioPerLengthPerFrequency<T, AmplitudeRatio> {
        LogRatioPerLengthPerFrequency::from_per_metre_hertz(
            self.per_metre_hertz.scale_by_factor(0.5),
        )
    }
}

impl<T: UnitScalar + RealField, Kind> LogRatioPerLength<T, Kind> {
    /// This attenuation coefficient divided by `frequency` to obtain a linear slope.
    #[inline]
    #[must_use]
    pub fn per_frequency(self, frequency: Frequency<T>) -> LogRatioPerLengthPerFrequency<T, Kind>
    where
        T: Div<Output = T>,
    {
        LogRatioPerLengthPerFrequency::from_per_metre_hertz(self.per_metre / frequency.into_base())
    }
}
