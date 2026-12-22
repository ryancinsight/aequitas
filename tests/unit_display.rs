//! Value-semantic checks for [`UnitDisplay`] formatting.

use aequitas::quantity::{AffineDisplay, UnitDisplay};
use aequitas::systems::si::{
    quantities::{Energy, Length, ThermodynamicTemperature, Velocity},
    units::{Celsius, DegreeCelsius, DegreeFahrenheit, Joule, Kilometer, MeterPerSecond},
};

#[test]
fn velocity_displays_value_with_unit_symbol() {
    let v = Velocity::from_base(2.5); // 2.5 m/s in canonical SI base
    let rendered = format!("{}", UnitDisplay::new(&v, MeterPerSecond));
    assert_eq!(rendered, "2.5 m/s");
}

#[test]
fn length_displays_scaled_unit() {
    let l = Length::from_base(1500.0); // 1500 m
    let rendered = format!("{}", UnitDisplay::new(&l, Kilometer));
    assert_eq!(rendered, "1.5 km");
}

#[test]
fn energy_displays_derived_unit() {
    let e = Energy::from_base(3.0); // 3 J
    let rendered = format!("{}", UnitDisplay::new(&e, Joule));
    assert_eq!(rendered, "3 J");
}

#[test]
fn unit_display_debug_matches_display() {
    let v = Velocity::from_base(1.0);
    let wrapper = UnitDisplay::new(&v, MeterPerSecond);
    assert_eq!(format!("{wrapper}"), format!("{wrapper:?}"));
}

#[test]
fn unit_display_does_not_mutate_the_quantity() {
    let v = Velocity::from_base(2.5);
    let _ = format!("{}", UnitDisplay::new(&v, MeterPerSecond));
    // The quantity still holds its canonical base value.
    assert!((*v.as_base() - 2.5_f64).abs() < f64::EPSILON);
}

#[test]
fn affine_display_formats_celsius_and_fahrenheit() {
    let body = ThermodynamicTemperature::from_base(310.15_f64);
    assert_eq!(format!("{}", AffineDisplay::new(&body, Celsius)), "37 °C");
    assert_eq!(
        format!("{}", AffineDisplay::new(&body, DegreeCelsius)),
        "37 degC"
    );
    let freezing = ThermodynamicTemperature::from_base(273.15_f64);
    let expected_f = freezing.in_affine_unit::<DegreeFahrenheit>();
    assert!((expected_f - 32.0).abs() <= 8.0 * f64::EPSILON * 32.0);
    assert_eq!(
        format!("{}", AffineDisplay::new(&freezing, DegreeFahrenheit)),
        format!("{expected_f} degF")
    );
    let body_f32 = ThermodynamicTemperature::from_base(310.15_f32);
    assert_eq!(
        format!("{}", AffineDisplay::new(&body_f32, Celsius)),
        "37 °C"
    );
    let wrapper = AffineDisplay::new(&body, Celsius);
    assert_eq!(format!("{wrapper}"), format!("{wrapper:?}"));
    assert!((*body.as_base() - 310.15_f64).abs() < f64::EPSILON);
}

#[test]
fn display_wrappers_forward_formatter_specifiers() {
    let v = Velocity::from_base(2.512_34_f64);
    assert_eq!(
        format!("{:.2}", UnitDisplay::new(&v, MeterPerSecond)),
        "2.51 m/s"
    );
    assert_eq!(
        format!("{:+.1}", UnitDisplay::new(&v, MeterPerSecond)),
        "+2.5 m/s"
    );
    let body = ThermodynamicTemperature::from_base(310.156_f64);
    assert_eq!(
        format!("{:.1}", AffineDisplay::new(&body, Celsius)),
        "37.0 °C"
    );
    assert_eq!(
        format!("{:+.2}", AffineDisplay::new(&body, Celsius)),
        "+37.01 °C"
    );
}
