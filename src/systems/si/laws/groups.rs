//! Tagged dimensionless groups and the bounded volume fraction.
//!
//! Every group is a dimensionless quantity with its own marker, so a Mach
//! number is not a Reynolds number. Constructors take the defining ratio.
//! `Dimensionless` itself is unchanged. Sums of a group use the additive
//! marker and are not re-checked against a bound; the unit-interval check
//! belongs to construction of a volume fraction.

use core::fmt;

use eunomia::{FloatElement, RealField};

use super::super::quantities::{
    AbsolutePressure, AngularVelocity, CapillaryNumber, CavitationNumber, CourantNumber,
    DeanNumber, DeborahNumber, Dimensionless, DynamicViscosity, Frequency, KinematicViscosity,
    Length, MachNumber, MassDensity, PecletNumber, PrandtlNumber, Pressure, PressureCoefficient,
    ReynoldsNumber, RoughnessPlus, StrouhalNumber, SurfaceTension, ThermalDiffusivity, Time,
    Velocity, VolumeFraction, WallDistancePlus, WallVelocityPlus, WeberNumber, WomersleyNumber,
};

/// A volume fraction was not a finite number on the closed unit interval.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FractionError {
    /// The value is NaN or infinite.
    NonFinite,
    /// The value is below 0 or above 1.
    OutOfRange,
}

impl fmt::Display for FractionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "volume fraction is not finite",
            Self::OutOfRange => "volume fraction is outside [0, 1]",
        })
    }
}

impl core::error::Error for FractionError {}

fn try_unit_interval<T: RealField>(value: T) -> Result<T, FractionError> {
    if !value.is_finite() {
        Err(FractionError::NonFinite)
    } else if value < T::ZERO || value > T::ONE {
        Err(FractionError::OutOfRange)
    } else {
        Ok(value)
    }
}

impl<T: RealField> VolumeFraction<T> {
    /// A fraction in canonical units, where 1 is the whole volume.
    ///
    /// # Errors
    ///
    /// Returns [`FractionError::NonFinite`] for NaN or infinity and
    /// [`FractionError::OutOfRange`] outside `[0, 1]`.
    #[inline]
    pub fn try_new(value: T) -> Result<Self, FractionError> {
        try_unit_interval(value).map(Self::from_base)
    }

    /// `percent / 100` for a percentage in `[0, 100]`. 45 means 45 %, which is
    /// the fraction 0.45.
    ///
    /// # Errors
    ///
    /// Returns [`FractionError::NonFinite`] for NaN or infinity and
    /// [`FractionError::OutOfRange`] outside `[0, 100]`.
    #[inline]
    pub fn try_from_percent(percent: T) -> Result<Self, FractionError> {
        // Read before dividing: a tiny negative percentage rounds to −0, which
        // the interval check would accept.
        if percent.is_finite() && percent < T::ZERO {
            return Err(FractionError::OutOfRange);
        }
        Self::try_new(percent / T::from_f64(100.0))
    }

    /// This fraction as a percentage number. 0.45 becomes 45.
    #[inline]
    #[must_use]
    pub fn to_percent(self) -> T {
        self.into_base() * T::from_f64(100.0)
    }

    /// The same number as an untagged dimensionless quantity.
    #[inline]
    #[must_use]
    pub fn value(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.into_base())
    }
}

macro_rules! group_value {
    ($($name:ident),+ $(,)?) => {$(
        impl<T> $name<T> {
            /// This group as an untagged dimensionless quantity.
            #[inline]
            #[must_use]
            pub fn value(self) -> Dimensionless<T> {
                Dimensionless::from_base(self.into_base())
            }
        }
    )+};
}

group_value!(
    ReynoldsNumber,
    DeanNumber,
    WomersleyNumber,
    MachNumber,
    CavitationNumber,
    PressureCoefficient,
    CourantNumber,
    PrandtlNumber,
    PecletNumber,
    StrouhalNumber,
    WeberNumber,
    DeborahNumber,
    CapillaryNumber,
    WallDistancePlus,
    WallVelocityPlus,
    RoughnessPlus,
);

