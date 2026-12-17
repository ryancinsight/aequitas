//! Named SI quantity aliases.

use crate::quantity::Quantity;

use super::dimensions;

/// Dimensionless quantity.
pub type Dimensionless<T = f64> = Quantity<T, dimensions::Dimensionless>;
/// Plane or rotational angle quantity, stored in radians.
pub type Angle<T = f64> = Quantity<T, dimensions::Angle>;
/// Length quantity, a displacement or extent.
pub type Length<T = f64> = Quantity<T, dimensions::Length>;
/// Absolute position along one axis.
///
/// `Position + Length` and `Length + Position` are positions. The difference
/// of two positions is a length. Two positions do not add, and a bare scalar
/// does not scale a position. Millimetres and metres convert by scale alone;
/// a frame origin is consumer policy. A `D`-dimensional physical point is
/// `[Position<T>; D]` (or a Leto vector of `Position`); a displacement is the
/// same shape of `Length`.
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::Position;
/// let origin = Position::from_base(1.0_f64);
/// let _ = origin + origin;
/// ```
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::Position;
/// let origin = Position::from_base(1.0_f64);
/// let _ = origin * 2.0;
/// ```
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::Position;
/// let origin = Position::from_base(1.0_f64);
/// let _ = 2.0 * origin;
/// ```
pub type Position<T = f64> = Quantity<T, dimensions::Position>;
/// Reciprocal-length quantity.
pub type ReciprocalLength<T = f64> = Quantity<T, dimensions::ReciprocalLength>;
/// Mass quantity.
pub type Mass<T = f64> = Quantity<T, dimensions::Mass>;
/// Time quantity.
pub type Time<T = f64> = Quantity<T, dimensions::Time>;
/// Electric-current quantity.
pub type ElectricCurrent<T = f64> = Quantity<T, dimensions::ElectricCurrent>;
/// Electric-charge quantity.
pub type ElectricCharge<T = f64> = Quantity<T, dimensions::ElectricCharge>;
/// Electric-dipole-moment quantity.
pub type ElectricDipoleMoment<T = f64> = Quantity<T, dimensions::ElectricDipoleMoment>;
/// Electric-potential quantity.
pub type ElectricPotential<T = f64> = Quantity<T, dimensions::ElectricPotential>;
/// Electric-conductance quantity.
pub type ElectricConductance<T = f64> = Quantity<T, dimensions::ElectricConductance>;
/// Electrical-conductivity quantity.
pub type ElectricalConductivity<T = f64> = Quantity<T, dimensions::ElectricalConductivity>;
/// Electric-conductance-per-area quantity.
pub type ConductancePerArea<T = f64> = Quantity<T, dimensions::ConductancePerArea>;
/// Electrical-impedance quantity, including complex impedance phasors.
pub type ElectricalImpedance<T = f64> = Quantity<T, dimensions::ElectricalImpedance>;
/// Capacitance quantity.
pub type Capacitance<T = f64> = Quantity<T, dimensions::Capacitance>;
/// Capacitance-per-area quantity.
pub type CapacitancePerArea<T = f64> = Quantity<T, dimensions::CapacitancePerArea>;
/// Electric polarizability quantity, including complex phasors.
pub type Polarizability<T = f64> = Quantity<T, dimensions::Polarizability>;
/// Magnetic flux density quantity, the `B` field of the Lorentz force law.
pub type MagneticFluxDensity<T = f64> = Quantity<T, dimensions::MagneticFluxDensity>;
/// Magnetic flux density rate, also the dimension of curl E.
pub type MagneticFluxDensityRate<T = f64> = Quantity<T, dimensions::MagneticFluxDensityRate>;
/// Thermodynamic-temperature quantity.
pub type ThermodynamicTemperature<T = f64> = Quantity<T, dimensions::ThermodynamicTemperature>;
/// Temperature-difference quantity.
pub type TemperatureDifference<T = f64> = Quantity<T, dimensions::TemperatureDifference>;
/// Reciprocal-temperature quantity.
pub type ReciprocalTemperature<T = f64> = Quantity<T, dimensions::ReciprocalTemperature>;
/// Reciprocal-squared-temperature quantity.
pub type ReciprocalTemperatureSquared<T = f64> =
    Quantity<T, dimensions::ReciprocalTemperatureSquared>;
