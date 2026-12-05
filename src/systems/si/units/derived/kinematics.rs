use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

/// Mole per cubic metre, the coherent SI unit of molar concentration.
#[derive(Clone, Copy, Debug, Default)]
pub struct MolePerCubicMeter;
impl Sealed for MolePerCubicMeter {}
impl crate::unit::private::Named for MolePerCubicMeter {}
impl crate::unit::UnitDimension for MolePerCubicMeter {
    type Dimension = dimensions::MolarConcentration;
}

impl LinearUnit<dimensions::MolarConcentration> for MolePerCubicMeter {
    const SYMBOL: &'static str = "mol/m³";
    const SCALE: f64 = 1.0;
}

/// Kilogram per mole, the coherent SI unit of molar mass.
#[derive(Clone, Copy, Debug, Default)]
pub struct KilogramPerMole;
impl Sealed for KilogramPerMole {}
impl crate::unit::private::Named for KilogramPerMole {}
impl crate::unit::UnitDimension for KilogramPerMole {
    type Dimension = dimensions::MolarMass;
}

impl LinearUnit<dimensions::MolarMass> for KilogramPerMole {
    const SYMBOL: &'static str = "kg/mol";
    const SCALE: f64 = 1.0;
}

/// Mole per cubic metre per second, the coherent SI unit of volumetric
/// reaction rate.
#[derive(Clone, Copy, Debug, Default)]
pub struct MolePerCubicMeterSecond;
impl Sealed for MolePerCubicMeterSecond {}
impl crate::unit::private::Named for MolePerCubicMeterSecond {}
impl crate::unit::UnitDimension for MolePerCubicMeterSecond {
    type Dimension = dimensions::ReactionRate;
}

impl LinearUnit<dimensions::ReactionRate> for MolePerCubicMeterSecond {
    const SYMBOL: &'static str = "mol/(m³·s)";
    const SCALE: f64 = 1.0;
}

/// Mole per square metre per second, the coherent SI unit of molar flux.
#[derive(Clone, Copy, Debug, Default)]
pub struct MolePerSquareMeterSecond;
impl Sealed for MolePerSquareMeterSecond {}
impl crate::unit::private::Named for MolePerSquareMeterSecond {}
impl crate::unit::UnitDimension for MolePerSquareMeterSecond {
    type Dimension = dimensions::MolarFlux;
}

impl LinearUnit<dimensions::MolarFlux> for MolePerSquareMeterSecond {
    const SYMBOL: &'static str = "mol/(m²·s)";
    const SCALE: f64 = 1.0;
}

/// Metre per second, the coherent SI unit of velocity.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeterPerSecond;
impl Sealed for MeterPerSecond {}
impl crate::unit::private::Named for MeterPerSecond {}
impl crate::unit::UnitDimension for MeterPerSecond {
    type Dimension = dimensions::Velocity;
}

impl LinearUnit<dimensions::Velocity> for MeterPerSecond {
    const SYMBOL: &'static str = "m/s";
    const SCALE: f64 = 1.0;
}

/// Metre per second-kelvin, the coherent SI unit of a velocity temperature
/// derivative.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeterPerSecondKelvin;
impl Sealed for MeterPerSecondKelvin {}
impl crate::unit::private::Named for MeterPerSecondKelvin {}
impl crate::unit::UnitDimension for MeterPerSecondKelvin {
    type Dimension = dimensions::VelocityPerTemperature;
}

impl LinearUnit<dimensions::VelocityPerTemperature> for MeterPerSecondKelvin {
    const SYMBOL: &'static str = "m/(s·K)";
    const SCALE: f64 = 1.0;
}

/// Metre per second squared, the coherent SI unit of acceleration.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeterPerSecondSquared;
impl Sealed for MeterPerSecondSquared {}
impl crate::unit::private::Named for MeterPerSecondSquared {}
impl crate::unit::UnitDimension for MeterPerSecondSquared {
    type Dimension = dimensions::Acceleration;
}

impl LinearUnit<dimensions::Acceleration> for MeterPerSecondSquared {
    const SYMBOL: &'static str = "m/s²";
    const SCALE: f64 = 1.0;
}

/// Hertz, the coherent SI unit of frequency.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hertz;
impl Sealed for Hertz {}
impl crate::unit::private::Named for Hertz {}
impl crate::unit::UnitDimension for Hertz {
    type Dimension = dimensions::Frequency;
}

impl LinearUnit<dimensions::Frequency> for Hertz {
    const SYMBOL: &'static str = "Hz";
    const SCALE: f64 = 1.0;
}

/// Per second, the coherent SI unit of reciprocal time.
#[derive(Clone, Copy, Debug, Default)]
pub struct PerSecond;
impl Sealed for PerSecond {}
impl crate::unit::private::Named for PerSecond {}
impl crate::unit::UnitDimension for PerSecond {
    type Dimension = dimensions::ReciprocalTime;
}

impl LinearUnit<dimensions::ReciprocalTime> for PerSecond {
    const SYMBOL: &'static str = "s⁻¹";
    const SCALE: f64 = 1.0;
}

/// m³/(mol·s), a concentration-based mass-action coefficient unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct CubicMeterPerMoleSecond;
impl Sealed for CubicMeterPerMoleSecond {}
impl crate::unit::private::Named for CubicMeterPerMoleSecond {}
impl crate::unit::UnitDimension for CubicMeterPerMoleSecond {
    type Dimension = dimensions::SecondOrderRateCoefficient;
}
impl LinearUnit<dimensions::SecondOrderRateCoefficient> for CubicMeterPerMoleSecond {
    const SYMBOL: &'static str = "m³/(mol·s)";
    const SCALE: f64 = 1.0;
}

/// L/(mol·s), a concentration-based mass-action coefficient unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct LiterPerMoleSecond;
impl Sealed for LiterPerMoleSecond {}
impl crate::unit::private::Named for LiterPerMoleSecond {}
impl crate::unit::UnitDimension for LiterPerMoleSecond {
    type Dimension = dimensions::SecondOrderRateCoefficient;
}
impl LinearUnit<dimensions::SecondOrderRateCoefficient> for LiterPerMoleSecond {
    const SYMBOL: &'static str = "L/(mol·s)";
    const SCALE: f64 = 1.0e-3;
}

/// m⁶/(mol²·s), a concentration-based mass-action coefficient unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct SexticMeterPerSquareMoleSecond;
impl Sealed for SexticMeterPerSquareMoleSecond {}
impl crate::unit::private::Named for SexticMeterPerSquareMoleSecond {}
impl crate::unit::UnitDimension for SexticMeterPerSquareMoleSecond {
    type Dimension = dimensions::ThirdOrderRateCoefficient;
}
impl LinearUnit<dimensions::ThirdOrderRateCoefficient> for SexticMeterPerSquareMoleSecond {
    const SYMBOL: &'static str = "m⁶/(mol²·s)";
    const SCALE: f64 = 1.0;
}

/// L²/(mol²·s), a concentration-based mass-action coefficient unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareLiterPerSquareMoleSecond;
impl Sealed for SquareLiterPerSquareMoleSecond {}
impl crate::unit::private::Named for SquareLiterPerSquareMoleSecond {}
impl crate::unit::UnitDimension for SquareLiterPerSquareMoleSecond {
    type Dimension = dimensions::ThirdOrderRateCoefficient;
}
impl LinearUnit<dimensions::ThirdOrderRateCoefficient> for SquareLiterPerSquareMoleSecond {
    const SYMBOL: &'static str = "L²/(mol²·s)";
    const SCALE: f64 = 1.0e-6;
}
