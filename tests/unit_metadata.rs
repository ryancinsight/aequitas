//! Public API regressions for shared unit markers (Gaia #397).

use aequitas::systems::si::dimensions as d;
use aequitas::systems::si::quantities::Length;
use aequitas::systems::si::units::{
    Celsius, Centimeter, DegreeFahrenheit, Meter, Millimeter, Pascal, PerSecond, PoundPerSquareInch,
};
use aequitas::unit::{AffineUnit, LinearUnit, Prefixed, Unit, prefixes::Milli};

const MM: f64 = Millimeter::SCALE;
const CM: f64 = Centimeter::SCALE;
const CHANNEL: Length = Length::from_base(10.0 * MM);

#[test]
fn gaia_constants_work_with_both_unit_traits_in_scope() {
    assert_eq!(MM.to_bits(), 1e-3_f64.to_bits());
    assert_eq!(CM.to_bits(), 1e-2_f64.to_bits());
    assert_eq!(CHANNEL.into_base().to_bits(), CM.to_bits());
    assert_eq!(Millimeter::SYMBOL, "mm");
    assert_eq!(Centimeter::SYMBOL, "cm");
}

fn check<D, U: LinearUnit<D>>(scale: f64, symbol: &str) {
    assert_eq!(U::SCALE.to_bits(), scale.to_bits());
    assert_eq!(U::SYMBOL, symbol);
    assert_eq!(<U as Unit<D>>::SCALE.to_bits(), scale.to_bits());
}

#[test]
fn qualified_readings_keep_the_same_bits_and_spelling() {
    check::<d::Length, Millimeter>(MM, "mm");
    check::<d::Position, Millimeter>(MM, "mm");
    check::<d::GridSpacing, Millimeter>(MM, "mm");
    check::<d::Length, Centimeter>(CM, "cm");
    check::<d::Position, Centimeter>(CM, "cm");
    check::<d::GridSpacing, Centimeter>(CM, "cm");

    check::<d::Pressure, Pascal>(Pascal::SCALE, "Pa");
    check::<d::AbsolutePressure, Pascal>(1.0, Pascal::SYMBOL);
    check::<d::PressureDifference, Pascal>(1.0, "Pa");
    check::<d::Stress, Pascal>(1.0, "Pa");
    check::<d::ElasticModulus, Pascal>(1.0, "Pa");
    check::<d::ShearRate, PerSecond>(PerSecond::SCALE, "s⁻¹");
    check::<d::DecayConstant, PerSecond>(1.0, PerSecond::SYMBOL);

    // 8896443230521 / 1290320000, rounded once.
    let psi = 6_894.757_293_168_362_f64;
    assert_eq!(PoundPerSquareInch::SCALE.to_bits(), psi.to_bits());
    check::<d::PressureDifference, PoundPerSquareInch>(psi, "psi");
}

#[test]
fn prefixes_and_affine_offsets_stay_separate() {
    type Mm = Prefixed<Milli, Meter>;
    type MilliCelsius = Prefixed<Milli, Celsius>;
    type Temperature = d::ThermodynamicTemperature;

    assert_eq!(Mm::SCALE.to_bits(), MM.to_bits());
    assert_eq!(Mm::SYMBOL, Millimeter::SYMBOL);
    check::<d::GridSpacing, Mm>(MM, "mm");
    check::<d::TemperatureDifference, MilliCelsius>(MM, "m°C");
    assert_eq!(
        <MilliCelsius as AffineUnit<Temperature>>::OFFSET.to_bits(),
        273.15_f64.to_bits()
    );
    assert_eq!(
        <MilliCelsius as AffineUnit<Temperature>>::SCALE.to_bits(),
        MilliCelsius::SCALE.to_bits()
    );
    assert_eq!(DegreeFahrenheit::SCALE.to_bits(), (5.0_f64 / 9.0).to_bits());
    check::<d::TemperatureDifference, DegreeFahrenheit>(DegreeFahrenheit::SCALE, "degF");
}
