//! Affine arithmetic: addition and subtraction that relate a point to its interval.
//!
//! Absolute temperature and a temperature difference, a length position and a
//! length, absolute pressure and a pressure difference, and an index position
//! and an index offset each share a unit but are distinct dimensions. These
//! operations are the ones the dimension-generic kernel in `additive` cannot
//! express:
//!
//! * point + interval = point
//! * interval + point = point
//! * point − point = interval
//! * point − interval = point
//!
//! An interval plus or minus an interval is ordinary same-tag addition, so it
//! comes from the additive kernel. A point is not an additive marker, so
//! point + point does not compile.
//!
//! Each value is read through `into_base`, which for these units is a plain
//! value conversion rather than a scale, so the laws stay allocation-free.

use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::{dimension::Local, quantity::Quantity, systems::si::dimensions};

macro_rules! affine_pair {
    ($point:ty, $interval:ty) => {
        impl<T> Add<Quantity<T, $interval>> for Quantity<T, $point>
        where
            T: Add<Output = T>,
        {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Quantity<T, $interval>) -> Self::Output {
                Self::from_base(self.value + rhs.into_base())
            }
        }

        impl<T> Add<Quantity<T, $point>> for Quantity<T, $interval>
        where
            T: Add<Output = T>,
        {
            type Output = Quantity<T, $point>;

            #[inline]
            fn add(self, rhs: Quantity<T, $point>) -> Self::Output {
                Quantity::from_base(self.value + rhs.into_base())
            }
        }

        impl<T> AddAssign<Quantity<T, $interval>> for Quantity<T, $point>
        where
            T: AddAssign,
        {
            #[inline]
            fn add_assign(&mut self, rhs: Quantity<T, $interval>) {
                self.value += rhs.into_base();
            }
        }

        impl<T> Sub for Quantity<T, $point>
        where
            T: Sub<Output = T>,
        {
            type Output = Quantity<T, $interval>;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Quantity::from_base(self.value - rhs.value)
            }
        }

        impl<T> Sub<Quantity<T, $interval>> for Quantity<T, $point>
        where
            T: Sub<Output = T>,
        {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Quantity<T, $interval>) -> Self::Output {
                Self::from_base(self.value - rhs.into_base())
            }
        }

        impl<T> SubAssign<Quantity<T, $interval>> for Quantity<T, $point>
        where
            T: SubAssign,
        {
            #[inline]
            fn sub_assign(&mut self, rhs: Quantity<T, $interval>) {
                self.value -= rhs.into_base();
            }
        }
    };
}

affine_pair!(
    dimensions::ThermodynamicTemperature,
    dimensions::TemperatureDifference
);
affine_pair!(dimensions::Position, dimensions::Length);
affine_pair!(Local<dimensions::Position>, Local<dimensions::Length>);
affine_pair!(dimensions::AbsolutePressure, dimensions::PressureDifference);
affine_pair!(dimensions::IndexPosition, dimensions::IndexOffset);
