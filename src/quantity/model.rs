use core::{fmt, marker::PhantomData};

/// Physical quantity with scalar value `T` and type-level dimension `D`.
///
/// Values are stored in the base unit of `D`. For a
/// [`Dimension`](crate::dimension::Dimension) that is the coherent SI unit. For
/// a [`Local`](crate::dimension::Local) dimension it is the unit that the owner
/// of the number states at run time, and only a
/// [`LocalUnit`](crate::unit::LocalUnit) relates it to SI.
///
/// `D` is carried by [`PhantomData`] and occupies no storage, so this type has
/// the size and alignment of `T`. The `serde` feature writes the stored number
/// alone, so whoever writes local quantities has to write their unit as well.
#[repr(transparent)]
pub struct Quantity<T, D> {
    pub(super) value: T,
    pub(super) dimension: PhantomData<D>,
}

impl<T, D> Quantity<T, D> {
    /// Construct a quantity from a value already expressed in the base unit of
    /// `D`.
    #[inline]
    #[must_use]
    pub const fn from_base(value: T) -> Self {
        Self {
            value,
            dimension: PhantomData,
        }
    }

    /// Borrow the value in the base unit of `D` without conversion.
    #[inline]
    #[must_use]
    pub const fn as_base(&self) -> &T {
        &self.value
    }

    /// Mutably borrow the value in the base unit of `D`.
    ///
    /// For an array or buffer, this gives a numerical kernel direct access to
    /// its existing storage. Each write must use the base unit of `D`.
    #[inline]
    #[must_use]
    pub const fn as_base_mut(&mut self) -> &mut T {
        &mut self.value
    }

    /// Move the value out in the base unit of `D`.
    #[inline]
    #[must_use]
    pub fn into_base(self) -> T {
        self.value
    }
}

// Manual structural implementations avoid imposing irrelevant trait bounds on
// the zero-sized dimension parameter.
impl<T: Copy, D> Copy for Quantity<T, D> {}

impl<T: Clone, D> Clone for Quantity<T, D> {
    #[inline]
    fn clone(&self) -> Self {
        Self::from_base(self.value.clone())
    }
}

impl<T: Default, D> Default for Quantity<T, D> {
    #[inline]
    fn default() -> Self {
        Self::from_base(T::default())
    }
}

impl<T: fmt::Debug, D> fmt::Debug for Quantity<T, D> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Quantity")
            .field(&self.value)
            .finish()
    }
}

impl<T: PartialEq, D> PartialEq for Quantity<T, D> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T: Eq, D> Eq for Quantity<T, D> {}

impl<T: PartialOrd, D> PartialOrd for Quantity<T, D> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl<T: Ord, D> Ord for Quantity<T, D> {
    #[inline]
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T: core::hash::Hash, D> core::hash::Hash for Quantity<T, D> {
    #[inline]
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
