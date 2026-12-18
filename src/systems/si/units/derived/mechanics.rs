use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

/// Pascal, the coherent SI unit of pressure.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pascal;
impl Sealed for Pascal {}
impl crate::unit::private::Named for Pascal {}
impl crate::unit::UnitDimension for Pascal {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for Pascal {
    const SYMBOL: &'static str = "Pa";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::Stress> for Pascal {
    const SYMBOL: &'static str = "Pa";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::ElasticModulus> for Pascal {
    const SYMBOL: &'static str = "Pa";
    const SCALE: f64 = 1.0;
}

/// Pascal per second, the coherent SI unit of pressure rate.
#[derive(Clone, Copy, Debug, Default)]
pub struct PascalPerSecond;
impl Sealed for PascalPerSecond {}
impl crate::unit::private::Named for PascalPerSecond {}
impl crate::unit::UnitDimension for PascalPerSecond {
    type Dimension = dimensions::PressureRate;
}

impl LinearUnit<dimensions::PressureRate> for PascalPerSecond {
    const SYMBOL: &'static str = "Pa/s";
    const SCALE: f64 = 1.0;
}

/// Newton, the coherent SI unit of force.
#[derive(Clone, Copy, Debug, Default)]
pub struct Newton;
impl Sealed for Newton {}
impl crate::unit::private::Named for Newton {}
impl crate::unit::UnitDimension for Newton {
    type Dimension = dimensions::Force;
}

impl LinearUnit<dimensions::Force> for Newton {
    const SYMBOL: &'static str = "N";
    const SCALE: f64 = 1.0;
}

/// Newton second, the coherent SI unit of linear momentum.
#[derive(Clone, Copy, Debug, Default)]
pub struct NewtonSecond;
impl Sealed for NewtonSecond {}
impl crate::unit::private::Named for NewtonSecond {}
impl crate::unit::UnitDimension for NewtonSecond {
    type Dimension = dimensions::Momentum;
}

impl LinearUnit<dimensions::Momentum> for NewtonSecond {
    const SYMBOL: &'static str = "N·s";
    const SCALE: f64 = 1.0;
}

/// Kilogram square meter, the coherent SI unit of moment of inertia.
#[derive(Clone, Copy, Debug, Default)]
pub struct KilogramSquareMeter;
impl Sealed for KilogramSquareMeter {}
impl crate::unit::private::Named for KilogramSquareMeter {}
impl crate::unit::UnitDimension for KilogramSquareMeter {
    type Dimension = dimensions::MomentOfInertia;
}

impl LinearUnit<dimensions::MomentOfInertia> for KilogramSquareMeter {
    const SYMBOL: &'static str = "kg·m²";
    const SCALE: f64 = 1.0;
}

/// Joule, the coherent SI unit of energy.
#[derive(Clone, Copy, Debug, Default)]
pub struct Joule;
impl Sealed for Joule {}
impl crate::unit::private::Named for Joule {}
impl crate::unit::UnitDimension for Joule {
    type Dimension = dimensions::Energy;
}

impl LinearUnit<dimensions::Energy> for Joule {
    const SYMBOL: &'static str = "J";
    const SCALE: f64 = 1.0;
}

/// Joule per square metre, the coherent SI unit of energy per area.
#[derive(Clone, Copy, Debug, Default)]
pub struct JoulePerSquareMeter;
impl Sealed for JoulePerSquareMeter {}
impl crate::unit::private::Named for JoulePerSquareMeter {}
impl crate::unit::UnitDimension for JoulePerSquareMeter {
    type Dimension = dimensions::EnergyPerArea;
}

impl LinearUnit<dimensions::EnergyPerArea> for JoulePerSquareMeter {
    const SYMBOL: &'static str = "J/m²";
    const SCALE: f64 = 1.0;
}

/// Millijoule per square centimetre, a common optical pulse fluence unit.
///
/// One mJ/cm² equals 10 J/m².
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::Intensity, units::MillijoulePerSquareCentimeter};
/// let _ = Intensity::from_unit::<MillijoulePerSquareCentimeter>(1.0_f64);
/// ```
/// ```compile_fail
/// use aequitas::systems::si::{quantities::SurfaceTension, units::MillijoulePerSquareCentimeter};
/// let _ = SurfaceTension::from_unit::<MillijoulePerSquareCentimeter>(1.0_f64);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct MillijoulePerSquareCentimeter;
impl Sealed for MillijoulePerSquareCentimeter {}
impl crate::unit::private::Named for MillijoulePerSquareCentimeter {}
impl crate::unit::UnitDimension for MillijoulePerSquareCentimeter {
    type Dimension = dimensions::EnergyPerArea;
}

