//! Assignments the 0.12 markers reject.
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let origin = Position::from_base(1.0_f64);
//! let _ = origin + origin;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let origin = Position::from_base(1.0_f64);
//! let _ = origin * 2.0;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let origin = Position::from_base(1.0_f64);
//! let _ = 2.0_f64 * origin;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::AbsolutePressure;
//! let pressure = AbsolutePressure::from_base(101_325.0_f64);
//! let _ = pressure + pressure;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{Frequency, ShearRate};
//! fn apparent(rate: ShearRate<f64>) -> f64 { rate.into_base() }
//! let _ = apparent(Frequency::from_base(50.0_f64));
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{KinematicViscosity, ThermalDiffusivity};
//! let alpha = ThermalDiffusivity::from_base(1.4e-7_f64);
//! let _nu: KinematicViscosity = alpha;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{Dimensionless, VolumeFraction};
//! let ratio = Dimensionless::from_base(45.0_f64);
//! let _: VolumeFraction = ratio;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ForcePerLength, SpringStiffness};
//! let line_load = ForcePerLength::from_base(10.0_f64);
//! let _: SpringStiffness = line_load;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ForcePerLength, SurfaceTension};
//! let line_load = ForcePerLength::from_base(10.0_f64);
//! let _: SurfaceTension = line_load;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{Frequency, NormalizedFrequency};
//! let cutoff = NormalizedFrequency::try_from_sample_fraction(0.05_f64).expect("valid");
//! let _: Frequency = cutoff;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{Dimensionless, NormalizedFrequency};
//! let cutoff = NormalizedFrequency::try_from_sample_fraction(0.05_f64).expect("valid");
//! let _: Dimensionless = cutoff;
//! ```
