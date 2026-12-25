//! Value-semantic checks for generic linear-unit composition.

mod support;

use core::fmt::Debug;

use aequitas::{
    Quantity,
    dimension::Dimension,
    quantity::UnitDisplay,
    systems::si::{
        dimensions,
        quantities::{Area, Dimensionless, Intensity},
        units::{
            Centimeter, CubicMillimeter, DegreeCelsius, Kelvin, Meter, Nanometer, Second,
            SquareCentimeter, Watt, WattPerSquareMeter,
        },
    },
    unit::{LinearUnit, Power as UnitPower, Product, Quotient},
};
use eunomia::{Complex32, Complex64, FloatElement, UnitScalar};
use tracing::info_span;
use typenum::{N1, N2147483648, P1, P2, P20, P35, P2147483647, Z0};

fn assert_composed_intensity_matches_named<T>(value: T)
where
    T: UnitScalar + Copy + Debug + PartialEq,
{
    type Composed = Quotient<Watt, Product<Meter, Meter>>;

    let named = Intensity::<T>::from_unit::<WattPerSquareMeter>(value);
    let composed = Intensity::<T>::from_unit::<Composed>(value);

    assert_eq!(composed, named);
    assert_eq!(composed.in_unit::<WattPerSquareMeter>(), value);
}

#[test]
fn composed_intensity_matches_named_unit_for_supported_real_scalars() {
    assert_composed_intensity_matches_named(12.0_f32);
    assert_composed_intensity_matches_named(12.0_f64);
}

fn assert_centimeter_area_scale<T>(one: T, square_centimeters_per_square_meter: T)
where
    T: UnitScalar + Copy + Debug + PartialEq,
{
    type ProductArea = Product<Centimeter, Centimeter>;
    type PoweredArea = UnitPower<Centimeter, P2>;

    let named = Area::<T>::from_unit::<SquareCentimeter>(one);
    let product = Area::<T>::from_unit::<ProductArea>(one);
    let powered = Area::<T>::from_unit::<PoweredArea>(one);

    assert_eq!(product, named);
    assert_eq!(powered, named);
    assert_eq!(
        Area::<T>::from_unit::<ProductArea>(square_centimeters_per_square_meter),
        Area::<T>::from_base(one)
    );
}

#[test]
fn composed_centimeter_area_uses_the_product_scale() {
    assert_centimeter_area_scale(1.0_f32, 10_000.0_f32);
    assert_centimeter_area_scale(1.0_f64, 10_000.0_f64);
}

fn assert_scaled_denominator<T>(value: T, base_value: T)
where
    T: UnitScalar + Copy + Debug + PartialEq,
{
    type WattsPerSquareCentimeter = Quotient<Watt, UnitPower<Centimeter, P2>>;

    let composed = Intensity::<T>::from_unit::<WattsPerSquareCentimeter>(value);
    let coherent = Intensity::<T>::from_unit::<WattPerSquareMeter>(base_value);

    assert_eq!(composed, coherent);
}

#[test]
fn scaled_denominator_converts_watts_per_square_centimeter() {
    assert_scaled_denominator(12.0_f32, 120_000.0_f32);
    assert_scaled_denominator(12.0_f64, 120_000.0_f64);
}

#[test]
fn nested_quotients_and_inverse_powers_normalize_to_the_same_dimension() {
    type Grouped = Quotient<Watt, Product<Meter, Meter>>;
    type Nested = Quotient<Quotient<Watt, Meter>, Meter>;
    type InversePowers = Product<Watt, Product<UnitPower<Meter, N1>, UnitPower<Meter, N1>>>;

    let grouped = Intensity::from_unit::<Grouped>(7.5_f64);
    let nested = Intensity::from_unit::<Nested>(7.5_f64);
    let inverse_powers = Intensity::from_unit::<InversePowers>(7.5_f64);

    assert_eq!(nested, grouped);
    assert_eq!(inverse_powers, grouped);
}

#[test]
fn composed_unit_constructs_a_quantity_without_a_catalog_entry() {
    type SquareMeterSecond = Product<UnitPower<Meter, P2>, Second>;

    let quantity = Quantity::from_unit::<SquareMeterSecond>(3.25_f64);

    assert_eq!(quantity.into_base().to_bits(), 3.25_f64.to_bits());
}

#[test]
fn inferred_composed_dimension_matches_its_normalized_form() {
    type AreaTime = Dimension<P2, Z0, P1, Z0, Z0, Z0, Z0>;
    type SquareMeterSecond = Product<UnitPower<Meter, P2>, Second>;

    let inferred = Quantity::from_unit::<SquareMeterSecond>(3.25_f64);
    let normalized = Quantity::<f64, AreaTime>::from_base(3.25_f64);

    assert_eq!(inferred, normalized);
}

#[test]
fn zero_power_produces_a_dimensionless_unit() {
    type MeterToZero = UnitPower<Meter, Z0>;

    let quantity = Dimensionless::from_unit::<MeterToZero>(4.0_f64);

    assert_eq!(quantity.into_base().to_bits(), 4.0_f64.to_bits());
}

