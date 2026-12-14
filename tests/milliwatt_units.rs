//! Named milliwatt units agree with coherent SI and composed units.
//!
//! Added for the kwavers IEC thermal-index conversion (aequitas#244,
//! kwavers#1674): the IEC TIS/TIB formulas are expressed natively in mW
//! and mW/cm², so those scales need named units before the API can be
//! typed.

use aequitas::{
    systems::si::{
        quantities::{Intensity, Power},
        units::{
            Milliwatt, MilliwattPerSquareCentimeter, SquareCentimeter, Watt, WattPerSquareMeter,
        },
    },
    unit::{Prefixed, Quotient, prefixes::Milli},
};

type ComposedMilliwatt = Prefixed<Milli, Watt>;
type ComposedMilliwattPerSquareCentimeter = Quotient<Prefixed<Milli, Watt>, SquareCentimeter>;

#[test]
fn milliwatt_matches_coherent_f64() {
    // 1 mW = 1e-3 W. 4.4 mW is the IEC TIB power divisor, pinned exactly.
    for (value, expected) in [(1.0_f64, 1.0e-3), (4.4, 4.4e-3), (250.0, 0.25)] {
        let named = Power::from_unit::<Milliwatt>(value);
        let composed = Power::from_unit::<ComposedMilliwatt>(value);
        let coherent = Power::from_unit::<Watt>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!((named.in_unit::<Milliwatt>() - value).abs() <= 4.0 * f64::EPSILON * value);
    }
}

#[test]
fn milliwatt_per_square_centimeter_matches_coherent_f64() {
    // 1 mW/cm² = 1e-3 W / 1e-4 m² = 10 W/m²: the milli- numerator and the
    // square-centimetre denominator combine to a factor of ten, not 1e-3.
    // 50 mW/cm² is a generic intensity fixture, not the TIB divisor.
    for (value, expected) in [(1.0_f64, 10.0), (50.0, 500.0), (0.62, 6.2)] {
        let named = Intensity::from_unit::<MilliwattPerSquareCentimeter>(value);
        let composed = Intensity::from_unit::<ComposedMilliwattPerSquareCentimeter>(value);
        let coherent = Intensity::from_unit::<WattPerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!(
            (named.in_unit::<MilliwattPerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn power_product_scales_and_dimensions() {
    use aequitas::systems::si::{
        quantities::{Frequency, Length, PowerFrequency, PowerPerLength},
        units::{
            Centimeter, Hertz, Megahertz, Meter, MilliwattMegahertz, MilliwattPerCentimeter,
            WattHertz, WattPerMeter,
        },
    };
    let tib: PowerPerLength = PowerPerLength::from_unit::<MilliwattPerCentimeter>(50.0);
    let tic: PowerPerLength = PowerPerLength::from_unit::<MilliwattPerCentimeter>(40.0);
    let tis: PowerFrequency = PowerFrequency::from_unit::<MilliwattMegahertz>(210.0);
    let composed_length: PowerPerLength =
        Power::from_unit::<Milliwatt>(50.0) / Length::from_unit::<Centimeter>(1.0);
    let composed_frequency: PowerFrequency =
        Power::from_unit::<Milliwatt>(210.0) * Frequency::from_unit::<Megahertz>(1.0);
    assert!((tib.in_unit::<WattPerMeter>() - 5.0).abs() < 1e-14);
    assert!((tic.in_unit::<WattPerMeter>() - 4.0).abs() < 1e-14);
    assert!((tis.in_unit::<WattHertz>() - 210_000.0).abs() < 1e-9);
    assert!((tib.into_base() - composed_length.into_base()).abs() < 1e-14);
    assert!((tis.into_base() - composed_frequency.into_base()).abs() < 1e-9);
    assert!((tib.in_unit::<MilliwattPerCentimeter>() - 50.0).abs() < 1e-13);
    let coherent: PowerPerLength = Power::from_unit::<Watt>(5.0) / Length::from_unit::<Meter>(1.0);
    let coherent_tis: PowerFrequency =
        Power::from_unit::<Watt>(0.21) * Frequency::from_unit::<Hertz>(1_000_000.0);
    assert!((tib.into_base() - coherent.into_base()).abs() < 1e-14);
    assert!((tis.into_base() - coherent_tis.into_base()).abs() < 1e-9);
}
