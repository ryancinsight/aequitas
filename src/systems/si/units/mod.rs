//! Zero-sized SI and non-SI unit markers.
//!
//! [`Celsius`], [`DegreeCelsius`], [`DegreeFahrenheit`] and [`Fahrenheit`] use affine
//! conversions for absolute temperatures and linear conversions for intervals.

#[macro_use]
mod linear_catalog;

mod base;
mod brochure;
mod derived;
mod non_si;
mod prefix_bases;
mod scaled;
mod scaled_electrical;
mod temperature;

pub use base::{Ampere, Candela, Kelvin, Kilogram, Meter, Mole, Radian, Second};
pub use derived::*;
pub use temperature::{Celsius, DegreeCelsius, DegreeFahrenheit, Fahrenheit, Rankine};

pub use scaled::{
    Bar, Centimeter, Degree, ElectronVolt, FootPerSecond, Gram, GramPerCubicCentimeter,
    JoulePerMilliliter, Kilohertz, Kilometer, KilometerPerHour, Kilopascal, Knot, MegaElectronVolt,
    Megahertz, Megapascal, MicromolePerLiter, Microsecond, MilePerHour, Millimeter,
    MillimeterOfMercury, MillipascalSecond, Millisecond, Milliwatt, MilliwattPerSquareCentimeter,
    MolePerLiter, Nanometer, PerCentimeter, PoundPerSquareInch, SquareCentimeterPerGram,
    StandardAtmosphere,
};

pub use scaled_electrical::{
    MicroamperePerSquareCentimeter, Microfarad, MicrofaradPerSquareCentimeter, Millisiemens,
    MillisiemensPerSquareCentimeter, Millivolt,
};

mod physical_constants;
mod typing;
pub use physical_constants::{
    FaradPerMeter, HenryPerMeter, JouleSecond, PerMole, WattPerSquareMeterKelvinToFourth,
};

pub use brochure::{
    AmperePerMeter, AmperePerSquareMeter, CandelaPerSquareMeter, CubicMeterPerKilogram, Henry,
    Katal, KatalPerCubicMeter, KilogramPerSquareMeter, Lumen, LumenPerWatt, Lux, NewtonMeter, One,
    RadianPerSecond, RadianPerSecondSquared, Steradian, VoltPerMeter, WattPerSquareMeterSteradian,
    WattPerSteradian, Weber,
};
pub use non_si::{
    Angstrom, Arcminute, Arcsecond, ArcsecondAs, Are, AstronomicalUnit, AtomicMassUnit, Barn, Bit,
    Dalton, Day, DegreeOfArc, Gal, Hectare, Hour, Inch, Liter, LiterLowercase, Minute,
    NauticalMile, PartsPerMillion, PerHour, PerMinute, Percent, Tonne, TurnoversPerMinute,
    TurnoversPerSecond, Var, VoltAmpere,
};

mod power_products;
pub use power_products::{MilliwattMegahertz, MilliwattPerCentimeter, WattHertz, WattPerMeter};
pub use typing::{
    Byte, LiterPerMoleCentimeter, MeterToFourth, MicrogramPerKilogramMinute,
    MilligramPerKilogramHour, NewtonSquareMeter, PerGram, PerKilogram, SamplePerSecond,
    SecondPerSquareMeter, SecondPerSquareMillimeter, SquareMeterPerMole, SquareMeterPerSecondCubed,
    SquareMillimeterPerSecond, WattPerSquareCentimeter,
};
