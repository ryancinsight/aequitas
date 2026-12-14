//! Type-level physical dimensions and their algebra.

mod algebra;
mod exponent;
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
pub use model::{
    AngularWavenumberSemantics, ApparentPowerSemantics, ElasticModulusSemantics,
    FirstOrderRateConstantSemantics,
};
pub use pow::PowDimension;
pub use root::{CbrtDimension, SqrtDimension};
pub(crate) use semantics::AdditiveSemantics;
pub use semantics::{SemanticTag, TaggedSemantics};

pub use wire::WireDimension;
