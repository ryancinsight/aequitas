//! Runtime discriminant for the Aequitas semantic markers.

use super::{
    AbsolutePressureSemantics, AngularWavenumberSemantics, ApparentPowerSemantics,
    BodyMassSpecificDoseRateSemantics, CapacitancePerLengthSemantics, CapillaryNumberSemantics,
    CavitationNumberSemantics, ConductancePerLengthSemantics, CourantNumberSemantics,
    DeanNumberSemantics, DeborahNumberSemantics, DecadicMolarAttenuationSemantics,
    ElasticComplianceSemantics, ElasticModulusSemantics, EnergyDensitySemantics,
    FirstOrderRateConstantSemantics, GridSpacingSemantics, IndexOffsetSemantics,
    IndexPositionSemantics, InductancePerLengthSemantics, KinematicPressureSemantics,
    KinematicViscositySemantics, MachNumberSemantics, NapierianMolarAttenuationSemantics,
    NormalizedFrequencySemantics, PecletNumberSemantics, PhotonFluxDensitySemantics,
    PhotonFluxSemantics, PositionSemantics, PowerSpectralDensitySemantics, PrandtlNumberSemantics,
    PressureCoefficientSemantics, PressureDifferenceSemantics, ResistancePerLengthSemantics,
    ReynoldsNumberSemantics, RoughnessPlusSemantics, SampleRateSemantics, ShearRateSemantics,
    SheetResistanceSemantics, StrouhalNumberSemantics, TurbulentDissipationRateSemantics,
    TurbulentKineticEnergySemantics, VolumeFractionSemantics, WallDistancePlusSemantics,
    WallVelocityPlusSemantics, WeberNumberSemantics, WomersleyNumberSemantics,
};
use super::{
    AbsoluteTemperatureSemantics, ActivityConcentrationSemantics, ActivitySemantics,
    AngleSemantics, AngularAccelerationSemantics, AngularMomentumSemantics,
    AngularVelocitySemantics, BaseSemantics, DecayConstantSemantics, DoseEquivalentRateSemantics,
    DoseEquivalentSemantics, FlexuralRigiditySemantics, InformationSemantics, LuminanceSemantics,
    LuminousFluxSemantics, MassDiffusivitySemantics, MassFlowRateSemantics,
    MechanicalImpedanceSemantics, MolarConcentrationSemantics, OpticalPowerSemantics,
    RadianceSemantics, RadiantIntensitySemantics, RadiationExposureSemantics,
    ReactivePowerSemantics, ReciprocalVolumeSemantics, SolidAngleSemantics,
    SpringStiffnessSemantics, StressSemantics, SurfaceTensionSemantics,
    TemperatureDifferenceSemantics, TorqueSemantics, TurnoverRateSemantics,
};