#[test]
fn composed_unit_converts_complex_values_componentwise() {
    type WattsPerSquareCentimeter = Quotient<Watt, UnitPower<Centimeter, P2>>;

    let phasor = Complex64::new(12.0, -3.0);
    let intensity = Intensity::<Complex64>::from_unit::<WattsPerSquareCentimeter>(phasor);

    assert_eq!(
        intensity.in_unit::<WattPerSquareMeter>(),
        Complex64::new(120_000.0, -30_000.0)
    );
}

/// `cm^20` scales by `1e-40`, which is subnormal in `f32`: the stored base
/// value keeps 17 significant bits, so it cannot carry `1.0` back exactly.
/// Eunomia rounds each direction once against the exact `f64` coefficient,
/// so the stored value is the nearest `f32` to `1e-40` and the recovered
/// value is within one subnormal spacing (relative to the stored value) of
/// `1.0`. Zero still round-trips exactly.
#[test]
fn small_power_scale_converts_native_single_precision_once() {
    type Tiny = UnitPower<Centimeter, P20>;

    let _trace = support::trace_phases();
    let arrange = info_span!("arrange").entered();
    let exact_scale = Quantity::from_unit::<Tiny>(1.0_f64).into_base();
    let nearest_scale = exact_scale.to_f32();
    let spacing_bound = f32::from_bits(1) / nearest_scale;
    drop(arrange);

    let act = info_span!("act").entered();
    let stored = Quantity::from_unit::<Tiny>(1.0_f32);
    let recovered = stored.in_unit::<Tiny>();
    let zero = Quantity::from_unit::<Tiny>(0.0_f32).in_unit::<Tiny>();
    let complex = Quantity::from_unit::<Tiny>(Complex32::new(1.0, 0.0));
    let complex_recovered = complex.in_unit::<Tiny>();
    let complex_zero = Quantity::from_unit::<Tiny>(Complex32::new(0.0, 0.0)).in_unit::<Tiny>();
    drop(act);

    let _assert = info_span!("assert").entered();
    // Exact rational 1/10^40, nearest binary32 subnormal (ties to even).
    assert_eq!(nearest_scale.to_bits(), 0x0001_16c2);
    assert_eq!(stored.as_base().to_bits(), nearest_scale.to_bits());
    assert!(nearest_scale.is_subnormal());
    assert!(recovered.is_finite());
    assert!((recovered - 1.0).abs() <= spacing_bound);
    assert_eq!(zero.to_bits(), 0.0_f32.to_bits());
    assert_eq!(complex.as_base().re.to_bits(), nearest_scale.to_bits());
    assert!((complex_recovered.re - 1.0).abs() <= spacing_bound);
    assert_eq!(complex_recovered.im.to_bits(), 0.0_f32.to_bits());
    assert_eq!(complex_zero.re.to_bits(), 0.0_f32.to_bits());
    assert_eq!(complex_zero.im.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn small_power_scale_round_trips_native_double_precision() {
    type Tiny = UnitPower<Nanometer, P35>;

    for value in [1.0_f64, 0.0_f64] {
        let recovered = Quantity::from_unit::<Tiny>(value).in_unit::<Tiny>();
        assert_eq!(recovered.to_bits(), value.to_bits());
    }
}

#[test]
fn signed_32_bit_power_bounds_evaluate_and_display() {
    type Minimum = UnitPower<Meter, N2147483648>;
    type Maximum = UnitPower<Meter, P2147483647>;

    let minimum = Quantity::from_unit::<Minimum>(1.0_f64);
    let maximum = Quantity::from_unit::<Maximum>(1.0_f64);

    assert_eq!(minimum.in_unit::<Minimum>().to_bits(), 1.0_f64.to_bits());
    assert_eq!(maximum.in_unit::<Maximum>().to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        format!("{}", UnitDisplay::new(&minimum, Minimum::default())),
        "1 (m^-2147483648)"
    );
    assert_eq!(
        format!("{}", UnitDisplay::new(&maximum, Maximum::default())),
        "1 (m^2147483647)"
    );
}

#[test]
fn composed_celsius_rate_is_a_kelvin_difference_rate() {
    type CelsiusPerSecond = Quotient<DegreeCelsius, Second>;
    type KelvinPerSecond = Quotient<Kelvin, Second>;

    let celsius_rate = Quantity::from_unit::<CelsiusPerSecond>(12.5_f64);
    let kelvin_rate = Quantity::from_unit::<KelvinPerSecond>(12.5_f64);

    assert_eq!(celsius_rate, kelvin_rate);
    assert_eq!(
        celsius_rate.in_unit::<KelvinPerSecond>().to_bits(),
        12.5_f64.to_bits()
    );
}

#[test]
fn composed_unit_display_renders_the_expression() {
    type Composed = Quotient<Watt, Product<Meter, Meter>>;

    let intensity = Intensity::from_unit::<Composed>(12.0_f64);
    let rendered = format!("{}", UnitDisplay::new(&intensity, Composed::default()));

    assert_eq!(rendered, "12 (W/(m*m))");
}

#[test]
fn units_defined_through_power_keep_their_literal_scales() {
    assert_eq!(
        <SquareCentimeter as LinearUnit<dimensions::Area>>::SCALE.to_bits(),
        1.0e-4_f64.to_bits()
    );
    assert_eq!(
        <CubicMillimeter as LinearUnit<dimensions::Volume>>::SCALE.to_bits(),
        1.0e-9_f64.to_bits()
    );
}