/// Amount-of-substance quantity.
pub type AmountOfSubstance<T = f64> = Quantity<T, dimensions::AmountOfSubstance>;
/// Luminous-intensity quantity.
pub type LuminousIntensity<T = f64> = Quantity<T, dimensions::LuminousIntensity>;
/// Area quantity.
pub type Area<T = f64> = Quantity<T, dimensions::Area>;
/// Area-per-mass quantity.
pub type AreaPerMass<T = f64> = Quantity<T, dimensions::AreaPerMass>;
/// Volume quantity.
pub type Volume<T = f64> = Quantity<T, dimensions::Volume>;
/// Number-density quantity, expressed as entities per volume.
pub type NumberDensity<T = f64> = Quantity<T, dimensions::NumberDensity>;
/// Reciprocal-volume quantity for geometric field coefficients.
pub type ReciprocalVolume<T = f64> = Quantity<T, dimensions::ReciprocalVolume>;
/// Molar-concentration quantity, expressed as amount of substance per volume.
pub type MolarConcentration<T = f64> = Quantity<T, dimensions::MolarConcentration>;
/// Molar-mass quantity.
pub type MolarMass<T = f64> = Quantity<T, dimensions::MolarMass>;
/// Volumetric reaction rate.
pub type ReactionRate<T = f64> = Quantity<T, dimensions::ReactionRate>;
/// Second-order concentration-based mass-action coefficient.
pub type SecondOrderRateCoefficient<T = f64> = Quantity<T, dimensions::SecondOrderRateCoefficient>;
/// Third-order concentration-based mass-action coefficient.
pub type ThirdOrderRateCoefficient<T = f64> = Quantity<T, dimensions::ThirdOrderRateCoefficient>;
/// Molar flux across a surface.
pub type MolarFlux<T = f64> = Quantity<T, dimensions::MolarFlux>;
/// Velocity quantity.
pub type Velocity<T = f64> = Quantity<T, dimensions::Velocity>;
/// Reciprocal-velocity quantity, the unit of a per-speed density.
pub type ReciprocalVelocity<T = f64> = Quantity<T, dimensions::ReciprocalVelocity>;
/// Temperature derivative of velocity, expressed in m/(s·K).
pub type VelocityPerTemperature<T = f64> = Quantity<T, dimensions::VelocityPerTemperature>;
/// Acceleration quantity.
pub type Acceleration<T = f64> = Quantity<T, dimensions::Acceleration>;
/// Frequency quantity.
pub type Frequency<T = f64> = Quantity<T, dimensions::Frequency>;
/// Shear rate, distinct from [`Frequency`].
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{Frequency, ShearRate};
/// fn mu_app(gamma_dot: ShearRate<f64>) -> f64 { gamma_dot.into_base() }
/// let f = Frequency::from_base(50.0_f64);
/// let _ = mu_app(f);
/// ```
pub type ShearRate<T = f64> = Quantity<T, dimensions::ShearRate>;
/// Sample rate, distinct from [`Frequency`].
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{Frequency, SampleRate};
/// let f = Frequency::from_base(44_100.0_f64);
/// let _: SampleRate = f;
/// ```
pub type SampleRate<T = f64> = Quantity<T, dimensions::SampleRate>;
/// Body-mass-normalised dose rate, distinct from [`Frequency`].
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{BodyMassSpecificDoseRate, Frequency};
/// let f = Frequency::from_base(1.0_f64);
/// let _: BodyMassSpecificDoseRate = f;
/// ```
pub type BodyMassSpecificDoseRate<T = f64> = Quantity<T, dimensions::BodyMassSpecificDoseRate>;
/// Reciprocal-time quantity.
pub type ReciprocalTime<T = f64> = Quantity<T, dimensions::ReciprocalTime>;
/// Reciprocal-time-squared quantity, used by vorticity-squared metrics.
pub type ReciprocalTimeSquared<T = f64> = Quantity<T, dimensions::ReciprocalTimeSquared>;
/// Pressure quantity, untagged, for callers that do not distinguish absolute and gauge.
pub type Pressure<T = f64> = Quantity<T, dimensions::Pressure>;
/// Absolute pressure.
///
/// Subtracting two absolute pressures yields a [`PressureDifference`]. Adding
/// two absolute pressures does not compile. Convert gauge to absolute only
/// with an explicit reference.
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::AbsolutePressure;
/// let p = AbsolutePressure::from_base(101_325.0_f64);
/// let _ = p + p;
/// ```
pub type AbsolutePressure<T = f64> = Quantity<T, dimensions::AbsolutePressure>;
/// Gauge pressure or a pressure difference.
pub type PressureDifference<T = f64> = Quantity<T, dimensions::PressureDifference>;
/// Gauge pressure, the same quantity as [`PressureDifference`].
pub type GaugePressure<T = f64> = Quantity<T, dimensions::PressureDifference>;
/// Mechanical stress, dimensionally pressure with distinct semantics.
pub type Stress<T = f64> = Quantity<T, dimensions::Stress>;
/// Elastic modulus quantity, dimensionally pressure with distinct semantics.
///
/// A pressure or a stress is not a modulus; convert explicitly with
/// `ElasticModulus::from_pressure`.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{ElasticModulus, Pressure};
/// let gauge = Pressure::from_base(2.0e5_f64);
/// let _: ElasticModulus = gauge;
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{ElasticModulus, Stress};
/// let shear = ElasticModulus::from_base(8.0e10_f64);
/// let _: Stress = shear;
/// ```
pub type ElasticModulus<T = f64> = Quantity<T, dimensions::ElasticModulus>;
/// Pressure-rate quantity, expressed as pascals per second.
pub type PressureRate<T = f64> = Quantity<T, dimensions::PressureRate>;
/// Force quantity.
pub type Force<T = f64> = Quantity<T, dimensions::Force>;
/// Linear-momentum quantity.
pub type Momentum<T = f64> = Quantity<T, dimensions::Momentum>;
/// Mass-flow-rate quantity.
pub type MassFlowRate<T = f64> = Quantity<T, dimensions::MassFlowRate>;
/// Moment-of-inertia quantity.
pub type MomentOfInertia<T = f64> = Quantity<T, dimensions::MomentOfInertia>;
/// Angular-momentum quantity.
pub type AngularMomentum<T = f64> = Quantity<T, dimensions::AngularMomentum>;
/// Pressure-per-electric-current quantity.
pub type PressurePerElectricCurrent<T = f64> = Quantity<T, dimensions::PressurePerElectricCurrent>;
/// Pressure-per-electric-potential quantity.
pub type PressurePerElectricPotential<T = f64> =
    Quantity<T, dimensions::PressurePerElectricPotential>;
