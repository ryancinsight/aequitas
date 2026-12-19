//! Units added for typed quantities that share an existing scale.
//!
//! A shared token such as the pascal keeps the scale of its original
//! dimension. New tokens below are definitions, not second copies of a scale
//! that already has a name.

use crate::{
    systems::si::dimensions,
    unit::{LinearUnit, private::Sealed},
};

use super::{
    Angstrom, Bar, Centimeter, Hertz, Inch, JoulePerCubicMeter, JoulePerKilogram, Kilometer,
    Kilopascal, Megapascal, Meter, Millimeter, MillimeterOfMercury, Nanometer, One, Pascal,
    PerSecond, Percent, PoundPerSquareInch, SquareMeterPerSecond, StandardAtmosphere,
    non_si::{HOUR_IN_SECONDS, LITER_IN_CUBIC_METERS, MINUTE_IN_SECONDS},
};

macro_rules! share_scale {
    ($unit:ty, $source:ty, $($dimension:ty),+ $(,)?) => {$(
        impl LinearUnit<$dimension> for $unit {
            const SYMBOL: &'static str = <$unit as LinearUnit<$source>>::SYMBOL;
            const SCALE: f64 = <$unit as LinearUnit<$source>>::SCALE;
        }
    )+};
}

share_scale!(
    Pascal,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    Bar,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    StandardAtmosphere,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    PoundPerSquareInch,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    MillimeterOfMercury,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    Kilopascal,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);
share_scale!(
    Megapascal,
    dimensions::Pressure,
    dimensions::AbsolutePressure,
    dimensions::PressureDifference,
);

/// Byte, exactly eight bits (IEC 80000-13).
#[derive(Clone, Copy, Debug, Default)]
pub struct Byte;
impl Sealed for Byte {}
impl crate::unit::private::Named for Byte {}
impl crate::unit::UnitDimension for Byte {
    type Dimension = dimensions::Information;
}

impl LinearUnit<dimensions::Information> for Byte {
    const SYMBOL: &'static str = "B";
    const SCALE: f64 = 8.0;
}

/// One sample per second.
#[derive(Clone, Copy, Debug, Default)]
pub struct SamplePerSecond;
impl Sealed for SamplePerSecond {}
impl crate::unit::private::Named for SamplePerSecond {}
impl crate::unit::UnitDimension for SamplePerSecond {
    type Dimension = dimensions::SampleRate;
}

impl LinearUnit<dimensions::SampleRate> for SamplePerSecond {
    const SYMBOL: &'static str = "Sa/s";
    const SCALE: f64 = 1.0;
}

/// Square metre per cubic second, the coherent unit of a turbulent dissipation rate.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareMeterPerSecondCubed;
impl Sealed for SquareMeterPerSecondCubed {}
impl crate::unit::private::Named for SquareMeterPerSecondCubed {}
impl crate::unit::UnitDimension for SquareMeterPerSecondCubed {
    type Dimension = dimensions::TurbulentDissipationRate;
}

impl LinearUnit<dimensions::TurbulentDissipationRate> for SquareMeterPerSecondCubed {
    const SYMBOL: &'static str = "m²/s³";
    const SCALE: f64 = 1.0;
}

/// Square metre per mole, the coherent molar attenuation unit.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareMeterPerMole;
impl Sealed for SquareMeterPerMole {}
impl crate::unit::private::Named for SquareMeterPerMole {}
impl crate::unit::UnitDimension for SquareMeterPerMole {
    type Dimension = dimensions::NapierianMolarAttenuation;
}

impl LinearUnit<dimensions::NapierianMolarAttenuation> for SquareMeterPerMole {
    const SYMBOL: &'static str = "m²/mol";
    const SCALE: f64 = 1.0;
}

impl LinearUnit<dimensions::DecadicMolarAttenuation> for SquareMeterPerMole {
    const SYMBOL: &'static str = "m²/mol";
    const SCALE: f64 = 1.0;
}

/// Litre per mole per centimetre, equal to 0.1 m²/mol.
///
/// `1 L·mol⁻¹·cm⁻¹ = (10⁻³ m³) / (10⁻² m) / mol`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LiterPerMoleCentimeter;
impl Sealed for LiterPerMoleCentimeter {}
impl crate::unit::private::Named for LiterPerMoleCentimeter {}
impl crate::unit::UnitDimension for LiterPerMoleCentimeter {
    type Dimension = dimensions::DecadicMolarAttenuation;
}

impl LinearUnit<dimensions::DecadicMolarAttenuation> for LiterPerMoleCentimeter {
    const SYMBOL: &'static str = "L/(mol·cm)";
    const SCALE: f64 = LITER_IN_CUBIC_METERS / 1.0e-2;
}

