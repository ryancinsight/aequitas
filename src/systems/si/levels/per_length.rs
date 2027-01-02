//! Attenuation coefficient: a logarithmic level per length.
//!
//! `LogRatio` is not a quantity, so it cannot be divided by a length. This
//! value is that quotient. Storage is the natural logarithm of the kind's
//! ratio per metre. An amplitude neper per metre is the coefficient in
//! `exp(−α x)`. A decibel is a power unit, so a decibel reading becomes an
//! amplitude coefficient only through [`LogRatioPerLength::square_law_amplitude`].

use core::f64::consts::LN_10;
use core::marker::PhantomData;
use core::ops::{Div, Mul};

use eunomia::{RealField, UnitScalar};

use crate::quantity::Quantity;
use crate::systems::si::dimensions::ReciprocalLength;
use crate::systems::si::quantities::Length;
use crate::unit::private::Sealed;

use super::wrapper::impl_log_wrapper;
use super::{AmplitudeLevel, AmplitudeRatio, LogRatio, PowerLevel, PowerRatio};

/// Level per length, stored as the kind's natural logarithm per metre.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct LogRatioPerLength<T, Kind> {
    pub(super) per_metre: T,
    kind: PhantomData<Kind>,
}

impl_log_wrapper!(LogRatioPerLength, per_metre, from_per_metre);

/// Attenuation coefficient. The same type as [`LogRatioPerLength`].
pub type AttenuationCoefficient<T = f64, Kind = AmplitudeRatio> = LogRatioPerLength<T, Kind>;

/// Unit of a logarithmic level per length.
pub trait LogarithmicDensityUnit: Sealed {
    /// Amplitude or power ratio.
    type Kind;

    /// Unit symbol.
    const SYMBOL: &'static str;

    /// Natural logarithm of this kind's ratio, per metre, for a reading of one.
    const PER_METRE: f64;
}

macro_rules! density_unit {
    ($(#[$doc:meta])* $name:ident, $kind:ident, $symbol:literal, $per_metre:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name;

        impl Sealed for $name {}
        impl LogarithmicDensityUnit for $name {
            type Kind = $kind;
            const SYMBOL: &'static str = $symbol;
            const PER_METRE: f64 = $per_metre;
        }
    };
}

density_unit!(
    /// Neper per metre, the coherent amplitude attenuation unit.
    NeperPerMeter,
    AmplitudeRatio,
    "Np/m",
    1.0
);
density_unit!(
    /// Decibel per metre, a power attenuation of one decibel on each metre.
    DecibelPerMeter,
    PowerRatio,
    "dB/m",
    LN_10 / 10.0
);
density_unit!(
    /// Decibel per centimetre, a power attenuation of one decibel on each centimetre.
    ///
    /// One decibel per centimetre is one hundred decibels per metre.
    DecibelPerCentimeter,
    PowerRatio,
    "dB/cm",
    LN_10 / 10.0 * 100.0
);

impl<T, Kind> LogRatioPerLength<T, Kind> {
    #[inline]
    pub(super) const fn from_per_metre(per_metre: T) -> Self {
        Self {
            per_metre,
            kind: PhantomData,
        }
    }
}

impl<T: UnitScalar + RealField, Kind> LogRatioPerLength<T, Kind> {
    /// A reading in unit `U` of this kind.
    #[inline]
    #[must_use]
    pub fn from_unit<U: LogarithmicDensityUnit<Kind = Kind>>(value: T) -> Self {
        Self::from_per_metre(value.scale_by_factor(U::PER_METRE))
    }

    /// The reading in unit `U` of this kind.
    #[inline]
    #[must_use]
    pub fn in_unit<U: LogarithmicDensityUnit<Kind = Kind>>(&self) -> T {
        self.per_metre.divide_by_factor(U::PER_METRE)
    }

    /// Level accumulated over `length`: the stored density times the length.
    #[inline]
    #[must_use]
    pub fn over(self, length: Length<T>) -> LogRatio<T, Kind>
    where
        T: Mul<Output = T>,
    {
        LogRatio::from_natural_log(self.per_metre * length.into_base())
    }
}

impl<T: UnitScalar + RealField> LogRatioPerLength<T, AmplitudeRatio> {
    /// Power attenuation under the square-law `ln(power) = 2 ln(amplitude)`.
    #[inline]
    #[must_use]
    pub fn square_law_power(self) -> LogRatioPerLength<T, PowerRatio> {
        LogRatioPerLength::from_per_metre(self.per_metre.scale_by_factor(2.0))
    }

    /// Amplitude coefficient in nepers per metre, for `exp(−α x)`.
    ///
    /// The stored value of an amplitude kind is already that coefficient.
    #[inline]
    #[must_use]
    pub fn as_reciprocal_length(self) -> Quantity<T, ReciprocalLength> {
        Quantity::from_base(self.per_metre)
    }

    /// Construct an amplitude attenuation coefficient from nepers per metre.
    #[inline]
    #[must_use]
    pub fn from_reciprocal_length(value: Quantity<T, ReciprocalLength>) -> Self {
        Self::from_per_metre(value.into_base())
    }
}

impl<T: UnitScalar + RealField> LogRatioPerLength<T, PowerRatio> {
    /// Amplitude attenuation under the same square law.
    ///
    /// A power decibel converts to amplitude nepers by this factor of one half,
    /// which is `ln(10)/20` per decibel.
    #[inline]
    #[must_use]
    pub fn square_law_amplitude(self) -> LogRatioPerLength<T, AmplitudeRatio> {
        LogRatioPerLength::from_per_metre(self.per_metre.scale_by_factor(0.5))
    }
}

impl<T: UnitScalar + RealField> AmplitudeLevel<T> {
    /// This level spread over `length`.
    #[inline]
    #[must_use]
    pub fn per_length(self, length: Length<T>) -> LogRatioPerLength<T, AmplitudeRatio>
    where
        T: Div<Output = T>,
    {
        LogRatioPerLength::from_per_metre(self.log / length.into_base())
    }
}

impl<T: UnitScalar + RealField> PowerLevel<T> {
    /// This level spread over `length`.
    #[inline]
    #[must_use]
    pub fn per_length(self, length: Length<T>) -> LogRatioPerLength<T, PowerRatio>
    where
        T: Div<Output = T>,
    {
        LogRatioPerLength::from_per_metre(self.log / length.into_base())
    }
}

impl<T, Kind> LogRatioPerLength<T, Kind> {
    /// Natural logarithm of the kind's ratio per metre.
    #[inline]
    #[must_use]
    pub const fn per_metre(&self) -> &T {
        &self.per_metre
    }
}
