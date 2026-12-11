//! Electromagnetic dimensional regression for Faraday's law.
use aequitas::systems::si::quantities::{
    ElectricFieldStrength, Length, MagneticFluxDensity, MagneticFluxDensityRate, Time,
};

#[test]
fn faraday_rate_has_consistent_dimensions() {
    let electric = ElectricFieldStrength::from_base(12.0_f64);
    let spacing = Length::from_base(3.0_f64);
    let rate: MagneticFluxDensityRate = electric / spacing;
    let flux: MagneticFluxDensity = rate * Time::from_base(0.5_f64);
    assert!((*rate.as_base() - 4.0).abs() < f64::EPSILON);
    assert!((*flux.as_base() - 2.0).abs() < f64::EPSILON);
}
