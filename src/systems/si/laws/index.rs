//! Index-space coordinates, index offsets, and physical grid spacing.
//!
//! [`IndexPosition`] is an affine point in dimensionless pixel or voxel index
//! units; its interval is [`IndexOffset`], and [`GridSpacing`] is the physical
//! length per index step. The four [`MultiplyDimension`]/[`DivideDimension`]
//! rules below drive `Quantity`'s `Mul` and `Div` implementations so that
//! scaling an offset by spacing yields a [`Length`] and dividing a [`Length`]
//! by spacing or offset recovers the index-space partner instead of erasing its
//! semantic tag. All three types intentionally opt out of
//! `NormalizingSemantics`; convert with [`IndexOffset::value`] or
//! [`GridSpacing::length`] for general dimensionless or length algebra.

use core::ops::{Add, Div, Mul, Sub};

use crate::dimension::{DivideDimension, MultiplyDimension};

use super::super::{
    dimensions,
    quantities::{Dimensionless, GridSpacing, IndexOffset, IndexPosition, Length, Position},
};

impl MultiplyDimension<dimensions::GridSpacing> for dimensions::IndexOffset {
    type Output = dimensions::Length;
}

impl MultiplyDimension<dimensions::IndexOffset> for dimensions::GridSpacing {
    type Output = dimensions::Length;
}

impl DivideDimension<dimensions::GridSpacing> for dimensions::Length {
    type Output = dimensions::IndexOffset;
}

impl DivideDimension<dimensions::IndexOffset> for dimensions::Length {
    type Output = dimensions::GridSpacing;
}

impl DivideDimension<dimensions::IndexOffset> for dimensions::IndexOffset {
    type Output = dimensions::Dimensionless;
}

impl DivideDimension<dimensions::GridSpacing> for dimensions::GridSpacing {
    type Output = dimensions::Dimensionless;
}

impl MultiplyDimension<dimensions::Dimensionless> for dimensions::IndexOffset {
    type Output = dimensions::IndexOffset;
}

impl MultiplyDimension<dimensions::IndexOffset> for dimensions::Dimensionless {
    type Output = dimensions::IndexOffset;
}

impl DivideDimension<dimensions::Dimensionless> for dimensions::IndexOffset {
    type Output = dimensions::IndexOffset;
}

impl MultiplyDimension<dimensions::Dimensionless> for dimensions::GridSpacing {
    type Output = dimensions::GridSpacing;
}

impl MultiplyDimension<dimensions::GridSpacing> for dimensions::Dimensionless {
    type Output = dimensions::GridSpacing;
}

impl DivideDimension<dimensions::Dimensionless> for dimensions::GridSpacing {
    type Output = dimensions::GridSpacing;
}

impl MultiplyDimension<dimensions::GridSpacing> for dimensions::GridSpacing {
    type Output = dimensions::Area;
}

impl<T> IndexPosition<T> {
    /// Construct an index position measured as `offset` from index zero.
    #[inline]
    #[must_use]
    pub fn from_origin(offset: IndexOffset<T>) -> Self {
        Self::from_base(offset.into_base())
    }

    /// Extract the signed offset of this index position from index zero.
    #[inline]
    #[must_use]
    pub fn offset_from_origin(self) -> IndexOffset<T> {
        IndexOffset::from_base(self.into_base())
    }

    /// Map this index position to physical coordinates: `origin + index * spacing`.
    #[inline]
    #[must_use]
    pub fn to_position(self, origin: Position<T>, spacing: GridSpacing<T>) -> Position<T>
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        origin + self.offset_from_origin() * spacing
    }
}

impl<T> Position<T> {
    /// Construct a physical position measured as `offset` from the frame origin.
    #[inline]
    #[must_use]
    pub fn from_origin(offset: Length<T>) -> Self {
        Self::from_base(offset.into_base())
    }

    /// Extract the signed displacement of this position from the frame origin.
    #[inline]
    #[must_use]
    pub fn offset_from_origin(self) -> Length<T> {
        Length::from_base(self.into_base())
    }

    /// Map this physical position to index space: `(self - origin) / spacing`.
    #[inline]
    #[must_use]
    pub fn to_index(self, origin: Position<T>, spacing: GridSpacing<T>) -> IndexPosition<T>
    where
        T: Sub<Output = T> + Div<Output = T>,
    {
        IndexPosition::from_origin((self - origin) / spacing)
    }
}

impl<T> GridSpacing<T> {
    /// Tag a physical step length as a per-index grid spacing.
    #[inline]
    #[must_use]
    pub fn from_length(length: Length<T>) -> Self {
        Self::from_base(length.into_base())
    }

    /// Unwrap this grid spacing into the physical length of one index step.
    #[inline]
    #[must_use]
    pub fn length(self) -> Length<T> {
        Length::from_base(self.into_base())
    }
}

impl<T> IndexOffset<T> {
    /// Tag a dimensionless count as an index offset.
    #[inline]
    #[must_use]
    pub fn from_value(value: Dimensionless<T>) -> Self {
        Self::from_base(value.into_base())
    }

    /// View this index offset as an untagged dimensionless count.
    #[inline]
    #[must_use]
    pub fn value(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base())
    }
}