impl<T: FloatElement> ReynoldsNumber<T> {
    /// `Re = ρ u L / μ`.
    #[inline]
    #[must_use]
    pub fn from_dynamic(
        density: MassDensity<T>,
        velocity: Velocity<T>,
        length: Length<T>,
        viscosity: DynamicViscosity<T>,
    ) -> Self {
        Self::from_base(
            density
                .reynolds_number(velocity, length, viscosity)
                .into_base(),
        )
    }

    /// `Re = u L / ν`.
    #[inline]
    #[must_use]
    pub fn from_kinematic(
        velocity: Velocity<T>,
        length: Length<T>,
        viscosity: KinematicViscosity<T>,
    ) -> Self {
        Self::from_base(velocity.into_base() * length.into_base() / viscosity.into_base())
    }

    /// Pipe Reynolds number `Re = ū D_h / ν` from the bulk mean speed and the
    /// hydraulic diameter, not from a centreline maximum or a radius.
    #[inline]
    #[must_use]
    pub fn pipe(
        mean_velocity: Velocity<T>,
        hydraulic_diameter: Length<T>,
        viscosity: KinematicViscosity<T>,
    ) -> Self {
        Self::from_kinematic(mean_velocity, hydraulic_diameter, viscosity)
    }
}

impl<T: FloatElement> DeanNumber<T> {
    /// `De = Re √(D_h / (2 R))` for a curved pipe of hydraulic diameter `D_h`
    /// and centreline radius `R`.
    #[inline]
    #[must_use]
    pub fn from_reynolds(
        reynolds: ReynoldsNumber<T>,
        hydraulic_diameter: Length<T>,
        curvature_radius: Length<T>,
    ) -> Self {
        let ratio =
            hydraulic_diameter.into_base() / (T::from_f64(2.0) * curvature_radius.into_base());
        Self::from_base(reynolds.into_base() * ratio.sqrt())
    }
}

impl<T: FloatElement> WomersleyNumber<T> {
    /// `α = R √(ω / ν)` from the angular frequency in radians per second.
    #[inline]
    #[must_use]
    pub fn from_radius(
        radius: Length<T>,
        angular_frequency: AngularVelocity<T>,
        viscosity: KinematicViscosity<T>,
    ) -> Self {
        let ratio = angular_frequency.into_base() / viscosity.into_base();
        Self::from_base(radius.into_base() * ratio.sqrt())
    }
}

impl<T: FloatElement> MachNumber<T> {
    /// `M = u / c`.
    #[inline]
    #[must_use]
    pub fn new(velocity: Velocity<T>, sound_speed: Velocity<T>) -> Self {
        Self::from_base(velocity.into_base() / sound_speed.into_base())
    }
}

fn dynamic_denominator<T: FloatElement>(density: MassDensity<T>, velocity: Velocity<T>) -> T {
    let speed = velocity.into_base();
    T::from_f64(0.5) * density.into_base() * speed * speed
}

impl<T: FloatElement> CavitationNumber<T> {
    /// `σ = Δp / (½ ρ u²)` from a pressure difference.
    #[inline]
    #[must_use]
    pub fn from_difference(
        difference: Pressure<T>,
        density: MassDensity<T>,
        velocity: Velocity<T>,
    ) -> Self {
        Self::from_base(difference.into_base() / dynamic_denominator(density, velocity))
    }

    /// `σ = (p∞ − p_v) / (½ ρ u²)`. Both pressures are absolute.
    #[inline]
    #[must_use]
    pub fn from_absolute(
        far_field: AbsolutePressure<T>,
        vapour: AbsolutePressure<T>,
        density: MassDensity<T>,
        velocity: Velocity<T>,
    ) -> Self
    where
        T: core::ops::Sub<Output = T>,
    {
        let difference = far_field - vapour;
        Self::from_base(difference.into_base() / dynamic_denominator(density, velocity))
    }
}

impl<T: FloatElement> PressureCoefficient<T> {
    /// `C_p = Δp / (½ ρ u²)`.
    #[inline]
    #[must_use]
    pub fn from_difference(
        difference: Pressure<T>,
        density: MassDensity<T>,
        velocity: Velocity<T>,
    ) -> Self {
        Self::from_base(difference.into_base() / dynamic_denominator(density, velocity))
    }
}

