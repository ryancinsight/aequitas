//! The dimension-checked extractor a consumer binds its arguments to.

use core::marker::PhantomData;

use aequitas::Quantity;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt};
use pyo3::{Borrowed, FromPyObject};

use super::finiteness::{Finite, Finiteness};
use super::value::{missing_protocol, try_read};
use crate::tag::TaggedDimension;

/// A parameter accepting a base-unit float or a quantity of dimension `D`.
///
/// The float arm carries an already-published contract forward: a consumer
/// whose signature was `f64` in canonical SI base units keeps accepting every
/// finite magnitude it accepted before, unconverted. The quantity arm is the
/// addition, and its dimension is checked -- passing a time where a length
/// belongs raises rather than silently scaling.
///
/// What the float arm no longer accepts is a magnitude that is not a value:
/// both arms reject `NaN`, and infinity extracts only under [`MayBeInfinite`],
/// for a parameter that publishes it as a sentinel. That is a deliberate
/// tightening, not a preserved contract -- a caller passing `float('nan')`
/// used to be forwarded and now raises. Without this the binding layer forwards a
/// non-finite number into a computation that returns one, which is how a
/// self-heating power came back as `NaN` from a `NaN` drive voltage.
///
/// [`MayBeInfinite`]: super::MayBeInfinite
///
/// `D` is a type-level Aequitas dimension, so the expected tag is a constant
/// and the check is a comparison of two 8-byte values.
///
/// ```ignore
/// #[pyfunction]
/// fn focus(radius: Dimensioned<dimensions::Length>) -> f64 {
///     let radius: Length<f64> = radius.quantity();
///     // ...
/// }
/// ```
#[derive(Debug)]
pub struct Dimensioned<D, F = Finite> {
    base: f64,
    dimension: PhantomData<D>,
    finiteness: PhantomData<F>,
}

impl<D, F> Dimensioned<D, F> {
    /// Construct from a magnitude already in canonical SI base units.
    #[must_use]
    pub const fn from_base(base: f64) -> Self {
        Self {
            base,
            dimension: PhantomData,
            finiteness: PhantomData,
        }
    }

    /// The magnitude in canonical SI base units.
    #[must_use]
    pub const fn base(&self) -> f64 {
        self.base
    }

    /// The typed Aequitas quantity.
    ///
    /// The point of the extractor: past this call the value is dimensioned in
    /// the Rust type system again, and the binding layer is the only place a
    /// bare number existed.
    #[must_use]
    pub const fn quantity(&self) -> Quantity<f64, D> {
        Quantity::from_base(self.base)
    }
}

impl<D, F> Clone for Dimensioned<D, F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D, F> Copy for Dimensioned<D, F> {}

impl<'py, D, F> FromPyObject<'_, 'py> for Dimensioned<D, F>
where
    D: TaggedDimension,
    F: Finiteness,
{
    type Error = PyErr;

    fn extract(object: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        // Exact `float` and `int` cannot carry the protocol attributes.
        if object.is_exact_instance_of::<PyFloat>() || object.is_exact_instance_of::<PyInt>() {
            return Self::checked(object.extract::<f64>()?);
        }

        // The protocol is checked before `__float__`, and read in a single pass.
        // A quantity type may define `__float__` (pint's does), so trying the
        // number first would discard its dimension.
        if let Some((base, tag)) = try_read(&object)? {
            let expected = <D as TaggedDimension>::TAG;
            if tag != expected {
                return Err(PyValueError::new_err(format!(
                    "expected a quantity of `{expected}`, got `{tag}`"
                )));
            }
            return Self::checked(base);
        }

        if let Ok(base) = object.extract::<f64>() {
            return Self::checked(base);
        }

        Err(missing_protocol(&object)?)
    }
}

impl<D, F> Dimensioned<D, F>
where
    D: TaggedDimension,
    F: Finiteness,
{
    /// The magnitude, or a rejection naming the dimension and what it admits.
    fn checked(base: f64) -> Result<Self, PyErr> {
        if base.is_nan() || (base.is_infinite() && !F::ALLOWS_INFINITE) {
            let expected = <D as TaggedDimension>::TAG;
            return Err(PyValueError::new_err(format!(
                "`{expected}` requires {}, got `{base}`",
                F::ADMITS
            )));
        }
        Ok(Self::from_base(base))
    }
}
