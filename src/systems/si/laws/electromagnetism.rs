//! Electromagnetic laws over typed quantities.
//!
//! Ohm, Lorentz force, capacitance, and the vacuum wave speed. Scalar
//! transcendence runs through [`eunomia::FloatElement`].

use core::ops::{Div, Mul};

use eunomia::FloatElement;

use super::super::constants::SPEED_OF_LIGHT;
use super::super::quantities::{
    AngularFrequency, Capacitance, ElectricCharge, ElectricConductance, ElectricCurrent,
    ElectricDipoleMoment, ElectricFieldStrength, ElectricPotential, ElectricalImpedance, Force,
    Frequency, Inductance, Length, MagneticFluxDensity, MagneticPermeability, Permittivity, Power,
    PowerSpectralDensity, Torque, Velocity,
};

impl<T: FloatElement> ElectricPotential<T> {
    /// Ohm current `I = V / R`.
    #[inline]
    #[must_use]
    pub fn ohm_current(
        self,
        resistance: super::super::quantities::ElectricalImpedance<T>,
    ) -> ElectricCurrent<T> {
        self / resistance
    }

    /// Capacitance from charge and voltage: `C = Q / V`.
    #[inline]
    #[must_use]
    pub fn capacitance_for_charge(self, charge: ElectricCharge<T>) -> Capacitance<T> {
        charge / self
    }
}

impl<T: FloatElement> ElectricDipoleMoment<T> {
    /// Torque magnitude `|tau| = p * E` on a dipole in a perpendicular field.
    ///
    /// The general magnitude is `p * E * sin(theta)`; this is the
    /// perpendicular case, the same convention as the Lorentz-force
    /// magnitude laws in this leaf.
    #[inline]
    #[must_use]
    pub fn torque(self, field: ElectricFieldStrength<T>) -> Torque<T> {
        Torque::from_base(self.into_base() * field.into_base())
    }
}

impl<T: FloatElement> ElectricCharge<T> {
    /// Electric dipole moment `p = q * d` for a charge separated by `separation`.
    #[inline]
    #[must_use]
    pub fn dipole_moment(self, separation: Length<T>) -> ElectricDipoleMoment<T> {
        self * separation
    }

    /// Lorentz electric force `F = q · E`.
    #[inline]
    #[must_use]
    pub fn electric_force(
        self,
        field: super::super::quantities::ElectricFieldStrength<T>,
    ) -> Force<T> {
        self * field
    }
}

impl<T: FloatElement> MagneticFluxDensity<T> {
    /// Lorentz magnetic force magnitude `F = q · v · B` (perpendicular case).
    ///
    /// The general `q·v×B` needs the angle; the perpendicular magnitude is
    /// the common accelerator/spectrometer form.
    #[inline]
    #[must_use]
    pub fn magnetic_force(self, charge: ElectricCharge<T>, velocity: Velocity<T>) -> Force<T> {
        self * charge * velocity
    }
}

impl<T: FloatElement> Permittivity<T> {
    /// Vacuum wave speed `c = 1 / sqrt(mu₀ · eps₀)`.
    ///
    /// Takes the permeability as the companion constant; both resolve
    /// through the type-level root to a velocity with no raw scalar.
    #[inline]
    #[must_use]
    pub fn vacuum_wave_speed(self, permeability: MagneticPermeability<T>) -> Velocity<T> {
        let product = self.into_base() * permeability.into_base();
        Velocity::from_base(T::ONE / product.sqrt())
    }
}

impl<T: FloatElement> MagneticPermeability<T> {
    /// Relative wave speed `v = c₀ / sqrt(eps_r · mu_r)`.
    ///
    /// Scales the exact defining speed [`SPEED_OF_LIGHT`] by the relative
    /// material constants, so vacuum (`eps_r = mu_r = 1`) returns `c₀` bit for
    /// bit. `1/sqrt(eps₀·mu₀)` from the CODATA values is 1.8e-4 m/s low (#222).
    #[inline]
    #[must_use]
    pub fn medium_wave_speed(
        relative_permittivity: super::super::quantities::Dimensionless<T>,
        relative_permeability: super::super::quantities::Dimensionless<T>,
    ) -> Velocity<T> {
        let index = (relative_permittivity.into_base() * relative_permeability.into_base()).sqrt();
        Velocity::from_base(SPEED_OF_LIGHT.cast::<T>().into_base() / index)
    }
}

