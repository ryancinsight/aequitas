use crate::{RuntimeDimension, StaticDimension};
use aequitas::Quantity;
use core::ops::Deref;

/// A scalar or homogeneous buffer in canonical SI units, with one exact
/// dimension shared by all its values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeQuantity<V> {
    value: V,
    dimension: RuntimeDimension,
}

impl<V> RuntimeQuantity<V> {
    /// Attach a runtime dimension to data expressed in its coherent SI units.
    pub const fn from_base(value: V, dimension: RuntimeDimension) -> Self {
        Self { value, dimension }
    }

    /// Physical dimension of the value or every element in the buffer.
    pub const fn dimension(&self) -> &RuntimeDimension {
        &self.dimension
    }

    /// Borrow the coherent SI value.
    pub const fn as_base(&self) -> &V {
        &self.value
    }

    /// Move the coherent SI value out of the quantity.
    pub fn into_base(self) -> V {
        self.value
    }

    /// Borrow the underlying slice or other dereference target with its units.
    ///
    /// Prefer [`Self::as_deref_ref`] to borrow the dimension without cloning
    /// its rational exponents.
    pub fn as_deref(&self) -> RuntimeQuantity<&V::Target>
    where
        V: Deref,
    {
        RuntimeQuantity::from_base(&self.value, self.dimension.clone())
    }

    /// Borrow the underlying slice or other dereference target together with a
    /// borrowed dimension, avoiding any `Rational`/`BigInt` exponent clones.
    #[must_use]
    pub fn as_deref_ref(&self) -> RuntimeQuantityRef<'_, V::Target>
    where
        V: Deref,
    {
        RuntimeQuantityRef {
            value: &self.value,
            dimension: &self.dimension,
        }
    }
}

/// Borrowed view of a coherent SI value or slice and its runtime dimension.
#[derive(Debug, Eq, Hash, PartialEq)]
pub struct RuntimeQuantityRef<'a, V: ?Sized> {
    value: &'a V,
    dimension: &'a RuntimeDimension,
}

impl<V: ?Sized> Clone for RuntimeQuantityRef<'_, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V: ?Sized> Copy for RuntimeQuantityRef<'_, V> {}

impl<'a, V: ?Sized> RuntimeQuantityRef<'a, V> {
    /// Physical dimension of the borrowed value or every element in the slice.
    #[must_use]
    pub const fn dimension(&self) -> &'a RuntimeDimension {
        self.dimension
    }

    /// Borrow the coherent SI value or slice.
    #[must_use]
    pub const fn as_base(&self) -> &'a V {
        self.value
    }

    /// Clone the borrowed dimension into an owned `RuntimeQuantity<&'a V>`.
    #[must_use]
    pub fn to_owned_dimension(&self) -> RuntimeQuantity<&'a V> {
        RuntimeQuantity::from_base(self.value, self.dimension.clone())
    }
}

impl<V, D: StaticDimension> From<Quantity<V, D>> for RuntimeQuantity<V> {
    fn from(value: Quantity<V, D>) -> Self {
        Self::from_base(value.into_base(), RuntimeDimension::of::<D>())
    }
}
