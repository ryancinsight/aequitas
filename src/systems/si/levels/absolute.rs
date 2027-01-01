//! Reference-anchored logarithmic levels (`dBm`, `dBW`, `dBV`, `dBµV`).
//!
//! An [`AbsoluteLevel<T, Ref>`] is an affine point on a logarithmic scale
//! anchored to a physical reference (for example, `1 mW` for [`Dbm`] or
//! `1 V` for [`Dbv`]). Relative gains and losses ([`PowerLevel`]) add to or
//! subtract from an absolute level, and subtracting two absolute levels with
//! the same reference yields their [`PowerLevel`] difference. Adding two
//! absolute levels or mixing distinct references is rejected at compile time.
//!
//! ```compile_fail
//! use aequitas::systems::si::levels::{DbmLevel};
//! let a = DbmLevel::from_db(10.0_f64);
//! let b = DbmLevel::from_db(10.0_f64);
//! let _ = a + b;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::levels::{DbmLevel, DbvLevel};
//! let p = DbmLevel::from_db(0.0_f64);
//! let v = DbvLevel::from_db(0.0_f64);
//! let _ = p - v;
//! ```

use core::marker::PhantomData;
use core::ops::{Add, Sub};

use eunomia::{FloatElement, RealField, UnitScalar};

use crate::Quantity;
use crate::systems::si::dimensions::{ElectricPotential, Power};
use crate::unit::private::Sealed;

use super::ratio::positive_log_ratio;
use super::{Decibel, LogarithmicUnit, PowerLevel};

/// Physical reference anchoring an [`AbsoluteLevel`].
pub trait LevelReference: Sealed {
    /// SI dimension of the referenced physical quantity.
    type Dimension;

    /// Conventional level symbol (`dBm`, `dBW`, `dBV`, `dBµV`).
    const SYMBOL: &'static str;

    /// Reference magnitude in coherent SI base units (`W` or `V`).
    const REFERENCE_BASE: f64;

    /// Power-law exponent relating the quantity to power: `1.0` for power
    /// references (`10 log₁₀(P/P₀)`) and `2.0` for field/voltage references
    /// (`20 log₁₀(V/V₀)`).
    const POWER_EXPONENT: f64;
}

macro_rules! level_reference {
    ($(#[$doc:meta])* $name:ident, $dim:ty, $symbol:literal, $ref_base:expr, $exp:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub struct $name;

        impl Sealed for $name {}
        impl LevelReference for $name {
            type Dimension = $dim;
            const SYMBOL: &'static str = $symbol;
            const REFERENCE_BASE: f64 = $ref_base;
            const POWER_EXPONENT: f64 = $exp;
        }
    };
}

level_reference!(
    /// Power level referenced to `1 mW` (`0 dBm = 1 mW`).
    Dbm, Power, "dBm", 1.0e-3, 1.0
);
level_reference!(
    /// Power level referenced to `1 W` (`0 dBW = 1 W`).
    Dbw, Power, "dBW", 1.0, 1.0
);
level_reference!(
    /// Voltage level referenced to `1 V` (`0 dBV = 1 V`).
    Dbv, ElectricPotential, "dBV", 1.0, 2.0
);
level_reference!(
    /// Voltage level referenced to `1 µV` (`0 dBµV = 1 µV`).
    Dbuv, ElectricPotential, "dBµV", 1.0e-6, 2.0
);

/// Reference-anchored logarithmic level stored as the natural logarithm of the
/// power ratio relative to `Ref`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct AbsoluteLevel<T, Ref> {
    log: T,
    reference: PhantomData<Ref>,
}

/// Power level in dBm (referenced to 1 mW).
pub type DbmLevel<T = f64> = AbsoluteLevel<T, Dbm>;
/// Power level in dBW (referenced to 1 W).
pub type DbwLevel<T = f64> = AbsoluteLevel<T, Dbw>;
/// Voltage level in dBV (referenced to 1 V).
pub type DbvLevel<T = f64> = AbsoluteLevel<T, Dbv>;
/// Voltage level in dBµV (referenced to 1 µV).
pub type DbuvLevel<T = f64> = AbsoluteLevel<T, Dbuv>;