/// Electric-potential-per-pressure quantity.
pub type ElectricPotentialPerPressure<T = f64> =
    Quantity<T, dimensions::ElectricPotentialPerPressure>;
/// Length-per-electric-potential quantity.
pub type LengthPerElectricPotential<T = f64> = Quantity<T, dimensions::LengthPerElectricPotential>;
/// Surface electric-charge density quantity.
pub type SurfaceChargeDensity<T = f64> = Quantity<T, dimensions::SurfaceChargeDensity>;
/// Volume electric-charge density quantity.
pub type VolumeChargeDensity<T = f64> = Quantity<T, dimensions::VolumeChargeDensity>;
/// Mechanical spring-stiffness quantity.
pub type SpringStiffness<T = f64> = Quantity<T, dimensions::SpringStiffness>;
/// Mechanical damping-coefficient quantity.
pub type DampingCoefficient<T = f64> = Quantity<T, dimensions::DampingCoefficient>;
/// Mechanical impedance quantity, including complex force-per-velocity phasors.
pub type MechanicalImpedance<T = f64> = Quantity<T, dimensions::MechanicalImpedance>;
/// Flexural-rigidity quantity.
pub type FlexuralRigidity<T = f64> = Quantity<T, dimensions::FlexuralRigidity>;
/// Pressure-gradient quantity.
pub type PressureGradient<T = f64> = Quantity<T, dimensions::PressureGradient>;
/// Hydraulic-resistance quantity.
pub type HydraulicResistance<T = f64> = Quantity<T, dimensions::HydraulicResistance>;
/// Hydraulic-inertance quantity.
pub type HydraulicInertance<T = f64> = Quantity<T, dimensions::HydraulicInertance>;
/// Hydraulic-compliance quantity.
pub type Compliance<T = f64> = Quantity<T, dimensions::Compliance>;
/// Quadratic-hydraulic-resistance quantity.
pub type QuadraticHydraulicResistance<T = f64> =
    Quantity<T, dimensions::QuadraticHydraulicResistance>;
