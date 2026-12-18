//! Hooke's law and `ElasticModulus` bridge identities (#269).

use aequitas::systems::si::quantities::{Dimensionless, ElasticModulus, Pressure, Stress};
use eunomia::RealField;

fn retag_with_real_field<T: RealField>(pressure: Pressure<T>) -> Pressure<T> {
    let modulus = ElasticModulus::from_pressure(pressure);
    modulus.pressure()
}

#[test]
fn pressure_bridges_work_under_real_field_without_unit_scalar() {
    let p64 = Pressure::from_base(101_325.0_f64);
    assert!((retag_with_real_field(p64).into_base() - 101_325.0).abs() <= f64::EPSILON);

    let p32 = Pressure::from_base(2.5_f32);
    assert!((retag_with_real_field(p32).into_base() - 2.5_f32).abs() <= f32::EPSILON);
}

#[test]
fn hookes_law_round_trips_for_f64_and_f32() {
    let modulus = ElasticModulus::from_base(200.0e9_f64);
    let strain = Dimensionless::from_base(1.5e-3_f64);
    let stress: Stress<f64> = modulus.stress_from_strain(strain);
    assert!((stress.into_base() - 300.0e6).abs() <= 1.0e-6);

    let recovered = stress.strain_from_modulus(modulus);
    assert!((recovered.into_base() - strain.into_base()).abs() <= 1.0e-15);

    let ratio: Dimensionless<f64> = stress / modulus;
    assert!((ratio.into_base() - strain.into_base()).abs() <= 1.0e-15);

    let modulus_f32 = ElasticModulus::from_base(70.0e9_f32);
    let strain_f32 = Dimensionless::from_base(2.0e-3_f32);
    let stress_f32: Stress<f32> = modulus_f32.stress_from_strain(strain_f32);
    assert!((stress_f32.into_base() - 140.0e6_f32).abs() <= 100.0_f32);
    assert!(
        (stress_f32.strain_from_modulus(modulus_f32).into_base() - strain_f32.into_base()).abs()
            <= 1.0e-8_f32
    );
}
