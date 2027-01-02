//! Ordering, equality, hashing, and rendering.
//!
//! Equality is total across dimensions and foreign objects -- it answers
//! `False` rather than raising -- while ordering refuses across them.

use super::fixtures::{length, time};
use crate::quantity::PyQuantity;
use crate::tag::{DimensionTag, SemanticTag};
use pyo3::prelude::*;

#[test]
fn comparison_orders_within_a_dimension_and_refuses_across_one() {
    Python::attach(|py| {
        let shorter = length(1.0);
        let longer = length(2.0).into_pyobject(py).expect("bind");
        let ordered = shorter
            .__richcmp__(&longer, pyo3::basic::CompareOp::Lt)
            .expect("lengths order");
        assert!(ordered.extract::<bool>(py).expect("bool"));

        let second = time(2.0).into_pyobject(py).expect("bind");
        assert!(
            shorter
                .__richcmp__(&second, pyo3::basic::CompareOp::Lt)
                .is_err(),
            "a length does not order against a time"
        );
    });
}

#[test]
fn equality_across_dimensions_is_false_not_an_error() {
    Python::attach(|py| {
        let metre = length(1.0);
        let second = time(1.0).into_pyobject(py).expect("bind");
        let equal = metre
            .__richcmp__(&second, pyo3::basic::CompareOp::Eq)
            .expect("equality is total");
        assert!(!equal.extract::<bool>(py).expect("bool"));
    });
}

#[test]
fn equality_against_a_foreign_object_delegates_via_not_implemented() {
    Python::attach(|py| {
        let metre = length(1.0);
        let text = "not a quantity".into_pyobject(py).expect("bind");
        let equal = metre
            .__richcmp__(&text, pyo3::basic::CompareOp::Eq)
            .expect("equality returns NotImplemented");
        assert!(equal.is(py.NotImplemented()));
        let bound = metre.into_pyobject(py).expect("bind quantity");
        assert!(!bound.eq(&text).expect("python == evaluates to False"));
    });
}

#[test]
fn equal_quantities_hash_equally() {
    let one = length(1.5);
    let other = length(1.5);
    assert_eq!(one.__hash__(), other.__hash__());

    // Signed zero compares equal, so it must hash equally too.
    assert_eq!(length(0.0).__hash__(), length(-0.0).__hash__());

    // A different dimension with the same magnitude should not collide.
    assert_ne!(length(1.5).__hash__(), time(1.5).__hash__());
}

#[test]
fn repr_names_the_quantity_and_str_names_the_dimension() {
    let metre = length(2.0);
    assert_eq!(metre.__repr__(), "Quantity(2, 'length')");
    assert_eq!(metre.__str__(), "2 m");
}

#[test]
fn an_unnamed_derived_dimension_still_renders() {
    // L^5 has no alias; the repr falls back to the unit algebra rather than
    // failing or claiming a name it does not have.
    let odd = PyQuantity::from_base(
        1.0,
        DimensionTag::new([5, 0, 0, 0, 0, 0, 0], SemanticTag::Base),
    );
    assert_eq!(odd.quantity(), None);
    assert!(odd.__repr__().contains("m^5"), "{}", odd.__repr__());
}

#[test]
fn richcmp_propagates_malformed_tags_and_getter_errors() {
    let source = r"
class Malformed:
    __aequitas_base__ = 1.0
    __aequitas_dimension__ = ((1, 0, 0), 'base')

class Raising:
    @property
    def __aequitas_base__(self):
        raise RuntimeError('getter boom')

    __aequitas_dimension__ = ((1, 0, 0, 0, 0, 0, 0), 'base')

result = (Malformed(), Raising())
";
    Python::attach(|py| {
        let globals = pyo3::types::PyDict::new(py);
        py.run(
            &std::ffi::CString::new(source).expect("no nul"),
            Some(&globals),
            None,
        )
        .expect("define classes");
        let pair = globals.get_item("result").expect("lookup").expect("result");
        let malformed = pair.get_item(0).expect("malformed");
        let raising = pair.get_item(1).expect("raising");

        let metre = length(1.0);
        let tag_err = metre
            .__richcmp__(&malformed, pyo3::basic::CompareOp::Eq)
            .expect_err("malformed tag must propagate");
        assert!(tag_err.is_instance_of::<pyo3::exceptions::PyValueError>(py));

        let getter_err = metre
            .__richcmp__(&raising, pyo3::basic::CompareOp::Eq)
            .expect_err("getter error must propagate");
        assert!(getter_err.is_instance_of::<pyo3::exceptions::PyRuntimeError>(py));
        assert!(getter_err.to_string().contains("getter boom"));
    });
}
