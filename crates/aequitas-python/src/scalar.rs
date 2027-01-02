//! Shared scalar hashing and comparison helpers for Python wrappers.

use pyo3::{basic::CompareOp, exceptions::PyValueError, prelude::*};

/// Hash an `f64` by bit pattern after normalizing `-0.0` to `+0.0`.
pub(crate) fn hash_scalar(value: f64) -> u64 {
    if value == 0.0 {
        0.0_f64.to_bits()
    } else {
        value.to_bits()
    }
}

/// Compare two `f64` values under Python rich-comparison semantics.
///
/// Equality and inequality are total (`NaN == x` is `False`, `NaN != x` is
/// `True`); ordering comparisons against `NaN` raise `ValueError`.
pub(crate) fn compare_values(
    py: Python<'_>,
    lhs: f64,
    rhs: f64,
    op: CompareOp,
) -> PyResult<Py<PyAny>> {
    let ordering = lhs.partial_cmp(&rhs);
    let result = match op {
        CompareOp::Eq => matches!(ordering, Some(core::cmp::Ordering::Equal)),
        CompareOp::Ne => !matches!(ordering, Some(core::cmp::Ordering::Equal)),
        _ => op.matches(
            ordering.ok_or_else(|| PyValueError::new_err("comparison against NaN is undefined"))?,
        ),
    };
    Ok(result.into_pyobject(py)?.to_owned().into())
}
