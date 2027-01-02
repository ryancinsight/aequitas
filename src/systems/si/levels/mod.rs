//! Logarithmic ratio units from SI Brochure Table 8, footnote (m),
//! and reference-anchored absolute levels (`dBm`, `dBW`, `dBV`, `dBµV`).

mod absolute;
mod per_length;
mod ratio;
mod slope;
mod units;
mod wrapper;

pub use absolute::{
    AbsoluteLevel, Dbm, DbmLevel, Dbuv, DbuvLevel, Dbv, DbvLevel, Dbw, DbwLevel, LevelReference,
};
pub use per_length::{
    AttenuationCoefficient, DecibelPerCentimeter, DecibelPerMeter, LogRatioPerLength,
    LogarithmicDensityUnit, NeperPerMeter,
};
pub use ratio::{AmplitudeLevel, LogRatio, NoiseFigure, PowerLevel};
pub use slope::{
    AttenuationSlope, DecibelPerCentimeterMegahertz, DecibelPerMeterMegahertz,
    LogRatioPerLengthPerFrequency, LogarithmicSlopeUnit, NeperPerMeterHertz,
};
pub use units::{AmplitudeRatio, Bel, Decibel, LogarithmicUnit, Neper, PowerRatio};
