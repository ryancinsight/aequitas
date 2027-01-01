//! Amplitude spectral density and detector detectivity.
//!
//! The dimension algebra has integer exponents, so `√(V²/Hz)`, `W/√Hz`, and
//! `m·√Hz/W` are not `Quantity` types. These `#[repr(transparent)]` wrappers
//! store coherent SI values and bridge back to typed `Quantity` values without
//! raw scalars.

use core::marker::PhantomData;

use eunomia::{FloatElement, UnitScalar};

use crate::quantity::Quantity;

use super::dimensions::{self, ElectricCurrent, ElectricPotential, Length, Power, Pressure};
use super::quantities::{Area, Frequency};

/// `√(PSD)` of a signal whose dimension is `D`.
///
/// The value is in coherent SI: volts per square-root hertz for voltage, watts
/// per square-root hertz for power (NEP), and the analogous unit for current,
/// length, and pressure.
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
/// Power amplitude spectral density, W/√Hz.
pub type PowerAmplitudeSpectralDensity<T = f64> = AmplitudeSpectralDensity<T, dimensions::Power>;
/// Noise-equivalent power (NEP), W/√Hz, aliasing [`PowerAmplitudeSpectralDensity`].
pub type NoiseEquivalentPower<T = f64> = PowerAmplitudeSpectralDensity<T>;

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
impl SpectralSignal for Power {
    type Power = dimensions::PowerNoisePsd;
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
    dimensions::PowerNoisePsd => Power,
}

/// Specific detectivity `D*` of an optical or radiation detector, in coherent SI `m·√Hz/W`.
///
/// Defined as `D* = √A / NEP`, where `A` is the detector active area and `NEP`
/// is its [`NoiseEquivalentPower`]. The conventional unit is the Jones
/// (`1 Jones = 1 cm·√Hz/W = 10⁻² m·√Hz/W`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct SpecificDetectivity<T = f64> {
    value: T,
}

/// Scale of one Jones (`cm·√Hz/W`) in coherent SI (`m·√Hz/W`).
const JONES_IN_SI: f64 = 1.0e-2;

#[cfg(feature = "serde")]
impl<T: serde::Serialize> serde::Serialize for SpecificDetectivity<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for SpecificDetectivity<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::from_base)
    }
}

impl<T> SpecificDetectivity<T> {
    /// Construct a specific detectivity already in coherent SI (`m·√Hz/W`).
    #[inline]
    #[must_use]
    pub const fn from_base(value: T) -> Self {
        Self { value }
    }

    /// Borrow the coherent SI value (`m·√Hz/W`).
    #[inline]
    #[must_use]
    pub const fn as_base(&self) -> &T {
        &self.value
    }

    /// Consume and return the coherent SI value (`m·√Hz/W`).
    #[inline]
    #[must_use]
    pub fn into_base(self) -> T {
        self.value
    }
}

impl<T: UnitScalar> SpecificDetectivity<T> {
    /// Construct from a value in Jones (`cm·√Hz/W`, `10⁻² m·√Hz/W`).
    #[inline]
    #[must_use]
    pub fn from_jones(value: T) -> Self {
        Self::from_base(value.scale_by_factor(JONES_IN_SI))
    }

    /// Convert to Jones (`cm·√Hz/W`).
    #[inline]
    #[must_use]
    pub fn in_jones(&self) -> T {
        self.value.divide_by_factor(JONES_IN_SI)
    }
}

impl<T: FloatElement> SpecificDetectivity<T> {
    /// Compute specific detectivity `D* = √A / NEP` from active area and NEP.
    #[inline]
    #[must_use]
    pub fn from_nep(area: Area<T>, nep: NoiseEquivalentPower<T>) -> Self {
        Self::from_base(area.into_base().sqrt() / nep.into_base())
    }

    /// Recover noise-equivalent power `NEP = √A / D*` for a given active area.
    #[inline]
    #[must_use]
    pub fn nep(self, area: Area<T>) -> NoiseEquivalentPower<T> {
        NoiseEquivalentPower::from_base(area.into_base().sqrt() / self.value)
    }
}
