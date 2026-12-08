//! Named optical fluence unit agrees with composed SI units.

use aequitas::{
    systems::si::{
        quantities::EnergyPerArea,
        units::{Joule, JoulePerSquareMeter, MillijoulePerSquareCentimeter, SquareCentimeter},
    },
    unit::{Prefixed, Quotient, prefixes::Milli},
};

type ComposedFluence = Quotient<Prefixed<Milli, Joule>, SquareCentimeter>;

#[test]
fn named_fluence_matches_si_and_composition_f64() {
    for (value, expected) in [(1.0_f64, 10.0), (20.0, 200.0), (0.62, 6.2)] {
        let named = EnergyPerArea::from_unit::<MillijoulePerSquareCentimeter>(value);
        let composed = EnergyPerArea::from_unit::<ComposedFluence>(value);
        let coherent = EnergyPerArea::from_unit::<JoulePerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!(
            (named.in_unit::<MillijoulePerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn named_fluence_matches_si_and_composition_f32() {
    for (value, expected) in [(1.0_f32, 10.0), (20.0, 200.0), (0.62, 6.2)] {
        let named = EnergyPerArea::from_unit::<MillijoulePerSquareCentimeter>(value);
        let composed = EnergyPerArea::from_unit::<ComposedFluence>(value);
        let tolerance = 4.0 * f32::EPSILON * expected;
        assert!((named.into_base() - expected).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!(
            (named.in_unit::<MillijoulePerSquareCentimeter>() - value).abs()
                <= 4.0 * f32::EPSILON * value
        );
    }
}
