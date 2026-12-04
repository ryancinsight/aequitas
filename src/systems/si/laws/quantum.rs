//! Quantum matter-wave and atomic-structure laws over typed quantities.
//!
//! de Broglie matter waves, the photoelectric effect, Compton scattering
//! and the Bohr hydrogen atom. Scalar transcendence runs through
//! [`eunomia::FloatElement`]; the exact constants come from the
//! [`super::super::constants`] module, so no empirical value enters any
//! identity.

use eunomia::FloatElement;

use super::super::constants::{
    ELECTRON_MASS, ELEMENTARY_CHARGE, PLANCK_CONSTANT, REDUCED_PLANCK_CONSTANT, SPEED_OF_LIGHT,
    VACUUM_PERMITTIVITY,
};
use super::super::quantities::{Angle, Dimensionless, Energy, Frequency, Length, Mass, Momentum};

impl<T: FloatElement> Momentum<T> {
    /// de Broglie wavelength `λ = h/p`.
    #[inline]
    #[must_use]
    pub fn de_broglie_wavelength(self) -> Length<T> {
        Length::from_base(PLANCK_CONSTANT.cast::<T>().into_base() / self.into_base())
    }
}

impl<T: FloatElement> Frequency<T> {
    /// Photoelectric maximum kinetic energy `K = hf − φ`.
    ///
    /// `self` is the incident photon frequency; `work_function` the material
    /// threshold. A negative result means no emission (photon below threshold).
    #[inline]
    #[must_use]
    pub fn photoelectric_energy(self, work_function: Energy<T>) -> Energy<T> {
        Energy::from_base(
            PLANCK_CONSTANT.cast::<T>().into_base() * self.into_base() - work_function.into_base(),
        )
    }
}

impl<T: FloatElement> Angle<T> {
    /// Compton wavelength shift `Δλ = (h/m_e·c)·(1 − cos θ)`.
    ///
    /// `self` is the photon scattering angle; the Compton wavelength of the
    /// electron is composed from the exact constants.
    #[inline]
    #[must_use]
    pub fn compton_shift(self) -> Length<T> {
        let compton = PLANCK_CONSTANT.cast::<T>().into_base()
            / (ELECTRON_MASS.cast::<T>().into_base() * SPEED_OF_LIGHT.cast::<T>().into_base());
        Length::from_base(compton * (T::ONE - self.into_base().cos()))
    }
}

impl<T: FloatElement> Dimensionless<T> {
    /// Bohr radius `a₀ = 4πε₀ħ²/(m_e·e²)`, from the principal quantum number.
    ///
    /// An associated function: the radius is fixed by the exact constants,
    /// so no receiver value enters. The argument is accepted and checked to
    /// be exactly one, documenting that this is the `n = 1` orbit.
    ///
    /// # Panics
    ///
    /// Panics when `n ≠ 1`: higher orbits scale as `n²` and need
    /// [`Self::bohr_orbit_radius`].
    #[inline]
    #[must_use]
    pub fn bohr_radius(principal: Self) -> Length<T> {
        assert!(
            principal.into_base() == T::ONE,
            "bohr_radius is the n = 1 orbit; use bohr_orbit_radius for n > 1"
        );
        Self::bohr_orbit_radius_float(T::ONE)
    }

    /// Hydrogen orbital radius `r_n = n²·a₀`.
    ///
    /// An associated function of the principal quantum number.
    #[inline]
    #[must_use]
    pub fn bohr_orbit_radius(principal: Self) -> Length<T> {
        let n = principal.into_base();
        Self::bohr_orbit_radius_float(n * n)
    }

    /// Hydrogen energy level `E_n = −13.6 eV/n²`, composed from constants.
    ///
    /// `E_n = −m_e·e⁴/(8·ε₀²·h²·n²)`: the exact-constant form, not the
    /// rounded electron-volt figure. An associated function of the
    /// principal quantum number.
    #[inline]
    #[must_use]
    pub fn hydrogen_energy_level(principal: Self) -> Energy<T> {
        let n = principal.into_base();
        let charge = ELEMENTARY_CHARGE.cast::<T>().into_base();
        let planck = PLANCK_CONSTANT.cast::<T>().into_base();
        let vacuum = VACUUM_PERMITTIVITY.cast::<T>().into_base();
        Energy::from_base(
            T::ZERO
                - ELECTRON_MASS.cast::<T>().into_base() * charge * charge * charge * charge
                    / (T::from_f64(8.0) * vacuum * vacuum * planck * planck * n * n),
        )
    }

    /// Bohr radius scaled by `square`: `a₀ · square`.
    ///
    /// Private helper sharing the exact-constant composition between
    /// [`Self::bohr_radius`] and [`Self::bohr_orbit_radius`].
    fn bohr_orbit_radius_float(square: T) -> Length<T> {
        let hbar = REDUCED_PLANCK_CONSTANT.cast::<T>().into_base();
        let charge = ELEMENTARY_CHARGE.cast::<T>().into_base();
        Length::from_base(
            T::from_f64(4.0)
                * T::from_f64(core::f64::consts::PI)
                * VACUUM_PERMITTIVITY.cast::<T>().into_base()
                * hbar
                * hbar
                / (ELECTRON_MASS.cast::<T>().into_base() * charge * charge)
                * square,
        )
    }
}

/// Heisenberg momentum floor `Δp ≥ ħ/(2·Δx)` for a position spread.
///
/// The lower bound on the momentum uncertainty compatible with localizing
/// a particle to `self`. An equality: the bound itself, not an estimate.
impl<T: FloatElement> Length<T> {
    /// Heisenberg momentum bound `Δp = ħ/(2·Δx)`.
    #[inline]
    #[must_use]
    pub fn heisenberg_momentum(self) -> Momentum<T> {
        Momentum::from_base(
            REDUCED_PLANCK_CONSTANT.cast::<T>().into_base() / (T::from_f64(2.0) * self.into_base()),
        )
    }
}

/// de Broglie frequency relation for a massive particle at rest:
/// `f = mc²/h`.
impl<T: FloatElement> Mass<T> {
    /// Compton frequency `f = mc²/h`.
    #[inline]
    #[must_use]
    pub fn compton_frequency(self) -> Frequency<T> {
        let light = SPEED_OF_LIGHT.cast::<T>().into_base();
        Frequency::from_base(
            self.into_base() * light * light / PLANCK_CONSTANT.cast::<T>().into_base(),
        )
    }
}
