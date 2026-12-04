//! Geometrical-optics values: Snell refraction, thin-lens imaging,
//! lensmaker power and the critical angle.

use aequitas::systems::si::{
    quantities::{Angle, Dimensionless, Length, OpticalPower, ReciprocalLength},
    units::{Dioptre, Meter, PerMeter, Radian},
};

#[test]
fn snell_air_to_glass_matches_closed_form() {
    // 30° incidence from air (n = 1) into glass (n = 1.5):
    // sin(θ₂) = sin(30°)/1.5 = 1/3.
    let incidence = Angle::from_unit::<Radian>(core::f64::consts::FRAC_PI_6);
    let transmitted: Angle = incidence.snell_transmit(
        Dimensionless::from_base(1.0_f64),
        Dimensionless::from_base(1.5_f64),
    );

    assert!((transmitted.into_base() - (1.0_f64 / 3.0).asin()).abs() <= 1e-15);
}

#[test]
fn snell_is_identity_for_matched_indices() {
    let incidence = Angle::from_unit::<Radian>(0.7_f64);
    let transmitted: Angle = incidence.snell_transmit(
        Dimensionless::from_base(1.33_f64),
        Dimensionless::from_base(1.33_f64),
    );

    assert!((transmitted.into_base() - 0.7).abs() <= 1e-15);
}

#[test]
fn critical_angle_matches_closed_form() {
    // Glass to air: θc = asin(1/1.5).
    let critical: Angle = Angle::critical_angle(
        Dimensionless::from_base(1.5_f64),
        Dimensionless::from_base(1.0_f64),
    );

    assert!((critical.into_base() - (1.0_f64 / 1.5).asin()).abs() <= 1e-15);
}

#[test]
fn thin_lens_image_distance_matches_closed_form() {
    // P = +5 dpt, object at 0.30 m: 1/s' = 5 - 1/0.3 = 5/3, s' = 0.60 m.
    let power = OpticalPower::from_unit::<Dioptre>(5.0_f64);
    let object = Length::from_unit::<Meter>(0.30_f64);

    let image: Length = power.image_distance(object);

    assert!((image.in_unit::<Meter>() - 0.60).abs() <= 1e-12);
}

#[test]
fn transverse_magnification_signs_inversion() {
    // s' = 0.60 m, s = 0.30 m: m = -2 (inverted, doubled).
    let magnification = OpticalPower::transverse_magnification(
        Length::from_unit::<Meter>(0.60_f64),
        Length::from_unit::<Meter>(0.30_f64),
    );

    assert!((magnification.into_base() + 2.0).abs() <= 1e-15);
}

#[test]
fn lensmaker_biconvex_matches_closed_form() {
    // n = 1.5, R₁ = +0.20 m, R₂ = -0.20 m:
    // P = 0.5 · (5 + 5) = +5 dpt.
    let first = ReciprocalLength::from_unit::<PerMeter>(5.0_f64);
    let second = ReciprocalLength::from_unit::<PerMeter>(-5.0_f64);

    let power: OpticalPower = first.lensmaker_power(second, Dimensionless::from_base(1.5_f64));

    assert!((power.in_unit::<Dioptre>() - 5.0).abs() <= 1e-12);
}

#[test]
fn lensmaker_plano_concave_is_diverging() {
    // n = 1.5, R₁ = ∞ (plano), R₂ = +0.25 m: P = 0.5 · (0 - 4) = -2 dpt.
    let first = ReciprocalLength::from_unit::<PerMeter>(0.0_f64);
    let second = ReciprocalLength::from_unit::<PerMeter>(4.0_f64);

    let power: OpticalPower = first.lensmaker_power(second, Dimensionless::from_base(1.5_f64));

    assert!((power.in_unit::<Dioptre>() + 2.0).abs() <= 1e-12);
}