impl LinearUnit<dimensions::EnergyPerArea> for MillijoulePerSquareCentimeter {
    const SYMBOL: &'static str = "mJ/cm²";
    const SCALE: f64 = 10.0;
}

/// Newton per metre, the coherent SI unit of surface tension.
#[derive(Clone, Copy, Debug, Default)]
pub struct NewtonPerMeter;
impl Sealed for NewtonPerMeter {}
impl crate::unit::private::Named for NewtonPerMeter {}
impl crate::unit::UnitDimension for NewtonPerMeter {
    type Dimension = dimensions::SurfaceTension;
}

impl LinearUnit<dimensions::SurfaceTension> for NewtonPerMeter {
    const SYMBOL: &'static str = "N/m";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::SpringStiffness> for NewtonPerMeter {
    const SYMBOL: &'static str = "N/m";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::ForcePerLength> for NewtonPerMeter {
    const SYMBOL: &'static str = "N/m";
    const SCALE: f64 = 1.0;
}

/// Kilonewton per metre, one thousand newtons per metre (line load).
#[derive(Clone, Copy, Debug, Default)]
pub struct KilonewtonPerMeter;
impl Sealed for KilonewtonPerMeter {}
impl crate::unit::private::Named for KilonewtonPerMeter {}
impl crate::unit::UnitDimension for KilonewtonPerMeter {
    type Dimension = dimensions::ForcePerLength;
}

impl LinearUnit<dimensions::ForcePerLength> for KilonewtonPerMeter {
    const SYMBOL: &'static str = "kN/m";
    const SCALE: f64 = 1_000.0;
}

/// Newton per cubic metre, the coherent SI unit of body-force density.
#[derive(Clone, Copy, Debug, Default)]
pub struct NewtonPerCubicMeter;
impl Sealed for NewtonPerCubicMeter {}
impl crate::unit::private::Named for NewtonPerCubicMeter {}
impl crate::unit::UnitDimension for NewtonPerCubicMeter {
    type Dimension = dimensions::ForcePerVolume;
}

impl LinearUnit<dimensions::ForcePerVolume> for NewtonPerCubicMeter {
    const SYMBOL: &'static str = "N/m³";
    const SCALE: f64 = 1.0;
}

/// Kilonewton per cubic metre, one thousand newtons per cubic metre.
#[derive(Clone, Copy, Debug, Default)]
pub struct KilonewtonPerCubicMeter;
impl Sealed for KilonewtonPerCubicMeter {}
impl crate::unit::private::Named for KilonewtonPerCubicMeter {}
impl crate::unit::UnitDimension for KilonewtonPerCubicMeter {
    type Dimension = dimensions::ForcePerVolume;
}

impl LinearUnit<dimensions::ForcePerVolume> for KilonewtonPerCubicMeter {
    const SYMBOL: &'static str = "kN/m³";
    const SCALE: f64 = 1_000.0;
}

impl LinearUnit<dimensions::FlexuralRigidity> for Joule {
    const SYMBOL: &'static str = "J";
    const SCALE: f64 = 1.0;
}

/// Kilogram per second, the coherent SI unit of mechanical damping coefficient.
#[derive(Clone, Copy, Debug, Default)]
pub struct KilogramPerSecond;
impl Sealed for KilogramPerSecond {}
impl crate::unit::private::Named for KilogramPerSecond {}
impl crate::unit::UnitDimension for KilogramPerSecond {
    type Dimension = dimensions::DampingCoefficient;
}

impl LinearUnit<dimensions::DampingCoefficient> for KilogramPerSecond {
    const SYMBOL: &'static str = "kg/s";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::MechanicalImpedance> for KilogramPerSecond {
    const SYMBOL: &'static str = "kg/s";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::MassFlowRate> for KilogramPerSecond {
    const SYMBOL: &'static str = "kg/s";
    const SCALE: f64 = 1.0;
}
