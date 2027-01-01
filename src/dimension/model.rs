use core::marker::PhantomData;

/// Default semantic marker for dimensions without an affine distinction.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct BaseSemantics;

/// Semantic marker for absolute thermodynamic temperature.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AbsoluteTemperatureSemantics;

/// Semantic marker for a thermodynamic temperature difference.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct TemperatureDifferenceSemantics;

/// Semantic marker for interfacial or surface tension.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct SurfaceTensionSemantics;

/// Semantic marker for mechanical spring stiffness.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct SpringStiffnessSemantics;

/// Semantic marker for mass diffusivity.
///
/// Fickian mass diffusion and Fourier heat conduction share the `m²/s` SI
/// exponents; the marker keeps a mass-diffusion coefficient from being
/// substituted for a thermal diffusivity at public boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct MassDiffusivitySemantics;
/// Semantic marker for force-per-velocity mechanical impedance.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct MechanicalImpedanceSemantics;

/// Semantic marker for flexural rigidity.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct FlexuralRigiditySemantics;

/// Semantic marker for plane and rotational angles measured in radians.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AngleSemantics;

/// Semantic marker for geometric reciprocal-volume coefficients.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ReciprocalVolumeSemantics;

/// Semantic marker for mechanical stress.
///
/// Stress shares the pressure dimension but is a distinct physical concept: a
/// second-order tensor component describing internal force per unit area on an
/// oriented surface, where pressure is the isotropic scalar part of that state
/// and an elastic modulus is a material property. Separating them keeps a
/// modulus from being assigned where a stress is meant.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct StressSemantics;

/// Semantic marker for amount-of-substance concentration per volume.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct MolarConcentrationSemantics;

/// Semantic marker for lens optical power.
///
/// A dioptre shares the reciprocal-length `m⁻¹` SI exponents with wavenumber,
/// but a focusing power is not a spatial frequency: the marker keeps a lens
/// prescription from being substituted for a spectroscopic line position at
/// public boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct OpticalPowerSemantics;

/// Seven-axis SI dimension vector with an optional semantic marker.
///
/// The type parameters are type-level integer exponents in this order:
/// length, mass, time, electric current, thermodynamic temperature, amount of
/// substance, and luminous intensity. The semantic marker occupies no storage
/// and is normalized by dimensional multiplication and division (except
/// index-space markers, whose rules live in `systems::si::laws::index`).
pub struct Dimension<
    Length,
    Mass,
    Time,
    Current,
    Temperature,
    Amount,
    Luminosity,
    Semantics = BaseSemantics,
>(
    #[expect(
        clippy::type_complexity,
        reason = "one zero-sized marker carries all SI axes and semantic identity"
    )]
    PhantomData<(
        Length,
        Mass,
        Time,
        Current,
        Temperature,
        Amount,
        Luminosity,
        Semantics,
    )>,
);

impl<L, M, T, I, Th, N, J, S> Copy for Dimension<L, M, T, I, Th, N, J, S> {}

impl<L, M, T, I, Th, N, J, S> Clone for Dimension<L, M, T, I, Th, N, J, S> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<L, M, T, I, Th, N, J, S> Default for Dimension<L, M, T, I, Th, N, J, S> {
    #[inline]
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<L, M, T, I, Th, N, J, S> core::fmt::Debug for Dimension<L, M, T, I, Th, N, J, S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Dimension")
    }
}