/// Hydraulic-conductance quantity.
pub type HydraulicConductance<T = f64> = Quantity<T, dimensions::HydraulicConductance>;
/// Energy quantity.
pub type Energy<T = f64> = Quantity<T, dimensions::Energy>;
/// Energy-per-area quantity.
pub type EnergyPerArea<T = f64> = Quantity<T, dimensions::EnergyPerArea>;
/// Surface or interfacial tension quantity.
pub type SurfaceTension<T = f64> = Quantity<T, dimensions::SurfaceTension>;
/// Absorbed-dose quantity.
pub type AbsorbedDose<T = f64> = Quantity<T, dimensions::AbsorbedDose>;
/// Specific-energy quantity, expressed in joules per kilogram.
pub type SpecificEnergy<T = f64> = Quantity<T, dimensions::SpecificEnergy>;
/// Absorbed-dose-rate quantity, equivalently power per mass.
pub type AbsorbedDoseRate<T = f64> = Quantity<T, dimensions::AbsorbedDoseRate>;
/// Specific-absorption-rate quantity, the radiofrequency-dosimetry name for
/// absorbed dose rate.
pub type SpecificAbsorptionRate<T = f64> = Quantity<T, dimensions::SpecificAbsorptionRate>;
/// Molar-energy quantity.
pub type MolarEnergy<T = f64> = Quantity<T, dimensions::MolarEnergy>;
/// Molar-heat-capacity quantity.
pub type MolarHeatCapacity<T = f64> = Quantity<T, dimensions::MolarHeatCapacity>;
/// Power quantity.
pub type Power<T = f64> = Quantity<T, dimensions::Power>;
/// Power per unit length.
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::PowerPerLength, units::MilliwattPerSquareCentimeter};
/// let _ = PowerPerLength::<f64>::from_unit::<MilliwattPerSquareCentimeter>(50.0);
/// ```
pub type PowerPerLength<T = f64> = Quantity<T, dimensions::PowerPerLength>;
/// Power-frequency product.
pub type PowerFrequency<T = f64> = Quantity<T, dimensions::PowerFrequency>;
/// Heat-capacity quantity.
pub type HeatCapacity<T = f64> = Quantity<T, dimensions::HeatCapacity>;
/// Specific-heat-capacity quantity.
pub type SpecificHeatCapacity<T = f64> = Quantity<T, dimensions::SpecificHeatCapacity>;
/// Thermal-conductivity quantity.
pub type ThermalConductivity<T = f64> = Quantity<T, dimensions::ThermalConductivity>;
/// Area-per-time quantity, including planar flow rate per unit width.
pub type AreaPerTime<T = f64> = Quantity<T, dimensions::AreaPerTime>;
/// Thermal-diffusivity quantity.
pub type ThermalDiffusivity<T = f64> = Quantity<T, dimensions::ThermalDiffusivity>;
/// Mass-density quantity.
pub type MassDensity<T = f64> = Quantity<T, dimensions::MassDensity>;
/// Temperature derivative of mass density, expressed in kg/(m³·K).
pub type MassDensityPerTemperature<T = f64> = Quantity<T, dimensions::MassDensityPerTemperature>;
/// Mass-density-rate quantity.
pub type MassDensityRate<T = f64> = Quantity<T, dimensions::MassDensityRate>;
/// Dynamic-viscosity quantity.
pub type DynamicViscosity<T = f64> = Quantity<T, dimensions::DynamicViscosity>;
/// Kinematic viscosity, no longer interchangeable with [`ThermalDiffusivity`].
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{KinematicViscosity, ThermalDiffusivity};
/// let alpha = ThermalDiffusivity::from_base(1.4e-7_f64);
/// let _nu: KinematicViscosity = alpha;
/// ```
pub type KinematicViscosity<T = f64> = Quantity<T, dimensions::KinematicViscosity>;
/// Mass-diffusivity quantity, the Fick-law coefficient.
pub type MassDiffusivity<T = f64> = Quantity<T, dimensions::MassDiffusivity>;
/// Optical-power quantity, the lensmaker/thin-lens focusing power in dioptres.
pub type OpticalPower<T = f64> = Quantity<T, dimensions::OpticalPower>;
/// Volumetric-flow-rate quantity.
pub type VolumetricFlowRate<T = f64> = Quantity<T, dimensions::VolumetricFlowRate>;
/// Acoustic-impedance quantity.
pub type AcousticImpedance<T = f64> = Quantity<T, dimensions::AcousticImpedance>;
/// Intensity quantity, expressed as power per area.
pub type Intensity<T = f64> = Quantity<T, dimensions::Intensity>;
/// Volumetric-power-density quantity.
pub type VolumetricPowerDensity<T = f64> = Quantity<T, dimensions::VolumetricPowerDensity>;
/// Spatial gradient of volumetric power density, expressed in W/m⁴.
pub type VolumetricPowerDensityGradient<T = f64> =
    Quantity<T, dimensions::VolumetricPowerDensityGradient>;
