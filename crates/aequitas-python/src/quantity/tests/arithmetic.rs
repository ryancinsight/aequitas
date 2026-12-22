//! Dimensional algebra through the `#[pymethods]` operators.
//!
//! Each operation has a type-level counterpart in Aequitas; what `rustc`
//! rejects at compile time these assert at call time, value-semantically.

use super::fixtures::{assert_exact, length, time};
use crate::quantity::PyQuantity;
use crate::tag::{DimensionTag, SemanticTag, TaggedDimension};
use aequitas::systems::si::dimensions;
use aequitas::systems::si::quantities::{Angle, Dimensionless, Pressure, Stress};
use pyo3::prelude::*;

#[test]
fn addition_requires_identical_dimensions() {
    Python::attach(|py| {
        let metre = length(2.0);
        let second = time(3.0).into_pyobject(py).expect("bind");
        let error = metre.__add__(&second).expect_err("m + s is not defined");
        assert!(error.to_string().contains("dimensions differ"), "{error}");
    });
}

#[test]
fn addition_of_like_dimensions_sums_magnitudes() {
    Python::attach(|py| {
        let sum = length(2.0)
            .__add__(&length(3.0).into_pyobject(py).expect("bind"))
            .expect("m + m is defined");
        assert_exact(sum.base_value(), 5.0);
        assert_eq!(sum.tag(), <dimensions::Length as TaggedDimension>::TAG);
    });
}

#[test]
fn multiplication_combines_dimensions() {
    Python::attach(|py| {
        let area = length(3.0)
            .__mul__(&length(4.0).into_pyobject(py).expect("bind"))
            .expect("m * m is defined");
        assert_exact(area.base_value(), 12.0);
        assert_eq!(area.tag(), <dimensions::Area as TaggedDimension>::TAG);
    });
}

#[test]
fn division_yields_the_derived_dimension() {
    Python::attach(|py| {
        let velocity = length(10.0)
            .__truediv__(&time(2.0).into_pyobject(py).expect("bind"))
            .expect("m / s is defined");
        assert_exact(velocity.base_value(), 5.0);
        assert_eq!(
            velocity.tag(),
            <dimensions::Velocity as TaggedDimension>::TAG
        );
        assert_eq!(velocity.quantity(), Some("velocity"));
    });
}

#[test]
fn a_scalar_multiplies_without_changing_the_dimension() {
    Python::attach(|py| {
        let scaled = length(3.0)
            .__mul__(&2.0_f64.into_pyobject(py).expect("bind"))
            .expect("m * scalar is defined");
        assert_exact(scaled.base_value(), 6.0);
        assert_eq!(scaled.tag(), <dimensions::Length as TaggedDimension>::TAG);
    });
}

#[test]
fn a_scalar_divided_by_a_quantity_inverts_the_dimension() {
    Python::attach(|py| {
        let inverted = time(4.0)
            .__rtruediv__(&1.0_f64.into_pyobject(py).expect("bind"))
            .expect("scalar / s is defined");
        assert_exact(inverted.base_value(), 0.25);
        assert_eq!(
            inverted.tag(),
            <dimensions::Frequency as TaggedDimension>::TAG
        );
    });
}

#[test]
fn division_by_zero_raises_rather_than_producing_infinity() {
    Python::attach(|py| {
        let error = length(1.0)
            .__truediv__(&time(0.0).into_pyobject(py).expect("bind"))
            .expect_err("division by zero");
        assert!(error.is_instance_of::<pyo3::exceptions::PyZeroDivisionError>(py));
    });
}

#[test]
fn multiplying_a_stress_by_an_area_normalizes_to_force() {
    Python::attach(|py| {
        let stress = PyQuantity::from_base(2.0, <dimensions::Stress as TaggedDimension>::TAG);
        let area = PyQuantity::from_base(3.0, <dimensions::Area as TaggedDimension>::TAG);
        let force = stress
            .__mul__(&area.into_pyobject(py).expect("bind"))
            .expect("stress * area is defined");

        assert_exact(force.base_value(), 6.0);
        assert_eq!(force.tag().semantics(), SemanticTag::Base);
        assert_eq!(force.tag(), <dimensions::Force as TaggedDimension>::TAG);
    });
}

#[test]
fn a_stress_and_a_pressure_do_not_add() {
    Python::attach(|py| {
        let stress = PyQuantity::from_base(1.0, <dimensions::Stress as TaggedDimension>::TAG);
        let pressure = PyQuantity::from_base(1.0, <dimensions::Pressure as TaggedDimension>::TAG);
        let error = stress
            .__add__(&pressure.into_pyobject(py).expect("bind"))
            .expect_err("stress and pressure are not interchangeable");
        assert!(error.to_string().contains("stress"), "{error}");
    });
}

