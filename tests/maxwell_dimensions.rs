//! Electromagnetic dimensional regression for Faraday's law.

mod support;

use aequitas::systems::si::quantities::{
    ElectricFieldStrength, Length, MagneticFluxDensity, MagneticFluxDensityRate, Time,
};

#[test]
fn faraday_rate_has_consistent_dimensions() {
    let _subscriber = support::trace_phases();
    let (electric, spacing, time) = tracing::info_span!("arrange").in_scope(|| {
        (
            ElectricFieldStrength::from_base(12.0_f64),
            Length::from_base(3.0_f64),
            Time::from_base(0.5_f64),
        )
    });
    let (rate, flux): (MagneticFluxDensityRate, MagneticFluxDensity) = tracing::info_span!("act")
        .in_scope(|| {
            let rate = electric / spacing;
            (rate, rate * time)
        });
    let _assert = tracing::info_span!("assert").entered();
    assert!((*rate.as_base() - 4.0).abs() < f64::EPSILON);
    assert!((*flux.as_base() - 2.0).abs() < f64::EPSILON);
}
