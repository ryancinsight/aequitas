//! Zero-copy slice views between raw storage and [`Quantity`] slices.
//!
//! Because [`Quantity<T, D>`] is `#[repr(transparent)]` over `T` with a
//! zero-sized [`PhantomData<D>`](core::marker::PhantomData) marker and imposes
//! no validity invariant beyond `T`, borrowing `&[T]` as `&[Quantity<T, D>]`
//! (and mutably in both directions) is sound without copying or allocation.
//!
//! These conversions are provided **only** on unconstrained [`Quantity<T, D>`]
//! storage — never on invariant-carrying wrappers such as
//! [`StandardHu`](crate::systems::ct::StandardHu),
//! [`Calibration`](crate::systems::si::Calibration), or level types. Note that
//! bounded semantic aliases such as
//! [`VolumeFraction`](crate::systems::si::quantities::VolumeFraction) and
//! [`NormalizedFrequency`](crate::systems::si::quantities::NormalizedFrequency)
//! are type aliases for [`Quantity<T, D>`]; callers holding values that must
//! satisfy domain bounds or finiteness invariants must validate before calling
//! `from_base_slice` / `from_base_slice_mut` and after mutating through
//! `as_base_slice_mut`.

use core::slice;

use super::Quantity;

impl<T, D> Quantity<T, D> {
    /// View a slice of values in the base unit of `D` as a slice of quantities
    /// without copying.
    ///
    /// Callers using type aliases that carry domain invariants by convention
    /// (such as `VolumeFraction` or `NormalizedFrequency`) must validate the
    /// values before wrapping them.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Quantity<T, D> is #[repr(transparent)] over T with ZST PhantomData<D>"
    )]
    pub const fn from_base_slice(raw: &[T]) -> &[Self] {
        // SAFETY: `Quantity<T, D>` is `#[repr(transparent)]` over `T` with a
        // zero-sized `PhantomData<D>`, so `Self` and `T` have identical size,
        // alignment, and layout (including for ZST `T`), and `Quantity<T, D>`
        // adds no value invariant. `raw` is a live, properly aligned slice of
        // `raw.len()` initialized `T` values whose byte length fits in `isize`.
        // The returned shared slice preserves `raw`'s lifetime and aliasing.
        unsafe { slice::from_raw_parts(raw.as_ptr().cast::<Self>(), raw.len()) }
    }

    /// Mutably view a slice of values in the base unit of `D` as a slice of
    /// quantities without copying.
    ///
    /// Each write through the returned slice must remain in the base unit of
    /// `D`. Callers using bounded semantic aliases must validate values
    /// before and after mutation.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Quantity<T, D> is #[repr(transparent)] over T with ZST PhantomData<D>"
    )]
    pub const fn from_base_slice_mut(raw: &mut [T]) -> &mut [Self] {
        // SAFETY: `Quantity<T, D>` is `#[repr(transparent)]` over `T` with a
        // zero-sized `PhantomData<D>`, so `Self` and `T` have identical size,
        // alignment, and layout (including for ZST `T`), and `Quantity<T, D>`
        // adds no value invariant. `raw` is a live, properly aligned, uniquely
        // borrowed slice of `raw.len()` initialized `T` values whose byte
        // length fits in `isize`. The returned mutable slice preserves `raw`'s
        // lifetime and exclusivity, and writing any valid `Self` writes a valid
        // `T`.
        unsafe { slice::from_raw_parts_mut(raw.as_mut_ptr().cast::<Self>(), raw.len()) }
    }

    /// View a slice of quantities as a slice of their values in the base unit of
    /// `D` without copying.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Quantity<T, D> is #[repr(transparent)] over T with ZST PhantomData<D>"
    )]
    pub const fn as_base_slice(values: &[Self]) -> &[T] {
        // SAFETY: `Quantity<T, D>` is `#[repr(transparent)]` over `T` with a
        // zero-sized `PhantomData<D>`, so `Self` and `T` have identical size,
        // alignment, and layout (including for ZST `T`). `values` is a live,
        // properly aligned slice of `values.len()` initialized `Self` values
        // whose inner `T` elements are initialized and valid, and whose byte
        // length fits in `isize`. The returned shared slice preserves `values`'
        // lifetime and aliasing.
        unsafe { slice::from_raw_parts(values.as_ptr().cast::<T>(), values.len()) }
    }

    /// Mutably view a slice of quantities as a slice of their values in the base
    /// unit of `D` without copying.
    ///
    /// Writes must remain in the base unit of `D`. Callers using bounded
    /// semantic aliases (such as `VolumeFraction` or `NormalizedFrequency`)
    /// must re-validate domain invariants after mutating through the returned
    /// slice.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Quantity<T, D> is #[repr(transparent)] over T with ZST PhantomData<D>"
    )]
    pub const fn as_base_slice_mut(values: &mut [Self]) -> &mut [T] {
        // SAFETY: `Quantity<T, D>` is `#[repr(transparent)]` over `T` with a
        // zero-sized `PhantomData<D>`, so `Self` and `T` have identical size,
        // alignment, and layout (including for ZST `T`), and `Quantity<T, D>`
        // adds no value invariant. `values` is a live, properly aligned,
        // uniquely borrowed slice of `values.len()` initialized `Self` values
        // whose byte length fits in `isize`. Writing any valid `T` yields a
        // valid `Self`. The returned mutable slice preserves `values`' lifetime
        // and exclusivity.
        unsafe { slice::from_raw_parts_mut(values.as_mut_ptr().cast::<T>(), values.len()) }
    }
}
