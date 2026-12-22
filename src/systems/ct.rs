//! Typed coordinates on the calibrated CT attenuation scale.
//!
//! HU is a non-SI imaging coordinate: nominal water is 0 HU and air is
//! -1000 HU. It is not a mass density, electron density, or generic ratio.
//! Scanner calibration, valid image ranges, padding and material mapping
//! belong to consumers. DICOM distinguishes HU from modified HU and other
//! rescale types; see [PS3.3 C.8.2](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.8.2.html).
//!
//! Coordinates permit checked translation by an interval, not addition of
//! two absolute coordinates. Shifted coordinates are explicitly converted;
//! their stored numbers are preserved for compatibility with legacy fits.
//!
//! ```
//! use aequitas::systems::ct::{StandardHu, HuDifference};
//! use aequitas::systems::si::quantities::Dimensionless;
//! let air = StandardHu::try_from_hu(-1000.0_f64).expect("finite");
//! let water = StandardHu::try_from_hu(0.0).expect("finite");
//! let interval = water.checked_difference(air).expect("finite difference");
//! let shifted = air.to_shifted().expect("finite shifted coordinate");
//! assert_eq!(shifted.to_standard(), Some(air));
//! let fraction: Dimensionless = interval.checked_ratio(
//!     HuDifference::try_from_hu(2000.0).expect("finite")
//! ).expect("nonzero denominator");
//! assert!((fraction.into_base() - 0.5).abs() < f64::EPSILON);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::ct::StandardHu;
//! let water = StandardHu::try_from_hu(0.0_f64).expect("finite");
//! let _ = water + water;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::ct::{StandardHu, ShiftedCtNumber};
//! fn physical_calibration(_: StandardHu) {}
//! physical_calibration(ShiftedCtNumber::try_from_number(1000.0).expect("finite"));
//! ```

use eunomia::RealField;

use crate::{dimension::SemanticTag, unit::CoordinateDescriptor};

use super::si::quantities::Dimensionless;

const STANDARD_TO_SHIFTED: f64 = 1000.0;

macro_rules! coordinate {
    ($name:ident, $doc:literal, $ctor:ident, $getter:ident, $read_doc:literal) => {
        #[doc = $doc]
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        pub struct $name<T = f64>(T);

        impl<T: RealField> $name<T> {
            /// Construct from a finite reading; no scanner-specific bounds are imposed.
            #[inline]
            #[must_use]
            pub fn $ctor(value: T) -> Option<Self> {
                value.is_finite().then_some(Self(value))
            }

            #[doc = $read_doc]
            #[inline]
            #[must_use]
            pub const fn $getter(self) -> T {
                self.0
            }
        }

        #[cfg(feature = "serde")]
        impl<T: serde::Serialize> serde::Serialize for $name<T> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.0.serialize(serializer)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de, T: RealField + serde::Deserialize<'de>> serde::Deserialize<'de> for $name<T> {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::$ctor(T::deserialize(deserializer)?)
                    .ok_or_else(|| serde::de::Error::custom("CT coordinate must be finite"))
            }
        }
    };
}

coordinate!(
    StandardHu,
    "Standard Hounsfield coordinate (water = 0, nominal air = -1000).",
    try_from_hu,
    into_hu,
    "Return the standard HU reading at an explicit scalar boundary."
);
coordinate!(
    HuDifference,
    "Signed interval between CT attenuation coordinates, expressed in HU.",
    try_from_hu,
    into_hu,
    "Return the signed interval in HU."
);
coordinate!(
    ShiftedCtNumber,
    "Legacy CT coordinate equal to standard HU plus 1000; not standard HU.",
    try_from_number,
    into_number,
    "Return the shifted numeric reading for a compatibility boundary."
);

impl StandardHu {
    /// Stable descriptor for a standard HU point in the canonical HU frame.
    pub const DESCRIPTOR: CoordinateDescriptor =
        CoordinateDescriptor::ct(SemanticTag::StandardHu, Some(0.0));
}

