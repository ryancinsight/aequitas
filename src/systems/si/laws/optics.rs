//! Geometrical-optics laws over typed quantities.
//!
//! Snell refraction, thin-lens imaging and the lensmaker power. Scalar
//! transcendence runs through [`eunomia::FloatElement`]; angles stay in
//! radians (the `Angle` base unit) throughout, so no degree/radian factor
//! enters any identity.

use eunomia::FloatElement;

use super::super::quantities::{Angle, Dimensionless, Length, OpticalPower, ReciprocalLength};

impl<T: FloatElement> Angle<T> {
    /// Sine of this angle, returned dimensionless.
    ///
    /// The `Angle` base unit is the radian, which is what the scalar sine
    /// expects; no conversion factor enters.
    #[inline]
    #[must_use]
    pub fn sin_value(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base().sin())
    }

    /// Angle whose sine is `value`, the inverse of [`Self::sin_value`].
    ///
    /// # Domain
    ///
    /// Returns NaN when `|value| > 1`: no real angle has a sine outside that
    /// range. The law propagates NaN rather than branching, so it stays
    /// branch-free in vectorised kernels (#215).
    #[inline]
    #[must_use]
    pub fn asin_value(value: Dimensionless<T>) -> Self {
        Self::from_base(value.into_base().asin())
    }

    /// Snell refraction `n₁·sin(θ₁) = n₂·sin(θ₂)`, solved for the transmitted
    /// angle `θ₂`.
    ///
    /// `self` is the incidence angle in the medium with refractive index
    /// `n_incident`; `n_transmitted` is the index beyond the interface. Both
    /// indices are dimensionless ratios against vacuum.
    ///
    /// # Domain
    ///
    /// Returns NaN on total internal reflection (`n₁·sin(θ₁)/n₂ > 1`): no
    /// real transmitted angle exists. Test with [`Self::critical_angle`] or
    /// `is_nan` where reflection is possible.
    #[inline]
    #[must_use]
    pub fn snell_transmit(
        self,
        n_incident: Dimensionless<T>,
        n_transmitted: Dimensionless<T>,
    ) -> Self {
        let ratio = n_incident.into_base() / n_transmitted.into_base() * self.into_base().sin();
        Self::asin_value(Dimensionless::from_base(ratio))
    }

    /// Critical angle `θc = asin(n₂/n₁)` for total internal reflection.
    ///
    /// An associated function: the angle depends only on the two indices, so
    /// no receiver value enters. Requires `n_incident ≥ n_transmitted`.
    ///
    /// # Domain
    ///
    /// Returns NaN when `n_transmitted > n_incident`: the ratio exceeds unity
    /// and no real critical angle exists.
    #[inline]
    #[must_use]
    pub fn critical_angle(n_incident: Dimensionless<T>, n_transmitted: Dimensionless<T>) -> Self {
        Self::asin_value(Dimensionless::from_base(
            n_transmitted.into_base() / n_incident.into_base(),
        ))
    }
}

impl<T: FloatElement> OpticalPower<T> {
    /// Thin-lens image distance `1/s' = P - 1/s`.
    ///
    /// `self` is the lens power and `object_distance` the (positive) object
    /// distance; the result is the signed image distance on the transmitted
    /// side.
    #[inline]
    #[must_use]
    pub fn image_distance(self, object_distance: Length<T>) -> Length<T> {
        Length::from_base(T::ONE / (self.into_base() - T::ONE / object_distance.into_base()))
    }

    /// Transverse magnification `m = -s'/s` for an image at `image_distance`
    /// of an object at `object_distance`.
    ///
    /// An associated function: the magnification depends only on the two
    /// conjugate distances, so no receiver value enters. Negative for an
    /// inverted real image, positive for an erect virtual one.
    #[inline]
    #[must_use]
    pub fn transverse_magnification(
        image_distance: Length<T>,
        object_distance: Length<T>,
    ) -> Dimensionless<T> {
        Dimensionless::from_base(T::ZERO - image_distance.into_base() / object_distance.into_base())
    }
}

impl<T: FloatElement> ReciprocalLength<T> {
    /// Lensmaker power `P = (n - 1)·(1/R₁ - 1/R₂)`.
    ///
    /// `self` is the first surface curvature `1/R₁` (positive when the centre
    /// of curvature lies on the transmitted side); `second_curvature` is
    /// `1/R₂` with the same sign convention, and `refractive_index` the
    /// lens-to-surrounding ratio. The result carries the optical-power
    /// semantics, not the wavenumber ones, even though both share the `m⁻¹`
    /// exponents.
    #[inline]
    #[must_use]
    pub fn lensmaker_power(
        self,
        second_curvature: Self,
        refractive_index: Dimensionless<T>,
    ) -> OpticalPower<T> {
        OpticalPower::from_base(
            (refractive_index.into_base() - T::ONE)
                * (self.into_base() - second_curvature.into_base()),
        )
    }
}
