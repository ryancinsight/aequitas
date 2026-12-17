//! Amplitude spectral density, the square root of a power spectral density.
//!
//! The dimension algebra has integer exponents, so `√(V²/Hz)` is not a
//! `Quantity`. This wrapper stores that square root in coherent SI
//! (signal unit times seconds to the power one half) and squares back to the
//! power spectral density. `rms_over` multiplies by the square root of a
//! bandwidth in hertz.

use core::marker::PhantomData;

use eunomia::FloatElement;

use crate::quantity::Quantity;

use super::dimensions::{self, ElectricCurrent, ElectricPotential, Length, Pressure};
use super::quantities::Frequency;

/// `√(PSD)` of a signal whose dimension is `D`.
///
/// The value is in coherent SI: volts per square-root hertz for voltage, and
/// the analogous unit for current, length and pressure.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmplitudeSpectralDensity<T, D> {
    value: T,
    signal: PhantomData<D>,
}

/// Voltage amplitude spectral density, V/√Hz.
pub type VoltageAmplitudeSpectralDensity<T = f64> =
    AmplitudeSpectralDensity<T, dimensions::ElectricPotential>;
/// Current amplitude spectral density, A/√Hz.
pub type CurrentAmplitudeSpectralDensity<T = f64> =
    AmplitudeSpectralDensity<T, dimensions::ElectricCurrent>;
/// Length amplitude spectral density, m/√Hz.
pub type LengthAmplitudeSpectralDensity<T = f64> = AmplitudeSpectralDensity<T, dimensions::Length>;
/// Pressure amplitude spectral density, Pa/√Hz.
pub type PressureAmplitudeSpectralDensity<T = f64> =
    AmplitudeSpectralDensity<T, dimensions::Pressure>;

/// Signal dimension whose power spectral density is `Self::Power`.
pub trait SpectralSignal {
    /// Dimension of the signal squared per hertz.
    type Power;
}

impl SpectralSignal for ElectricPotential {
    type Power = dimensions::VoltageNoisePsd;
}
impl SpectralSignal for ElectricCurrent {
    type Power = dimensions::CurrentNoisePsd;
}
impl SpectralSignal for Length {
    type Power = dimensions::LengthNoisePsd;
}
impl SpectralSignal for Pressure {
    type Power = dimensions::PressureNoisePsd;
}

impl<T, D> AmplitudeSpectralDensity<T, D> {
    /// A density already in coherent SI.
    #[inline]
    #[must_use]
    pub const fn from_base(value: T) -> Self {
        Self {
            value,
            signal: PhantomData,
        }
    }

    /// Coherent SI value.
    #[inline]
    #[must_use]
    pub const fn as_base(&self) -> &T {
        &self.value
    }

    /// Coherent SI value.
    #[inline]
    #[must_use]
    pub fn into_base(self) -> T {
        self.value
    }
}

impl<T: FloatElement, D: SpectralSignal> AmplitudeSpectralDensity<T, D> {
    /// Square back to the power spectral density.
    #[inline]
    #[must_use]
    pub fn squared(self) -> Quantity<T, D::Power> {
        Quantity::from_base(self.value * self.value)
    }

    /// Root-mean-square signal over a bandwidth: `asd · √(Δf)`.
    ///
    /// `bandwidth` is in hertz. The square root follows IEEE 754, so a
    /// negative bandwidth produces NaN.
    #[inline]
    #[must_use]
    pub fn rms_over(self, bandwidth: Frequency<T>) -> Quantity<T, D> {
        Quantity::from_base(self.value * bandwidth.into_base().sqrt())
    }
}

/// Square root of a power spectral density.
///
/// `Quantity::sqrt` exists only when every exponent is even, so it cannot be
/// the method of a `V²/Hz` quantity. This trait is that operation: bring it
/// into scope and call `psd.sqrt()`.
pub trait SpectralRoot {
    /// Amplitude spectral density, `√(self)` in coherent SI.
    type Amplitude;

    /// IEEE square root of this density. A negative density produces NaN.
    fn sqrt(self) -> Self::Amplitude;
}

macro_rules! psd_sqrt {
    ($($psd:ty => $signal:ty),+ $(,)?) => {$(
        impl<T: FloatElement> SpectralRoot for Quantity<T, $psd> {
            type Amplitude = AmplitudeSpectralDensity<T, $signal>;

            #[inline]
            fn sqrt(self) -> Self::Amplitude {
                AmplitudeSpectralDensity::from_base(self.into_base().sqrt())
            }
        }
    )+};
}

psd_sqrt! {
    dimensions::VoltageNoisePsd => ElectricPotential,
    dimensions::CurrentNoisePsd => ElectricCurrent,
    dimensions::LengthNoisePsd => Length,
    dimensions::PressureNoisePsd => Pressure,
}
