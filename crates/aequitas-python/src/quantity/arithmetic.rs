//! Dimensional arithmetic on the Python side.
//!
//! Every operation here has a type-level counterpart in Aequitas. Addition
//! normally requires identical dimensions. Temperature, position, absolute
//! pressure, and index position delegate to the provider's affine operators: a
//! point plus an interval is a point, and two points subtract to the interval.
//! Multiplying or dividing by a quantity combines exponents and normalizes the
//! semantic marker, matching `MultiplyDimension` and `DivideDimension`, except
//! non-normalizing types: `Position` and `IndexPosition` reject all
//! multiplication, division, powers, roots, reciprocals, and unary negation;
//! `ThermodynamicTemperature` and `AbsolutePressure` also reject unary
//! negation; `IndexOffset` and `GridSpacing` only combine with each other or
//! divide `Length`, and reject powers, roots, and reciprocals. Scaling by a
//! bare number keeps the dimension, marker included, except for a position or
//! index position, which are not scalable. What `rustc` rejects at compile time
//! this module raises at call time.

use aequitas::systems::si::dimensions;
use pyo3::exceptions::{PyValueError, PyZeroDivisionError};
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyFloat, PyInt};

use super::classes::Classed;
use super::model::PyQuantity;
use super::wire::extract_quantity;
use crate::consumer::carries_protocol;
use crate::tag::{DimensionTag, TaggedDimension};

struct AffineAxes {
    point: DimensionTag,
    interval: DimensionTag,
    /// Plural noun in "cannot add two …".
    point_plural: &'static str,
    /// Singular noun in "cannot subtract … from …".
    point_singular: &'static str,
    /// Interval noun in that same sentence.
    interval_phrase: &'static str,
}

const AFFINE: &[AffineAxes] = &[
    AffineAxes {
        point: dimensions::ThermodynamicTemperature::TAG,
        interval: dimensions::TemperatureDifference::TAG,
        point_plural: "absolute temperatures",
        point_singular: "an absolute temperature",
        interval_phrase: "a temperature interval",
    },
    AffineAxes {
        point: dimensions::Position::TAG,
        interval: dimensions::Length::TAG,
        point_plural: "positions",
        point_singular: "a position",
        interval_phrase: "a length",
    },
    AffineAxes {
        point: dimensions::AbsolutePressure::TAG,
        interval: dimensions::PressureDifference::TAG,
        point_plural: "absolute pressures",
        point_singular: "an absolute pressure",
        interval_phrase: "a pressure difference",
    },
    AffineAxes {
        point: dimensions::IndexPosition::TAG,
        interval: dimensions::IndexOffset::TAG,
        point_plural: "index positions",
        point_singular: "an index position",
        interval_phrase: "an index offset",
    },
];

fn affine_axes(left: DimensionTag, right: DimensionTag) -> Option<&'static AffineAxes> {
    AFFINE.iter().find(|axes| {
        (left == axes.point || left == axes.interval)
            && (right == axes.point || right == axes.interval)
    })
}

fn affine_add(
    left: DimensionTag,
    right: DimensionTag,
    lhs: f64,
    rhs: f64,
) -> Option<PyResult<Classed>> {
    let axes = affine_axes(left, right)?;
    Some(match (left == axes.point, right == axes.point) {
        (true, true) => Err(PyValueError::new_err(format!(
            "cannot add two {}",
            axes.point_plural
        ))),
        (true, false) | (false, true) => Ok(PyQuantity::from_base(lhs + rhs, axes.point).into()),
        (false, false) => Ok(PyQuantity::from_base(lhs + rhs, axes.interval).into()),
    })
}

fn affine_sub(
    left: DimensionTag,
    right: DimensionTag,
    lhs: f64,
    rhs: f64,
) -> Option<PyResult<Classed>> {
    let axes = affine_axes(left, right)?;
    Some(match (left == axes.point, right == axes.point) {
        (true, false) => Ok(PyQuantity::from_base(lhs - rhs, axes.point).into()),
        (false, true) => Err(PyValueError::new_err(format!(
            "cannot subtract {} from {}",
            axes.point_singular, axes.interval_phrase
        ))),
        (true, true) | (false, false) => Ok(PyQuantity::from_base(lhs - rhs, axes.interval).into()),
    })
}