impl<T: FloatElement> Length<T> {
    /// Wavelength `lambda = v / f` in a medium with phase speed `speed`.
    #[inline]
    #[must_use]
    pub fn wavelength_for_frequency(
        speed: Velocity<T>,
        frequency: super::super::quantities::Frequency<T>,
    ) -> Self {
        speed / frequency
    }
}

impl<T: Mul<Output = T>> ElectricCurrent<T> {
    /// Ohm voltage `V = I · R` (or complex phasor `V = I · Z`).
    #[inline]
    #[must_use]
    pub fn ohm_voltage(self, impedance: ElectricalImpedance<T>) -> ElectricPotential<T> {
        self * impedance
    }
}

impl<T: Copy + Mul<Output = T>> ElectricCurrent<T> {
    /// Joule heating power `P = I² · R`.
    #[inline]
    #[must_use]
    pub fn joule_power(self, resistance: ElectricalImpedance<T>) -> Power<T> {
        let i = self.into_base();
        Power::from_base(i * i * resistance.into_base())
    }
}

impl<T: Div<Output = T>> ElectricPotential<T> {
    /// Ohm resistance or impedance `R = V / I`.
    #[inline]
    #[must_use]
    pub fn ohm_resistance(self, current: ElectricCurrent<T>) -> ElectricalImpedance<T> {
        self / current
    }
}

impl<T: Mul<Output = T>> ElectricPotential<T> {
    /// Electrical power `P = V · I`.
    #[inline]
    #[must_use]
    pub fn electrical_power(self, current: ElectricCurrent<T>) -> Power<T> {
        self * current
    }
}

impl<T: Copy + Mul<Output = T> + Div<Output = T>> ElectricPotential<T> {
    /// Dissipated power `P = V² / R`.
    #[inline]
    #[must_use]
    pub fn dissipated_power(self, resistance: ElectricalImpedance<T>) -> Power<T> {
        let v = self.into_base();
        Power::from_base((v * v) / resistance.into_base())
    }
}

impl<T: Mul<Output = T>> AngularFrequency<T> {
    /// Inductive reactance `X_L = ω · L` in ohms.
    #[inline]
    #[must_use]
    pub fn inductive_reactance(self, inductance: Inductance<T>) -> ElectricalImpedance<T> {
        ElectricalImpedance::from_base(self.into_base() * inductance.into_base())
    }

    /// Capacitive susceptance `B_C = ω · C` in siemens.
    #[inline]
    #[must_use]
    pub fn capacitive_susceptance(self, capacitance: Capacitance<T>) -> ElectricConductance<T> {
        ElectricConductance::from_base(self.into_base() * capacitance.into_base())
    }
}

impl<T: FloatElement> AngularFrequency<T> {
    /// Capacitive reactance `X_C = −1 / (ω · C)` in ohms.
    #[inline]
    #[must_use]
    pub fn capacitive_reactance(self, capacitance: Capacitance<T>) -> ElectricalImpedance<T> {
        ElectricalImpedance::from_base(
            T::from_f64(-1.0) / (self.into_base() * capacitance.into_base()),
        )
    }

    /// Inductive susceptance `B_L = −1 / (ω · L)` in siemens.
    #[inline]
    #[must_use]
    pub fn inductive_susceptance(self, inductance: Inductance<T>) -> ElectricConductance<T> {
        ElectricConductance::from_base(
            T::from_f64(-1.0) / (self.into_base() * inductance.into_base()),
        )
    }
}

impl<T: Mul<Output = T>> Inductance<T> {
    /// Inductive reactance `X_L = ω · L` in ohms.
    #[inline]
    #[must_use]
    pub fn reactance(self, angular_frequency: AngularFrequency<T>) -> ElectricalImpedance<T> {
        angular_frequency.inductive_reactance(self)
    }
}

