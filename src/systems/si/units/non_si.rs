//! Linear non-SI units including those from the SI Brochure.
//!
//! Decimal coefficients are exact definitions apart from the CODATA dalton
//! estimate. Conversions use binary64 metadata and the selected scalar's
//! native operations. The dalton also retains its decimal estimate for
//! single-rounding prefix composition.

use super::Degree;
use crate::unit::DecimalScale;

pub(super) const MINUTE_IN_SECONDS: f64 = 60.0;
pub(super) const HOUR_IN_SECONDS: f64 = 60.0 * MINUTE_IN_SECONDS;
pub(super) const NAUTICAL_MILE_IN_METERS: f64 = 1852.0;
pub(super) const LITER_IN_CUBIC_METERS: f64 = 1.0e-3;

// The pinned CODATA 2022 central estimate, not an exact physical constant.
pub(super) const DALTON_DECIMAL: DecimalScale = DecimalScale::new(166_053_906_892, -38);

linear_units! {
    /// Catalytic events per active site per second.
    TurnoversPerSecond, TurnoverRate, "turnover/s", 1.0;
    /// One event per minute per site is 1/60 event per second per site.
    TurnoversPerMinute, TurnoverRate, "turnover/min", 1.0 / MINUTE_IN_SECONDS;
    /// Minute, 60 seconds.
    Minute, Time, "min", MINUTE_IN_SECONDS;
    /// Hour, 60 minutes.
    Hour, Time, "h", HOUR_IN_SECONDS;
    /// Day as a unit of elapsed time, 24 hours.
    Day, Time, "d", 24.0 * HOUR_IN_SECONDS;
    /// Degree of arc with the SI Brochure symbol.
    DegreeOfArc, Angle, "°", Degree::SCALE;
    /// Arcminute, one sixtieth of a degree.
    Arcminute, Angle, "′", Degree::SCALE / 60.0;
    /// Arcsecond, one sixtieth of an arcminute. Use the symbol `as` with a prefix.
    Arcsecond, Angle, "″", Arcminute::SCALE / 60.0;
    /// Arcsecond with its alternative symbol `as`, used with decimal prefixes.
    ArcsecondAs, Angle, "as", Arcsecond::SCALE;
    /// Are, the area of a square decametre.
    Are, Area, "a", 1.0e2;
    /// Hectare, the area of a square hectometre.
    Hectare, Area, "ha", 1.0e4;
    /// Barn, one hundred square femtometres.
    Barn, Area, "b", 1.0e-28;
    /// Litre with uppercase symbol, the volume of a cubic decimetre.
    Liter, Volume, "L", LITER_IN_CUBIC_METERS;
    /// Litre with its alternative lowercase symbol.
    LiterLowercase, Volume, "l", LITER_IN_CUBIC_METERS;
    /// Tonne, one megagram.
    Tonne, Mass, "t", 1.0e3;
    /// Angstrom, one tenth of a nanometre.
    Angstrom, Length | Position | GridSpacing, "Å", 1.0e-10;
    /// International inch, exactly 0.0254 metres.
    Inch, Length | Position | GridSpacing, "in", 0.0254;
    /// International foot, exactly 0.3048 metres (12 inches).
    ///
    /// The foot, yard, mile, pound and ounce follow the international yard
    /// and pound agreement of 1959: 1 yd = 0.9144 m and 1 lb = 0.45359237 kg,
    /// both exact.
    Foot, Length | Position | GridSpacing, "ft", 0.3048;
    /// International yard, exactly 0.9144 metres (3 feet).
    Yard, Length | Position | GridSpacing, "yd", 0.9144;
    /// International mile, exactly 1609.344 metres (1760 yards).
    Mile, Length, "mi", 1609.344;
    /// Avoirdupois pound, exactly 0.45359237 kilograms.
    Pound, Mass, "lb", 0.453_592_37;
    /// Avoirdupois ounce, exactly one sixteenth of a pound.
    Ounce, Mass, "oz", Pound::SCALE / 16.0;
    /// Gal, one centimetre per second squared.
    Gal, Acceleration, "Gal", 1.0e-2;
    /// Dalton, one twelfth of a free neutral carbon-12 atom's mass at rest in its ground state.
    ///
    /// The 2022 CODATA estimate is 1.660 539 068 92(52) × 10⁻²⁷ kg.
    Dalton, Mass, "Da", DALTON_DECIMAL.rounded();
    /// Unified atomic mass unit, the same unit as the dalton.
    AtomicMassUnit, Mass, "u", Dalton::SCALE;
    /// International nautical mile, exactly 1852 metres. The catalogue uses `nmi`.
    NauticalMile, Length, "nmi", NAUTICAL_MILE_IN_METERS;
    /// Astronomical unit, exactly 149 597 870 700 metres.
    AstronomicalUnit, Length, "au", 149_597_870_700.0;
    /// Volt ampere, the coherent unit of apparent power and, per SI
    /// Brochure Table 8 note (n), of reactive power.
    VoltAmpere, ReactivePower | ApparentPower, "V·A", 1.0;
    /// Var, the special name of the volt ampere for reactive power.
    Var, ReactivePower, "var", VoltAmpere::SCALE;
    /// One hundredth of a dimensionless ratio.
    Percent, Dimensionless | VolumeFraction, "%", 1.0e-2;
    /// One millionth of a dimensionless ratio.
    PartsPerMillion, Dimensionless, "ppm", 1.0e-6;
    /// Bit, the information unit used in the brochure's prefix example.
    Bit, Information, "bit", 1.0;
    /// Per minute: a first-order rate of one e-fold per 60 s.
    PerMinute, FirstOrderRateConstant | DecayConstant, "min⁻¹", 1.0 / MINUTE_IN_SECONDS;
    /// Per hour: a first-order rate of one e-fold per 3600 s.
    PerHour, FirstOrderRateConstant | DecayConstant, "h⁻¹", 1.0 / HOUR_IN_SECONDS;
    /// Mil (one thousandth of an international inch, exactly `25.4 µm`).
    Mil, Length | Position | GridSpacing, "mil", 2.54e-5;
    /// Thou, alternative name for the mil (`0.001 in = 25.4 µm`).
    Thou, Length | Position | GridSpacing, "th", Mil::SCALE;
    /// Avoirdupois ounce per square international foot (PCB copper weight, ≈ `0.305152 kg/m²`).
    OuncePerSquareFoot, SurfaceDensity, "oz/ft²", Ounce::SCALE / (Foot::SCALE * Foot::SCALE);
}