#[test]
fn an_interval_translates_an_absolute_temperature() {
    Python::attach(|py| {
        let absolute = PyQuantity::from_base(
            310.0,
            <dimensions::ThermodynamicTemperature as TaggedDimension>::TAG,
        );
        let difference = PyQuantity::from_base(
            2.0,
            <dimensions::TemperatureDifference as TaggedDimension>::TAG,
        );
        let sum = absolute
            .__add__(&difference.into_pyobject(py).expect("bind"))
            .expect("point plus interval");
        assert_exact(sum.base_value(), 312.0);
        assert_eq!(sum.tag(), absolute.tag());
    });
}

#[test]
fn position_and_absolute_pressure_follow_the_affine_laws() {
    Python::attach(|py| {
        let origin = PyQuantity::from_base(1.0, <dimensions::Position as TaggedDimension>::TAG);
        let place = PyQuantity::from_base(4.0, <dimensions::Position as TaggedDimension>::TAG);
        let step = PyQuantity::from_base(2.0, <dimensions::Length as TaggedDimension>::TAG);
        let span = place
            .__sub__(&origin.into_pyobject(py).expect("bind"))
            .expect("position minus position");
        assert_exact(span.base_value(), 3.0);
        assert_eq!(span.tag(), <dimensions::Length as TaggedDimension>::TAG);
        let moved = origin
            .__add__(&step.into_pyobject(py).expect("bind"))
            .expect("position plus length");
        assert_eq!(moved.tag(), origin.tag());
        let rejected = origin
            .__add__(&place.into_pyobject(py).expect("bind"))
            .expect_err("two positions do not add")
            .to_string();
        assert!(rejected.contains("cannot add two positions"), "{rejected}");
        let scaled = origin
            .__mul__(&2.0_f64.into_pyobject(py).expect("bind"))
            .expect_err("a number does not scale a position")
            .to_string();
        assert!(
            scaled.contains("cannot scale a position by a number"),
            "{scaled}"
        );

        let high =
            PyQuantity::from_base(3.0, <dimensions::AbsolutePressure as TaggedDimension>::TAG);
        let low =
            PyQuantity::from_base(1.0, <dimensions::AbsolutePressure as TaggedDimension>::TAG);
        let gap = high
            .__sub__(&low.into_pyobject(py).expect("bind"))
            .expect("absolute minus absolute");
        assert_eq!(
            gap.tag(),
            <dimensions::PressureDifference as TaggedDimension>::TAG
        );
        let summed = high
            .__add__(&low.into_pyobject(py).expect("bind"))
            .expect_err("two absolute pressures do not add")
            .to_string();
        assert!(
            summed.contains("cannot add two absolute pressures"),
            "{summed}"
        );
        let doubled = high
            .__mul__(&2.0_f64.into_pyobject(py).expect("bind"))
            .expect("absolute pressure scales");
        assert_eq!(doubled.tag(), high.tag());
        assert_exact(doubled.base_value(), 6.0);
    });
}

#[test]
fn index_position_follows_the_affine_laws() {
    Python::attach(|py| {
        let start =
            PyQuantity::from_base(10.0, <dimensions::IndexPosition as TaggedDimension>::TAG);
        let end = PyQuantity::from_base(14.0, <dimensions::IndexPosition as TaggedDimension>::TAG);
        let offset = PyQuantity::from_base(2.5, <dimensions::IndexOffset as TaggedDimension>::TAG);
        let gap = end
            .__sub__(&start.into_pyobject(py).expect("bind"))
            .expect("index minus index");
        assert_exact(gap.base_value(), 4.0);
        assert_eq!(gap.tag(), <dimensions::IndexOffset as TaggedDimension>::TAG);
        let moved = start
            .__add__(&offset.into_pyobject(py).expect("bind"))
            .expect("index plus offset");
        assert_exact(moved.base_value(), 12.5);
        assert_eq!(moved.tag(), start.tag());
        let sum_error = start
            .__add__(&end.into_pyobject(py).expect("bind"))
            .expect_err("two index positions do not add")
            .to_string();
        assert!(
            sum_error.contains("cannot add two index positions"),
            "{sum_error}"
        );
        let reverse_error = offset
            .__sub__(&start.into_pyobject(py).expect("bind"))
            .expect_err("cannot subtract index position from offset")
            .to_string();
        assert!(
            reverse_error.contains("cannot subtract an index position from an index offset"),
            "{reverse_error}"
        );
        let mul_error = start
            .__mul__(&2.0_f64.into_pyobject(py).expect("bind"))
            .expect_err("a number does not scale an index position")
            .to_string();
        assert!(
            mul_error.contains("cannot scale an index position by a number"),
            "{mul_error}"
        );
        let div_error = start
            .__truediv__(&2.0_f64.into_pyobject(py).expect("bind"))
            .expect_err("a number does not divide an index position")
            .to_string();
        assert!(
            div_error.contains("cannot scale an index position by a number"),
            "{div_error}"
        );
    });
}

