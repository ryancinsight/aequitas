use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

/// Degree of arc, expressed with the ASCII symbol `deg`.
///
/// `SCALE` is the binary64 rounding of the defining ratio `pi / 180`: one degree is that many
/// radians, so `to_base` multiplies by it and `in_unit::<Degree>` divides.
/// `Angle` carries its own dimension semantics, so a degree value cannot be
/// mistaken for a bare scalar or for radians once it is inside a `Quantity`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Degree;
impl Sealed for Degree {}
impl crate::unit::private::Named for Degree {}
impl crate::unit::UnitDimension for Degree {
    type Dimension = dimensions::Angle;
}

impl LinearUnit<dimensions::Angle> for Degree {
    const SYMBOL: &'static str = "deg";
    const SCALE: f64 = core::f64::consts::PI / 180.0;
}

/// Joule per millilitre, a scaled energy-per-volume unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct JoulePerMilliliter;
impl Sealed for JoulePerMilliliter {}
impl crate::unit::private::Named for JoulePerMilliliter {}
impl crate::unit::UnitDimension for JoulePerMilliliter {
    type Dimension = dimensions::EnergyPerVolume;
}

impl LinearUnit<dimensions::EnergyPerVolume> for JoulePerMilliliter {
    const SYMBOL: &'static str = "J/ml";
    const SCALE: f64 = 1.0e6;
}

/// Millimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct Millimeter;
impl Sealed for Millimeter {}
impl crate::unit::private::Named for Millimeter {}
impl crate::unit::UnitDimension for Millimeter {
    type Dimension = dimensions::Length;
}

impl LinearUnit<dimensions::Length> for Millimeter {
    const SYMBOL: &'static str = "mm";
    const SCALE: f64 = 1.0e-3;
}

/// Nanometre.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nanometer;
impl Sealed for Nanometer {}
impl crate::unit::private::Named for Nanometer {}
impl crate::unit::UnitDimension for Nanometer {
    type Dimension = dimensions::Length;
}

impl LinearUnit<dimensions::Length> for Nanometer {
    const SYMBOL: &'static str = "nm";
    const SCALE: f64 = 1.0e-9;
}

/// Centimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct Centimeter;
impl Sealed for Centimeter {}
impl crate::unit::private::Named for Centimeter {}
impl crate::unit::UnitDimension for Centimeter {
    type Dimension = dimensions::Length;
}

impl LinearUnit<dimensions::Length> for Centimeter {
    const SYMBOL: &'static str = "cm";
    const SCALE: f64 = 1.0e-2;
}

/// Per centimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct PerCentimeter;
impl Sealed for PerCentimeter {}
impl crate::unit::private::Named for PerCentimeter {}
impl crate::unit::UnitDimension for PerCentimeter {
    type Dimension = dimensions::ReciprocalLength;
}

impl LinearUnit<dimensions::ReciprocalLength> for PerCentimeter {
    const SYMBOL: &'static str = "cm⁻¹";
    const SCALE: f64 = 1.0e2;
}

/// Kilometre.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kilometer;
impl Sealed for Kilometer {}
impl crate::unit::private::Named for Kilometer {}
impl crate::unit::UnitDimension for Kilometer {
    type Dimension = dimensions::Length;
}

impl LinearUnit<dimensions::Length> for Kilometer {
    const SYMBOL: &'static str = "km";
    const SCALE: f64 = 1.0e3;
}

/// Millisecond.
#[derive(Clone, Copy, Debug, Default)]
pub struct Millisecond;
impl Sealed for Millisecond {}
impl crate::unit::private::Named for Millisecond {}
impl crate::unit::UnitDimension for Millisecond {
    type Dimension = dimensions::Time;
}

impl LinearUnit<dimensions::Time> for Millisecond {
    const SYMBOL: &'static str = "ms";
    const SCALE: f64 = 1.0e-3;
}