/// Energy-per-volume quantity.
pub type EnergyPerVolume<T = f64> = Quantity<T, dimensions::EnergyPerVolume>;
/// Temperature derivative of reciprocal length, expressed in 1/(m·K).
pub type ReciprocalLengthPerTemperature<T = f64> =
    Quantity<T, dimensions::ReciprocalLengthPerTemperature>;

/// Action, the product of energy and time.
pub type Action<T = f64> = Quantity<T, dimensions::Action>;
/// Newtonian gravitational constant quantity.
pub type GravitationalConstant<T = f64> = Quantity<T, dimensions::GravitationalConstant>;
/// Standard gravitational parameter quantity, `μ = GM`.
pub type StandardGravitationalParameter<T = f64> =
    Quantity<T, dimensions::StandardGravitationalParameter>;
/// Reciprocal amount of substance.
pub type ReciprocalAmountOfSubstance<T = f64> =
    Quantity<T, dimensions::ReciprocalAmountOfSubstance>;
/// Electric permittivity, capacitance per length.
pub type Permittivity<T = f64> = Quantity<T, dimensions::Permittivity>;
/// Magnetic permeability, inductance per length.
pub type MagneticPermeability<T = f64> = Quantity<T, dimensions::MagneticPermeability>;

/// Activity of a radionuclide in decays per second.
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::Frequency, units::Becquerel};
/// let _ = Frequency::from_unit::<Becquerel>(800.0_f64);
/// ```
pub type Activity<T = f64> = Quantity<T, dimensions::Activity>;

/// Radioactive decay constant quantity, the per-nucleus decay rate.
pub type DecayConstant<T = f64> = Quantity<T, dimensions::DecayConstant>;