/// A binary operation was given operands of incompatible dimension.
fn mismatch(op: &str, left: DimensionTag, right: DimensionTag) -> PyErr {
    PyValueError::new_err(format!(
        "cannot {op} `{left}` and `{right}`: dimensions differ"
    ))
}

/// Either a quantity or a bare number, as accepted by scalar-tolerant operators.
enum Operand {
    Quantity(PyQuantity),
    Scalar(f64),
}

impl Operand {
    /// A bare `float`/`int` is a dimensionless scalar; an object carrying
    /// the quantity protocol is a quantity; only an object without the
    /// protocol is read through `__float__`.
    ///
    /// The protocol must be consulted before `__float__`: a quantity type
    /// may define both (pint's defines `__float__`), and reading one as a
    /// scalar keeps its magnitude and drops its dimension, so `length * time`
    /// came back a length without an error. `Dimensioned<D>` had the same
    /// order and was corrected in #58.
    ///
    /// The two exact-type arms are the fast paths, not a semantic choice: a
    /// native quantity needs no attribute lookup, and an exact `float` or
    /// `int` cannot carry the protocol attributes.
    fn parse(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        if let Ok(native) = value.cast::<PyQuantity>() {
            return Ok(Self::Quantity(*native.get()));
        }
        if value.is_exact_instance_of::<PyFloat>() || value.is_exact_instance_of::<PyInt>() {
            return value.extract::<f64>().map(Self::Scalar);
        }
        if !carries_protocol(value.as_borrowed())
            && let Ok(scalar) = value.extract::<f64>()
        {
            return Ok(Self::Scalar(scalar));
        }
        // Conforming, or neither a quantity nor a number: the protocol read
        // yields the quantity or the diagnostic naming what was expected.
        extract_quantity(value).map(Self::Quantity)
    }

    /// View as a quantity, treating a bare scalar as dimensionless.
    fn as_quantity(&self) -> PyQuantity {
        match *self {
            Self::Quantity(quantity) => quantity,
            Self::Scalar(scalar) => PyQuantity::from_base(scalar, DimensionTag::DIMENSIONLESS),
        }
    }
}

fn is_position(tag: DimensionTag) -> bool {
    tag == dimensions::Position::TAG
}

fn is_index_point(tag: DimensionTag) -> bool {
    tag == dimensions::IndexPosition::TAG
}

fn is_index_linear(tag: DimensionTag) -> bool {
    tag == dimensions::IndexOffset::TAG || tag == dimensions::GridSpacing::TAG
}

fn is_non_normalizing(tag: DimensionTag) -> bool {
    is_position(tag) || is_index_point(tag) || is_index_linear(tag)
}