/// Microsecond.
#[derive(Clone, Copy, Debug, Default)]
pub struct Microsecond;
impl Sealed for Microsecond {}
impl crate::unit::private::Named for Microsecond {}
impl crate::unit::UnitDimension for Microsecond {
    type Dimension = dimensions::Time;
}

impl LinearUnit<dimensions::Time> for Microsecond {
    const SYMBOL: &'static str = "µs";
    const SCALE: f64 = 1.0e-6;
}

/// Micromole per litre, equivalent to millimole per cubic metre.
#[derive(Clone, Copy, Debug, Default)]
pub struct MicromolePerLiter;
impl Sealed for MicromolePerLiter {}
impl crate::unit::private::Named for MicromolePerLiter {}
impl crate::unit::UnitDimension for MicromolePerLiter {
    type Dimension = dimensions::MolarConcentration;
}

impl LinearUnit<dimensions::MolarConcentration> for MicromolePerLiter {
    const SYMBOL: &'static str = "µmol/L";
    const SCALE: f64 = 1.0e-3;
}

/// Mole per litre, the conventional molar concentration unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct MolePerLiter;
impl Sealed for MolePerLiter {}
impl crate::unit::private::Named for MolePerLiter {}
impl crate::unit::UnitDimension for MolePerLiter {
    type Dimension = dimensions::MolarConcentration;
}

impl LinearUnit<dimensions::MolarConcentration> for MolePerLiter {
    const SYMBOL: &'static str = "mol/L";
    const SCALE: f64 = 1.0e3;
}

/// Gram.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gram;
impl Sealed for Gram {}
impl crate::unit::private::Named for Gram {}
impl crate::unit::UnitDimension for Gram {
    type Dimension = dimensions::Mass;
}

impl LinearUnit<dimensions::Mass> for Gram {
    const SYMBOL: &'static str = "g";
    const SCALE: f64 = 1.0e-3;
}

/// Square centimetre per gram.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareCentimeterPerGram;
impl Sealed for SquareCentimeterPerGram {}
impl crate::unit::private::Named for SquareCentimeterPerGram {}
impl crate::unit::UnitDimension for SquareCentimeterPerGram {
    type Dimension = dimensions::AreaPerMass;
}

impl LinearUnit<dimensions::AreaPerMass> for SquareCentimeterPerGram {
    const SYMBOL: &'static str = "cm²/g";
    const SCALE: f64 = 1.0e-1;
}

/// Kilohertz.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kilohertz;
impl Sealed for Kilohertz {}
impl crate::unit::private::Named for Kilohertz {}
impl crate::unit::UnitDimension for Kilohertz {
    type Dimension = dimensions::Frequency;
}

impl LinearUnit<dimensions::Frequency> for Kilohertz {
    const SYMBOL: &'static str = "kHz";
    const SCALE: f64 = 1.0e3;
}

/// Megahertz.
#[derive(Clone, Copy, Debug, Default)]
pub struct Megahertz;
impl Sealed for Megahertz {}
impl crate::unit::private::Named for Megahertz {}
impl crate::unit::UnitDimension for Megahertz {
    type Dimension = dimensions::Frequency;
}

impl LinearUnit<dimensions::Frequency> for Megahertz {
    const SYMBOL: &'static str = "MHz";
    const SCALE: f64 = 1.0e6;
}