/// Catalytic events per active site per second at saturation (`k_cat`).
/// A sampling frequency cannot stand in for catalytic turnover.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{Frequency, TurnoverRate};
/// let sampling = Frequency::from_base(2.0_f64);
/// let _: TurnoverRate = sampling;
/// ```
pub type TurnoverRate<T = f64> = Quantity<T, dimensions::TurnoverRate>;

/// First-order rate constant `k` in `dA/dt = −k·A`, such as a
/// pharmacokinetic elimination constant. Neither a frequency nor a nuclear
/// decay constant stands in for it; `FirstOrderRateConstant::from_decay_constant`
/// is the explicit bridge from the latter.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{FirstOrderRateConstant, Frequency};
/// let transducer = Frequency::from_base(1.0e6_f64);
/// let _: FirstOrderRateConstant = transducer;
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{DecayConstant, FirstOrderRateConstant};
/// let lambda = DecayConstant::from_base(1.0e-3_f64);
/// let _: FirstOrderRateConstant = lambda;
/// ```
pub type FirstOrderRateConstant<T = f64> = Quantity<T, dimensions::FirstOrderRateConstant>;

/// Activity per volume.
pub type ActivityConcentration<T = f64> = Quantity<T, dimensions::ActivityConcentration>;

/// Radiation-weighted dose, dimensionally energy per mass.
///
/// ```compile_fail
/// use aequitas::systems::si::{quantities::AbsorbedDose, units::Sievert};
/// let _ = AbsorbedDose::from_unit::<Sievert>(1.0_f64);
/// ```
pub type DoseEquivalent<T = f64> = Quantity<T, dimensions::DoseEquivalent>;

/// Radiation-weighted dose per time.
pub type DoseEquivalentRate<T = f64> = Quantity<T, dimensions::DoseEquivalentRate>;

/// Ionizing radiation exposure in charge of one sign produced per mass of air.
pub type RadiationExposure<T = f64> = Quantity<T, dimensions::RadiationExposure>;

/// Solid angle, stored in steradians.
pub type SolidAngle<T = f64> = Quantity<T, dimensions::SolidAngle>;
/// Magnetic flux, electric potential times time.
pub type MagneticFlux<T = f64> = Quantity<T, dimensions::MagneticFlux>;
/// Inductance, magnetic flux per electric current.
pub type Inductance<T = f64> = Quantity<T, dimensions::Inductance>;
/// Luminous flux, luminous intensity integrated over solid angle.
pub type LuminousFlux<T = f64> = Quantity<T, dimensions::LuminousFlux>;
/// Incident luminous flux per surface area.
pub type Illuminance<T = f64> = Quantity<T, dimensions::Illuminance>;
/// Catalytic activity, amount transformed per unit time.
pub type CatalyticActivity<T = f64> = Quantity<T, dimensions::CatalyticActivity>;
/// Surface mass density, mass per area.
pub type SurfaceDensity<T = f64> = Quantity<T, dimensions::SurfaceDensity>;
/// Specific volume, volume per mass.
pub type SpecificVolume<T = f64> = Quantity<T, dimensions::SpecificVolume>;
/// Electric current per cross-sectional area.
pub type CurrentDensity<T = f64> = Quantity<T, dimensions::CurrentDensity>;
/// Magnetic field strength, current per length.
pub type MagneticFieldStrength<T = f64> = Quantity<T, dimensions::MagneticFieldStrength>;
/// Luminance, luminous intensity per projected area.
pub type Luminance<T = f64> = Quantity<T, dimensions::Luminance>;
/// Moment of force, expressed in newton metres.
pub type Torque<T = f64> = Quantity<T, dimensions::Torque>;
/// Angular velocity or angular frequency, expressed in radians per second.
pub type AngularVelocity<T = f64> = Quantity<T, dimensions::AngularVelocity>;
/// Angular acceleration, change of angular velocity per unit time.
pub type AngularAcceleration<T = f64> = Quantity<T, dimensions::AngularAcceleration>;
/// Electric potential difference per length.
pub type ElectricFieldStrength<T = f64> = Quantity<T, dimensions::ElectricFieldStrength>;
/// Radiant flux per solid angle.
pub type RadiantIntensity<T = f64> = Quantity<T, dimensions::RadiantIntensity>;
/// Radiant flux per projected area per solid angle.
pub type Radiance<T = f64> = Quantity<T, dimensions::Radiance>;
/// Catalytic activity per volume.
pub type CatalyticActivityConcentration<T = f64> =
    Quantity<T, dimensions::CatalyticActivityConcentration>;
