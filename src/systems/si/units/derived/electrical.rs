use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

/// Coulomb, the coherent SI unit of electric charge.
#[derive(Clone, Copy, Debug, Default)]
pub struct Coulomb;
impl Sealed for Coulomb {}
impl crate::unit::private::Named for Coulomb {}
impl crate::unit::UnitDimension for Coulomb {
    type Dimension = dimensions::ElectricCharge;
}

impl LinearUnit<dimensions::ElectricCharge> for Coulomb {
    const SYMBOL: &'static str = "C";
    const SCALE: f64 = 1.0;
}

/// Coulomb meter, the coherent SI unit of electric dipole moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoulombMeter;
impl Sealed for CoulombMeter {}
impl crate::unit::private::Named for CoulombMeter {}
impl crate::unit::UnitDimension for CoulombMeter {
    type Dimension = dimensions::ElectricDipoleMoment;
}

impl LinearUnit<dimensions::ElectricDipoleMoment> for CoulombMeter {
    const SYMBOL: &'static str = "C·m";
    const SCALE: f64 = 1.0;
}

/// Coulomb per cubic metre, the coherent SI unit of volume charge density.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoulombPerCubicMeter;
impl Sealed for CoulombPerCubicMeter {}
impl crate::unit::private::Named for CoulombPerCubicMeter {}
impl crate::unit::UnitDimension for CoulombPerCubicMeter {
    type Dimension = dimensions::VolumeChargeDensity;
}

impl LinearUnit<dimensions::VolumeChargeDensity> for CoulombPerCubicMeter {
    const SYMBOL: &'static str = "C/m³";
    const SCALE: f64 = 1.0;
}

/// Volt, the coherent SI unit of electric potential.
#[derive(Clone, Copy, Debug, Default)]
pub struct Volt;
impl Sealed for Volt {}
impl crate::unit::private::Named for Volt {}
impl crate::unit::UnitDimension for Volt {
    type Dimension = dimensions::ElectricPotential;
}

impl LinearUnit<dimensions::ElectricPotential> for Volt {
    const SYMBOL: &'static str = "V";
    const SCALE: f64 = 1.0;
}

/// Siemens, the coherent SI unit of electric conductance.
#[derive(Clone, Copy, Debug, Default)]
pub struct Siemens;
impl Sealed for Siemens {}
impl crate::unit::private::Named for Siemens {}
impl crate::unit::UnitDimension for Siemens {
    type Dimension = dimensions::ElectricConductance;
}

impl LinearUnit<dimensions::ElectricConductance> for Siemens {
    const SYMBOL: &'static str = "S";
    const SCALE: f64 = 1.0;
}

/// Siemens per metre, the coherent SI unit of electrical conductivity.
#[derive(Clone, Copy, Debug, Default)]
pub struct SiemensPerMeter;
impl Sealed for SiemensPerMeter {}
impl crate::unit::private::Named for SiemensPerMeter {}
impl crate::unit::UnitDimension for SiemensPerMeter {
    type Dimension = dimensions::ElectricalConductivity;
}

impl LinearUnit<dimensions::ElectricalConductivity> for SiemensPerMeter {
    const SYMBOL: &'static str = "S/m";
    const SCALE: f64 = 1.0;
}

/// Siemens per square metre, the coherent SI unit of electric conductance per unit area.
#[derive(Clone, Copy, Debug, Default)]
pub struct SiemensPerSquareMeter;
impl Sealed for SiemensPerSquareMeter {}
impl crate::unit::private::Named for SiemensPerSquareMeter {}
impl crate::unit::UnitDimension for SiemensPerSquareMeter {
    type Dimension = dimensions::ConductancePerArea;
}

impl LinearUnit<dimensions::ConductancePerArea> for SiemensPerSquareMeter {
    const SYMBOL: &'static str = "S/m²";
    const SCALE: f64 = 1.0;
}

/// Siemens per square centimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct SiemensPerSquareCentimeter;
impl Sealed for SiemensPerSquareCentimeter {}
impl crate::unit::private::Named for SiemensPerSquareCentimeter {}
impl crate::unit::UnitDimension for SiemensPerSquareCentimeter {
    type Dimension = dimensions::ConductancePerArea;
}

impl LinearUnit<dimensions::ConductancePerArea> for SiemensPerSquareCentimeter {
    const SYMBOL: &'static str = "S/cm²";
    const SCALE: f64 = 1.0e4;
}

/// Ohm, the coherent SI unit of electrical impedance.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ohm;
impl Sealed for Ohm {}
impl crate::unit::private::Named for Ohm {}
impl crate::unit::UnitDimension for Ohm {
    type Dimension = dimensions::ElectricalImpedance;
}

impl LinearUnit<dimensions::ElectricalImpedance> for Ohm {
    const SYMBOL: &'static str = "Ω";
    const SCALE: f64 = 1.0;
}

