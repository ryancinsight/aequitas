//! Exact SI algebra for static and dynamically selected powers.
use aequitas::systems::si::{dimensions, quantities::Pressure};
use aequitas_runtime::{Exponent, RuntimeDimension, RuntimeQuantity};
use proptest::prelude::*;

#[test]
fn pressure_per_root_second() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let pressure = tracing::info_span!("arrange")
            .in_scope(|| RuntimeQuantity::from(Pressure::from_base([3_i32, 4])));
        let time = RuntimeDimension::of::<dimensions::Time>();
        let half = Exponent::ratio(1, 2).expect("nonzero denominator");
        let units = tracing::info_span!("act")
            .in_scope(|| pressure.dimension().quotient(&time.power(&half)));
        tracing::info_span!("assert").in_scope(|| {
            assert_eq!(units.axes()[2], Exponent::ratio(-5, 2).expect("two"));
            assert_eq!(units.product(&time.power(&half)), *pressure.dimension());
            assert_eq!(pressure.as_base(), &[3, 4]);
            assert!(Exponent::ratio(1, 0).is_none());
            assert!(Exponent::from_scalar(f32::INFINITY).is_none());
            assert!(Exponent::from_scalar(f64::NAN).is_none());
        });
    });
}

proptest! {
    #[test]
    fn adding_an_order_and_removing_it_recovers_all_axes(bits: u64) {
        let value = f64::from_bits(bits);
        prop_assume!(value.is_finite());
        let order = Exponent::from_scalar(value).expect("finite binary number");
        prop_assert_eq!(order.to_string(), eunomia::Rational::from_f64_exact(value).expect("finite").to_string());
        let time = RuntimeDimension::of::<dimensions::Time>().power(&order);
        let pressure = RuntimeDimension::of::<dimensions::Pressure>();
        let out = pressure.quotient(&time);
        prop_assert_eq!(out.product(&time), pressure.clone());
        prop_assert_eq!(out == pressure, value == 0.0);
    }
}

#[test]
fn exact_rational_and_native_endpoints() {
    use eunomia::Rational;
    for x in [
        f32::from_bits(1),
        -f32::MAX,
        0.0,
        -0.0,
        0.5,
        0.5_f32.next_up(),
    ] {
        assert_eq!(
            Exponent::from_scalar(x).expect("finite").to_string(),
            Rational::from_f32_exact(x).expect("finite").to_string()
        );
    }
    for x in [f64::from_bits(1), -f64::MAX, 0.5_f64.next_down()] {
        assert_eq!(
            Exponent::from_scalar(x).expect("finite").to_string(),
            Rational::from_f64_exact(x).expect("finite").to_string()
        );
    }
    let time = RuntimeDimension::of::<dimensions::Time>();
    let third = time.power(&Exponent::ratio(1, 3).expect("three"));
    assert_eq!(third.power(&3.into()), time);
}

#[test]
fn native_exponents_and_ergonomics() {
    use aequitas::dimension::{Bit0, Bit1, Dimension, Negative, Positive, Zero};
    type One = Bit1<Zero>;
    type Two = Bit0<One>;
    type NativeVelocity = Dimension<Positive<One>, Zero, Negative<Two>, Zero, Zero, Zero, Zero>;

    let vel = RuntimeDimension::of::<NativeVelocity>();
    assert_eq!(vel.axes()[0], Exponent::one());
    assert_eq!(vel.axes()[2], Exponent::from(-2));
    assert_eq!(vel.to_string(), "m·s^-2");
    assert_eq!(vel.recip().to_string(), "m^-1·s^2");
    assert!(RuntimeDimension::dimensionless().is_dimensionless());
    assert_eq!(RuntimeDimension::dimensionless().to_string(), "1");
    assert!(Exponent::zero().is_zero());
    assert!(Exponent::one().is_integer());
    assert!(!Exponent::ratio(1, 2).expect("two").is_integer());

    let qty = RuntimeQuantity::from_base(42_i32, RuntimeDimension::dimensionless());
    let same = RuntimeQuantity::from_base(42_i32, RuntimeDimension::dimensionless());
    assert_eq!(qty, same);
}

#[test]
fn as_deref_ref_borrows_slice_and_dimension_without_cloning() {
    use aequitas_runtime::RuntimeQuantityRef;

    let pressure = RuntimeQuantity::from(Pressure::from_base(vec![3.0_f64, 4.0]));
    let view: RuntimeQuantityRef<'_, [f64]> = pressure.as_deref_ref();
    let copied = view;

    assert!(core::ptr::eq(copied.dimension(), pressure.dimension()));
    assert!(core::ptr::eq(
        copied.as_base(),
        pressure.as_base().as_slice()
    ));
    assert_eq!(copied.to_owned_dimension(), pressure.as_deref());
    assert_eq!(copied.dimension().to_string(), "m^-1·kg·s^-2");
}