impl<T: PartialEq, Ref> PartialEq for AbsoluteLevel<T, Ref> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.log == other.log
    }
}

impl<T: PartialOrd, Ref> PartialOrd for AbsoluteLevel<T, Ref> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.log.partial_cmp(&other.log)
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize, Ref> serde::Serialize for AbsoluteLevel<T, Ref> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.log.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de>, Ref> serde::Deserialize<'de> for AbsoluteLevel<T, Ref> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::from_natural_log)
    }
}

impl<T, Ref> AbsoluteLevel<T, Ref> {
    #[inline]
    const fn from_natural_log(log: T) -> Self {
        Self {
            log,
            reference: PhantomData,
        }
    }

    /// Borrow the stored natural logarithm of the power ratio relative to `Ref`.
    #[inline]
    #[must_use]
    pub const fn as_natural_log(&self) -> &T {
        &self.log
    }

    /// Consume this level and return the stored natural logarithm.
    #[inline]
    #[must_use]
    pub fn into_natural_log(self) -> T {
        self.log
    }
}

impl<T: Add<Output = T>, Ref> Add<PowerLevel<T>> for AbsoluteLevel<T, Ref> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: PowerLevel<T>) -> Self::Output {
        Self::from_natural_log(self.log + rhs.log)
    }
}

impl<T: Sub<Output = T>, Ref> Sub<PowerLevel<T>> for AbsoluteLevel<T, Ref> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: PowerLevel<T>) -> Self::Output {
        Self::from_natural_log(self.log - rhs.log)
    }
}

impl<T: Sub<Output = T>, Ref> Sub for AbsoluteLevel<T, Ref> {
    type Output = PowerLevel<T>;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        PowerLevel::from_natural_log(self.log - rhs.log)
    }
}

impl<T: UnitScalar + RealField, Ref: LevelReference> AbsoluteLevel<T, Ref> {
    /// Construct an absolute level from a reading in decibels relative to `Ref`.
    #[inline]
    #[must_use]
    pub fn from_db(db: T) -> Self {
        Self::from_natural_log(db.scale_by_factor(Decibel::FACTOR))
    }

    /// Return the reading in decibels relative to `Ref`.
    #[inline]
    #[must_use]
    pub fn in_db(&self) -> T {
        self.log.divide_by_factor(Decibel::FACTOR)
    }

    /// Convert a positive physical quantity of dimension `Ref::Dimension` to
    /// its level relative to `Ref`.
    ///
    /// Returns `None` if `value` is nonpositive or nonfinite.
    #[inline]
    #[must_use]
    pub fn from_quantity(value: Quantity<T, Ref::Dimension>) -> Option<Self> {
        let v = value.into_base();
        let reference = T::ONE.scale_by_factor(Ref::REFERENCE_BASE);
        if !(v.is_finite() && reference.is_finite() && v > T::ZERO && reference > T::ZERO) {
            return None;
        }
        let ln_ratio = if v >= reference {
            positive_log_ratio(v, reference)
        } else {
            -positive_log_ratio(reference, v)
        };
        Some(Self::from_natural_log(
            ln_ratio.scale_by_factor(Ref::POWER_EXPONENT),
        ))
    }

    /// Recover the physical quantity in coherent SI units (`W` or `V`).
    #[inline]
    #[must_use]
    pub fn to_quantity(&self) -> Quantity<T, Ref::Dimension> {
        let ln_quantity_ratio = self.log.divide_by_factor(Ref::POWER_EXPONENT);
        let ratio = FloatElement::exp(ln_quantity_ratio);
        Quantity::from_base(ratio.scale_by_factor(Ref::REFERENCE_BASE))
    }
}
