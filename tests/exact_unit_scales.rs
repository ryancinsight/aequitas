//! Unit scales equal the binary64 value nearest to their exact definition
//! (#295), and the customary units and torr that supply them (#294, #296).
//!
//! The oracle is Rust's float parser: it rounds a decimal literal to nearest and
//! shares no code with the scale arithmetic. Each literal holds the defining
//! rational (or multiple of pi) to 30 or more digits.

mod support;

use aequitas::systems::si::{
    quantities::{Length, Mass, Pressure, Stress},
    units::{
        Arcminute, Arcsecond, AtomicMassUnit, Dalton, Day, Degree, DegreeFahrenheit, ElectronVolt,
        Foot, FootPerSecond, Hour, Inch, Kilogram, KilometerPerHour, Knot, LiterPerMoleCentimeter,
        MegaElectronVolt, Meter, MicrogramPerKilogramMinute, MicrosievertPerHour, Mile,
        MilePerHour, MilligramPerKilogramHour, MillimeterOfMercury, MilliwattMegahertz,
        MilliwattPerCentimeter, Ounce, PerHour, PerMinute, Pound, PoundPerSquareInch,
        StandardAtmosphere, Torr, TurnoversPerMinute, Yard,
    },
};

use tracing::info_span;

fn nearest(decimal: &str) -> f64 {
    decimal
        .parse()
        .expect("invariant: the literal is a valid float")
}

/// Each named unit with a composed or customary scale, and its exact definition.
const DEFINITIONS: &[(&str, f64, &str)] = &[
    ("ElectronVolt", ElectronVolt::SCALE, "1.602176634e-19"),
    (
        "MegaElectronVolt",
        MegaElectronVolt::SCALE,
        "1.602176634e-13",
    ),
    // The pinned CODATA estimate, not an exact physical constant.
    ("Dalton", Dalton::SCALE, "1.66053906892e-27"),
    ("AtomicMassUnit", AtomicMassUnit::SCALE, "1.66053906892e-27"),
    (
        "Degree",
        Degree::SCALE,
        "0.01745329251994329576923690768488612713443",
    ),
    (
        "Arcminute",
        Arcminute::SCALE,
        "0.0002908882086657215961539484614147687855738",
    ),
    (
        "Arcsecond",
        Arcsecond::SCALE,
        "0.000004848136811095359935899141023579479759564",
    ),
    // 5 / 9
    (
        "DegreeFahrenheit",
        DegreeFahrenheit::SCALE,
        "0.5555555555555555555555555555555555555556",
    ),
    (
        "MilliwattPerCentimeter",
        MilliwattPerCentimeter::SCALE,
        "0.1",
    ),
    ("MilliwattMegahertz", MilliwattMegahertz::SCALE, "1000"),
    ("Hour", Hour::SCALE, "3600"),
    ("Day", Day::SCALE, "86400"),
    // 8896443230521 / 1290320000
    (
        "PoundPerSquareInch",
        PoundPerSquareInch::SCALE,
        "6894.757293168361336722673445346890693781",
    ),
    (
        "MillimeterOfMercury",
        MillimeterOfMercury::SCALE,
        "133.322387415",
    ),
    // 101325 / 760
    (
        "Torr",
        Torr::SCALE,
        "133.3223684210526315789473684210526315789",
    ),
    (
        "KilometerPerHour",
        KilometerPerHour::SCALE,
        "0.2777777777777777777777777777777777777778",
    ),
    ("MilePerHour", MilePerHour::SCALE, "0.44704"),
    (
        "Knot",
        Knot::SCALE,
        "0.5144444444444444444444444444444444444444",
    ),
    ("FootPerSecond", FootPerSecond::SCALE, "0.3048"),
    (
        "PerMinute",
        PerMinute::SCALE,
        "0.01666666666666666666666666666666666666667",
    ),
    (
        "PerHour",
        PerHour::SCALE,
        "0.0002777777777777777777777777777777777777778",
    ),
    (
        "TurnoversPerMinute",
        TurnoversPerMinute::SCALE,
        "0.01666666666666666666666666666666666666667",
    ),
    (
        "MicrosievertPerHour",
        MicrosievertPerHour::SCALE,
        "2.777777777777777777777777777777777777778e-10",
    ),
    (
        "MilligramPerKilogramHour",
        MilligramPerKilogramHour::SCALE,
        "2.777777777777777777777777777777777777778e-10",
    ),
    (
        "MicrogramPerKilogramMinute",
        MicrogramPerKilogramMinute::SCALE,
        "1.666666666666666666666666666666666666667e-11",
    ),
    (
        "LiterPerMoleCentimeter",
        LiterPerMoleCentimeter::SCALE,
        "0.1",
    ),
    ("Inch", Inch::SCALE, "0.0254"),
    ("Foot", Foot::SCALE, "0.3048"),
    ("Yard", Yard::SCALE, "0.9144"),
    ("Mile", Mile::SCALE, "1609.344"),
    ("Pound", Pound::SCALE, "0.45359237"),
    ("Ounce", Ounce::SCALE, "0.028349523125"),
];