impl HuDifference {
    /// Stable descriptor for an interval expressed in HU.
    pub const DESCRIPTOR: CoordinateDescriptor =
        CoordinateDescriptor::ct(SemanticTag::HuDifference, None);
}

impl ShiftedCtNumber {
    /// Stable descriptor for a shifted CT point, mapped back to standard HU.
    pub const DESCRIPTOR: CoordinateDescriptor =
        CoordinateDescriptor::ct(SemanticTag::ShiftedCtNumber, Some(-STANDARD_TO_SHIFTED));
}

impl<T: core::fmt::Display> core::fmt::Display for StandardHu<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)?;
        f.write_str(" HU")
    }
}

impl<T: core::fmt::Display> core::fmt::Display for HuDifference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)?;
        f.write_str(" ΔHU")
    }
}

impl<T: core::fmt::Display> core::fmt::Display for ShiftedCtNumber<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)?;
        f.write_str(" CT")
    }
}

impl<T: RealField> StandardHu<T> {
    /// Subtract two coordinates, rejecting an unrepresentable interval.
    #[inline]
    #[must_use]
    pub fn checked_difference(self, other: Self) -> Option<HuDifference<T>> {
        HuDifference::try_from_hu(self.0 - other.0)
    }

    /// Translate by an interval, rejecting an unrepresentable result.
    #[inline]
    #[must_use]
    pub fn checked_translate(self, interval: HuDifference<T>) -> Option<Self> {
        Self::try_from_hu(self.0 + interval.0)
    }

    /// Explicitly convert to the shifted convention, subject to scalar rounding.
    #[inline]
    #[must_use]
    pub fn to_shifted(self) -> Option<ShiftedCtNumber<T>> {
        ShiftedCtNumber::try_from_number(self.0 + T::from_f64(STANDARD_TO_SHIFTED))
    }
}

impl<T: RealField> ShiftedCtNumber<T> {
    /// Explicitly recover standard HU, subject to scalar rounding.
    #[inline]
    #[must_use]
    pub fn to_standard(self) -> Option<StandardHu<T>> {
        StandardHu::try_from_hu(self.0 - T::from_f64(STANDARD_TO_SHIFTED))
    }
}

impl<T: RealField> HuDifference<T> {
    /// Divide two intervals to obtain a dimensionless ratio.
    ///
    /// Rejects zero denominator and nonfinite results.
    #[inline]
    #[must_use]
    pub fn checked_ratio(self, denominator: Self) -> Option<Dimensionless<T>> {
        if denominator.0 == T::ZERO {
            return None;
        }
        let ratio = self.0 / denominator.0;
        ratio.is_finite().then(|| Dimensionless::from_base(ratio))
    }

    /// Add two intervals, rejecting nonfinite results.
    #[inline]
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Self::try_from_hu(self.0 + other.0)
    }

    /// Subtract two intervals, rejecting nonfinite results.
    #[inline]
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        Self::try_from_hu(self.0 - other.0)
    }

    /// Zero HU difference (`0 ΔHU`).
    #[must_use]
    pub fn zero() -> Self {
        Self(T::ZERO)
    }

    /// Magnitude of this HU difference, preserving finiteness.
    #[inline]
    #[must_use]
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Scale an interval by a dimensionless quantity, rejecting nonfinite results.
    #[inline]
    #[must_use]
    pub fn checked_scale(self, factor: Dimensionless<T>) -> Option<Self> {
        Self::try_from_hu(self.0 * factor.into_base())
    }
}