/// Reactive power, expressed in var or volt amperes.
pub type ReactivePower<T = f64> = Quantity<T, dimensions::ReactivePower>;
/// Apparent power, expressed in volt amperes.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{ApparentPower, ReactivePower};
/// let q = ReactivePower::from_base(600.0_f64);
/// let _: ApparentPower = q;
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{ApparentPower, Power};
/// let p = Power::from_base(800.0_f64);
/// let _: ApparentPower = p;
/// ```
///
/// Apparent and reactive power each add with their own tag, never with
/// each other:
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{ApparentPower, ReactivePower};
/// let s = ApparentPower::from_base(1_000.0_f64);
/// let _ = s + ReactivePower::from_base(600.0_f64);
/// ```
pub type ApparentPower<T = f64> = Quantity<T, dimensions::ApparentPower>;
/// Luminous flux per radiant power.
pub type LuminousEfficacy<T = f64> = Quantity<T, dimensions::LuminousEfficacy>;
/// Amount of information, stored in bits.
pub type Information<T = f64> = Quantity<T, dimensions::Information>;
/// Wavenumber, inverse wavelength.
pub type Wavenumber<T = f64> = Quantity<T, dimensions::ReciprocalLength>;
/// Angular wavenumber `k = 2π/λ`, expressed in radians per metre.
///
/// An inverse wavelength is not an angular wavenumber; convert explicitly
/// with `AngularWavenumber::from_wavenumber`, which applies the 2π.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{AngularWavenumber, Wavenumber};
/// let sigma = Wavenumber::from_base(1.0e3_f64);
/// let _: AngularWavenumber = sigma;
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{AngularWavenumber, Wavenumber};
/// let k = AngularWavenumber::from_base(1.0e3_f64);
/// let _: Wavenumber = k;
/// ```
pub type AngularWavenumber<T = f64> = Quantity<T, dimensions::AngularWavenumber>;
/// Mass of a constituent per volume of a mixture.
pub type MassConcentration<T = f64> = Quantity<T, dimensions::MassDensity>;
/// Angular frequency of a periodic phenomenon.
pub type AngularFrequency<T = f64> = Quantity<T, dimensions::AngularVelocity>;
/// Heat flow per unit area.
pub type HeatFluxDensity<T = f64> = Quantity<T, dimensions::Intensity>;
/// Incident radiant flux per unit area.
pub type Irradiance<T = f64> = Quantity<T, dimensions::Intensity>;
/// Thermodynamic entropy.
pub type Entropy<T = f64> = Quantity<T, dimensions::HeatCapacity>;
/// Entropy per mass.
pub type SpecificEntropy<T = f64> = Quantity<T, dimensions::SpecificHeatCapacity>;
/// Entropy per amount of substance.
pub type MolarEntropy<T = f64> = Quantity<T, dimensions::MolarHeatCapacity>;
/// Electric displacement, electric flux per area.
pub type ElectricDisplacement<T = f64> = Quantity<T, dimensions::SurfaceChargeDensity>;

/// Ratio of radiant exitance to the fourth power of absolute temperature.
pub type StefanBoltzmannCoefficient<T = f64> = Quantity<T, dimensions::StefanBoltzmannCoefficient>;