/// Farad, the coherent SI unit of capacitance.
#[derive(Clone, Copy, Debug, Default)]
pub struct Farad;
impl Sealed for Farad {}
impl crate::unit::private::Named for Farad {}
impl crate::unit::UnitDimension for Farad {
    type Dimension = dimensions::Capacitance;
}

impl LinearUnit<dimensions::Capacitance> for Farad {
    const SYMBOL: &'static str = "F";
    const SCALE: f64 = 1.0;
}

/// Farad per square metre, the coherent SI unit of capacitance per unit area.
#[derive(Clone, Copy, Debug, Default)]
pub struct FaradPerSquareMeter;
impl Sealed for FaradPerSquareMeter {}
impl crate::unit::private::Named for FaradPerSquareMeter {}
impl crate::unit::UnitDimension for FaradPerSquareMeter {
    type Dimension = dimensions::CapacitancePerArea;
}

impl LinearUnit<dimensions::CapacitancePerArea> for FaradPerSquareMeter {
    const SYMBOL: &'static str = "F/m²";
    const SCALE: f64 = 1.0;
}

/// Farad per square centimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct FaradPerSquareCentimeter;
impl Sealed for FaradPerSquareCentimeter {}
impl crate::unit::private::Named for FaradPerSquareCentimeter {}
impl crate::unit::UnitDimension for FaradPerSquareCentimeter {
    type Dimension = dimensions::CapacitancePerArea;
}

impl LinearUnit<dimensions::CapacitancePerArea> for FaradPerSquareCentimeter {
    const SYMBOL: &'static str = "F/cm²";
    const SCALE: f64 = 1.0e4;
}

/// Farad square metre, the coherent SI unit of electric polarizability.
#[derive(Clone, Copy, Debug, Default)]
pub struct FaradSquareMeter;
impl Sealed for FaradSquareMeter {}
impl crate::unit::private::Named for FaradSquareMeter {}
impl crate::unit::UnitDimension for FaradSquareMeter {
    type Dimension = dimensions::Polarizability;
}

impl LinearUnit<dimensions::Polarizability> for FaradSquareMeter {
    const SYMBOL: &'static str = "F·m²";
    const SCALE: f64 = 1.0;
}

/// Tesla, the coherent SI unit of magnetic flux density.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tesla;
impl Sealed for Tesla {}
impl crate::unit::private::Named for Tesla {}
impl crate::unit::UnitDimension for Tesla {
    type Dimension = dimensions::MagneticFluxDensity;
}

impl LinearUnit<dimensions::MagneticFluxDensity> for Tesla {
    const SYMBOL: &'static str = "T";
    const SCALE: f64 = 1.0;
}

/// Pascal per volt, the coherent SI unit of voltage-driven pressure gain.
#[derive(Clone, Copy, Debug, Default)]
pub struct PascalPerVolt;
impl Sealed for PascalPerVolt {}
impl crate::unit::private::Named for PascalPerVolt {}
impl crate::unit::UnitDimension for PascalPerVolt {
    type Dimension = dimensions::PressurePerElectricPotential;
}

impl LinearUnit<dimensions::PressurePerElectricPotential> for PascalPerVolt {
    const SYMBOL: &'static str = "Pa/V";
    const SCALE: f64 = 1.0;
}

/// Volt per pascal, the coherent SI unit of pressure-to-voltage sensitivity.
#[derive(Clone, Copy, Debug, Default)]
pub struct VoltPerPascal;
impl Sealed for VoltPerPascal {}
impl crate::unit::private::Named for VoltPerPascal {}
impl crate::unit::UnitDimension for VoltPerPascal {
    type Dimension = dimensions::ElectricPotentialPerPressure;
}

impl LinearUnit<dimensions::ElectricPotentialPerPressure> for VoltPerPascal {
    const SYMBOL: &'static str = "V/Pa";
    const SCALE: f64 = 1.0;
}

/// Metre per volt, the coherent SI unit of voltage-driven displacement.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeterPerVolt;
impl Sealed for MeterPerVolt {}
impl crate::unit::private::Named for MeterPerVolt {}
impl crate::unit::UnitDimension for MeterPerVolt {
    type Dimension = dimensions::LengthPerElectricPotential;
}

impl LinearUnit<dimensions::LengthPerElectricPotential> for MeterPerVolt {
    const SYMBOL: &'static str = "m/V";
    const SCALE: f64 = 1.0;
}

/// Coulomb per square metre, the coherent SI unit of surface charge density.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoulombPerSquareMeter;
impl Sealed for CoulombPerSquareMeter {}
impl crate::unit::private::Named for CoulombPerSquareMeter {}
impl crate::unit::UnitDimension for CoulombPerSquareMeter {
    type Dimension = dimensions::SurfaceChargeDensity;
}

impl LinearUnit<dimensions::SurfaceChargeDensity> for CoulombPerSquareMeter {
    const SYMBOL: &'static str = "C/m²";
    const SCALE: f64 = 1.0;
}