impl<L, M, T, I, Th, N, J, S> PartialEq for Dimension<L, M, T, I, Th, N, J, S> {
    #[inline]
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl<L, M, T, I, Th, N, J, S> Eq for Dimension<L, M, T, I, Th, N, J, S> {}

impl<L, M, T, I, Th, N, J, S> core::hash::Hash for Dimension<L, M, T, I, Th, N, J, S> {
    #[inline]
    fn hash<H: core::hash::Hasher>(&self, _state: &mut H) {}
}

/// Semantic marker for activity.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ActivitySemantics;

/// Semantic marker for activity concentration.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ActivityConcentrationSemantics;

/// Semantic marker for dose equivalent.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct DoseEquivalentSemantics;

/// Semantic marker for dose equivalent rate.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct DoseEquivalentRateSemantics;

/// Semantic marker for ionizing radiation exposure.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct RadiationExposureSemantics;

/// Semantic marker for angular acceleration in radians per second squared.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AngularAccelerationSemantics;

/// Semantic marker for angular velocity or angular frequency in radians per second.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AngularVelocitySemantics;

/// Semantic marker for an amount of information.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct InformationSemantics;

/// Semantic marker for luminous intensity per projected area.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct LuminanceSemantics;

/// Semantic marker for luminous flux in lumens.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct LuminousFluxSemantics;

/// Semantic marker for radiant flux per projected area per solid angle.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct RadianceSemantics;

/// Semantic marker for radiant flux per solid angle.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct RadiantIntensitySemantics;

/// Semantic marker for reactive power in var.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ReactivePowerSemantics;

/// Semantic marker for solid angle in steradians.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct SolidAngleSemantics;

/// Semantic marker for moment of force.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct TorqueSemantics;

/// Semantic marker for mass flow rate.
///
/// A mass flow shares the `kg/s` SI exponents with a mechanical damping
/// coefficient (force per velocity), but a species/continuity flux is not
/// a damper: the marker keeps a mass flow from being substituted for a
/// damping coefficient at public boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct MassFlowRateSemantics;

/// Semantic marker for a radioactive decay constant.
///
/// A decay constant shares the `1/s` SI exponents with frequency and with
/// activity, but a per-nucleus probability rate is neither a cycle rate
/// nor a counted decay rate: the marker keeps a decay constant from being
/// substituted for either at public boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct DecayConstantSemantics;

/// Catalytic events per active site per unit time.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct TurnoverRateSemantics;

/// Semantic marker for a first-order rate constant `k` in `dA/dt = −k·A`.
///
/// Pharmacokinetic absorption and elimination constants and first-order
/// chemical rate constants share the `1/s` SI exponents with frequency, but
/// an e-folding rate is not a cycle rate, and it is not the nuclear decay
/// constant either: the marker keeps a hertz value or a radionuclide's `λ`
/// from being passed as one without an explicit bridge.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct FirstOrderRateConstantSemantics;

/// Semantic marker for apparent power `S`, in volt amperes.
///
/// Active power `P` (W), reactive power `Q` (var) and apparent power `S`
/// (V·A) share the `kg·m²·s⁻³` SI exponents (IEC 80000-6); the marker keeps
/// a transformer or UPS rating from being read as either of the others.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ApparentPowerSemantics;

/// Semantic marker for an angular wavenumber `k = 2π/λ`, in radians per metre.
///
/// It shares the `m⁻¹` SI exponents with the wavenumber `σ = 1/λ`; the
/// marker keeps the factor of 2π between them visible in the types, as the
/// angular-velocity marker does between rad/s and Hz.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AngularWavenumberSemantics;

/// Semantic marker for an elastic modulus.
///
/// Young's, shear, bulk and P-wave moduli and the Lamé parameters share the
/// pressure dimension, but a modulus is a material property, not a state
/// of stress or a pressure: the marker keeps one from being assigned where
/// the other is meant.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ElasticModulusSemantics;

/// Semantic marker for angular momentum.
///
/// Angular momentum shares the `kg·m²/s` SI exponents with action (the
/// Planck-constant dimension), but a rotational state variable is not a
/// Lagrangian action: the marker keeps an angular momentum from being
/// substituted for an action at public boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct AngularMomentumSemantics;

macro_rules! semantic_marker {
    ($($(#[$attr:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$attr])*
            #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
            pub struct $name;
        )+
    };
}

semantic_marker! {
    /// Absolute position along one length axis. A displacement is a length.
    ///
    /// The marker shares the metre axis with length and is not additive and not
    /// scalable: two positions do not add, and a bare scalar does not scale a
    /// coordinate. Frame offsets stay with the consumer.
    PositionSemantics,
    /// A fraction of a volume, including hematocrit and void fraction, on [0, 1].
    VolumeFractionSemantics,
    /// Inertial-to-viscous force ratio.
    ReynoldsNumberSemantics,
    /// Curved-pipe Reynolds number.
    DeanNumberSemantics,
    /// Unsteady inertial-to-viscous ratio.
    WomersleyNumberSemantics,
    /// Flow speed relative to the local speed of sound.
    MachNumberSemantics,
    /// Static-pressure margin above vapour pressure, over dynamic pressure.
    CavitationNumberSemantics,
    /// Pressure difference over dynamic pressure.
    PressureCoefficientSemantics,
    /// Advective distance over a mesh spacing in one time step.
    CourantNumberSemantics,
    /// Momentum diffusivity over thermal diffusivity.
    PrandtlNumberSemantics,
    /// Advective transport over diffusive transport.
    PecletNumberSemantics,
    /// Oscillation time scale over an advective time scale.
    StrouhalNumberSemantics,
    /// Inertial force over surface tension.
    WeberNumberSemantics,
    /// Relaxation time over an observation time.
    DeborahNumberSemantics,
    /// Viscous force over surface tension.
    CapillaryNumberSemantics,
    /// Wall-normal distance in units of the viscous length.
    WallDistancePlusSemantics,
    /// Velocity in units of the friction velocity.
    WallVelocityPlusSemantics,
    /// Sand-grain roughness in units of the viscous length.
    RoughnessPlusSemantics,
    /// Absolute pressure, a point on the pressure axis.
    AbsolutePressureSemantics,
    /// A pressure interval: gauge pressure relative to a stated reference, or a difference.
    PressureDifferenceSemantics,
    /// Rate of shear or strain, distinct from a cyclic frequency.
    ShearRateSemantics,
    /// Momentum diffusivity, distinct from thermal diffusivity.
    KinematicViscositySemantics,
    /// Turbulent kinetic energy per unit mass, distinct from specific energy and absorbed dose.
    TurbulentKineticEnergySemantics,
    /// Pressure divided by mass density.
    KinematicPressureSemantics,
    /// Dissipation of turbulent kinetic energy per unit mass, distinct from an absorbed dose rate.
    TurbulentDissipationRateSemantics,
    /// Energy per volume, distinct from the isotropic pressure that shares its exponents.
    EnergyDensitySemantics,
    /// Counting rate of samples, distinct from a spectral frequency.
    SampleRateSemantics,
    /// Decadic molar attenuation coefficient ε in the Beer–Lambert law A = ε c ℓ.
    DecadicMolarAttenuationSemantics,
    /// Napierian molar attenuation coefficient κ = ln(10) · ε.
    NapierianMolarAttenuationSemantics,
    /// Mass of drug per mass of patient per time.
    BodyMassSpecificDoseRateSemantics,
    /// Normalized frequency in cycles per sample (`f / f_s`), bounded to `[0, 0.5]` at construction.
    NormalizedFrequencySemantics,
    /// Affine coordinate along a pixel or voxel index axis; not additive and not scalable.
    IndexPositionSemantics,
    /// Signed displacement or extent in pixel or voxel index units.
    IndexOffsetSemantics,
    /// Physical length per pixel or voxel index step.
    GridSpacingSemantics,
    /// Power spectral density in W/Hz, distinct from energy (J).
    PowerSpectralDensitySemantics,
    /// Elastic compliance (1/Pa), reciprocal of elastic modulus.
    ElasticComplianceSemantics,
    /// Photon rate (photon/s), distinct from cyclic frequency and activity.
    PhotonFluxSemantics,
    /// Photon flux per unit area (photon/(m²·s)).
    PhotonFluxDensitySemantics,
    /// Sheet resistance (Ω/sq), semantically distinct from lumped electrical impedance.
    SheetResistanceSemantics,
    /// Transmission-line series resistance per unit length (Ω/m).
    ResistancePerLengthSemantics,
    /// Transmission-line series inductance per unit length (H/m), distinct from magnetic permeability.
    InductancePerLengthSemantics,
    /// Transmission-line shunt capacitance per unit length (F/m), distinct from permittivity.
    CapacitancePerLengthSemantics,
    /// Transmission-line shunt conductance per unit length (S/m), distinct from electrical conductivity.
    ConductancePerLengthSemantics,
}
