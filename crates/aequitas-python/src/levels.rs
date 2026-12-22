//! Python images of the two kinds of logarithmic level.

use aequitas::Quantity;
use aequitas::systems::si::{
    dimensions::Dimensionless,
    levels::{AmplitudeLevel, Bel, Decibel, LogarithmicUnit, Neper, PowerLevel},
};
use pyo3::{basic::CompareOp, exceptions::PyValueError, prelude::*};

use crate::quantity::extract_quantity;
use crate::tag::SemanticTag;

fn hash_scalar(value: f64) -> u64 {
    if value == 0.0 {
        0.0_f64.to_bits()
    } else {
        value.to_bits()
    }
}

fn equal_values(py: Python<'_>, lhs: f64, rhs: f64, op: CompareOp) -> PyResult<Py<PyAny>> {
    match op {
        CompareOp::Eq => {
            let eq = matches!(lhs.partial_cmp(&rhs), Some(core::cmp::Ordering::Equal));
            Ok(eq.into_pyobject(py)?.to_owned().into())
        }
        CompareOp::Ne => {
            let ne = !matches!(lhs.partial_cmp(&rhs), Some(core::cmp::Ordering::Equal));
            Ok(ne.into_pyobject(py)?.to_owned().into())
        }
        _ => Ok(py.NotImplemented()),
    }
}

#[pyclass(
    name = "AmplitudeLevel",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyAmplitudeLevel(AmplitudeLevel);

#[pymethods]
impl PyAmplitudeLevel {
    #[new]
    #[pyo3(signature = (value, unit = "Np"))]
    fn new(value: f64, unit: &str) -> PyResult<Self> {
        match unit {
            Neper::SYMBOL | "Neper" => Ok(Self(AmplitudeLevel::from_unit::<Neper>(value))),
            _ => Err(invalid_unit(unit, "amplitude")),
        }
    }

    #[staticmethod]
    fn from_ratio(value: &Bound<'_, PyAny>, reference: &Bound<'_, PyAny>) -> PyResult<Self> {
        let (value, reference) = ratio_operands(value, reference)?;
        AmplitudeLevel::from_ratio(value, reference)
            .map(Self)
            .ok_or_else(invalid_ratio)
    }

    fn in_unit(slf: &Bound<'_, Self>, unit: &str) -> PyResult<f64> {
        match unit {
            Neper::SYMBOL | "Neper" => Ok(slf.get().0.in_unit::<Neper>()),
            _ => Err(invalid_unit(unit, "amplitude")),
        }
    }

    fn ratio(slf: &Bound<'_, Self>) -> f64 {
        slf.get().0.ratio()
    }

    fn square_law_power(slf: &Bound<'_, Self>) -> PyPowerLevel {
        PyPowerLevel(slf.get().0.square_law_power())
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("AmplitudeLevel({}, 'Np')", slf.get().0.in_unit::<Neper>())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} Np", slf.get().0.in_unit::<Neper>())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.in_unit::<Neper>()).rotate_left(7) ^ 1
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let Ok(rhs) = other.extract::<Self>() else {
            return Ok(other.py().NotImplemented());
        };
        equal_values(
            other.py(),
            slf.get().0.in_unit::<Neper>(),
            rhs.0.in_unit::<Neper>(),
            op,
        )
    }
}

#[pyclass(
    name = "PowerLevel",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyPowerLevel(PowerLevel);

#[pymethods]
impl PyPowerLevel {
    #[new]
    #[pyo3(signature = (value, unit = "dB"))]
    fn new(value: f64, unit: &str) -> PyResult<Self> {
        match unit {
            Bel::SYMBOL | "Bel" => Ok(Self(PowerLevel::from_unit::<Bel>(value))),
            Decibel::SYMBOL | "Decibel" => Ok(Self(PowerLevel::from_unit::<Decibel>(value))),
            _ => Err(invalid_unit(unit, "power")),
        }
    }

    #[staticmethod]
    fn from_ratio(value: &Bound<'_, PyAny>, reference: &Bound<'_, PyAny>) -> PyResult<Self> {
        let (value, reference) = ratio_operands(value, reference)?;
        PowerLevel::from_ratio(value, reference)
            .map(Self)
            .ok_or_else(invalid_ratio)
    }

    fn in_unit(slf: &Bound<'_, Self>, unit: &str) -> PyResult<f64> {
        match unit {
            Bel::SYMBOL | "Bel" => Ok(slf.get().0.in_unit::<Bel>()),
            Decibel::SYMBOL | "Decibel" => Ok(slf.get().0.in_unit::<Decibel>()),
            _ => Err(invalid_unit(unit, "power")),
        }
    }

    fn ratio(slf: &Bound<'_, Self>) -> f64 {
        slf.get().0.ratio()
    }

    fn square_law_amplitude(slf: &Bound<'_, Self>) -> PyAmplitudeLevel {
        PyAmplitudeLevel(slf.get().0.square_law_amplitude())
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("PowerLevel({}, 'dB')", slf.get().0.in_unit::<Decibel>())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} dB", slf.get().0.in_unit::<Decibel>())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.in_unit::<Decibel>()).rotate_left(7) ^ 2
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let Ok(rhs) = other.extract::<Self>() else {
            return Ok(other.py().NotImplemented());
        };
        equal_values(
            other.py(),
            slf.get().0.in_unit::<Decibel>(),
            rhs.0.in_unit::<Decibel>(),
            op,
        )
    }
}

fn ratio_operands(
    value: &Bound<'_, PyAny>,
    reference: &Bound<'_, PyAny>,
) -> PyResult<(Quantity<f64, Dimensionless>, Quantity<f64, Dimensionless>)> {
    let value = extract_quantity(value)?;
    let reference = extract_quantity(reference)?;
    if matches!(
        value.tag().semantics(),
        SemanticTag::Position | SemanticTag::IndexPosition
    ) {
        return Err(PyValueError::new_err(
            "cannot form a logarithmic ratio from an affine position",
        ));
    }
    if value.tag() != reference.tag() {
        return Err(PyValueError::new_err(
            "a level requires a reference of the same quantity kind",
        ));
    }
    // The runtime tags have established equality of physical kind and both
    // inputs use canonical units, so the shared dimension cancels in the ratio.
    Ok((
        Quantity::from_base(value.base_value()),
        Quantity::from_base(reference.base_value()),
    ))
}

fn invalid_unit(unit: &str, kind: &str) -> PyErr {
    PyValueError::new_err(format!(
        "unit '{unit}' is invalid for a logarithmic {kind} level"
    ))
}

fn invalid_ratio() -> PyErr {
    PyValueError::new_err("a level requires positive, finite measurements")
}
