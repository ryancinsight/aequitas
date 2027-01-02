//! Python images of the two kinds of logarithmic level.

use aequitas::Quantity;
use aequitas::systems::si::{
    dimensions::Dimensionless,
    levels::{AmplitudeLevel, Bel, Decibel, LogarithmicUnit, Neper, PowerLevel},
};
use pyo3::{basic::CompareOp, exceptions::PyValueError, prelude::*};

use crate::quantity::extract_quantity;
use crate::tag::SemanticTag;

pub(crate) fn hash_scalar(value: f64) -> u64 {
    if value == 0.0 {
        0.0_f64.to_bits()
    } else {
        value.to_bits()
    }
}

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

    fn __add__(slf: &Bound<'_, Self>, other: Self) -> Self {
        Self(slf.get().0 + other.0)
    }

    fn __sub__(slf: &Bound<'_, Self>, other: Self) -> Self {
        Self(slf.get().0 - other.0)
    }

    fn __neg__(slf: &Bound<'_, Self>) -> Self {
        Self(-slf.get().0)
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("AmplitudeLevel({}, 'Np')", slf.get().0.in_unit::<Neper>())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} Np", slf.get().0.in_unit::<Neper>())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(*slf.get().0.as_natural_log()).rotate_left(7) ^ 1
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
            *slf.get().0.as_natural_log(),
            *rhs.0.as_natural_log(),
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

    fn __add__(slf: &Bound<'_, Self>, other: Self) -> Self {
        Self(slf.get().0 + other.0)
    }

    fn __sub__(slf: &Bound<'_, Self>, other: Self) -> Self {
        Self(slf.get().0 - other.0)
    }

    fn __neg__(slf: &Bound<'_, Self>) -> Self {
        Self(-slf.get().0)
    }

    fn __repr__(slf: &Bound<'_, Self>) -> String {
        format!("PowerLevel({}, 'dB')", slf.get().0.in_unit::<Decibel>())
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} dB", slf.get().0.in_unit::<Decibel>())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(*slf.get().0.as_natural_log()).rotate_left(7) ^ 2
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
            *slf.get().0.as_natural_log(),
            *rhs.0.as_natural_log(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extreme_finite_power_levels_compare_and_hash_by_natural_log() {
        Python::attach(|py| {
            let low = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Bel>(2.0e307)))
                .expect("bind low");
            let high = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Bel>(3.0e307)))
                .expect("bind high");
            assert!(low.get().0.in_unit::<Decibel>().is_infinite());
            assert!(high.get().0.in_unit::<Decibel>().is_infinite());
            assert_ne!(low.get().0, high.get().0);

            let eq = PyPowerLevel::__richcmp__(&low, high.as_any(), CompareOp::Eq)
                .expect("eq succeeds")
                .extract::<bool>(py)
                .expect("bool");
            let lt = PyPowerLevel::__richcmp__(&low, high.as_any(), CompareOp::Lt)
                .expect("lt succeeds")
                .extract::<bool>(py)
                .expect("bool");
            assert!(!eq);
            assert!(lt);
            assert_ne!(PyPowerLevel::__hash__(&low), PyPowerLevel::__hash__(&high));

            let neg_low = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Bel>(-2.0e307)))
                .expect("bind neg_low");
            let neg_high = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Bel>(-3.0e307)))
                .expect("bind neg_high");
            assert!(neg_low.get().0.in_unit::<Decibel>().is_infinite());
            assert!(neg_high.get().0.in_unit::<Decibel>().is_infinite());
            let neg_lt = PyPowerLevel::__richcmp__(&neg_high, neg_low.as_any(), CompareOp::Lt)
                .expect("lt succeeds")
                .extract::<bool>(py)
                .expect("bool");
            assert!(neg_lt);
            assert_ne!(
                PyPowerLevel::__hash__(&neg_low),
                PyPowerLevel::__hash__(&neg_high)
            );
        });
    }

    #[test]
    fn power_and_amplitude_hashes_match_canonical_natural_log() {
        Python::attach(|py| {
            let db = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Decibel>(10.0)))
                .expect("bind dB");
            let bel = Bound::new(py, PyPowerLevel(PowerLevel::from_unit::<Bel>(1.0)))
                .expect("bind B");
            assert_eq!(
                PyPowerLevel::__hash__(&db),
                hash_scalar(*db.get().0.as_natural_log()).rotate_left(7) ^ 2
            );
            assert_eq!(PyPowerLevel::__hash__(&db), PyPowerLevel::__hash__(&bel));

            let amp = Bound::new(py, PyAmplitudeLevel(AmplitudeLevel::from_unit::<Neper>(2.5)))
                .expect("bind amp");
            assert_eq!(
                PyAmplitudeLevel::__hash__(&amp),
                hash_scalar(*amp.get().0.as_natural_log()).rotate_left(7) ^ 1
            );
        });
    }
}
