//! Python images of attenuation coefficient and attenuation slope.
//!
//! Internally both wrappers store the amplitude (`Np`) kind, matching
//! `aequitas::systems::si::levels::{AttenuationCoefficient, AttenuationSlope}`.
//! Decibel units belong to `PowerRatio` in Rust and are converted explicitly
//! via `square_law_amplitude()` / `square_law_power()` (`ln(power) = 2 ln(amplitude)`).

use aequitas::systems::si::{
    dimensions::ReciprocalLength,
    levels::{
        AttenuationCoefficient, AttenuationSlope, DecibelPerCentimeter,
        DecibelPerCentimeterMegahertz, DecibelPerMeter, DecibelPerMeterMegahertz,
        LogRatioPerLength, LogRatioPerLengthPerFrequency, NeperPerMeter, NeperPerMeterHertz,
        PowerRatio,
    },
};
use pyo3::{basic::CompareOp, exceptions::PyValueError, prelude::*};

use crate::levels::{compare_values, hash_scalar};
use crate::quantity::extract_quantity;
use crate::tag::TaggedDimension;

#[pyclass(
    name = "AttenuationCoefficient",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyAttenuationCoefficient(AttenuationCoefficient);

#[pymethods]
impl PyAttenuationCoefficient {
    #[new]
    #[pyo3(signature = (value, unit = "Np/m"))]
    fn new(value: f64, unit: &str) -> PyResult<Self> {
        match unit {
            "Np/m" => Ok(Self(AttenuationCoefficient::from_unit::<NeperPerMeter>(
                value,
            ))),
            "dB/m" => Ok(Self(
                LogRatioPerLength::<f64, PowerRatio>::from_unit::<DecibelPerMeter>(value)
                    .square_law_amplitude(),
            )),
            "dB/cm" => Ok(Self(
                LogRatioPerLength::<f64, PowerRatio>::from_unit::<DecibelPerCentimeter>(value)
                    .square_law_amplitude(),
            )),
            _ => Err(invalid_unit(unit, "attenuation coefficient")),
        }
    }

    #[staticmethod]
    fn from_reciprocal_length(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        let q = extract_quantity(value)?;
        if q.tag() != ReciprocalLength::TAG {
            return Err(PyValueError::new_err(
                "AttenuationCoefficient.from_reciprocal_length requires a reciprocal length",
            ));
        }
        Ok(Self(AttenuationCoefficient::from_reciprocal_length(
            aequitas::systems::si::quantities::ReciprocalLength::from_base(q.base_value()),
        )))
    }

    fn in_unit(slf: &Bound<'_, Self>, unit: &str) -> PyResult<f64> {
        match unit {
            "Np/m" => Ok(slf.get().0.in_unit::<NeperPerMeter>()),
            "dB/m" => Ok(slf.get().0.square_law_power().in_unit::<DecibelPerMeter>()),
            "dB/cm" => Ok(slf
                .get()
                .0
                .square_law_power()
                .in_unit::<DecibelPerCentimeter>()),
            _ => Err(invalid_unit(unit, "attenuation coefficient")),
        }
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
        format!(
            "AttenuationCoefficient({}, 'Np/m')",
            slf.get().0.in_unit::<NeperPerMeter>()
        )
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!("{} Np/m", slf.get().0.in_unit::<NeperPerMeter>())
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.in_unit::<NeperPerMeter>()).rotate_left(7) ^ 3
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
            slf.get().0.in_unit::<NeperPerMeter>(),
            rhs.0.in_unit::<NeperPerMeter>(),
            op,
        )
    }
}

#[pyclass(
    name = "AttenuationSlope",
    module = "pyaequitas._pyaequitas",
    frozen,
    from_py_object
)]
#[derive(Clone, Copy)]
pub(crate) struct PyAttenuationSlope(AttenuationSlope);

#[pymethods]
impl PyAttenuationSlope {
    #[new]
    #[pyo3(signature = (value, unit = "dB/(cm·MHz)"))]
    fn new(value: f64, unit: &str) -> PyResult<Self> {
        match unit {
            "dB/(cm·MHz)" | "dB/(cm*MHz)" => Ok(Self(
                LogRatioPerLengthPerFrequency::<f64, PowerRatio>::from_unit::<
                    DecibelPerCentimeterMegahertz,
                >(value)
                .square_law_amplitude(),
            )),
            "dB/(m·MHz)" | "dB/(m*MHz)" => Ok(Self(
                LogRatioPerLengthPerFrequency::<f64, PowerRatio>::from_unit::<
                    DecibelPerMeterMegahertz,
                >(value)
                .square_law_amplitude(),
            )),
            "Np/(m·Hz)" | "Np/(m*Hz)" => Ok(Self(
                AttenuationSlope::from_unit::<NeperPerMeterHertz>(value),
            )),
            _ => Err(invalid_unit(unit, "attenuation slope")),
        }
    }

    fn in_unit(slf: &Bound<'_, Self>, unit: &str) -> PyResult<f64> {
        match unit {
            "dB/(cm·MHz)" | "dB/(cm*MHz)" => Ok(slf
                .get()
                .0
                .square_law_power()
                .in_unit::<DecibelPerCentimeterMegahertz>()),
            "dB/(m·MHz)" | "dB/(m*MHz)" => Ok(slf
                .get()
                .0
                .square_law_power()
                .in_unit::<DecibelPerMeterMegahertz>()),
            "Np/(m·Hz)" | "Np/(m*Hz)" => Ok(slf.get().0.in_unit::<NeperPerMeterHertz>()),
            _ => Err(invalid_unit(unit, "attenuation slope")),
        }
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
        format!(
            "AttenuationSlope({}, 'dB/(cm·MHz)')",
            slf.get()
                .0
                .square_law_power()
                .in_unit::<DecibelPerCentimeterMegahertz>()
        )
    }

    fn __str__(slf: &Bound<'_, Self>) -> String {
        format!(
            "{} dB/(cm·MHz)",
            slf.get()
                .0
                .square_law_power()
                .in_unit::<DecibelPerCentimeterMegahertz>()
        )
    }

    fn __hash__(slf: &Bound<'_, Self>) -> u64 {
        hash_scalar(slf.get().0.in_unit::<NeperPerMeterHertz>()).rotate_left(7) ^ 4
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
            slf.get().0.in_unit::<NeperPerMeterHertz>(),
            rhs.0.in_unit::<NeperPerMeterHertz>(),
            op,
        )
    }
}

fn invalid_unit(unit: &str, kind: &str) -> PyErr {
    PyValueError::new_err(format!("unit '{unit}' is invalid for an {kind}"))
}
