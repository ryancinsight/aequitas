//! Logarithmic ratio units from SI Brochure Table 8, footnote (m).

mod per_length;
mod ratio;
mod slope;
mod units;

pub use per_length::{
    AttenuationCoefficient, DecibelPerCentimeter, DecibelPerMeter, LogRatioPerLength,
    LogarithmicDensityUnit, NeperPerMeter,
};
pub use ratio::{AmplitudeLevel, LogRatio, PowerLevel};
pub use slope::{
    AttenuationSlope, DecibelPerCentimeterMegahertz, DecibelPerMeterMegahertz,
    LogRatioPerLengthPerFrequency, LogarithmicSlopeUnit, NeperPerMeterHertz,
};
pub use units::{AmplitudeRatio, Bel, Decibel, LogarithmicUnit, Neper, PowerRatio};
