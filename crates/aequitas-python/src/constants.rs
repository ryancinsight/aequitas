//! SI defining and CODATA 2022 physical constants as typed quantities.

use aequitas::systems::si::{constants, dimensions};
use pyo3::prelude::*;

use crate::quantity::PyQuantity;
use crate::quantity::classes::Classed;
use crate::tag::TaggedDimension;

fn constant<D: TaggedDimension>(value: f64) -> Classed {
    PyQuantity::from_base(value, D::TAG).into()
}

/// Register the `constants` submodule on the compiled extension.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(module.py(), "constants")?;
    macro_rules! export {
        ($($name:ident : $dim:ident),+ $(,)?) => {
            $(
                sub.add(
                    stringify!($name),
                    constant::<dimensions::$dim>(constants::$name.into_base()),
                )?;
            )+
        };
    }
    export! {
        SPEED_OF_LIGHT: Velocity,
        AVOGADRO_CONSTANT: ReciprocalAmountOfSubstance,
        BOLTZMANN_CONSTANT: HeatCapacity,
        PLANCK_CONSTANT: Action,
        ELEMENTARY_CHARGE: ElectricCharge,
        CESIUM_HYPERFINE_TRANSITION_FREQUENCY: Frequency,
        LUMINOUS_EFFICACY: LuminousEfficacy,
        DALTON_STANDARD_UNCERTAINTY: Mass,
        STANDARD_ATMOSPHERIC_PRESSURE: Pressure,
        STANDARD_GRAVITY: Acceleration,
        MOLAR_GAS_CONSTANT: MolarHeatCapacity,
        REDUCED_PLANCK_CONSTANT: Action,
        STEFAN_BOLTZMANN_CONSTANT: StefanBoltzmannCoefficient,
        VACUUM_PERMITTIVITY: Permittivity,
        VACUUM_PERMEABILITY: MagneticPermeability,
        VACUUM_IMPEDANCE: ElectricalImpedance,
        ELECTRON_MASS: Mass,
        CLASSICAL_ELECTRON_RADIUS: Length,
        ELECTRON_REST_ENERGY: Energy,
        PROTON_MASS: Mass,
        ATOMIC_MASS_CONSTANT: Mass,
        FINE_STRUCTURE_CONSTANT: Dimensionless,
        BOHR_RADIUS: Length,
        GRAVITATIONAL_CONSTANT: GravitationalConstant,
    }
    module.add_submodule(&sub)?;
    Ok(())
}
