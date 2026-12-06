//! Named per-area electrical units agree with coherent SI and composed units.

use aequitas::{
    systems::si::{
        quantities::{
            Capacitance, CapacitancePerArea, ConductancePerArea, ElectricConductance,
            ElectricPotential,
        },
        units::{
            Farad, FaradPerSquareCentimeter, FaradPerSquareMeter, Microfarad,
            MicrofaradPerSquareCentimeter, Millisiemens, MillisiemensPerSquareCentimeter,
            Millivolt, Siemens, SiemensPerSquareCentimeter, SiemensPerSquareMeter,
            SquareCentimeter, Volt,
        },
    },
    unit::{
        Prefixed, Quotient,
        prefixes::{Micro, Milli},
    },
};

type ComposedConductancePerArea = Quotient<Siemens, SquareCentimeter>;
type ComposedMilliConductancePerArea = Quotient<Prefixed<Milli, Siemens>, SquareCentimeter>;
type ComposedCapacitancePerArea = Quotient<Farad, SquareCentimeter>;
type ComposedMicroCapacitancePerArea = Quotient<Prefixed<Micro, Farad>, SquareCentimeter>;

#[test]
fn siemens_per_square_centimeter_matches_coherent_f64() {
    // 1 S/cm² = 1e4 S/m²: the square-centimetre denominator scales by 1e4.
    for (value, expected) in [(1.0_f64, 1.0e4), (2.5, 2.5e4), (0.62, 6.2e3)] {
        let named = ConductancePerArea::from_unit::<SiemensPerSquareCentimeter>(value);
        let composed = ConductancePerArea::from_unit::<ComposedConductancePerArea>(value);
        let coherent = ConductancePerArea::from_unit::<SiemensPerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!(
            (named.in_unit::<SiemensPerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn millisiemens_per_square_centimeter_matches_coherent_f64() {
    // 1 mS/cm² = 10 S/m²: the milli prefix (1e-3) and the square-centimetre
    // denominator (1e4) compose to a scale of exactly 10.
    for (value, expected) in [(1.0_f64, 10.0), (56.0, 560.0), (0.0205, 0.205)] {
        let named = ConductancePerArea::from_unit::<MillisiemensPerSquareCentimeter>(value);
        let composed = ConductancePerArea::from_unit::<ComposedMilliConductancePerArea>(value);
        let coherent = ConductancePerArea::from_unit::<SiemensPerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!((named.in_unit::<SiemensPerSquareMeter>() - expected).abs() <= tolerance);
        assert!(
            (named.in_unit::<MillisiemensPerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn farad_per_square_centimeter_matches_coherent_f64() {
    // 1 F/cm² = 1e4 F/m².
    for (value, expected) in [(1.0_f64, 1.0e4), (3.0, 3.0e4), (0.5, 5.0e3)] {
        let named = CapacitancePerArea::from_unit::<FaradPerSquareCentimeter>(value);
        let composed = CapacitancePerArea::from_unit::<ComposedCapacitancePerArea>(value);
        let coherent = CapacitancePerArea::from_unit::<FaradPerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!(
            (named.in_unit::<FaradPerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn microfarad_per_square_centimeter_matches_coherent_f64() {
    // 1 µF/cm² = 1e-2 F/m²: the micro prefix (1e-6) and the square-centimetre
    // denominator (1e4) compose to a scale of exactly 1e-2.
    for (value, expected) in [(1.0_f64, 1.0e-2), (2.0, 2.0e-2), (0.25, 2.5e-3)] {
        let named = CapacitancePerArea::from_unit::<MicrofaradPerSquareCentimeter>(value);
        let composed = CapacitancePerArea::from_unit::<ComposedMicroCapacitancePerArea>(value);
        let coherent = CapacitancePerArea::from_unit::<FaradPerSquareMeter>(expected);
        let tolerance = 4.0 * f64::EPSILON * expected;
        assert!((named.into_base() - coherent.into_base()).abs() <= tolerance);
        assert!((named.into_base() - composed.into_base()).abs() <= tolerance);
        assert!((named.in_unit::<FaradPerSquareMeter>() - expected).abs() <= tolerance);
        assert!(
            (named.in_unit::<MicrofaradPerSquareCentimeter>() - value).abs()
                <= 4.0 * f64::EPSILON * value
        );
    }
}

#[test]
fn scaled_electrical_units_round_trip_against_coherent_f64() {
    let potential = ElectricPotential::from_unit::<Millivolt>(-71.9_f64);
    assert!((potential.in_unit::<Volt>() - (-0.0719)).abs() <= 4.0 * f64::EPSILON * 0.0719);
    assert!((potential.in_unit::<Millivolt>() - (-71.9)).abs() <= 4.0 * f64::EPSILON * 71.9);

    let conductance = ElectricConductance::from_unit::<Millisiemens>(6.0_f64);
    assert!((conductance.in_unit::<Siemens>() - 0.006).abs() <= 4.0 * f64::EPSILON * 0.006);
    assert!((conductance.in_unit::<Millisiemens>() - 6.0).abs() <= 4.0 * f64::EPSILON * 6.0);

    let capacitance = Capacitance::from_unit::<Microfarad>(1.0_f64);
    assert!((capacitance.in_unit::<Farad>() - 1.0e-6).abs() <= 4.0 * f64::EPSILON * 1.0e-6);
    assert!((capacitance.in_unit::<Microfarad>() - 1.0).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn per_area_units_match_coherent_f32() {
    let conductance = ConductancePerArea::<f32>::from_unit::<MillisiemensPerSquareCentimeter>(56.0);
    assert!(
        (conductance.in_unit::<SiemensPerSquareMeter>() - 560.0).abs()
            <= 4.0 * f32::EPSILON * 560.0
    );

    let capacitance = CapacitancePerArea::<f32>::from_unit::<MicrofaradPerSquareCentimeter>(1.0);
    assert!(
        (capacitance.in_unit::<FaradPerSquareMeter>() - 0.01).abs() <= 4.0 * f32::EPSILON * 0.01
    );
}
