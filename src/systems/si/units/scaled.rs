use super::{Foot, Inch, Mile, Pound};
use crate::unit::{Prefixed, prefixes::Mega};

linear_units! {
    /// Degree of arc, expressed with the ASCII symbol `deg`.
    ///
    /// `SCALE` is the binary64 rounding of the defining ratio `pi / 180`: one degree is that many
    /// radians, so `to_base` multiplies by it and `in_unit::<Degree>` divides.
    /// `Angle` carries its own dimension semantics, so a degree value cannot be
    /// mistaken for a bare scalar or for radians once it is inside a `Quantity`.
    Degree, Angle, "deg", core::f64::consts::PI / 180.0;
    /// Joule per millilitre, a scaled energy-per-volume unit.
    JoulePerMilliliter, EnergyPerVolume | EnergyDensity, "J/ml", 1.0e6;
    /// Millimetre.
    Millimeter, Length | Position | GridSpacing, "mm", 1.0e-3;
    /// Nanometre.
    Nanometer, Length | Position | GridSpacing, "nm", 1.0e-9;
    /// Centimetre.
    Centimeter, Length | Position | GridSpacing, "cm", 1.0e-2;
    /// Per centimetre.
    PerCentimeter, ReciprocalLength, "cm⁻¹", 1.0e2;
    /// Kilometre.
    Kilometer, Length | Position | GridSpacing, "km", 1.0e3;
    /// Millisecond.
    Millisecond, Time, "ms", 1.0e-3;
    /// Microsecond.
    Microsecond, Time, "µs", 1.0e-6;
    /// Micromole per litre, equivalent to millimole per cubic metre.
    MicromolePerLiter, MolarConcentration, "µmol/L", 1.0e-3;
    /// Mole per litre, the conventional molar concentration unit.
    MolePerLiter, MolarConcentration, "mol/L", 1.0e3;
    /// Gram.
    Gram, Mass, "g", 1.0e-3;
    /// Square centimetre per gram.
    SquareCentimeterPerGram, AreaPerMass, "cm²/g", 1.0e-1;
    /// Kilohertz.
    Kilohertz, Frequency | SampleRate, "kHz", 1.0e3;
    /// Megahertz.
    Megahertz, Frequency | SampleRate, "MHz", 1.0e6;
    /// Kilopascal.
    Kilopascal, Pressure | Stress | ElasticModulus | AbsolutePressure | PressureDifference, "kPa",
        1.0e3;
    /// Megapascal.
    Megapascal, Pressure | Stress | ElasticModulus | AbsolutePressure | PressureDifference, "MPa",
        1.0e6;
    /// Milliwatt.
    Milliwatt, Power, "mW", 1.0e-3;
    /// Milliwatt per square centimetre.
    MilliwattPerSquareCentimeter, Intensity, "mW/cm²", 10.0;
    /// Bar: exactly 100 000 Pa by definition.
    Bar, Pressure | Stress | AbsolutePressure | PressureDifference, "bar", 1.0e5;
    /// Standard atmosphere: exactly 101 325 Pa by definition.
    StandardAtmosphere, Pressure | Stress | AbsolutePressure | PressureDifference, "atm", 101_325.0;
    /// Pound per square inch: 1 lbf is exactly 0.45359237 kg times standard
    /// gravity 9.80665 m/s² (= 4.4482216152605 N) and 1 in is exactly 0.0254 m,
    /// so 1 psi is that force over the square inch, 6894.757293168361... Pa.
    ///
    /// The scale is one quotient of whole numbers: the pound in units of
    /// 10⁻⁸ kg times gravity in 10⁻⁵ m/s², over the square inch in 10⁻⁸ m².
    /// Both products are exact in binary64, so only the quotient rounds;
    /// composing the decimal factors rounds four times and lands 1 ulp low.
    PoundPerSquareInch, Pressure | Stress | ElasticModulus | AbsolutePressure | PressureDifference, "psi",
        (Pound::SCALE * 1.0e8 * 980_665.0)
            / ((Inch::SCALE * 1.0e4) * (Inch::SCALE * 1.0e4) * 1.0e5);
    /// Conventional millimetre of mercury: the pressure of a 1 mm column of
    /// mercury with conventional density 13 595.1 kg/m³ under standard gravity
    /// 9.80665 m/s², i.e. 133.322387415 Pa exactly. This is not the
    /// [`Torr`] (101325/760 Pa); the two differ in the seventh digit.
    MillimeterOfMercury, Pressure | Stress | AbsolutePressure | PressureDifference, "mmHg",
        13_595.1 * 9.80665 / 1000.0;
    /// Torr: exactly 1/760 of a [`StandardAtmosphere`], 133.322368421... Pa.
    /// This is not the conventional [`MillimeterOfMercury`]
    /// (133.322387415 Pa), which is larger by 1.4 parts in 10⁷.
    Torr, Pressure | Stress | AbsolutePressure | PressureDifference, "Torr",
        StandardAtmosphere::SCALE / 760.0;
    /// Kilometre per hour: 1000 m per 3600 s.
    KilometerPerHour, Velocity, "km/h", 1000.0 / super::non_si::HOUR_IN_SECONDS;
    /// Mile per hour: the international mile is exactly 1609.344 m.
    MilePerHour, Velocity, "mph", Mile::SCALE / super::non_si::HOUR_IN_SECONDS;
    /// Knot: one international nautical mile (exactly 1852 m) per hour.
    Knot, Velocity, "kn", super::non_si::NAUTICAL_MILE_IN_METERS / super::non_si::HOUR_IN_SECONDS;
    /// Foot per second: the international foot is exactly 0.3048 m.
    FootPerSecond, Velocity, "ft/s", Foot::SCALE;
    /// Electronvolt.
    ElectronVolt, Energy, "eV", *crate::systems::si::constants::ELEMENTARY_CHARGE.as_base();
    /// Megaelectronvolt.
    MegaElectronVolt, Energy, "MeV", Prefixed::<Mega, ElectronVolt>::SCALE;
    /// Gram per cubic centimetre.
    GramPerCubicCentimeter, MassDensity, "g/cm³", 1.0e3;
    /// Millipascal second, a common dynamic-viscosity unit.
    MillipascalSecond, DynamicViscosity, "mPa·s", 1.0e-3;
    /// Megarayl, one million rayls (`10⁶ Pa·s/m`), standard in medical ultrasound.
    Megarayl, AcousticImpedance, "MRayl", 1.0e6;
    /// Gram per square metre (`10⁻³ kg/m²`), a common areal mass density unit.
    GramPerSquareMeter, SurfaceDensity, "g/m²", 1.0e-3;
}
