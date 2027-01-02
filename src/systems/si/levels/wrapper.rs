//! Declarative helpers for trait and operator impls shared by level wrappers.

macro_rules! impl_log_traits {
    ($ty:ident, $field:ident, $ctor:ident) => {
        impl<T: PartialEq, Kind> PartialEq for $ty<T, Kind> {
            #[inline]
            fn eq(&self, other: &Self) -> bool {
                self.$field == other.$field
            }
        }

        impl<T: PartialOrd, Kind> PartialOrd for $ty<T, Kind> {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                self.$field.partial_cmp(&other.$field)
            }
        }

        #[cfg(feature = "serde")]
        impl<T: serde::Serialize, Kind> serde::Serialize for $ty<T, Kind> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.$field.serialize(serializer)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de, T: serde::Deserialize<'de>, Kind> serde::Deserialize<'de> for $ty<T, Kind> {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                T::deserialize(deserializer).map(Self::$ctor)
            }
        }
    };
}

macro_rules! impl_log_wrapper {
    ($ty:ident, $field:ident, $ctor:ident) => {
        $crate::systems::si::levels::wrapper::impl_log_traits!($ty, $field, $ctor);

        impl<T: core::ops::Neg<Output = T>, Kind> core::ops::Neg for $ty<T, Kind> {
            type Output = Self;

            #[inline]
            fn neg(self) -> Self::Output {
                Self::$ctor(-self.$field)
            }
        }

        impl<T: core::ops::Add<Output = T>, Kind> core::ops::Add for $ty<T, Kind> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self::Output {
                Self::$ctor(self.$field + rhs.$field)
            }
        }

        impl<T: core::ops::Sub<Output = T>, Kind> core::ops::Sub for $ty<T, Kind> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Self::$ctor(self.$field - rhs.$field)
            }
        }
    };
}

pub(super) use {impl_log_traits, impl_log_wrapper};