/// Turbulent kinetic energy per unit mass.
pub type TurbulentKineticEnergy<T = f64> = Quantity<T, dimensions::TurbulentKineticEnergy>;
/// Kinematic pressure `p/ρ`.
pub type KinematicPressure<T = f64> = Quantity<T, dimensions::KinematicPressure>;
/// Turbulent dissipation rate.
pub type TurbulentDissipationRate<T = f64> = Quantity<T, dimensions::TurbulentDissipationRate>;
/// Energy per volume, distinct from [`Pressure`].
pub type EnergyDensity<T = f64> = Quantity<T, dimensions::EnergyDensity>;

/// Volume fraction on the closed unit interval. Checked constructors reject
/// non-finite and out-of-range values; this alias is not a [`Dimensionless`].
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::{Dimensionless, VolumeFraction};
/// let percent_looking = Dimensionless::from_base(45.0_f64);
/// let _: VolumeFraction = percent_looking;
/// ```
pub type VolumeFraction<T = f64> = Quantity<T, dimensions::VolumeFraction>;
/// A bounded fraction. The same quantity as [`VolumeFraction`].
pub type Fraction<T = f64> = Quantity<T, dimensions::VolumeFraction>;
/// Reynolds number.
pub type ReynoldsNumber<T = f64> = Quantity<T, dimensions::ReynoldsNumber>;
/// Dean number.
pub type DeanNumber<T = f64> = Quantity<T, dimensions::DeanNumber>;
/// Womersley number.
pub type WomersleyNumber<T = f64> = Quantity<T, dimensions::WomersleyNumber>;
/// Mach number.
pub type MachNumber<T = f64> = Quantity<T, dimensions::MachNumber>;
/// Cavitation number.
pub type CavitationNumber<T = f64> = Quantity<T, dimensions::CavitationNumber>;
/// Pressure coefficient.
pub type PressureCoefficient<T = f64> = Quantity<T, dimensions::PressureCoefficient>;
/// Courant number.
pub type CourantNumber<T = f64> = Quantity<T, dimensions::CourantNumber>;
/// Prandtl number.
pub type PrandtlNumber<T = f64> = Quantity<T, dimensions::PrandtlNumber>;
/// Péclet number.
pub type PecletNumber<T = f64> = Quantity<T, dimensions::PecletNumber>;
/// Strouhal number.
pub type StrouhalNumber<T = f64> = Quantity<T, dimensions::StrouhalNumber>;
/// Weber number.
pub type WeberNumber<T = f64> = Quantity<T, dimensions::WeberNumber>;
/// Deborah number.
pub type DeborahNumber<T = f64> = Quantity<T, dimensions::DeborahNumber>;
/// Capillary number.
pub type CapillaryNumber<T = f64> = Quantity<T, dimensions::CapillaryNumber>;
/// Wall distance y⁺.
pub type WallDistancePlus<T = f64> = Quantity<T, dimensions::WallDistancePlus>;
/// Friction-scaled velocity u⁺.
pub type WallVelocityPlus<T = f64> = Quantity<T, dimensions::WallVelocityPlus>;
/// Roughness in viscous units, kₛ⁺.
pub type RoughnessPlus<T = f64> = Quantity<T, dimensions::RoughnessPlus>;

/// Decadic molar attenuation coefficient.
pub type DecadicMolarAttenuationCoefficient<T = f64> =
    Quantity<T, dimensions::DecadicMolarAttenuation>;
/// Napierian molar attenuation coefficient.
pub type NapierianMolarAttenuationCoefficient<T = f64> =
    Quantity<T, dimensions::NapierianMolarAttenuation>;

/// Power spectral density of voltage, V²/Hz.
pub type VoltageNoisePsd<T = f64> = Quantity<T, dimensions::VoltageNoisePsd>;
/// Power spectral density of current, A²/Hz.
pub type CurrentNoisePsd<T = f64> = Quantity<T, dimensions::CurrentNoisePsd>;
/// Power spectral density of length, m²/Hz.
pub type LengthNoisePsd<T = f64> = Quantity<T, dimensions::LengthNoisePsd>;
/// Power spectral density of pressure, Pa²/Hz.
pub type PressureNoisePsd<T = f64> = Quantity<T, dimensions::PressureNoisePsd>;