macro_rules! semantic_tags {
    ($( $(#[$attribute:meta])* $variant:ident => $name:literal),+ $(,)?) => {
        /// Runtime image of a provider semantic marker.
        ///
        /// SI exponents alone cannot separate stress from pressure or absolute
        /// temperature from a temperature difference.
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum SemanticTag {
            $( $(#[$attribute])* $variant, )+
        }

        impl SemanticTag {
            /// Stable semantic name shared by the Rust and Python wire contracts.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            /// Resolve a stable semantic name.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant),)+
                    _ => None,
                }
            }

            /// Every currently supported semantic marker in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            // Derive the decode bound from the single provider vocabulary.
            pub(crate) const MAX_NAME_LEN: usize = {
                let mut max = 0;
                let mut index = 0;
                while index < Self::ALL.len() {
                    let len = Self::ALL[index].name().len();
                    if len > max {
                        max = len;
                    }
                    index += 1;
                }
                max
            };
        }
    };
}

semantic_tags! {
    /// No semantic distinction beyond the exponent vector.
    #[default]
    Base => "base",
    /// Absolute thermodynamic temperature.
    AbsoluteTemperature => "absolute_temperature",
    /// Thermodynamic temperature difference.
    TemperatureDifference => "temperature_difference",
    /// Interfacial or surface tension.
    SurfaceTension => "surface_tension",
    /// Mechanical spring stiffness.
    SpringStiffness => "spring_stiffness",
    /// Force-per-velocity mechanical impedance.
    MechanicalImpedance => "mechanical_impedance",
    /// Flexural rigidity.
    FlexuralRigidity => "flexural_rigidity",
    /// Plane or rotational angle.
    Angle => "angle",
    /// Geometric reciprocal-volume coefficient.
    ReciprocalVolume => "reciprocal_volume",
    /// Mechanical stress.
    Stress => "stress",
    /// Amount-of-substance concentration per volume.
    MolarConcentration => "molar_concentration",
    /// Radionuclide activity.
    Activity => "activity",
    /// Radionuclide activity per volume.
    ActivityConcentration => "activity_concentration",
    /// Radiation-weighted dose.
    DoseEquivalent => "dose_equivalent",
    /// Radiation-weighted dose per time.
    DoseEquivalentRate => "dose_equivalent_rate",
    /// Ionizing charge liberated per mass of air.
    RadiationExposure => "radiation_exposure",
    /// Angular acceleration in radians per second squared.
    AngularAcceleration => "angular_acceleration",
    /// Angular velocity or angular frequency in radians per second.
    AngularVelocity => "angular_velocity",
    /// An amount of information.
    Information => "information",
    /// Luminous intensity per projected area.
    Luminance => "luminance",
    /// Luminous flux in lumens.
    LuminousFlux => "luminous_flux",
    /// Radiant flux per projected area per solid angle.
    Radiance => "radiance",
    /// Radiant flux per solid angle.
    RadiantIntensity => "radiant_intensity",
    /// Reactive power in var.
    ReactivePower => "reactive_power",
    /// Solid angle in steradians.
    SolidAngle => "solid_angle",
    /// Moment of force.
    Torque => "torque",
    /// Mass diffusivity.
    MassDiffusivity => "mass_diffusivity",
    /// Lens optical power.
    OpticalPower => "optical_power",
    /// Angular momentum.
    AngularMomentum => "angular_momentum",
    /// Mass flow rate.
    MassFlowRate => "mass_flow_rate",
    /// Radioactive decay constant.
    DecayConstant => "decay_constant",
    /// Standard Hounsfield point.
    StandardHu => "standard_hu",
    /// Hounsfield interval.
    HuDifference => "hu_difference",
    /// Legacy shifted CT point.
    ShiftedCtNumber => "shifted_ct_number",
    /// Catalytic turnover per active site.
    TurnoverRate => "turnover_rate",
    /// First-order rate constant.
    FirstOrderRateConstant => "first_order_rate_constant",
    /// Apparent power in volt amperes.
    ApparentPower => "apparent_power",
    /// Angular wavenumber in radians per metre.
    AngularWavenumber => "angular_wavenumber",
    /// Elastic modulus of a material.
    ElasticModulus => "elastic_modulus",
    /// Absolute length coordinate along one axis.
    Position => "position",
    /// Volume fraction on the closed unit interval.
    VolumeFraction => "volume_fraction",
    /// Reynolds number.
    ReynoldsNumber => "reynolds_number",
    /// Dean number.
    DeanNumber => "dean_number",
    /// Womersley number.
    WomersleyNumber => "womersley_number",
    /// Mach number.
    MachNumber => "mach_number",
    /// Cavitation number.
    CavitationNumber => "cavitation_number",
    /// Pressure coefficient.
    PressureCoefficient => "pressure_coefficient",
    /// Courant number.
    CourantNumber => "courant_number",
    /// Prandtl number.
    PrandtlNumber => "prandtl_number",
    /// Péclet number.
    PecletNumber => "peclet_number",
    /// Strouhal number.
    StrouhalNumber => "strouhal_number",
    /// Weber number.
    WeberNumber => "weber_number",
    /// Deborah number.
    DeborahNumber => "deborah_number",
    /// Capillary number.
    CapillaryNumber => "capillary_number",
    /// Wall distance in viscous units, y⁺.
    WallDistancePlus => "wall_distance_plus",
    /// Velocity in friction units, u⁺.
    WallVelocityPlus => "wall_velocity_plus",
    /// Equivalent sand-grain roughness in viscous units, kₛ⁺.
    RoughnessPlus => "roughness_plus",
    /// Absolute pressure.
    AbsolutePressure => "absolute_pressure",
    /// Gauge pressure or a pressure difference.
    PressureDifference => "pressure_difference",
    /// Shear rate or strain rate.
    ShearRate => "shear_rate",
    /// Kinematic viscosity.
    KinematicViscosity => "kinematic_viscosity",
    /// Turbulent kinetic energy per mass.
    TurbulentKineticEnergy => "turbulent_kinetic_energy",
    /// Kinematic pressure, p/ρ.
    KinematicPressure => "kinematic_pressure",
    /// Turbulent dissipation rate.
    TurbulentDissipationRate => "turbulent_dissipation_rate",
    /// Energy per volume, distinct from pressure.
    EnergyDensity => "energy_density",
    /// Samples per time, distinct from a spectral frequency.
    SampleRate => "sample_rate",
    /// Decadic molar attenuation coefficient.
    DecadicMolarAttenuation => "decadic_molar_attenuation",
    /// Napierian molar attenuation coefficient.
    NapierianMolarAttenuation => "napierian_molar_attenuation",
    /// Drug mass per body mass per time.
    BodyMassSpecificDoseRate => "body_mass_specific_dose_rate",
    /// Normalized frequency in cycles per sample (`f / f_s`).
    NormalizedFrequency => "normalized_frequency",
    /// Affine coordinate along a pixel or voxel index axis.
    IndexPosition => "index_position",
    /// Signed offset in pixel or voxel index units.
    IndexOffset => "index_offset",
    /// Physical length per pixel or voxel index step.
    GridSpacing => "grid_spacing",
    /// Power spectral density in W/Hz, distinct from energy.
    PowerSpectralDensity => "power_spectral_density",
    /// Elastic compliance (1/Pa), reciprocal of elastic modulus.
    ElasticCompliance => "elastic_compliance",
    /// Photon rate (photon/s), distinct from cyclic frequency and activity.
    PhotonFlux => "photon_flux",
    /// Photon flux per unit area (photon/(m²·s)).
    PhotonFluxDensity => "photon_flux_density",
    /// Sheet resistance (Ω/sq), distinct from lumped electrical impedance.
    SheetResistance => "sheet_resistance",
    /// Transmission-line series resistance per unit length (Ω/m).
    ResistancePerLength => "resistance_per_length",
    /// Transmission-line series inductance per unit length (H/m), distinct from magnetic permeability.
    InductancePerLength => "inductance_per_length",
    /// Transmission-line shunt capacitance per unit length (F/m), distinct from permittivity.
    CapacitancePerLength => "capacitance_per_length",
    /// Transmission-line shunt conductance per unit length (S/m), distinct from electrical conductivity.
    ConductancePerLength => "conductance_per_length",
}

/// Type-level marker with a runtime discriminant.
///
/// Implemented for every built-in semantic marker Aequitas exports. A marker
/// without an implementation cannot be reflected into the shared vocabulary.
pub trait TaggedSemantics {
    /// Runtime image of this marker.
    const TAG: SemanticTag;
}

/// Semantic markers whose like quantities add and subtract linearly.
///
/// Every marker states its additivity where it is tagged below, so a new
/// marker cannot be added without deciding it. Absolute temperature is a
/// point on an affine scale and a temperature difference is its interval;
/// their mixed addition rules live in the affine arithmetic, not here.
pub(crate) trait AdditiveSemantics {}

/// Semantic markers that may be multiplied or divided by a bare scalar.
///
/// A length position is a point on an affine line: scaling it by a number is
/// not a displacement, so [`PositionSemantics`](super::PositionSemantics) does
/// not implement this. Every other marker does, including absolute
/// temperature, whose 0.11 scaling behavior stays available.
pub trait ScalableSemantics {}

/// Semantic markers whose products, quotients, powers, and roots normalize to `BaseSemantics`.
///
/// [`PositionSemantics`](super::PositionSemantics) and index-space markers opt
/// out so affine coordinate points cannot be multiplied, divided, raised to a
/// power, or rooted, and so `systems::si::laws::index` can preserve
/// `IndexOffset` and `GridSpacing` across index-space algebra.
pub(crate) trait NormalizingSemantics {}

macro_rules! tagged_semantics {
    ($($marker:ty => $tag:ident $(, $flag:ident)?);+ $(;)?) => {
        $(
            impl TaggedSemantics for $marker {
                const TAG: SemanticTag = SemanticTag::$tag;
            }
            tagged_semantics!(@flag $marker $(, $flag)?);
        )+
    };
    (@flag $marker:ty) => {
        impl ScalableSemantics for $marker {}
        impl NormalizingSemantics for $marker {}
    };
    (@flag $marker:ty, additive) => {
        impl AdditiveSemantics for $marker {}
        impl ScalableSemantics for $marker {}
        impl NormalizingSemantics for $marker {}
    };
    (@flag $marker:ty, point) => {};
    (@flag $marker:ty, index_additive) => {
        impl AdditiveSemantics for $marker {}
        impl ScalableSemantics for $marker {}
    };
    (@flag $marker:ty, index_point) => {};
}

tagged_semantics! {
    BaseSemantics => Base, additive;
    AbsoluteTemperatureSemantics => AbsoluteTemperature;
    TemperatureDifferenceSemantics => TemperatureDifference, additive;
    SurfaceTensionSemantics => SurfaceTension, additive;
    SpringStiffnessSemantics => SpringStiffness, additive;
    MechanicalImpedanceSemantics => MechanicalImpedance, additive;
    FlexuralRigiditySemantics => FlexuralRigidity, additive;
    AngleSemantics => Angle, additive;
    ReciprocalVolumeSemantics => ReciprocalVolume, additive;
    StressSemantics => Stress, additive;
    MolarConcentrationSemantics => MolarConcentration, additive;
    ActivitySemantics => Activity, additive;
    ActivityConcentrationSemantics => ActivityConcentration, additive;
    DoseEquivalentSemantics => DoseEquivalent, additive;
    DoseEquivalentRateSemantics => DoseEquivalentRate, additive;
    RadiationExposureSemantics => RadiationExposure, additive;
    AngularAccelerationSemantics => AngularAcceleration, additive;
    AngularVelocitySemantics => AngularVelocity, additive;
    InformationSemantics => Information, additive;
    LuminanceSemantics => Luminance, additive;
    LuminousFluxSemantics => LuminousFlux, additive;
    MassDiffusivitySemantics => MassDiffusivity, additive;
    OpticalPowerSemantics => OpticalPower, additive;
    AngularMomentumSemantics => AngularMomentum, additive;
    MassFlowRateSemantics => MassFlowRate, additive;
    DecayConstantSemantics => DecayConstant, additive;
    TurnoverRateSemantics => TurnoverRate, additive;
    RadianceSemantics => Radiance, additive;
    RadiantIntensitySemantics => RadiantIntensity, additive;
    ReactivePowerSemantics => ReactivePower, additive;
    SolidAngleSemantics => SolidAngle, additive;
    TorqueSemantics => Torque, additive;
    FirstOrderRateConstantSemantics => FirstOrderRateConstant, additive;
    ApparentPowerSemantics => ApparentPower, additive;
    AngularWavenumberSemantics => AngularWavenumber, additive;
    ElasticModulusSemantics => ElasticModulus, additive;
    PositionSemantics => Position, point;
    VolumeFractionSemantics => VolumeFraction, additive;
    ReynoldsNumberSemantics => ReynoldsNumber, additive;
    DeanNumberSemantics => DeanNumber, additive;
    WomersleyNumberSemantics => WomersleyNumber, additive;
    MachNumberSemantics => MachNumber, additive;
    CavitationNumberSemantics => CavitationNumber, additive;
    PressureCoefficientSemantics => PressureCoefficient, additive;
    CourantNumberSemantics => CourantNumber, additive;
    PrandtlNumberSemantics => PrandtlNumber, additive;
    PecletNumberSemantics => PecletNumber, additive;
    StrouhalNumberSemantics => StrouhalNumber, additive;
    WeberNumberSemantics => WeberNumber, additive;
    DeborahNumberSemantics => DeborahNumber, additive;
    CapillaryNumberSemantics => CapillaryNumber, additive;
    WallDistancePlusSemantics => WallDistancePlus, additive;
    WallVelocityPlusSemantics => WallVelocityPlus, additive;
    RoughnessPlusSemantics => RoughnessPlus, additive;
    AbsolutePressureSemantics => AbsolutePressure;
    PressureDifferenceSemantics => PressureDifference, additive;
    ShearRateSemantics => ShearRate, additive;
    KinematicViscositySemantics => KinematicViscosity, additive;
    TurbulentKineticEnergySemantics => TurbulentKineticEnergy, additive;
    KinematicPressureSemantics => KinematicPressure, additive;
    TurbulentDissipationRateSemantics => TurbulentDissipationRate, additive;
    EnergyDensitySemantics => EnergyDensity, additive;
    SampleRateSemantics => SampleRate, additive;
    DecadicMolarAttenuationSemantics => DecadicMolarAttenuation, additive;
    NapierianMolarAttenuationSemantics => NapierianMolarAttenuation, additive;
    BodyMassSpecificDoseRateSemantics => BodyMassSpecificDoseRate, additive;
    NormalizedFrequencySemantics => NormalizedFrequency, additive;
    IndexPositionSemantics => IndexPosition, index_point;
    IndexOffsetSemantics => IndexOffset, index_additive;
    GridSpacingSemantics => GridSpacing, index_additive;
    PowerSpectralDensitySemantics => PowerSpectralDensity, additive;
    ElasticComplianceSemantics => ElasticCompliance, additive;
    PhotonFluxSemantics => PhotonFlux, additive;
    PhotonFluxDensitySemantics => PhotonFluxDensity, additive;
    SheetResistanceSemantics => SheetResistance, additive;
    ResistancePerLengthSemantics => ResistancePerLength, additive;
    InductancePerLengthSemantics => InductancePerLength, additive;
    CapacitancePerLengthSemantics => CapacitancePerLength, additive;
    ConductancePerLengthSemantics => ConductancePerLength, additive;
}

impl SemanticTag {
    /// Small integer image used for hashing. Wire records use [`Self::name`].
    ///
    /// The mapping is exhaustive, so adding a marker fails compilation here
    /// until it is numbered.
    #[must_use]
    pub const fn discriminant(self) -> u8 {
        match self {
            Self::Base => 0,
            Self::AbsoluteTemperature => 1,
            Self::TemperatureDifference => 2,
            Self::SurfaceTension => 3,
            Self::SpringStiffness => 4,
            Self::MechanicalImpedance => 5,
            Self::FlexuralRigidity => 6,
            Self::Angle => 7,
            Self::ReciprocalVolume => 8,
            Self::Stress => 9,
            Self::MolarConcentration => 10,
            Self::Activity => 11,
            Self::ActivityConcentration => 12,
            Self::DoseEquivalent => 13,
            Self::DoseEquivalentRate => 14,
            Self::RadiationExposure => 15,
            Self::AngularAcceleration => 16,
            Self::AngularVelocity => 17,
            Self::Information => 18,
            Self::Luminance => 19,
            Self::LuminousFlux => 20,
            Self::Radiance => 21,
            Self::RadiantIntensity => 22,
            Self::ReactivePower => 23,
            Self::SolidAngle => 24,
            Self::Torque => 25,
            Self::MassDiffusivity => 26,
            Self::OpticalPower => 27,
            Self::AngularMomentum => 28,
            Self::MassFlowRate => 29,
            Self::DecayConstant => 30,
            Self::StandardHu => 31,
            Self::HuDifference => 32,
            Self::ShiftedCtNumber => 33,
            Self::TurnoverRate => 34,
            Self::FirstOrderRateConstant => 35,
            Self::ApparentPower => 36,
            Self::AngularWavenumber => 37,
            Self::ElasticModulus => 38,
            Self::Position => 39,
            Self::VolumeFraction => 40,
            Self::ReynoldsNumber => 41,
            Self::DeanNumber => 42,
            Self::WomersleyNumber => 43,
            Self::MachNumber => 44,
            Self::CavitationNumber => 45,
            Self::PressureCoefficient => 46,
            Self::CourantNumber => 47,
            Self::PrandtlNumber => 48,
            Self::PecletNumber => 49,
            Self::StrouhalNumber => 50,
            Self::WeberNumber => 51,
            Self::DeborahNumber => 52,
            Self::CapillaryNumber => 53,
            Self::WallDistancePlus => 54,
            Self::WallVelocityPlus => 55,
            Self::RoughnessPlus => 56,
            Self::AbsolutePressure => 57,
            Self::PressureDifference => 58,
            Self::ShearRate => 59,
            Self::KinematicViscosity => 60,
            Self::TurbulentKineticEnergy => 61,
            Self::KinematicPressure => 62,
            Self::TurbulentDissipationRate => 63,
            Self::EnergyDensity => 64,
            Self::SampleRate => 65,
            Self::DecadicMolarAttenuation => 66,
            Self::NapierianMolarAttenuation => 67,
            Self::BodyMassSpecificDoseRate => 68,
            Self::NormalizedFrequency => 69,
            Self::IndexPosition => 70,
            Self::IndexOffset => 71,
            Self::GridSpacing => 72,
            Self::PowerSpectralDensity => 73,
            Self::ElasticCompliance => 74,
            Self::PhotonFlux => 75,
            Self::PhotonFluxDensity => 76,
            Self::SheetResistance => 77,
            Self::ResistancePerLength => 78,
            Self::InductancePerLength => 79,
            Self::CapacitancePerLength => 80,
            Self::ConductancePerLength => 81,
        }
    }
}
