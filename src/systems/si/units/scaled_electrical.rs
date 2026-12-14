use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

/// Millivolt, a common electric-potential unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Millivolt;
impl Sealed for Millivolt {}
impl crate::unit::private::Named for Millivolt {}
impl crate::unit::UnitDimension for Millivolt {
    type Dimension = dimensions::ElectricPotential;
}

impl LinearUnit<dimensions::ElectricPotential> for Millivolt {
    const SYMBOL: &'static str = "mV";
    const SCALE: f64 = 1.0e-3;
}

/// Millisiemens, a common electric-conductance unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Millisiemens;
impl Sealed for Millisiemens {}
impl crate::unit::private::Named for Millisiemens {}
impl crate::unit::UnitDimension for Millisiemens {
    type Dimension = dimensions::ElectricConductance;
}

impl LinearUnit<dimensions::ElectricConductance> for Millisiemens {
    const SYMBOL: &'static str = "mS";
    const SCALE: f64 = 1.0e-3;
}

/// Microfarad, a common capacitance unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Microfarad;
impl Sealed for Microfarad {}
impl crate::unit::private::Named for Microfarad {}
impl crate::unit::UnitDimension for Microfarad {
    type Dimension = dimensions::Capacitance;
}

impl LinearUnit<dimensions::Capacitance> for Microfarad {
    const SYMBOL: &'static str = "µF";
    const SCALE: f64 = 1.0e-6;
}

/// Millisiemens per square centimetre, a common electric-conductance-per-area unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct MillisiemensPerSquareCentimeter;
impl Sealed for MillisiemensPerSquareCentimeter {}
impl crate::unit::private::Named for MillisiemensPerSquareCentimeter {}
impl crate::unit::UnitDimension for MillisiemensPerSquareCentimeter {
    type Dimension = dimensions::ConductancePerArea;
}

impl LinearUnit<dimensions::ConductancePerArea> for MillisiemensPerSquareCentimeter {
    const SYMBOL: &'static str = "mS/cm²";
    const SCALE: f64 = 10.0;
}

/// Microfarad per square centimetre, a common capacitance-per-area unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct MicrofaradPerSquareCentimeter;
impl Sealed for MicrofaradPerSquareCentimeter {}
impl crate::unit::private::Named for MicrofaradPerSquareCentimeter {}
impl crate::unit::UnitDimension for MicrofaradPerSquareCentimeter {
    type Dimension = dimensions::CapacitancePerArea;
}

impl LinearUnit<dimensions::CapacitancePerArea> for MicrofaradPerSquareCentimeter {
    const SYMBOL: &'static str = "µF/cm²";
    const SCALE: f64 = 1.0e-2;
}

linear_units! {
    /// Microampere per square centimetre, the membrane-model current density.
    ///
    /// `1 µA/cm² = 1e-6 A / 1e-4 m² = 1e-2 A/m²`, the product of 1 mS/cm² and
    /// 1 mV in Hodgkin–Huxley-type membrane equations.
    MicroamperePerSquareCentimeter, CurrentDensity, "µA/cm²", 1.0e-2;
}