#[test]
fn composed_scales_of_named_units_are_correctly_rounded() {
    let _trace = support::trace_phases();
    let definitions = info_span!("arrange").in_scope(|| DEFINITIONS);
    let expected = info_span!("act").in_scope(|| {
        definitions
            .iter()
            .map(|(_, _, exact)| nearest(exact).to_bits())
            .collect::<Vec<_>>()
    });
    info_span!("assert").in_scope(|| {
        for (&(unit, scale, exact), bits) in definitions.iter().zip(expected) {
            assert_eq!(
                scale.to_bits(),
                bits,
                "{unit}: {scale:e} is not the binary64 value nearest to {exact}"
            );
        }
    });
}

#[test]
fn customary_lengths_and_masses_convert_by_their_definitions() {
    let length = |meters: f64| Length::from_unit::<Meter>(meters);
    assert_eq!(Length::from_unit::<Inch>(1.0_f64), length(0.0254));
    assert_eq!(Length::from_unit::<Foot>(1.0_f64), length(0.3048));
    assert_eq!(Length::from_unit::<Yard>(1.0_f64), length(0.9144));
    assert_eq!(Length::from_unit::<Mile>(1.0_f64), length(1609.344));
    assert_eq!(
        Mass::from_unit::<Pound>(1.0_f64),
        Mass::from_unit::<Kilogram>(0.453_592_37)
    );
    assert_eq!(
        Mass::from_unit::<Ounce>(16.0_f64),
        Mass::from_unit::<Pound>(1.0)
    );
    for (symbol, want) in [
        (Foot::SYMBOL, "ft"),
        (Yard::SYMBOL, "yd"),
        (Mile::SYMBOL, "mi"),
        (Pound::SYMBOL, "lb"),
        (Ounce::SYMBOL, "oz"),
        (Torr::SYMBOL, "Torr"),
    ] {
        assert_eq!(symbol, want);
    }
}

#[test]
fn torr_is_one_760th_of_an_atmosphere_and_not_the_conventional_mmhg() {
    let atmosphere = Pressure::from_unit::<StandardAtmosphere>(1.0_f64);
    assert_eq!(Pressure::from_unit::<Torr>(760.0_f64), atmosphere);
    assert_eq!(
        Stress::from_unit::<Torr>(760.0_f64),
        Stress::from_unit::<StandardAtmosphere>(1.0)
    );
    // (133.322387415 - 101325/760) / (101325/760) = 1.4246e-7: the seventh digit.
    let gap = MillimeterOfMercury::SCALE / Torr::SCALE - 1.0;
    assert!((1.42e-7..1.43e-7).contains(&gap), "gap {gap:e}");
}
