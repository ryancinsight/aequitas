//! Sample rate, kept off the frequency marker.

use super::super::quantities::{Frequency, SampleRate};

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
