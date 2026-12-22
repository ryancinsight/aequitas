//! Unit-aware display for physical quantities.
//!
//! [`UnitDisplay`] formats a quantity's value in a chosen linear unit together
//! with that unit's symbol or compound expression, e.g. `"5.2 m/s"`.
//! [`AffineDisplay`] does the same for an [`AffineUnit`] such as
//! `DegreeCelsius` or `DegreeFahrenheit`, e.g. `"37 °C"`.
//! The value is materialized via [`Quantity::in_unit`] or
//! [`Quantity::in_affine_unit`] so the printed number is expressed in the
//! requested unit rather than the canonical SI base unit.
//!
//! ```
//! use aequitas::quantity::{AffineDisplay, UnitDisplay};
//! use aequitas::systems::si::{
//!     quantities::{ThermodynamicTemperature, Velocity},
//!     units::{Celsius, MeterPerSecond},
//! };
//! let v = Velocity::from_base(2.5);
//! assert_eq!(format!("{}", UnitDisplay::new(&v, MeterPerSecond)), "2.5 m/s");
//! let t = ThermodynamicTemperature::from_base(310.15_f64);
//! assert_eq!(format!("{}", AffineDisplay::new(&t, Celsius)), "37 °C");
//! ```

use core::fmt;

use eunomia::{RealField, UnitScalar};

use crate::unit::{AffineUnit, Unit};

use super::Quantity;

/// Formats a quantity's value in unit `U` with that unit's symbol.
///
/// The wrapper borrows the quantity and carries the unit type without storing
/// a marker value.
pub struct UnitDisplay<'a, T, D, U> {
    quantity: &'a Quantity<T, D>,
    unit: core::marker::PhantomData<U>,
}

impl<'a, T, D, U> UnitDisplay<'a, T, D, U> {
    /// Create a display wrapper for `quantity` expressed in unit `U`.
    #[inline]
    #[must_use]
    pub fn new(quantity: &'a Quantity<T, D>, _unit: U) -> Self {
        Self {
            quantity,
            unit: core::marker::PhantomData,
        }
    }
}

impl<T, D, U> Clone for UnitDisplay<'_, T, D, U> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            quantity: self.quantity,
            unit: core::marker::PhantomData,
        }
    }
}

impl<T, D, U> fmt::Display for UnitDisplay<'_, T, D, U>
where
    T: UnitScalar + fmt::Display,
    U: Unit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_unit::<U>();
        fmt::Display::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        U::fmt_symbol(formatter)
    }
}

impl<T, D, U> fmt::LowerExp for UnitDisplay<'_, T, D, U>
where
    T: UnitScalar + fmt::LowerExp,
    U: Unit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_unit::<U>();
        fmt::LowerExp::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        U::fmt_symbol(formatter)
    }
}

impl<T, D, U> fmt::UpperExp for UnitDisplay<'_, T, D, U>
where
    T: UnitScalar + fmt::UpperExp,
    U: Unit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_unit::<U>();
        fmt::UpperExp::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        U::fmt_symbol(formatter)
    }
}

impl<T, D, U> fmt::Debug for UnitDisplay<'_, T, D, U>
where
    T: UnitScalar + fmt::Display,
    U: Unit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

/// Formats a quantity's value in affine unit `U` with that unit's symbol.
///
/// The wrapper borrows the quantity and carries the unit marker without storing
/// a value. Unlike [`UnitDisplay`], it applies the unit's affine offset via
/// [`Quantity::in_affine_unit`], and requires `T: RealField` for the same
/// reason [`AffineUnit`] does.
pub struct AffineDisplay<'a, T, D, U> {
    quantity: &'a Quantity<T, D>,
    unit: core::marker::PhantomData<U>,
}

impl<'a, T, D, U> AffineDisplay<'a, T, D, U> {
    /// Create a display wrapper for `quantity` expressed in affine unit `U`.
    #[inline]
    #[must_use]
    pub fn new(quantity: &'a Quantity<T, D>, _unit: U) -> Self {
        Self {
            quantity,
            unit: core::marker::PhantomData,
        }
    }
}

impl<T, D, U> Clone for AffineDisplay<'_, T, D, U> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            quantity: self.quantity,
            unit: core::marker::PhantomData,
        }
    }
}

impl<T, D, U> fmt::Display for AffineDisplay<'_, T, D, U>
where
    T: UnitScalar + RealField + fmt::Display,
    U: AffineUnit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_affine_unit::<U>();
        fmt::Display::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        formatter.write_str(U::SYMBOL)
    }
}

impl<T, D, U> fmt::LowerExp for AffineDisplay<'_, T, D, U>
where
    T: UnitScalar + RealField + fmt::LowerExp,
    U: AffineUnit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_affine_unit::<U>();
        fmt::LowerExp::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        formatter.write_str(U::SYMBOL)
    }
}

impl<T, D, U> fmt::UpperExp for AffineDisplay<'_, T, D, U>
where
    T: UnitScalar + RealField + fmt::UpperExp,
    U: AffineUnit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.quantity.in_affine_unit::<U>();
        fmt::UpperExp::fmt(&value, formatter)?;
        formatter.write_str(" ")?;
        formatter.write_str(U::SYMBOL)
    }
}

impl<T, D> Quantity<T, D> {
    /// Wrap this quantity for formatting in linear unit `U`.
    #[inline]
    #[must_use]
    pub fn display<U>(&self, unit: U) -> UnitDisplay<'_, T, D, U> {
        UnitDisplay::new(self, unit)
    }

    /// Wrap this quantity for formatting in affine unit `U`.
    #[inline]
    #[must_use]
    pub fn display_affine<U>(&self, unit: U) -> AffineDisplay<'_, T, D, U> {
        AffineDisplay::new(self, unit)
    }
}

impl<T, D, U> fmt::Debug for AffineDisplay<'_, T, D, U>
where
    T: UnitScalar + RealField + fmt::Display,
    U: AffineUnit<D>,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}
