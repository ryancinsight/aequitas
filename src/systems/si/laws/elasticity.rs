//! Elastic modulus: the explicit bridge to and from pressure.
//!
//! A modulus carries pressure units but is a material property, so
//! [`ElasticModulus`] is a distinct semantic dimension. These two methods
//! are the only typed conversions between it and [`Pressure`]; both are
//! lossless and change only the semantic marker.

use eunomia::UnitScalar;

use super::super::quantities::{ElasticModulus, Pressure};

impl<T: UnitScalar> ElasticModulus<T> {
    /// The modulus with the value of `pressure`, such as a bulk modulus
    /// quoted as `K = −V·dp/dV`.
    #[inline]
    #[must_use]
    pub fn from_pressure(pressure: Pressure<T>) -> Self {
        Self::from_base(pressure.into_base())
    }

    /// This modulus as a pressure, for a law that takes one, such as
    /// [`MassDensity::sound_speed`](super::super::quantities::MassDensity::sound_speed).
    #[inline]
    #[must_use]
    pub fn pressure(self) -> Pressure<T> {
        Pressure::from_base(self.into_base())
    }
}
