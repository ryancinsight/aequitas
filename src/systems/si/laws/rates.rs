//! Sample rate and bounded normalized frequency, kept off the frequency marker.

use core::fmt;

use eunomia::RealField;

use super::super::quantities::{Dimensionless, Frequency, NormalizedFrequency, SampleRate};

/// A normalized frequency was non-finite, had a non-positive sample rate, or
/// fell outside the closed `[0, 0.5]` cycles-per-sample interval (`[0, 1]` as
/// a Nyquist fraction).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NormalizedFrequencyError {
    /// A value, frequency, or sample rate is NaN or infinite.
    NonFinite,
    /// The value lies outside its valid interval, or the sample rate is not positive.
    OutOfRange,
}

impl fmt::Display for NormalizedFrequencyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "normalized frequency is not finite",
            Self::OutOfRange => {
                "normalized frequency is outside [0, 0.5] cycles/sample or sample rate is non-positive"
            }
        })
    }
}

impl core::error::Error for NormalizedFrequencyError {}

impl<T> SampleRate<T> {
    /// The sample rate with the numerical value of a frequency.
    #[inline]
    #[must_use]
    pub fn from_frequency(frequency: Frequency<T>) -> Self {
        Self::from_base(frequency.into_base())
    }

    /// This sample rate as a frequency.
    #[inline]
    #[must_use]
    pub fn frequency(self) -> Frequency<T> {
        Frequency::from_base(self.into_base())
    }
}

impl<T> NormalizedFrequency<T> {
    /// This normalized frequency in cycles per sample (`f / f_s`).
    #[inline]
    #[must_use]
    pub fn as_sample_fraction(self) -> T {
        self.into_base()
    }

    /// The same number as an untagged dimensionless quantity.
    #[inline]
    #[must_use]
    pub fn value(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base())
    }
}

impl<T: RealField> NormalizedFrequency<T> {
    /// Constructs a normalized frequency from cycles per sample (`f / f_s`) in `[0, 0.5]`.
    ///
    /// # Errors
    ///
    /// Returns [`NormalizedFrequencyError::NonFinite`] for NaN or infinity and
    /// [`NormalizedFrequencyError::OutOfRange`] outside `[0, 0.5]`.
    #[inline]
    pub fn try_from_sample_fraction(value: T) -> Result<Self, NormalizedFrequencyError> {
        if !value.is_finite() {
            Err(NormalizedFrequencyError::NonFinite)
        } else if value < T::ZERO || value > T::from_f64(0.5) {
            Err(NormalizedFrequencyError::OutOfRange)
        } else {
            Ok(Self::from_base(value))
        }
    }

    /// Constructs a normalized frequency from a fraction of Nyquist (`f / (f_s / 2)`) in `[0, 1]`.
    ///
    /// # Errors
    ///
    /// Returns [`NormalizedFrequencyError::NonFinite`] for NaN or infinity and
    /// [`NormalizedFrequencyError::OutOfRange`] outside `[0, 1]`.
    #[inline]
    pub fn try_from_nyquist_fraction(value: T) -> Result<Self, NormalizedFrequencyError> {
        if !value.is_finite() {
            Err(NormalizedFrequencyError::NonFinite)
        } else if value < T::ZERO || value > T::ONE {
            Err(NormalizedFrequencyError::OutOfRange)
        } else {
            Ok(Self::from_base(value * T::from_f64(0.5)))
        }
    }

    /// Constructs a normalized frequency from `frequency / sample_rate`.
    ///
    /// # Errors
    ///
    /// Returns [`NormalizedFrequencyError::NonFinite`] when `frequency` or
    /// `sample_rate` is NaN or infinite, and
    /// [`NormalizedFrequencyError::OutOfRange`] when `sample_rate <= 0`,
    /// `frequency < 0` or the ratio exceeds 0.5.
    #[inline]
    pub fn try_from_ratio(
        frequency: Frequency<T>,
        sample_rate: SampleRate<T>,
    ) -> Result<Self, NormalizedFrequencyError> {
        let freq = frequency.into_base();
        let rate = sample_rate.into_base();
        if !freq.is_finite() || !rate.is_finite() {
            return Err(NormalizedFrequencyError::NonFinite);
        }
        // The sign is read before dividing: a tiny negative ratio rounds to
        // −0, which the interval check would accept.
        if rate <= T::ZERO || freq < T::ZERO {
            return Err(NormalizedFrequencyError::OutOfRange);
        }
        let ratio = freq / rate;
        if ratio > T::from_f64(0.5) {
            return Err(NormalizedFrequencyError::OutOfRange);
        }
        Ok(Self::from_base(ratio))
    }

    /// This normalized frequency as a fraction of the Nyquist frequency (`2 * f / f_s`).
    #[inline]
    #[must_use]
    pub fn as_nyquist_fraction(self) -> T {
        self.into_base() * T::from_f64(2.0)
    }

    /// Scales this normalized frequency back into a physical frequency for `sample_rate`.
    #[inline]
    #[must_use]
    pub fn to_frequency(self, sample_rate: SampleRate<T>) -> Frequency<T> {
        Frequency::from_base(self.into_base() * sample_rate.into_base())
    }
}

impl<T: RealField> Frequency<T> {
    /// Normalizes this frequency by `sample_rate`, returning cycles per sample in `[0, 0.5]`.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`NormalizedFrequency::try_from_ratio`].
    #[inline]
    pub fn normalized_by(
        self,
        sample_rate: SampleRate<T>,
    ) -> Result<NormalizedFrequency<T>, NormalizedFrequencyError> {
        NormalizedFrequency::try_from_ratio(self, sample_rate)
    }
}