fn combine_product(left: DimensionTag, right: DimensionTag) -> PyResult<DimensionTag> {
    if is_position(left) || is_position(right) {
        return Err(PyValueError::new_err("cannot multiply a position"));
    }
    if is_index_point(left) || is_index_point(right) {
        return Err(PyValueError::new_err("cannot multiply an index position"));
    }
    if is_index_linear(left) || is_index_linear(right) {
        let offset = dimensions::IndexOffset::TAG;
        let spacing = dimensions::GridSpacing::TAG;
        return if (left == offset && right == spacing) || (left == spacing && right == offset) {
            Ok(dimensions::Length::TAG)
        } else {
            Err(PyValueError::new_err(
                "index offset and grid spacing only multiply with each other to yield length",
            ))
        };
    }
    left.multiply(right)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

fn combine_quotient(left: DimensionTag, right: DimensionTag) -> PyResult<DimensionTag> {
    if is_position(left) || is_position(right) {
        return Err(PyValueError::new_err("cannot divide a position"));
    }
    if is_index_point(left) || is_index_point(right) {
        return Err(PyValueError::new_err("cannot divide an index position"));
    }
    if is_index_linear(left) || is_index_linear(right) {
        let length = dimensions::Length::TAG;
        let offset = dimensions::IndexOffset::TAG;
        let spacing = dimensions::GridSpacing::TAG;
        return match (left, right) {
            (l, r) if l == length && r == spacing => Ok(offset),
            (l, r) if l == length && r == offset => Ok(spacing),
            _ => Err(PyValueError::new_err(
                "index offset and grid spacing only divide length to yield their index-space partner",
            )),
        };
    }
    left.divide(right)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

#[pymethods]
impl PyQuantity {
    pub(crate) fn __add__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let rhs = extract_quantity(other)?;
        let (left, right) = (self.base_value(), rhs.base_value());
        let (lhs, rhs_tag) = (self.tag(), rhs.tag());
        if let Some(combined) = affine_add(lhs, rhs_tag, left, right) {
            return combined;
        }
        if lhs == rhs_tag {
            Ok(Self::from_base(left + right, lhs).into())
        } else {
            Err(mismatch("add", lhs, rhs_tag))
        }
    }

    pub(crate) fn __radd__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        self.__add__(other)
    }

    pub(crate) fn __sub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let rhs = extract_quantity(other)?;
        let (left, right) = (self.base_value(), rhs.base_value());
        let (lhs, rhs_tag) = (self.tag(), rhs.tag());
        if let Some(combined) = affine_sub(lhs, rhs_tag, left, right) {
            return combined;
        }
        if lhs == rhs_tag {
            Ok(Self::from_base(left - right, lhs).into())
        } else {
            Err(mismatch("subtract", lhs, rhs_tag))
        }
    }

    pub(crate) fn __rsub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let lhs = extract_quantity(other)?;
        let (left, right) = (lhs.base_value(), self.base_value());
        let (lhs_tag, rhs_tag) = (lhs.tag(), self.tag());
        if let Some(combined) = affine_sub(lhs_tag, rhs_tag, left, right) {
            return combined;
        }
        if lhs_tag == rhs_tag {
            Ok(Self::from_base(left - right, lhs_tag).into())
        } else {
            Err(mismatch("subtract", lhs_tag, rhs_tag))
        }
    }

    /// Scaling by a bare number keeps the dimension, marker included:
    /// `Quantity<T, D> * T` is `Quantity<T, D>` in Aequitas, so a stress times
    /// two is still a stress. Only a quantity operand combines dimensions.
    pub(crate) fn __mul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let (factor, tag) = match Operand::parse(other)? {
            Operand::Scalar(scalar) => {
                if self.tag() == dimensions::Position::TAG {
                    return Err(PyValueError::new_err("cannot scale a position by a number"));
                }
                if is_index_point(self.tag()) {
                    return Err(PyValueError::new_err(
                        "cannot scale an index position by a number",
                    ));
                }
                (scalar, self.tag())
            }
            Operand::Quantity(rhs) => (rhs.base_value(), combine_product(self.tag(), rhs.tag())?),
        };
        Ok(Self::from_base(self.base_value() * factor, tag).into())
    }

    /// Multiplication is commutative, so a scalar on the left routes here.
    pub(crate) fn __rmul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        self.__mul__(other)
    }

    /// Division by a bare number keeps the dimension, as `Div<T>` does in
    /// Aequitas; division by a quantity combines dimensions.
    pub(crate) fn __truediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let (divisor, tag) = match Operand::parse(other)? {
            Operand::Scalar(scalar) => {
                if self.tag() == dimensions::Position::TAG {
                    return Err(PyValueError::new_err("cannot scale a position by a number"));
                }
                if is_index_point(self.tag()) {
                    return Err(PyValueError::new_err(
                        "cannot scale an index position by a number",
                    ));
                }
                (scalar, self.tag())
            }
            Operand::Quantity(rhs) => (rhs.base_value(), combine_quotient(self.tag(), rhs.tag())?),
        };
        if divisor == 0.0 {
            return Err(PyZeroDivisionError::new_err("division by a zero quantity"));
        }
        Ok(Self::from_base(self.base_value() / divisor, tag).into())
    }

    /// Division is not commutative: a scalar on the left divides by this
    /// quantity, so the dimension inverts.
    pub(crate) fn __rtruediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Classed> {
        let lhs = Operand::parse(other)?.as_quantity();
        let tag = combine_quotient(lhs.tag(), self.tag())?;
        if self.base_value() == 0.0 {
            return Err(PyZeroDivisionError::new_err("division by a zero quantity"));
        }
        Ok(Self::from_base(lhs.base_value() / self.base_value(), tag).into())
    }

    pub(crate) fn __neg__(&self) -> PyResult<Classed> {
        if let Some(axes) = AFFINE.iter().find(|axes| axes.point == self.tag()) {
            return Err(PyValueError::new_err(format!(
                "cannot negate {}",
                axes.point_singular
            )));
        }
        Ok(Self::from_base(-self.base_value(), self.tag()).into())
    }

    pub(crate) fn __pos__(&self) -> Classed {
        (*self).into()
    }

    pub(crate) fn __abs__(&self) -> Classed {
        Self::from_base(self.base_value().abs(), self.tag()).into()
    }

    /// Integer powers only.
    ///
    /// A fractional power would produce a dimension the exponent vector cannot
    /// hold, which is the same reason Aequitas offers `sqrt`/`cbrt` over exact
    /// divisions rather than a general `powf`.
    pub(crate) fn __pow__(
        &self,
        exponent: &Bound<'_, PyAny>,
        modulo: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Classed> {
        if is_non_normalizing(self.tag()) {
            return Err(PyValueError::new_err(
                "cannot raise a position or index-space quantity to a power",
            ));
        }
        if modulo.is_some() {
            return Err(PyValueError::new_err(
                "modular exponentiation is not defined for a physical quantity",
            ));
        }
        if !exponent.is_instance_of::<pyo3::types::PyInt>() {
            return Err(PyValueError::new_err(
                "a quantity may be raised only to an integer power; use `sqrt` \
                 or `cbrt` for exact roots",
            ));
        }
        let power = exponent
            .extract::<i32>()
            .map_err(|_| PyValueError::new_err(format!("exponent {exponent} is out of range")))?;
        let tag = self
            .tag()
            .powi_checked(power)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        if power < 0 && self.base_value() == 0.0 {
            return Err(PyZeroDivisionError::new_err(
                "zero quantity cannot be raised to a negative power",
            ));
        }
        Ok(Self::from_base(self.base_value().powi(power), tag).into())
    }

    /// Square root, defined when every exponent is even.
    ///
    /// Runtime image of `SqrtDimension`, which has no impl for dimensions
    /// whose exponents do not halve exactly.
    pub(crate) fn sqrt(&self) -> PyResult<Classed> {
        if is_non_normalizing(self.tag()) {
            return Err(PyValueError::new_err(
                "cannot take the square root of a position or index-space quantity",
            ));
        }
        let tag = self
            .tag()
            .root(2)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        Ok(Self::from_base(self.base_value().sqrt(), tag).into())
    }

    /// Cube root, defined when every exponent is a multiple of three.
    ///
    /// Sign-preserving, matching Aequitas' `cbrt`: the cube root of a negative
    /// volume is a negative length.
    pub(crate) fn cbrt(&self) -> PyResult<Classed> {
        if is_non_normalizing(self.tag()) {
            return Err(PyValueError::new_err(
                "cannot take the cube root of a position or index-space quantity",
            ));
        }
        let tag = self
            .tag()
            .root(3)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        Ok(Self::from_base(self.base_value().cbrt(), tag).into())
    }

    /// Multiplicative inverse.
    pub(crate) fn reciprocal(&self) -> PyResult<Classed> {
        if is_non_normalizing(self.tag()) {
            return Err(PyValueError::new_err(
                "cannot take the reciprocal of a position or index-space quantity",
            ));
        }
        if self.base_value() == 0.0 {
            return Err(PyZeroDivisionError::new_err(
                "reciprocal of a zero quantity",
            ));
        }
        let tag = self
            .tag()
            .reciprocal()
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        Ok(Self::from_base(self.base_value().recip(), tag).into())
    }

    pub(crate) fn __richcmp__(
        &self,
        other: &Bound<'_, PyAny>,
        op: pyo3::basic::CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let py = other.py();
        let Ok(rhs) = extract_quantity(other) else {
            return Ok(py.NotImplemented());
        };
        if self.tag() != rhs.tag() {
            return match op {
                pyo3::basic::CompareOp::Eq => Ok(false.into_pyobject(py)?.to_owned().into()),
                pyo3::basic::CompareOp::Ne => Ok(true.into_pyobject(py)?.to_owned().into()),
                _ => Err(mismatch("order", self.tag(), rhs.tag())),
            };
        }
        let ordering = self.base_value().partial_cmp(&rhs.base_value());
        let result = match op {
            pyo3::basic::CompareOp::Eq => matches!(ordering, Some(core::cmp::Ordering::Equal)),
            pyo3::basic::CompareOp::Ne => !matches!(ordering, Some(core::cmp::Ordering::Equal)),
            _ => op.matches(
                ordering
                    .ok_or_else(|| PyValueError::new_err("comparison against NaN is undefined"))?,
            ),
        };
        Ok(result.into_pyobject(py)?.to_owned().into())
    }
}