#[test]
fn index_position_rejects_non_affine_operations() {
    Python::attach(|py| {
        let index = PyQuantity::from_base(4.0, <dimensions::IndexPosition as TaggedDimension>::TAG);
        let metre = length(2.0).into_pyobject(py).expect("bind");
        let two_f = 2.0_f64.into_pyobject(py).expect("bind");
        let two_i = 2_i32.into_pyobject(py).expect("bind");
        let index_py = index.into_pyobject(py).expect("bind");

        assert!(index.__mul__(&metre).is_err());
        assert!(length(2.0).__mul__(&index_py).is_err());
        assert!(index.__truediv__(&metre).is_err());
        assert!(length(2.0).__truediv__(&index_py).is_err());
        assert!(index.__rtruediv__(&two_f).is_err());
        assert!(index.__rtruediv__(&metre).is_err());
        assert!(index.__pow__(&two_i, None).is_err());
        assert!(index.sqrt().is_err());
        assert!(index.cbrt().is_err());
        assert!(index.reciprocal().is_err());
    });
}

#[test]
fn index_offset_and_grid_spacing_follow_index_laws() {
    Python::attach(|py| {
        let offset = PyQuantity::from_base(4.0, <dimensions::IndexOffset as TaggedDimension>::TAG);
        let spacing = PyQuantity::from_base(0.5, <dimensions::GridSpacing as TaggedDimension>::TAG);
        let span = length(2.0);
        let offset_py = offset.into_pyobject(py).expect("bind");
        let spacing_py = spacing.into_pyobject(py).expect("bind");
        let span_py = span.into_pyobject(py).expect("bind");
        let one_f = 1.0_f64.into_pyobject(py).expect("bind");

        let prod_a = offset.__mul__(&spacing_py).expect("offset * spacing");
        let prod_b = spacing.__mul__(&offset_py).expect("spacing * offset");
        assert_exact(prod_a.base_value(), 2.0);
        assert_exact(prod_b.base_value(), 2.0);
        assert_eq!(prod_a.tag(), span.tag());
        assert_eq!(prod_b.tag(), span.tag());

        let quot_off = span.__truediv__(&spacing_py).expect("length / spacing");
        let quot_sp = span.__truediv__(&offset_py).expect("length / offset");
        assert_eq!(quot_off.tag(), offset.tag());
        assert_eq!(quot_sp.tag(), spacing.tag());
        assert_exact(quot_off.base_value(), 4.0);
        assert_exact(quot_sp.base_value(), 0.5);

        assert_eq!(
            spacing.__rtruediv__(&span_py).expect("rtruediv").tag(),
            offset.tag()
        );
        assert_eq!(
            offset.__rtruediv__(&span_py).expect("rtruediv").tag(),
            spacing.tag()
        );

        assert!(offset.__mul__(&offset_py).is_err());
        assert!(span.__mul__(&spacing_py).is_err());
        let off_ratio = offset.__truediv__(&offset_py).expect("offset / offset");
        assert_eq!(
            off_ratio.tag(),
            <dimensions::Dimensionless as TaggedDimension>::TAG
        );
        assert_exact(off_ratio.base_value(), 1.0);
        let sp_ratio = spacing.__truediv__(&spacing_py).expect("spacing / spacing");
        assert_eq!(
            sp_ratio.tag(),
            <dimensions::Dimensionless as TaggedDimension>::TAG
        );
        assert_exact(sp_ratio.base_value(), 1.0);
        let pixel_area = spacing.__mul__(&spacing_py).expect("spacing * spacing");
        assert_eq!(pixel_area.tag(), <dimensions::Area as TaggedDimension>::TAG);
        assert_exact(pixel_area.base_value(), 0.25);
        assert!(offset.__rtruediv__(&one_f).is_err());
        assert!(spacing.__rtruediv__(&one_f).is_err());
        assert!(offset.reciprocal().is_err());
        assert!(spacing.reciprocal().is_err());
    });
}

