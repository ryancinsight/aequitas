//! Electromagnetic wave-propagation laws over typed quantities.
//!
//! Relative-medium speed, skin depth, plasma cutoff and the Poynting
//! magnitude. Scalar transcendence runs through
//! [`eunomia::FloatElement`].

use eunomia::FloatElement;

use super::super::constants::{
    ELECTRON_MASS, ELEMENTARY_CHARGE, SPEED_OF_LIGHT, VACUUM_PERMITTIVITY,
};
use super::super::quantities::{
    AngularVelocity, Dimensionless, ElectricFieldStrength, ElectricalConductivity, Frequency,
    Intensity, Length, MagneticPermeability, NumberDensity, Permittivity,
};

impl<T: FloatElement> AngularVelocity<T> {
    /// Skin depth `delta = sqrt(2 / (omega · mu · sigma))`.
    ///
    /// Good-conductor attenuation length for a harmonic field; takes the
    /// (possibly relative-scaled) permeability and the conductivity.
    #[inline]
    #[must_use]
    pub fn skin_depth(
        self,
        permeability: MagneticPermeability<T>,
        conductivity: ElectricalConductivity<T>,
    ) -> Length<T> {
        let denominator = self.into_base() * permeability.into_base() * conductivity.into_base();
        Length::from_base((T::from_f64(2.0) / denominator).sqrt())
    }
}

/// Plasma coefficient `e²/(ε₀·m_e)` in binary64.
///
/// `ε₀·m_e` is about 8e-42, subnormal in f32, so composing it in the caller's
/// scalar loses about 260 ulp there. The composite is a normal f32 (#216).
const PLASMA_COEFFICIENT: f64 = *ELEMENTARY_CHARGE.as_base() * *ELEMENTARY_CHARGE.as_base()
    / (*VACUUM_PERMITTIVITY.as_base() * *ELECTRON_MASS.as_base());

impl<T: FloatElement> NumberDensity<T> {
    /// Plasma angular cutoff `omega_p = sqrt(n · e² / (eps₀ · m_e))`.
    ///
    /// Uses the exact elementary charge and the CODATA 2022 vacuum
    /// permittivity and electron mass; the density is the electron number
    /// density.
    #[inline]
    #[must_use]
    pub fn plasma_frequency(self) -> AngularVelocity<T> {
        AngularVelocity::from_base((self.into_base() * T::from_f64(PLASMA_COEFFICIENT)).sqrt())
    }
}

impl<T: FloatElement> ElectricFieldStrength<T> {
    /// Time-averaged Poynting magnitude `S = E_rms² / Z`.
    ///
    /// Plane wave in a medium of wave impedance `Z`; `self` is the RMS
    /// electric-field amplitude.
    #[inline]
    #[must_use]
    pub fn poynting_magnitude(
        self,
        impedance: super::super::quantities::ElectricalImpedance<T>,
    ) -> Intensity<T> {
        let e = self.into_base();
        Intensity::from_base(e * e / impedance.into_base())
    }
}

impl<T: FloatElement> Permittivity<T> {
    /// Phase speed in a non-magnetic dielectric `v = c₀ / sqrt(eps_r)`.
    ///
    /// Takes the relative permittivity; the magnetic response stays vacuum.
    /// An associated function: `c₀` is the exact defining constant
    /// [`SPEED_OF_LIGHT`], so `eps_r = 1` returns it bit for bit (#222).
    #[inline]
    #[must_use]
    pub fn dielectric_wave_speed(
        relative_permittivity: Dimensionless<T>,
    ) -> super::super::quantities::Velocity<T> {
        super::super::quantities::Velocity::from_base(
            SPEED_OF_LIGHT.cast::<T>().into_base() / relative_permittivity.into_base().sqrt(),
        )
    }
}

impl<T: FloatElement> Frequency<T> {
    /// Free-space wavelength `lambda = c₀ / f`, stated for the wave
    /// frequency rather than an acoustic source.
    #[inline]
    #[must_use]
    pub fn free_space_wavelength(self) -> Length<T> {
        use super::super::constants::SPEED_OF_LIGHT;
        SPEED_OF_LIGHT.cast::<T>() / self
    }
}
