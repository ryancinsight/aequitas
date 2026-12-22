//! Non-normalizing `Position` and index-space product/quotient rules.
//!
//! Mirrors `src/systems/si/laws/index.rs` and `PositionSemantics` so Python
//! runtime arithmetic and generated `.pyi` stubs agree with Rust.

use aequitas::systems::si::dimensions;
use pyo3::{exceptions::PyValueError, prelude::*};

use crate::tag::{DimensionTag, TaggedDimension};

pub(super) fn is_position(tag: DimensionTag) -> bool {
    tag == dimensions::Position::TAG
}

pub(super) fn is_index_point(tag: DimensionTag) -> bool {
    tag == dimensions::IndexPosition::TAG
}

pub(super) fn is_index_linear(tag: DimensionTag) -> bool {
    tag == dimensions::IndexOffset::TAG || tag == dimensions::GridSpacing::TAG
}

pub(super) fn is_non_normalizing(tag: DimensionTag) -> bool {
    is_position(tag) || is_index_point(tag) || is_index_linear(tag)
}

pub(super) fn combine_product(left: DimensionTag, right: DimensionTag) -> PyResult<DimensionTag> {
    if is_position(left) || is_position(right) {
        return Err(PyValueError::new_err("cannot multiply a position"));
    }
    if is_index_point(left) || is_index_point(right) {
        return Err(PyValueError::new_err("cannot multiply an index position"));
    }
    if is_index_linear(left) || is_index_linear(right) {
        let offset = dimensions::IndexOffset::TAG;
        let spacing = dimensions::GridSpacing::TAG;
        let dimensionless = dimensions::Dimensionless::TAG;
        return match (left, right) {
            (l, r) if (l == offset && r == spacing) || (l == spacing && r == offset) => {
                Ok(dimensions::Length::TAG)
            }
            (l, r) if l == spacing && r == spacing => Ok(dimensions::Area::TAG),
            (l, r) if l == offset && r == dimensionless => Ok(offset),
            (l, r) if l == dimensionless && r == offset => Ok(offset),
            (l, r) if l == spacing && r == dimensionless => Ok(spacing),
            (l, r) if l == dimensionless && r == spacing => Ok(spacing),
            _ => Err(PyValueError::new_err(
                "index offset and grid spacing only multiply with each other, grid spacing, or dimensionless",
            )),
        };
    }
    left.multiply(right)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

pub(super) fn combine_quotient(left: DimensionTag, right: DimensionTag) -> PyResult<DimensionTag> {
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
        let dimensionless = dimensions::Dimensionless::TAG;
        return match (left, right) {
            (l, r) if l == length && r == spacing => Ok(offset),
            (l, r) if l == length && r == offset => Ok(spacing),
            (l, r) if l == offset && r == offset => Ok(dimensionless),
            (l, r) if l == spacing && r == spacing => Ok(dimensionless),
            (l, r) if l == offset && r == dimensionless => Ok(offset),
            (l, r) if l == spacing && r == dimensionless => Ok(spacing),
            _ => Err(PyValueError::new_err(
                "index offset and grid spacing only divide length, themselves, or dimensionless",
            )),
        };
    }
    left.divide(right)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}
