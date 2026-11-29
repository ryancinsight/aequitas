//! Type-level physical dimensions and their algebra.

mod algebra;
mod exponent;
mod model;
mod pow;
mod root;

pub use algebra::{DivideDimension, MultiplyDimension};
pub use exponent::{
    AddExponent, AddMagnitude, Bit0, Bit1, CompareMagnitude, DimensionExponent, DivExact,
    DoubleExponent, DoubleMagnitude, Equal, Greater, Less, Magnitude, MulExponent, MulMagnitude,
    NegateExponent, Negative, NonZeroMagnitude, Positive, SignedExponent, SubExponent,
    SubMagnitude, Zero,
};
pub use model::{
    AbsoluteTemperatureSemantics, ActivityConcentrationSemantics, ActivitySemantics,
    AngleSemantics, BaseSemantics, Dimension, DoseEquivalentRateSemantics, DoseEquivalentSemantics,
    FlexuralRigiditySemantics, MechanicalImpedanceSemantics, MolarConcentrationSemantics,
    RadiationExposureSemantics, ReciprocalVolumeSemantics, SpringStiffnessSemantics,
    StressSemantics, SurfaceTensionSemantics, TemperatureDifferenceSemantics,
};
pub use model::{
    AngularAccelerationSemantics, AngularVelocitySemantics, InformationSemantics,
    LuminanceSemantics, LuminousFluxSemantics, RadianceSemantics, RadiantIntensitySemantics,
    ReactivePowerSemantics, SolidAngleSemantics, TorqueSemantics,
};
pub use pow::PowDimension;
pub use root::{CbrtDimension, SqrtDimension};
