//! Runtime discriminant for the Aequitas semantic markers.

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
use super::{
    AngularWavenumberSemantics, ApparentPowerSemantics, ElasticModulusSemantics,
    FirstOrderRateConstantSemantics,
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
    /// First-order rate constant. At 25 bytes this is now the longest wire
    /// name; the framed coordinate-record bound follows the vocabulary.
    FirstOrderRateConstant => "first_order_rate_constant",
    /// Apparent power in volt amperes.
    ApparentPower => "apparent_power",
    /// Angular wavenumber in radians per metre.
    AngularWavenumber => "angular_wavenumber",
    /// Elastic modulus of a material.
    ElasticModulus => "elastic_modulus",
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

macro_rules! tagged_semantics {
    ($($marker:ty => $tag:ident $(, $additive:ident)?);+ $(;)?) => {
        $(
            impl TaggedSemantics for $marker {
                const TAG: SemanticTag = SemanticTag::$tag;
            }
            $(tagged_semantics!(@$additive $marker);)?
        )+
    };
    (@additive $marker:ty) => {
        impl AdditiveSemantics for $marker {}
    };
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
        }
    }
}
