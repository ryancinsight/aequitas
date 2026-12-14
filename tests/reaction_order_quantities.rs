//! Mass-action coefficient dimensional and unit regressions.
use aequitas::systems::si::quantities::{
    MolarConcentration, ReactionRate, SecondOrderRateCoefficient, ThirdOrderRateCoefficient,
};
use aequitas::systems::si::units::{
    CubicMeterPerMoleSecond, LiterPerMoleSecond, SexticMeterPerSquareMoleSecond,
    SquareLiterPerSquareMoleSecond,
};

#[test]
fn molar_coefficients_convert_to_coherent_si() {
    let k2 = SecondOrderRateCoefficient::from_unit::<LiterPerMoleSecond>(5.5e9_f64);
    let k3 = ThirdOrderRateCoefficient::from_unit::<SquareLiterPerSquareMoleSecond>(2.1e6_f64);
    assert!((k2.in_unit::<CubicMeterPerMoleSecond>() / 5.5e6 - 1.0).abs() < 1e-14);
    assert!((k3.in_unit::<SexticMeterPerSquareMoleSecond>() / 2.1 - 1.0).abs() < 1e-14);
    let c = MolarConcentration::from_base(1e-3_f64);
    let oxygen = MolarConcentration::from_base(0.26_f64);
    let r2: ReactionRate = k2 * c * c;
    let r3: ReactionRate = k3 * c * c * oxygen;
    assert!((r2.into_base() / 5.5 - 1.0).abs() < 1e-14);
    assert!((r3.into_base() / 5.46e-7 - 1.0).abs() < 1e-14);
}
