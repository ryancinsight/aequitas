//! Additive arithmetic for quantities whose dimension composes additively.
//!
//! `AdditiveDimension` admits linear quantities to addition and subtraction.
//! Every dimension whose semantic marker is declared additive has this
//! contract (base dimensions, angle, stress, torque, dose, ...; ADR 0005), and
//! the sum keeps the operands' marker, temperature differences included.
//! Absolute temperature is the one marker left out: it is a point on an
//! affine scale, and its relations to a temperature difference live in
//! `affine`.

use core::iter::Sum;
use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::{
    dimension::{AdditiveSemantics, Dimension, Local},
    quantity::Quantity,
};

pub(super) trait AdditiveDimension {}

impl<Length, Mass, Time, Current, Temperature, Amount, Luminosity, Semantics> AdditiveDimension
    for Dimension<Length, Mass, Time, Current, Temperature, Amount, Luminosity, Semantics>
where
    Semantics: AdditiveSemantics,
{
}

impl<D: AdditiveDimension> AdditiveDimension for Local<D> {}

/// Like quantities add and keep their semantic marker:
///
/// ```
/// use aequitas::systems::si::{quantities::{Angle, Stress}, units::{Pascal, Radian}};
///
/// let steered: Angle = Angle::from_unit::<Radian>(0.1_f64) + Angle::from_unit::<Radian>(0.2);
/// let superposed: Stress = Stress::from_unit::<Pascal>(1.0_f64) + Stress::from_unit::<Pascal>(2.0);
/// assert!((steered.into_base() - 0.3).abs() < 1e-15);
/// assert_eq!(superposed.into_base().to_bits(), 3.0_f64.to_bits());
/// ```
///
/// Two absolute temperatures are points on an affine scale and do not add:
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::ThermodynamicTemperature, units::Kelvin};
///
/// let t = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);
/// let _ = t + t;
/// ```
impl<T, D> Add for Quantity<T, D>
where
    D: AdditiveDimension,
    T: Add<Output = T>,
{
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::from_base(self.value + rhs.value)
    }
}

impl<T, D> AddAssign for Quantity<T, D>
where
    D: AdditiveDimension,
    T: AddAssign,
{
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.value += rhs.value;
    }
}

impl<T, D> Sub for Quantity<T, D>
where
    D: AdditiveDimension,
    T: Sub<Output = T>,
{
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::from_base(self.value - rhs.value)
    }
}

impl<T, D> SubAssign for Quantity<T, D>
where
    D: AdditiveDimension,
    T: SubAssign,
{
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.value -= rhs.value;
    }
}

impl<T, D> Sum for Quantity<T, D>
where
    D: AdditiveDimension,
    T: Default + Add<Output = T>,
{
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::from_base(T::default()), |acc, item| acc + item)
    }
}

impl<'a, T, D> Sum<&'a Self> for Quantity<T, D>
where
    D: AdditiveDimension,
    T: Copy + Default + Add<Output = T> + 'a,
{
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.copied().sum()
    }
}