/// Kilopascal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kilopascal;
impl Sealed for Kilopascal {}
impl crate::unit::private::Named for Kilopascal {}
impl crate::unit::UnitDimension for Kilopascal {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for Kilopascal {
    const SYMBOL: &'static str = "kPa";
    const SCALE: f64 = 1.0e3;
}

impl LinearUnit<dimensions::Stress> for Kilopascal {
    const SYMBOL: &'static str = "kPa";
    const SCALE: f64 = 1.0e3;
}

/// Megapascal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Megapascal;
impl Sealed for Megapascal {}
impl crate::unit::private::Named for Megapascal {}
impl crate::unit::UnitDimension for Megapascal {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for Megapascal {
    const SYMBOL: &'static str = "MPa";
    const SCALE: f64 = 1.0e6;
}

impl LinearUnit<dimensions::Stress> for Megapascal {
    const SYMBOL: &'static str = "MPa";
    const SCALE: f64 = 1.0e6;
}

/// Bar: exactly 100 000 Pa by definition.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bar;
impl Sealed for Bar {}
impl crate::unit::private::Named for Bar {}
impl crate::unit::UnitDimension for Bar {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for Bar {
    const SYMBOL: &'static str = "bar";
    const SCALE: f64 = 1.0e5;
}

impl LinearUnit<dimensions::Stress> for Bar {
    const SYMBOL: &'static str = "bar";
    const SCALE: f64 = 1.0e5;
}

/// Standard atmosphere: exactly 101 325 Pa by definition.
#[derive(Clone, Copy, Debug, Default)]
pub struct StandardAtmosphere;
impl Sealed for StandardAtmosphere {}
impl crate::unit::private::Named for StandardAtmosphere {}
impl crate::unit::UnitDimension for StandardAtmosphere {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for StandardAtmosphere {
    const SYMBOL: &'static str = "atm";
    const SCALE: f64 = 101_325.0;
}

impl LinearUnit<dimensions::Stress> for StandardAtmosphere {
    const SYMBOL: &'static str = "atm";
    const SCALE: f64 = 101_325.0;
}

/// Pound per square inch: 1 lbf is exactly 0.45359237 kg times standard
/// gravity 9.80665 m/s² (= 4.4482216152605 N) and 1 in is exactly 0.0254 m,
/// so 1 psi is that force over the square inch (= 6894.757293168... Pa).
#[derive(Clone, Copy, Debug, Default)]
pub struct PoundPerSquareInch;
impl Sealed for PoundPerSquareInch {}
impl crate::unit::private::Named for PoundPerSquareInch {}
impl crate::unit::UnitDimension for PoundPerSquareInch {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for PoundPerSquareInch {
    const SYMBOL: &'static str = "psi";
    const SCALE: f64 = (0.453_592_37 * 9.806_65) / (0.025_4 * 0.025_4);
}

impl LinearUnit<dimensions::Stress> for PoundPerSquareInch {
    const SYMBOL: &'static str = "psi";
    const SCALE: f64 = (0.453_592_37 * 9.806_65) / (0.025_4 * 0.025_4);
}

/// Conventional millimetre of mercury: the pressure of a 1 mm column of
/// mercury with conventional density 13 595.1 kg/m³ under standard gravity
/// 9.80665 m/s², i.e. 133.322387415 Pa exactly. This is not the torr
/// (1 Torr = 101325/760 Pa); the two differ in the seventh digit.
#[derive(Clone, Copy, Debug, Default)]
pub struct MillimeterOfMercury;
impl Sealed for MillimeterOfMercury {}
impl crate::unit::private::Named for MillimeterOfMercury {}
impl crate::unit::UnitDimension for MillimeterOfMercury {
    type Dimension = dimensions::Pressure;
}

impl LinearUnit<dimensions::Pressure> for MillimeterOfMercury {
    const SYMBOL: &'static str = "mmHg";
    const SCALE: f64 = 13_595.1 * 9.80665 / 1000.0;
}

impl LinearUnit<dimensions::Stress> for MillimeterOfMercury {
    const SYMBOL: &'static str = "mmHg";
    const SCALE: f64 = 13_595.1 * 9.80665 / 1000.0;
}

/// Kilometre per hour: 1000 m per 3600 s.
#[derive(Clone, Copy, Debug, Default)]
pub struct KilometerPerHour;
impl Sealed for KilometerPerHour {}
impl crate::unit::private::Named for KilometerPerHour {}
impl crate::unit::UnitDimension for KilometerPerHour {
    type Dimension = dimensions::Velocity;
}

impl LinearUnit<dimensions::Velocity> for KilometerPerHour {
    const SYMBOL: &'static str = "km/h";
    const SCALE: f64 = 1000.0 / super::non_si::HOUR_IN_SECONDS;
}

/// Mile per hour: the international mile is exactly 1609.344 m.
#[derive(Clone, Copy, Debug, Default)]
pub struct MilePerHour;
impl Sealed for MilePerHour {}
impl crate::unit::private::Named for MilePerHour {}
impl crate::unit::UnitDimension for MilePerHour {
    type Dimension = dimensions::Velocity;
}

impl LinearUnit<dimensions::Velocity> for MilePerHour {
    const SYMBOL: &'static str = "mph";
    const SCALE: f64 = 1609.344 / super::non_si::HOUR_IN_SECONDS;
}

/// Knot: one international nautical mile (exactly 1852 m) per hour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Knot;
impl Sealed for Knot {}
impl crate::unit::private::Named for Knot {}
impl crate::unit::UnitDimension for Knot {
    type Dimension = dimensions::Velocity;
}

impl LinearUnit<dimensions::Velocity> for Knot {
    const SYMBOL: &'static str = "kn";
    const SCALE: f64 = super::non_si::NAUTICAL_MILE_IN_METERS / super::non_si::HOUR_IN_SECONDS;
}

/// Foot per second: the international foot is exactly 0.3048 m.
#[derive(Clone, Copy, Debug, Default)]
pub struct FootPerSecond;
impl Sealed for FootPerSecond {}
impl crate::unit::private::Named for FootPerSecond {}
impl crate::unit::UnitDimension for FootPerSecond {
    type Dimension = dimensions::Velocity;
}

impl LinearUnit<dimensions::Velocity> for FootPerSecond {
    const SYMBOL: &'static str = "ft/s";
    const SCALE: f64 = 0.3048;
}

/// Electronvolt.
#[derive(Clone, Copy, Debug, Default)]
pub struct ElectronVolt;
impl Sealed for ElectronVolt {}
impl crate::unit::private::Named for ElectronVolt {}
impl crate::unit::UnitDimension for ElectronVolt {
    type Dimension = dimensions::Energy;
}

impl LinearUnit<dimensions::Energy> for ElectronVolt {
    const SYMBOL: &'static str = "eV";
    const SCALE: f64 = *crate::systems::si::constants::ELEMENTARY_CHARGE.as_base();
}

/// Megaelectronvolt.
#[derive(Clone, Copy, Debug, Default)]
pub struct MegaElectronVolt;
impl Sealed for MegaElectronVolt {}
impl crate::unit::private::Named for MegaElectronVolt {}
impl crate::unit::UnitDimension for MegaElectronVolt {
    type Dimension = dimensions::Energy;
}

impl LinearUnit<dimensions::Energy> for MegaElectronVolt {
    const SYMBOL: &'static str = "MeV";
    const SCALE: f64 = 1.602_176_634e-13;
}

/// Gram per cubic centimetre.
#[derive(Clone, Copy, Debug, Default)]
pub struct GramPerCubicCentimeter;
impl Sealed for GramPerCubicCentimeter {}
impl crate::unit::private::Named for GramPerCubicCentimeter {}
impl crate::unit::UnitDimension for GramPerCubicCentimeter {
    type Dimension = dimensions::MassDensity;
}

impl LinearUnit<dimensions::MassDensity> for GramPerCubicCentimeter {
    const SYMBOL: &'static str = "g/cm³";
    const SCALE: f64 = 1.0e3;
}

/// Millipascal second, a common dynamic-viscosity unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct MillipascalSecond;
impl Sealed for MillipascalSecond {}
impl crate::unit::private::Named for MillipascalSecond {}
impl crate::unit::UnitDimension for MillipascalSecond {
    type Dimension = dimensions::DynamicViscosity;
}

impl LinearUnit<dimensions::DynamicViscosity> for MillipascalSecond {
    const SYMBOL: &'static str = "mPa·s";
    const SCALE: f64 = 1.0e-3;
}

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