impl<T: FloatElement> Inductance<T> {
    /// Inductive susceptance `B_L = −1 / (ω · L)` in siemens.
    #[inline]
    #[must_use]
    pub fn susceptance(self, angular_frequency: AngularFrequency<T>) -> ElectricConductance<T> {
        angular_frequency.inductive_susceptance(self)
    }
}

impl<T: Mul<Output = T>> Capacitance<T> {
    /// Capacitive susceptance `B_C = ω · C` in siemens.
    #[inline]
    #[must_use]
    pub fn susceptance(self, angular_frequency: AngularFrequency<T>) -> ElectricConductance<T> {
        angular_frequency.capacitive_susceptance(self)
    }
}

impl<T: FloatElement> Capacitance<T> {
    /// Capacitive reactance `X_C = −1 / (ω · C)` in ohms.
    #[inline]
    #[must_use]
    pub fn reactance(self, angular_frequency: AngularFrequency<T>) -> ElectricalImpedance<T> {
        angular_frequency.capacitive_reactance(self)
    }
}

impl<T: Mul<Output = T>> PowerSpectralDensity<T> {
    /// Integrated power `P = S_P · Δf` over noise bandwidth `bandwidth`.
    #[inline]
    #[must_use]
    pub fn power_in_bandwidth(self, bandwidth: Frequency<T>) -> Power<T> {
        self * bandwidth
    }
}

impl<T: Div<Output = T>> Power<T> {
    /// Average power spectral density `S_P = P / Δf` over `bandwidth`.
    #[inline]
    #[must_use]
    pub fn spectral_density(self, bandwidth: Frequency<T>) -> PowerSpectralDensity<T> {
        PowerSpectralDensity::from_base(self.into_base() / bandwidth.into_base())
    }
}

impl<T: Mul<Output = T> + Div<Output = T>> super::super::quantities::SheetResistance<T> {
    /// Trace or film resistance `R = R_s · (L / W)` for a uniform rectangle.
    #[inline]
    #[must_use]
    pub fn trace_resistance(self, length: Length<T>, width: Length<T>) -> ElectricalImpedance<T> {
        ElectricalImpedance::from_base(self.into_base() * (length.into_base() / width.into_base()))
    }
}

impl<T: Mul<Output = T>> super::super::quantities::SheetResistance<T> {
    /// Resistance `R = R_s · N_sq` for a given square count.
    #[inline]
    #[must_use]
    pub fn resistance_for_squares(
        self,
        squares: super::super::quantities::Dimensionless<T>,
    ) -> ElectricalImpedance<T> {
        self * squares
    }
}

impl<T: Div<Output = T>> super::super::quantities::ElectricalResistivity<T> {
    /// Sheet resistance `R_s = ρ / t` of a uniform conductor layer of thickness `thickness`.
    #[inline]
    #[must_use]
    pub fn sheet_resistance(
        self,
        thickness: Length<T>,
    ) -> super::super::quantities::SheetResistance<T> {
        super::super::quantities::SheetResistance::from_base(
            self.into_base() / thickness.into_base(),
        )
    }
}

impl<T: Mul<Output = T>> ElectricFieldStrength<T> {
    /// Uniform-field voltage `V = E · d` (for example, dielectric breakdown voltage `V_br = E_bd · d`).
    #[inline]
    #[must_use]
    pub fn breakdown_voltage(self, gap: Length<T>) -> ElectricPotential<T> {
        self * gap
    }
}

impl<T: FloatElement> super::super::quantities::InductancePerLength<T> {
    /// Lossless transmission-line characteristic impedance `Z₀ = √(L' / C')`.
    #[inline]
    #[must_use]
    pub fn characteristic_impedance(
        self,
        capacitance: super::super::quantities::CapacitancePerLength<T>,
    ) -> ElectricalImpedance<T> {
        ElectricalImpedance::from_base((self.into_base() / capacitance.into_base()).sqrt())
    }

    /// Lossless transmission-line phase velocity `v_p = 1 / √(L' · C')`.
    #[inline]
    #[must_use]
    pub fn phase_velocity(
        self,
        capacitance: super::super::quantities::CapacitancePerLength<T>,
    ) -> Velocity<T> {
        Velocity::from_base(T::ONE / (self.into_base() * capacitance.into_base()).sqrt())
    }
}
