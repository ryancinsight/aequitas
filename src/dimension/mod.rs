//! Type-level physical dimensions and their algebra.

mod algebra;
mod exponent;
mod local;
mod model;
mod pow;
mod root;
mod semantics;
mod wire;

pub use algebra::{DivideDimension, MultiplyDimension};
pub use exponent::{
    AddExponent, AddMagnitude, Bit0, Bit1, DimensionExponent, MulMagnitude, NegateExponent,
    Negative, Positive, SubExponent, SubMagnitude, Zero,
};
pub use local::Local;
pub(crate) use local::{Counted, Localize};
pub use model::{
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
pub use model::{
    AbsoluteTemperatureSemantics, ActivityConcentrationSemantics, ActivitySemantics,
    AngleSemantics, BaseSemantics, DecayConstantSemantics, Dimension, DoseEquivalentRateSemantics,
    DoseEquivalentSemantics, FlexuralRigiditySemantics, MassDiffusivitySemantics,
    MassFlowRateSemantics, MechanicalImpedanceSemantics, MolarConcentrationSemantics,
    OpticalPowerSemantics, RadiationExposureSemantics, ReciprocalVolumeSemantics,
    SpringStiffnessSemantics, StressSemantics, SurfaceTensionSemantics,
    TemperatureDifferenceSemantics, TurnoverRateSemantics,
};
pub use model::{
    AngularAccelerationSemantics, AngularMomentumSemantics, AngularVelocitySemantics,
    InformationSemantics, LuminanceSemantics, LuminousFluxSemantics, RadianceSemantics,
    RadiantIntensitySemantics, ReactivePowerSemantics, SolidAngleSemantics, TorqueSemantics,
};
pub use pow::PowDimension;
pub use root::{CbrtDimension, SqrtDimension};
pub(crate) use semantics::{AdditiveSemantics, NormalizingSemantics};
pub use semantics::{ScalableSemantics, SemanticTag, TaggedSemantics};

pub use wire::WireDimension;