impl LinearUnit<dimensions::NapierianMolarAttenuation> for LiterPerMoleCentimeter {
    const SYMBOL: &'static str = "L/(mol·cm)";
    const SCALE: f64 = LITER_IN_CUBIC_METERS / 1.0e-2;
}

/// Microgram per kilogram per minute.
///
/// `1 µg = 10⁻⁹ kg` and `1 min = 60 s`, so the coherent scale is `10⁻⁹/60` s⁻¹.
#[derive(Clone, Copy, Debug, Default)]
pub struct MicrogramPerKilogramMinute;
impl Sealed for MicrogramPerKilogramMinute {}
impl crate::unit::private::Named for MicrogramPerKilogramMinute {}
impl crate::unit::UnitDimension for MicrogramPerKilogramMinute {
    type Dimension = dimensions::BodyMassSpecificDoseRate;
}

impl LinearUnit<dimensions::BodyMassSpecificDoseRate> for MicrogramPerKilogramMinute {
    const SYMBOL: &'static str = "µg/(kg·min)";
    const SCALE: f64 = 1.0e-9 / MINUTE_IN_SECONDS;
}

/// Milligram per kilogram per hour.
///
/// `1 mg = 10⁻⁶ kg` and `1 h = 3600 s`, so the coherent scale is `10⁻⁶/3600` s⁻¹.
#[derive(Clone, Copy, Debug, Default)]
pub struct MilligramPerKilogramHour;
impl Sealed for MilligramPerKilogramHour {}
impl crate::unit::private::Named for MilligramPerKilogramHour {}
impl crate::unit::UnitDimension for MilligramPerKilogramHour {
    type Dimension = dimensions::BodyMassSpecificDoseRate;
}

impl LinearUnit<dimensions::BodyMassSpecificDoseRate> for MilligramPerKilogramHour {
    const SYMBOL: &'static str = "mg/(kg·h)";
    const SCALE: f64 = 1.0e-6 / HOUR_IN_SECONDS;
}

share_scale!(
    Meter,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Millimeter,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Centimeter,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Kilometer,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Nanometer,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Inch,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);
share_scale!(
    Angstrom,
    dimensions::Length,
    dimensions::Position,
    dimensions::GridSpacing
);

share_scale!(
    PerSecond,
    dimensions::ReciprocalTime,
    dimensions::ShearRate,
    dimensions::SampleRate,
    dimensions::BodyMassSpecificDoseRate,
);
share_scale!(Hertz, dimensions::Frequency, dimensions::SampleRate);
share_scale!(
    SquareMeterPerSecond,
    dimensions::ThermalDiffusivity,
    dimensions::KinematicViscosity,
);
share_scale!(
    JoulePerKilogram,
    dimensions::SpecificEnergy,
    dimensions::TurbulentKineticEnergy,
    dimensions::KinematicPressure,
);
share_scale!(
    JoulePerCubicMeter,
    dimensions::EnergyPerVolume,
    dimensions::EnergyDensity,
);
share_scale!(
    Percent,
    dimensions::Dimensionless,
    dimensions::VolumeFraction
);
share_scale!(
    One,
    dimensions::Dimensionless,
    dimensions::VolumeFraction,
    dimensions::IndexPosition,
    dimensions::IndexOffset,
);

linear_units! {
    /// Reciprocal kilogram, the coherent SI unit of reciprocal mass.
    PerKilogram, ReciprocalMass, "1/kg", 1.0;
    /// Reciprocal gram, equal to `1000 / kg`.
    PerGram, ReciprocalMass, "1/g", 1.0e3;
    /// Second per square metre, the coherent SI unit of time per area.
    SecondPerSquareMeter, TimePerArea, "s/m²", 1.0;
    /// Second per square millimetre, equal to `10⁶ s/m²`.
    SecondPerSquareMillimeter, TimePerArea, "s/mm²", 1.0e6;
    /// Square millimetre per second, equal to `10⁻⁶ m²/s`.
    SquareMillimeterPerSecond, AreaPerTime, "mm²/s", 1.0e-6;
    /// Watt per square centimetre, equal to `10⁴ W/m²`.
    WattPerSquareCentimeter, Intensity, "W/cm²", 1.0e4;
    /// Metre to the fourth power, the coherent SI unit of second moment of area.
    MeterToFourth, SecondMomentOfArea, "m⁴", 1.0;
    /// Newton square metre, the coherent SI unit of beam flexural rigidity `EI`.
    NewtonSquareMeter, BeamFlexuralRigidity, "N·m²", 1.0;
}

share_scale!(
    SquareMillimeterPerSecond,
    dimensions::AreaPerTime,
    dimensions::MassDiffusivity,
    dimensions::KinematicViscosity,
);
