//! Python boundary for non-SI CT measurement coordinates.

use aequitas::systems::ct::{HuDifference, ShiftedCtNumber, StandardHu};
use pyo3::{basic::CompareOp, exceptions::PyValueError, prelude::*};

use crate::quantity::{PyQuantity, classes::Classed};

fn invalid_coordinate() -> PyErr {
    PyValueError::new_err("CT coordinate or arithmetic result must be finite")
}

fn hash_scalar(value: f64) -> u64 {
    if value == 0.0 {
        0.0_f64.to_bits()
    } else {
        value.to_bits()
    }
}

fn compare_values(py: Python<'_>, lhs: f64, rhs: f64, op: CompareOp) -> PyResult<Py<PyAny>> {
    let result = match op {
        CompareOp::Eq => matches!(lhs.partial_cmp(&rhs), Some(core::cmp::Ordering::Equal)),
        CompareOp::Ne => !matches!(lhs.partial_cmp(&rhs), Some(core::cmp::Ordering::Equal)),
        _ => op.matches(
            lhs.partial_cmp(&rhs)
                .ok_or_else(|| PyValueError::new_err("comparison against NaN is undefined"))?,
        ),
    };
    Ok(result.into_pyobject(py)?.to_owned().into())
}

#[pyclass(
    name = "StandardHu",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyStandardHu(StandardHu);

#[pymethods]
impl PyStandardHu {
    #[new]
    fn new(value: f64) -> PyResult<Self> {
        StandardHu::try_from_hu(value)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    #[getter]
    fn hu(slf: &Bound<'_, Self>) -> f64 {
        slf.get().0.into_hu()
    }

    fn difference(slf: &Bound<'_, Self>, other: Self) -> PyResult<PyHuDifference> {
        slf.get()
            .0
            .checked_difference(other.0)
            .map(PyHuDifference)
            .ok_or_else(invalid_coordinate)
    }

    fn translate(slf: &Bound<'_, Self>, interval: PyHuDifference) -> PyResult<Self> {
        slf.get()
            .0
            .checked_translate(interval.0)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    fn to_shifted(slf: &Bound<'_, Self>) -> PyResult<PyShiftedCtNumber> {
        slf.get()
            .0
            .to_shifted()
            .map(PyShiftedCtNumber)
            .ok_or_else(invalid_coordinate)
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("StandardHu({})", slf.get().0.into_hu())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} HU", slf.get().0.into_hu())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.into_hu()).rotate_left(7) ^ 1
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let Ok(rhs) = other.extract::<Self>() else {
            return Ok(other.py().NotImplemented());
        };
        compare_values(other.py(), slf.get().0.into_hu(), rhs.0.into_hu(), op)
    }
}

#[pyclass(
    name = "HuDifference",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyHuDifference(HuDifference);

#[pymethods]
impl PyHuDifference {
    #[new]
    fn new(value: f64) -> PyResult<Self> {
        HuDifference::try_from_hu(value)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    #[getter]
    fn hu(slf: &Bound<'_, Self>) -> f64 {
        slf.get().0.into_hu()
    }

    fn ratio(slf: &Bound<'_, Self>, denominator: Self) -> PyResult<Classed> {
        let ratio = slf
            .get()
            .0
            .checked_ratio(denominator.0)
            .ok_or_else(|| PyValueError::new_err("invalid HU interval ratio"))?;
        PyQuantity::from_base_of(ratio.into_base(), "dimensionless")
    }

    fn __add__(slf: &Bound<'_, Self>, other: Self) -> PyResult<Self> {
        slf.get()
            .0
            .checked_add(other.0)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    fn __sub__(slf: &Bound<'_, Self>, other: Self) -> PyResult<Self> {
        slf.get()
            .0
            .checked_sub(other.0)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    fn __neg__(slf: &Bound<'_, Self>) -> Self {
        Self(-slf.get().0)
    }

    fn __mul__(slf: &Bound<'_, Self>, factor: f64) -> PyResult<Self> {
        Self::new(slf.get().0.into_hu() * factor)
    }

    fn __rmul__(slf: &Bound<'_, Self>, factor: f64) -> PyResult<Self> {
        Self::new(slf.get().0.into_hu() * factor)
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("HuDifference({})", slf.get().0.into_hu())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} ΔHU", slf.get().0.into_hu())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.into_hu()).rotate_left(7) ^ 2
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let Ok(rhs) = other.extract::<Self>() else {
            return Ok(other.py().NotImplemented());
        };
        compare_values(other.py(), slf.get().0.into_hu(), rhs.0.into_hu(), op)
    }
}

#[pyclass(
    name = "ShiftedCtNumber",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyShiftedCtNumber(ShiftedCtNumber);

#[pymethods]
impl PyShiftedCtNumber {
    #[new]
    fn new(value: f64) -> PyResult<Self> {
        ShiftedCtNumber::try_from_number(value)
            .map(Self)
            .ok_or_else(invalid_coordinate)
    }

    #[getter]
    fn number(slf: &Bound<'_, Self>) -> f64 {
        slf.get().0.into_number()
    }

    fn to_standard(slf: &Bound<'_, Self>) -> PyResult<PyStandardHu> {
        slf.get()
            .0
            .to_standard()
            .map(PyStandardHu)
            .ok_or_else(invalid_coordinate)
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("ShiftedCtNumber({})", slf.get().0.into_number())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} CT", slf.get().0.into_number())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.into_number()).rotate_left(7) ^ 3
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let Ok(rhs) = other.extract::<Self>() else {
            return Ok(other.py().NotImplemented());
        };
        compare_values(
            other.py(),
            slf.get().0.into_number(),
            rhs.0.into_number(),
            op,
        )
    }
}
