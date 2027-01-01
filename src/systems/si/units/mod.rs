//! Zero-sized SI and non-SI unit markers.
//!
//! [`Celsius`], [`DegreeCelsius`], [`DegreeFahrenheit`] and [`Fahrenheit`] use affine
//! conversions for absolute temperatures and linear conversions for intervals.
//!
//! Named units expose their symbol and scale without a trait import. Conversion
//! still requires a unit declared for the quantity's dimension.
//!
//! ```
//! use aequitas::systems::si::units::Millimeter;
//! const MM: f64 = Millimeter::SCALE;
//! assert_eq!(MM.to_bits(), 1.0e-3_f64.to_bits());
//! assert_eq!(Millimeter::SYMBOL, "mm");
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::{quantities::Time, units::Millimeter};
//! let _ = Time::from_unit::<Millimeter>(1.0_f64);
//! ```

#[macro_use]
mod linear_catalog;

mod base;
mod brochure;
mod derived;
mod non_si;
mod prefix_bases;
pub(crate) use prefix_bases::exact_decimal_prefix;
mod scaled;
mod scaled_electrical;
mod temperature;

pub use base::{Ampere, Candela, Kelvin, Kilogram, Meter, Mole, Radian, Second};
pub use derived::*;
pub use temperature::{Celsius, DegreeCelsius, DegreeFahrenheit, Fahrenheit, Rankine};

pub use scaled::{
    Bar, Centimeter, Degree, ElectronVolt, FootPerSecond, Gram, GramPerCubicCentimeter,
    GramPerSquareMeter, JoulePerMilliliter, Kilohertz, Kilometer, KilometerPerHour, Kilopascal,
    Knot, MegaElectronVolt, Megahertz, Megapascal, Megarayl, MicromolePerLiter, Microsecond,
    MilePerHour, Millimeter, MillimeterOfMercury, MillipascalSecond, Millisecond, Milliwatt,
    MilliwattPerSquareCentimeter, MolePerLiter, Nanometer, PerCentimeter, PoundPerSquareInch,
    SquareCentimeterPerGram, StandardAtmosphere, Torr,
};

pub use scaled_electrical::{
    KilovoltPerMillimeter, MicroamperePerSquareCentimeter, Microfarad,
    MicrofaradPerSquareCentimeter, Millisiemens, MillisiemensPerSquareCentimeter, Millivolt,
    NanohenryPerMeter, PicofaradPerMeter, VoltPerMillimeter,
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
    Dalton, Day, DegreeOfArc, Foot, Gal, Hectare, Hour, Inch, Liter, LiterLowercase, Mil, Mile,
    Minute, NauticalMile, Ounce, OuncePerSquareFoot, PartsPerMillion, PerHour, PerMinute, Percent,
    Pound, Thou, Tonne, TurnoversPerMinute, TurnoversPerSecond, Var, VoltAmpere, Yard,
};

mod power_products;
pub use power_products::{MilliwattMegahertz, MilliwattPerCentimeter, WattHertz, WattPerMeter};
pub use typing::{
    Byte, LiterPerMoleCentimeter, MeterToFourth, MicrogramPerKilogramMinute,
    MilligramPerKilogramHour, NewtonSquareMeter, PerGram, PerKilogram, SamplePerSecond,
    SecondPerSquareMeter, SecondPerSquareMillimeter, SquareMeterPerMole, SquareMeterPerSecondCubed,
    SquareMillimeterPerSecond, WattPerSquareCentimeter,
};
