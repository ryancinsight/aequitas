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
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ElasticModulus, Pressure};
//! let gauge = Pressure::from_base(2.0e5_f64);
//! let _: ElasticModulus = gauge;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ElasticModulus, Stress};
//! let shear = ElasticModulus::from_base(8.0e10_f64);
//! let _: Stress = shear;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::{quantities::PowerPerLength, units::MilliwattPerSquareCentimeter};
//! let _ = PowerPerLength::<f64>::from_unit::<MilliwattPerSquareCentimeter>(50.0);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::{quantities::Frequency, units::Becquerel};
//! let _ = Frequency::from_unit::<Becquerel>(800.0_f64);
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{Frequency, TurnoverRate};
//! let sampling = Frequency::from_base(2.0_f64);
//! let _: TurnoverRate = sampling;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{FirstOrderRateConstant, Frequency};
//! let transducer = Frequency::from_base(1.0e6_f64);
//! let _: FirstOrderRateConstant = transducer;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{DecayConstant, FirstOrderRateConstant};
//! let lambda = DecayConstant::from_base(1.0e-3_f64);
//! let _: FirstOrderRateConstant = lambda;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::{quantities::AbsorbedDose, units::Sievert};
//! let _ = AbsorbedDose::from_unit::<Sievert>(1.0_f64);
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ApparentPower, ReactivePower};
//! let q = ReactivePower::from_base(600.0_f64);
//! let _: ApparentPower = q;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ApparentPower, Power};
//! let p = Power::from_base(800.0_f64);
//! let _: ApparentPower = p;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{ApparentPower, ReactivePower};
//! let s = ApparentPower::from_base(1_000.0_f64);
//! let _ = s + ReactivePower::from_base(600.0_f64);
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{AngularWavenumber, Wavenumber};
//! let sigma = Wavenumber::from_base(1.0e3_f64);
//! let _: AngularWavenumber = sigma;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{AngularWavenumber, Wavenumber};
//! let k = AngularWavenumber::from_base(1.0e3_f64);
//! let _: Wavenumber = k;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let idx = IndexPosition::from_base(4.0_f64);
//! let _ = idx + idx;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let idx = IndexPosition::from_base(4.0_f64);
//! let _ = idx * 2.0;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let idx = IndexPosition::from_base(4.0_f64);
//! let _ = 2.0_f64 * idx;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{IndexPosition, Position};
//! let pos = Position::from_base(1.0_f64);
//! let _: IndexPosition = pos;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{IndexOffset, Length};
//! let len = Length::from_base(1.0_f64);
//! let _: IndexOffset = len;
//! ```
//!
//! ```compile_fail,E0308
//! use aequitas::systems::si::quantities::{GridSpacing, Length};
//! let len = Length::from_base(1.0_f64);
//! let _: GridSpacing = len;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let _ = IndexPosition::from_base(4.0_f64).powi::<typenum::P2>();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let _ = IndexPosition::from_base(4.0_f64).reciprocal();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let _ = IndexPosition::from_base(4.0_f64).sqrt();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let _ = IndexPosition::from_base(8.0_f64).cbrt();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexOffset;
//! let _ = IndexOffset::from_base(4.0_f64).powi::<typenum::P2>();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexOffset;
//! let _ = IndexOffset::from_base(4.0_f64).reciprocal();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexOffset;
//! let _ = IndexOffset::from_base(4.0_f64).sqrt();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexOffset;
//! let _ = IndexOffset::from_base(8.0_f64).cbrt();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::GridSpacing;
//! let _ = GridSpacing::from_base(0.5_f64).powi::<typenum::P2>();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::GridSpacing;
//! let _ = GridSpacing::from_base(0.5_f64).reciprocal();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Dimensionless, Position};
//! let _ = Position::from_base(1.0_f64) * Dimensionless::from_base(2.0_f64);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let pos = Position::from_base(1.0_f64);
//! let _ = pos * pos;
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Position, Time};
//! let _ = Position::from_base(1.0_f64) / Time::from_base(2.0_f64);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let _ = Position::from_base(2.0_f64).powi::<typenum::P2>();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let _ = Position::from_base(2.0_f64).reciprocal();
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::Position;
//! let _ = -Position::from_base(1.0_f64);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::IndexPosition;
//! let _ = -IndexPosition::from_base(1.0_f64);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::ThermodynamicTemperature;
//! let _ = -ThermodynamicTemperature::from_base(300.0_f64);
//! ```
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::AbsolutePressure;
//! let _ = -AbsolutePressure::from_base(101_325.0_f64);
//! ```
//!
//! `PowerSpectralDensity` (`W/Hz`) and `Energy` (`J`) share `M·L²·T⁻²` but cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Energy, PowerSpectralDensity};
//! let psd = PowerSpectralDensity::from_base(1.0e-18_f64);
//! let e: Energy = psd;
//! ```
//!
//! `PhotonFlux` (`photon/s`) and `Frequency` (`Hz`) share `T⁻¹` but cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Frequency, PhotonFlux};
//! let flux = PhotonFlux::from_base(1.0e9_f64);
//! let f: Frequency = flux;
//! ```
//!
//! `ElasticCompliance` (`Pa⁻¹`) and hydraulic `Compliance` (`m³/Pa`) do not mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{Compliance, ElasticCompliance};
//! let s = ElasticCompliance::from_base(1.5e-11_f64);
//! let c: Compliance = s;
//! ```
//!
//! `SheetResistance` (`Ω/sq`) and lumped `ElectricalImpedance` (`Ω`) cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{ElectricalImpedance, SheetResistance};
//! let rs = SheetResistance::from_base(0.5e-3_f64);
//! let _z: ElectricalImpedance = rs;
//! ```
//!
//! `InductancePerLength` (`H/m`) and `MagneticPermeability` (`H/m`) cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{InductancePerLength, MagneticPermeability};
//! let l_prime = InductancePerLength::from_base(330.0e-9_f64);
//! let _mu: MagneticPermeability = l_prime;
//! ```
//!
//! `CapacitancePerLength` (`F/m`) and `Permittivity` (`F/m`) cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{CapacitancePerLength, Permittivity};
//! let c_prime = CapacitancePerLength::from_base(130.0e-12_f64);
//! let _eps: Permittivity = c_prime;
//! ```
//!
//! `ConductancePerLength` (`S/m`) and `ElectricalConductivity` (`S/m`) cannot mix:
//!
//! ```compile_fail
//! use aequitas::systems::si::quantities::{ConductancePerLength, ElectricalConductivity};
//! let g_prime = ConductancePerLength::from_base(1.0e-6_f64);
//! let _sigma: ElectricalConductivity = g_prime;
//! ```
