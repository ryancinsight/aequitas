//! Regression tests for quantity operator boundary checks.

use super::fixtures::length;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBool;

#[test]
fn pow_rejects_bool_exponents() {
    Python::attach(|py| {
        let metre = length(2.0);
        for value in [true, false] {
            let exponent = PyBool::new(py, value).to_owned().into_any();
            let err = metre
                .__pow__(&exponent, None)
                .expect_err("bool exponent must be rejected");
            assert!(err.is_instance_of::<PyValueError>(py), "{err}");
            assert!(err.to_string().contains("integer power"), "{err}");
        }
    });
}