impl<T: FloatElement> CourantNumber<T> {
    /// `C = u Δt / Δx`.
    #[inline]
    #[must_use]
    pub fn new(velocity: Velocity<T>, step: Time<T>, spacing: Length<T>) -> Self {
        Self::from_base(velocity.into_base() * step.into_base() / spacing.into_base())
    }
}

impl<T: FloatElement> PrandtlNumber<T> {
    /// `Pr = ν / α`.
    #[inline]
    #[must_use]
    pub fn new(viscosity: KinematicViscosity<T>, diffusivity: ThermalDiffusivity<T>) -> Self {
        Self::from_base(viscosity.into_base() / diffusivity.into_base())
    }
}

impl<T: FloatElement> PecletNumber<T> {
    /// `Pe = u L / α`.
    #[inline]
    #[must_use]
    pub fn new(
        velocity: Velocity<T>,
        length: Length<T>,
        diffusivity: ThermalDiffusivity<T>,
    ) -> Self {
        Self::from_base(velocity.into_base() * length.into_base() / diffusivity.into_base())
    }

    /// `Pe = Re · Pr`.
    #[inline]
    #[must_use]
    pub fn from_reynolds_prandtl(reynolds: ReynoldsNumber<T>, prandtl: PrandtlNumber<T>) -> Self {
        Self::from_base(reynolds.into_base() * prandtl.into_base())
    }
}

impl<T: FloatElement> StrouhalNumber<T> {
    /// `St = f L / u`.
    #[inline]
    #[must_use]
    pub fn new(frequency: Frequency<T>, length: Length<T>, velocity: Velocity<T>) -> Self {
        Self::from_base(frequency.into_base() * length.into_base() / velocity.into_base())
    }
}

impl<T: FloatElement> WeberNumber<T> {
    /// `We = ρ u² L / σ`.
    #[inline]
    #[must_use]
    pub fn new(
        density: MassDensity<T>,
        velocity: Velocity<T>,
        length: Length<T>,
        tension: SurfaceTension<T>,
    ) -> Self {
        let speed = velocity.into_base();
        Self::from_base(
            density.into_base() * speed * speed * length.into_base() / tension.into_base(),
        )
    }
}

impl<T: FloatElement> DeborahNumber<T> {
    /// `De = t_relax / t_obs`.
    #[inline]
    #[must_use]
    pub fn from_times(relaxation: Time<T>, observation: Time<T>) -> Self {
        Self::from_base(relaxation.into_base() / observation.into_base())
    }
}

impl<T: FloatElement> CapillaryNumber<T> {
    /// `Ca = μ u / σ`.
    #[inline]
    #[must_use]
    pub fn new(
        viscosity: DynamicViscosity<T>,
        velocity: Velocity<T>,
        tension: SurfaceTension<T>,
    ) -> Self {
        Self::from_base(viscosity.into_base() * velocity.into_base() / tension.into_base())
    }
}

impl<T: FloatElement> WallDistancePlus<T> {
    /// `y⁺ = y / δ_v`.
    #[inline]
    #[must_use]
    pub fn from_lengths(distance: Length<T>, viscous_length: Length<T>) -> Self {
        Self::from_base(distance.into_base() / viscous_length.into_base())
    }
}

impl<T: FloatElement> WallVelocityPlus<T> {
    /// `u⁺ = u / u_τ`.
    #[inline]
    #[must_use]
    pub fn from_velocities(velocity: Velocity<T>, friction_velocity: Velocity<T>) -> Self {
        Self::from_base(velocity.into_base() / friction_velocity.into_base())
    }
}

impl<T: FloatElement> RoughnessPlus<T> {
    /// `k_s⁺ = k_s / δ_v`.
    #[inline]
    #[must_use]
    pub fn from_lengths(roughness: Length<T>, viscous_length: Length<T>) -> Self {
        Self::from_base(roughness.into_base() / viscous_length.into_base())
    }
}