#[test]
fn sqrt_halves_the_dimension_and_rejects_an_odd_one() {
    let area = PyQuantity::from_base(9.0, <dimensions::Area as TaggedDimension>::TAG);
    let side = area.sqrt().expect("area halves exactly");
    assert_exact(side.base_value(), 3.0);
    assert_eq!(side.tag(), <dimensions::Length as TaggedDimension>::TAG);

    assert!(length(4.0).sqrt().is_err(), "L^1 does not halve");
}

#[test]
fn cbrt_preserves_sign() {
    let volume = PyQuantity::from_base(-8.0, <dimensions::Volume as TaggedDimension>::TAG);
    let side = volume.cbrt().expect("volume thirds exactly");
    assert_exact(side.base_value(), -2.0);
    assert_eq!(side.tag(), <dimensions::Length as TaggedDimension>::TAG);
}

#[test]
fn an_integer_power_multiplies_the_dimension() {
    Python::attach(|py| {
        let cube = length(2.0)
            .__pow__(&3_i32.into_pyobject(py).expect("bind"), None)
            .expect("integer powers are defined");
        assert_exact(cube.base_value(), 8.0);
        assert_eq!(cube.tag(), <dimensions::Volume as TaggedDimension>::TAG);
    });
}

#[test]
fn a_fractional_power_is_rejected() {
    Python::attach(|py| {
        let error = length(2.0)
            .__pow__(&0.5_f64.into_pyobject(py).expect("bind"), None)
            .expect_err("fractional powers have no exponent vector");
        assert!(error.to_string().contains("sqrt"), "{error}");
    });
}

/// Scaling by a bare number keeps the dimension, marker included.
///
/// The `let _: Stress<f64>` lines are the oracle: they compile only because
/// the law crate's `Mul<T>`, reflected `Mul`, and `Div<T>` for `Quantity<T, D>`
/// return the same `D`. The binding normalized the marker instead, so a stress
/// scaled by two came back a pressure and no longer added to a stress.
#[test]
fn scaling_by_a_number_keeps_the_semantic_marker() {
    let _: Stress<f64> = Stress::<f64>::from_base(1.0) * 2.0;
    let _: Stress<f64> = 2.0 * Stress::<f64>::from_base(1.0);
    let _: Stress<f64> = Stress::<f64>::from_base(1.0) / 2.0;
    let _: Angle<f64> = Angle::<f64>::from_base(1.0) * 2.0;

    let stress = <dimensions::Stress as TaggedDimension>::TAG;
    let angle = <dimensions::Angle as TaggedDimension>::TAG;
    Python::attach(|py| {
        let two = 2.0_f64.into_pyobject(py).expect("bind");

        let scaled = PyQuantity::from_base(1.0, stress)
            .__mul__(&two)
            .expect("stress * 2 is defined");
        assert_eq!(scaled.tag(), stress);
        assert_exact(scaled.base_value(), 2.0);

        let reflected = PyQuantity::from_base(1.0, stress)
            .__rmul__(&two)
            .expect("2 * stress is defined");
        assert_eq!(reflected.tag(), stress);

        let halved = PyQuantity::from_base(1.0, stress)
            .__truediv__(&two)
            .expect("stress / 2 is defined");
        assert_eq!(halved.tag(), stress);
        assert_exact(halved.base_value(), 0.5);

        let turned = PyQuantity::from_base(1.0, angle)
            .__mul__(&two)
            .expect("angle * 2 is defined");
        assert_eq!(turned.tag(), angle);
    });
}

/// A dimensionless *quantity* is not a bare number: multiplying by one combines
/// dimensions and normalizes the marker, as `MultiplyDimension` does.
#[test]
fn a_dimensionless_quantity_operand_normalizes_the_marker() {
    let _: Pressure<f64> = Stress::<f64>::from_base(1.0) * Dimensionless::<f64>::from_base(2.0);

    Python::attach(|py| {
        let factor = PyQuantity::from_base(2.0, DimensionTag::DIMENSIONLESS)
            .into_pyobject(py)
            .expect("bind");
        let product = PyQuantity::from_base(1.0, <dimensions::Stress as TaggedDimension>::TAG)
            .__mul__(&factor)
            .expect("stress * dimensionless is defined");
        assert_eq!(
            product.tag(),
            <dimensions::Pressure as TaggedDimension>::TAG
        );
    });
}
