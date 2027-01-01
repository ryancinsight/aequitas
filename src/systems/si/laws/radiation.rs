//! Radiation-transport laws over typed quantities.
//!
//! Decay, geometric attenuation, Beer–Lambert transmission, deposition and
//! the absorbed-dose bridge. Scalar transcendence runs through
//! [`eunomia::FloatElement`].

use eunomia::{FloatElement, scaled_exp};

use super::super::quantities::{
    AbsorbedDose, Activity, DecayConstant, Dimensionless, DoseEquivalent, Intensity, Length,
    MassDensity, Power, RadiantIntensity, ReciprocalLength, SpecificAbsorptionRate, Time,
    VolumetricPowerDensity,
};
use super::first_order::log_survival;

impl<T: FloatElement> Activity<T> {
    /// Radioactive decay `A(t) = A₀ · e^(−λt)`.
    ///
    /// Takes a [`DecayConstant`], not an untagged `ReciprocalTime`, so a
    /// frequency or a perfusion rate cannot stand in for `λ`; build `λ` from a
    /// half-life with [`DecayConstant::from_half_life`]. The result is nonzero
    /// whenever it is representable, even where the surviving fraction
    /// [`DecayConstant::remaining_fraction`] alone is not.
    #[inline]
    #[must_use]
    pub fn decayed(self, decay: DecayConstant<T>, elapsed: Time<T>) -> Self {
        Self::from_base(scaled_exp(
            self.into_base(),
            log_survival(decay.into_base(), elapsed.into_base()),
        ))
    }
}

impl<T: FloatElement> Intensity<T> {
    /// Inverse-square falloff `I(r) = I₀ · (r₀/r)²` from a reading `I₀`
    /// taken at `reference`.
    ///
    /// The distances enter as a dimensionless ratio, so the result does not
    /// depend on the unit either distance was given in.
    #[inline]
    #[must_use]
    pub fn inverse_square_from(self, reference: Length<T>, distance: Length<T>) -> Self {
        let ratio = reference.into_base() / distance.into_base();
        Self::from_base(self.into_base() * ratio * ratio)
    }

    /// Inverse-square falloff with a hidden 1 m reference distance.
    ///
    /// Multiplies W/m² by m⁻² and relabels the W/m⁴ result as an intensity,
    /// so it is correct only when `self` was measured at exactly 1 m. It now
    /// computes `inverse_square_from(1 m, distance)`, which can differ from
    /// the old `I·r⁻²` in the last bit.
    #[deprecated(
        since = "0.10.0",
        note = "hides a 1 m reference distance; use `inverse_square_from(reference, distance)`, \
                `Power::isotropic_irradiance` or `RadiantIntensity::irradiance_at`"
    )]
    #[inline]
    #[must_use]
    pub fn inverse_square(self, distance: Length<T>) -> Self {
        self.inverse_square_from(Length::from_base(T::from_f64(1.0)), distance)
    }

    /// Beer–Lambert transmission `I(x) = I₀ · e^(−μx)`.
    ///
    /// Nonzero whenever the transmitted intensity is representable, even where
    /// the transmittance alone is not. A medium that does not attenuate
    /// (`μ = 0`) transmits `I₀` over any path, an infinite one included.
    #[inline]
    #[must_use]
    pub fn beer_lambert(self, attenuation: ReciprocalLength<T>, path: Length<T>) -> Self {
        let log_transmittance = log_survival(attenuation.into_base(), path.into_base());
        Self::from_base(scaled_exp(self.into_base(), log_transmittance))
    }
}

impl<T: FloatElement> ReciprocalLength<T> {
    /// Optical depth `tau = μ · x` (dimensionless).
    #[inline]
    #[must_use]
    pub fn optical_depth(self, path: Length<T>) -> Dimensionless<T> {
        self * path
    }
}

impl<T: FloatElement> VolumetricPowerDensity<T> {
    /// Specific absorption rate `SAR = P_vol / rho`.
    ///
    /// The `W/kg ≡ Gy/s` identity is already the shared
    /// `SpecificAbsorptionRate` dimension; this names the deposition step.
    #[inline]
    #[must_use]
    pub fn specific_absorption_rate(self, density: MassDensity<T>) -> SpecificAbsorptionRate<T> {
        self / density
    }

    /// Absorbed dose from a constant deposition rate: `D = P_vol · t / rho`.
    #[inline]
    #[must_use]
    pub fn absorbed_dose(self, density: MassDensity<T>, duration: Time<T>) -> AbsorbedDose<T> {
        self * duration / density
    }
}

impl<T: core::ops::Mul<Output = T>> DoseEquivalent<T> {
    /// Dose equivalent `H = Q · D` for a specified dimensionless quality
    /// factor `Q` and absorbed dose `D` (SI Brochure §2.3.5).
    #[inline]
    #[must_use]
    pub fn from_absorbed_dose(dose: AbsorbedDose<T>, quality_factor: Dimensionless<T>) -> Self {
        Self::from_base(dose.into_base() * quality_factor.into_base())
    }
}

impl<T: FloatElement> SpecificAbsorptionRate<T> {
    /// Absorbed dose from a constant SAR: `D = SAR · t`.
    #[inline]
    #[must_use]
    pub fn absorbed_dose(self, duration: Time<T>) -> AbsorbedDose<T> {
        self * duration
    }
}

impl<T: FloatElement> Power<T> {
    /// Irradiance `E = P / (4π r²)` of an isotropic point source of total
    /// power `self` at `distance`.
    ///
    /// An isotropic source radiates `P / 4π` per steradian, so this is
    /// [`RadiantIntensity::irradiance_at`] of that radiant intensity.
    #[inline]
    #[must_use]
    pub fn isotropic_irradiance(self, distance: Length<T>) -> Intensity<T> {
        RadiantIntensity::from_base(self.into_base() / T::from_f64(4.0 * core::f64::consts::PI))
            .irradiance_at(distance)
    }
}

impl<T: FloatElement> RadiantIntensity<T> {
    /// Normal irradiance `E = I_e / r²` at `distance` from a point source of
    /// radiant intensity `self` (W/sr): a patch `dA` at `r` subtends
    /// `dA/r²` steradians.
    ///
    /// The quotient closes through `Div`, so the compiler checks that W/sr
    /// over m² is W/m²; only the steradian tag is dropped.
    #[inline]
    #[must_use]
    pub fn irradiance_at(self, distance: Length<T>) -> Intensity<T> {
        self / (distance * distance)
    }
}

impl<T: core::ops::Div<Output = T>> super::super::quantities::PhotonFlux<T> {
    /// Photon flux density `φ = Φ / A` over an irradiated area.
    #[inline]
    #[must_use]
    pub fn flux_density(
        self,
        area: super::super::quantities::Area<T>,
    ) -> super::super::quantities::PhotonFluxDensity<T> {
        super::super::quantities::PhotonFluxDensity::from_base(self.into_base() / area.into_base())
    }
}

impl<T: core::ops::Mul<Output = T>> super::super::quantities::PhotonFluxDensity<T> {
    /// Total photon flux `Φ = φ · A` integrated over an area.
    #[inline]
    #[must_use]
    pub fn photon_flux(
        self,
        area: super::super::quantities::Area<T>,
    ) -> super::super::quantities::PhotonFlux<T> {
        super::super::quantities::PhotonFlux::from_base(self.into_base() * area.into_base())
    }
}