impl<T: RealField> core::ops::Neg for HuDifference<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clinical_coordinates_round_trip() {
        for value in [-1024.0_f64, -1000.0, -950.0, -100.0, 0.0, 1500.0, 31_743.0] {
            let hu = StandardHu::try_from_hu(value).expect("finite");
            let shifted = hu.to_shifted().expect("finite shift");
            assert_eq!(shifted.into_number().to_bits(), (value + 1000.0).to_bits());
            assert_eq!(shifted.to_standard(), Some(hu));
        }
    }

    #[test]
    fn affine_difference_and_translation() {
        let air = StandardHu::try_from_hu(-1000.0_f32).expect("finite");
        let water = StandardHu::try_from_hu(0.0).expect("finite");
        let half = HuDifference::try_from_hu(500.0).expect("finite");
        let interval = water.checked_difference(air).expect("finite");
        assert_eq!(air.checked_translate(interval), Some(water));
        assert_eq!(
            interval.checked_ratio(half),
            Some(Dimensionless::from_base(2.0))
        );
        assert_eq!(
            interval.checked_scale(Dimensionless::from_base(0.5)),
            Some(half)
        );
    }

    #[test]
    fn hu_difference_add_sub_neg() {
        let width = HuDifference::try_from_hu(400.0_f64).expect("finite");
        let shift = HuDifference::try_from_hu(-50.0_f64).expect("finite");
        let offset = HuDifference::try_from_hu(150.0_f64).expect("finite");
        assert_eq!(width.checked_add(shift), HuDifference::try_from_hu(350.0));
        assert_eq!(width.checked_sub(offset), HuDifference::try_from_hu(250.0));
        assert_eq!(-shift, HuDifference::try_from_hu(50.0).expect("finite"));
        assert_eq!(-(-width), width);

        let width_f32 = HuDifference::try_from_hu(400.0_f32).expect("finite");
        let shift_f32 = HuDifference::try_from_hu(-50.0_f32).expect("finite");
        assert_eq!(
            width_f32.checked_add(shift_f32),
            HuDifference::try_from_hu(350.0_f32)
        );
        assert_eq!(
            -shift_f32,
            HuDifference::try_from_hu(50.0_f32).expect("finite")
        );
    }

    #[test]
    fn invalid_inputs_and_overflow_are_rejected() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(StandardHu::try_from_hu(value).is_none());
            assert!(HuDifference::try_from_hu(value).is_none());
            assert!(ShiftedCtNumber::try_from_number(value).is_none());
        }
        let high = StandardHu::try_from_hu(f64::MAX).expect("finite");
        let low = StandardHu::try_from_hu(-f64::MAX).expect("finite");
        let width = HuDifference::try_from_hu(f64::MAX).expect("finite");
        let neg_width = HuDifference::try_from_hu(f64::MIN).expect("finite");
        let zero = HuDifference::try_from_hu(0.0).expect("finite");
        assert!(high.checked_difference(low).is_none());
        assert!(high.checked_translate(width).is_none());
        assert!(width.checked_add(width).is_none());
        assert!(neg_width.checked_sub(width).is_none());
        assert!(width.checked_ratio(zero).is_none());
        assert!(width.checked_scale(Dimensionless::from_base(2.0)).is_none());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_rejects_nonfinite_coordinates() {
        use serde::Deserialize;
        use serde::de::value::{Error, F64Deserializer};

        let valid = F64Deserializer::<Error>::new(-1000.0);
        assert_eq!(
            StandardHu::<f64>::deserialize(valid).ok(),
            StandardHu::try_from_hu(-1000.0)
        );

        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(StandardHu::<f64>::deserialize(F64Deserializer::<Error>::new(value)).is_err());
            assert!(
                HuDifference::<f64>::deserialize(F64Deserializer::<Error>::new(value)).is_err()
            );
            assert!(
                ShiftedCtNumber::<f64>::deserialize(F64Deserializer::<Error>::new(value)).is_err()
            );
        }
    }

    #[test]
    fn transparent_storage() {
        use core::mem::{align_of, size_of};
        assert_eq!(size_of::<StandardHu<f32>>(), size_of::<f32>());
        assert_eq!(size_of::<HuDifference>(), size_of::<f64>());
        assert_eq!(size_of::<ShiftedCtNumber>(), size_of::<f64>());
        assert_eq!(align_of::<StandardHu>(), align_of::<f64>());
    }
}
