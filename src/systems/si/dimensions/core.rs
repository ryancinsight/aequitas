//! Core SI dimension aliases.

use typenum::{N1, N2, N3, N4, N7, P1, P2, P3, P4, P6, Z0};

use crate::dimension::{
    AbsolutePressureSemantics, AbsoluteTemperatureSemantics, AngleSemantics,
    AngularMomentumSemantics, BodyMassSpecificDoseRateSemantics, Dimension,
    ElasticModulusSemantics, FlexuralRigiditySemantics, KinematicPressureSemantics,
    MassFlowRateSemantics, MechanicalImpedanceSemantics, MolarConcentrationSemantics,
    PositionSemantics, PressureDifferenceSemantics, ReciprocalVolumeSemantics, SampleRateSemantics,
    ShearRateSemantics, SpringStiffnessSemantics, StressSemantics, SurfaceTensionSemantics,
    TemperatureDifferenceSemantics, TurbulentDissipationRateSemantics,
    TurbulentKineticEnergySemantics,
};

/// Dimensionless quantity.
pub type Dimensionless = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Plane or rotational angle, stored in radians.
pub type Angle = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, AngleSemantics>;
/// Length, a displacement or extent.
pub type Length = Dimension<P1, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Absolute position along one axis, sharing the metre with [`Length`].
///
/// A position is not a displacement: it adds a length and the difference of
/// two positions is a length. It is not scaled by a bare scalar.
pub type Position = Dimension<P1, Z0, Z0, Z0, Z0, Z0, Z0, PositionSemantics>;
/// Reciprocal length.
pub type ReciprocalLength = Dimension<N1, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Mass.
pub type Mass = Dimension<Z0, P1, Z0, Z0, Z0, Z0, Z0>;
/// Time.
pub type Time = Dimension<Z0, Z0, P1, Z0, Z0, Z0, Z0>;
/// Electric current.
pub type ElectricCurrent = Dimension<Z0, Z0, Z0, P1, Z0, Z0, Z0>;
/// Electric charge, current multiplied by time.
pub type ElectricCharge = Dimension<Z0, Z0, P1, P1, Z0, Z0, Z0>;
/// Electric potential, energy per electric charge.
pub type ElectricPotential = Dimension<P2, P1, N3, N1, Z0, Z0, Z0>;
/// Electric conductance, electric current per electric potential.
pub type ElectricConductance = Dimension<N2, N1, P3, P2, Z0, Z0, Z0>;
/// Electrical conductivity, electric conductance per length.
pub type ElectricalConductivity = Dimension<N3, N1, P3, P2, Z0, Z0, Z0>;
/// Electric conductance per unit area, electric conductance per area.
pub type ConductancePerArea = Dimension<N4, N1, P3, P2, Z0, Z0, Z0>;
/// Electrical impedance, electric potential per electric current.
pub type ElectricalImpedance = Dimension<P2, P1, N3, N2, Z0, Z0, Z0>;
/// Capacitance, electric charge per electric potential.
pub type Capacitance = Dimension<N2, N1, P4, P2, Z0, Z0, Z0>;
/// Capacitance per unit area, capacitance per area.
pub type CapacitancePerArea = Dimension<N4, N1, P4, P2, Z0, Z0, Z0>;
/// Electric polarizability, dipole moment per electric field.
pub type Polarizability = Dimension<Z0, N1, P4, P2, Z0, Z0, Z0>;
/// Magnetic flux density, force per electric current per length.
///
/// `B` in the Lorentz force law `F = B·I·L`; coherent unit Tesla,
/// `kg·s⁻²·A⁻¹`.
pub type MagneticFluxDensity = Dimension<Z0, P1, N2, N1, Z0, Z0, Z0>;
/// Magnetic flux density per time (tesla per second).
pub type MagneticFluxDensityRate = Dimension<Z0, P1, N3, N1, Z0, Z0, Z0>;
/// Absolute thermodynamic temperature.
pub type ThermodynamicTemperature =
    Dimension<Z0, Z0, Z0, Z0, P1, Z0, Z0, AbsoluteTemperatureSemantics>;
/// Temperature difference, distinct from absolute thermodynamic temperature.
pub type TemperatureDifference =
    Dimension<Z0, Z0, Z0, Z0, P1, Z0, Z0, TemperatureDifferenceSemantics>;
/// Reciprocal thermodynamic temperature.
pub type ReciprocalTemperature = Dimension<Z0, Z0, Z0, Z0, N1, Z0, Z0>;
/// Reciprocal squared thermodynamic temperature.
pub type ReciprocalTemperatureSquared = Dimension<Z0, Z0, Z0, Z0, N2, Z0, Z0>;
/// Amount of substance.
pub type AmountOfSubstance = Dimension<Z0, Z0, Z0, Z0, Z0, P1, Z0>;
/// Luminous intensity.
pub type LuminousIntensity = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, P1>;
/// Area.
pub type Area = Dimension<P2, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Area per mass.
pub type AreaPerMass = Dimension<P2, N1, Z0, Z0, Z0, Z0, Z0>;
/// Volume.
pub type Volume = Dimension<P3, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Number density, expressed as entities per volume.
pub type NumberDensity = Dimension<N3, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Reciprocal volume without an entity-count semantic.
pub type ReciprocalVolume = Dimension<N3, Z0, Z0, Z0, Z0, Z0, Z0, ReciprocalVolumeSemantics>;
/// Amount of substance per volume, conventionally molar concentration.
pub type MolarConcentration = Dimension<N3, Z0, Z0, Z0, Z0, P1, Z0, MolarConcentrationSemantics>;
/// Molar mass, mass per amount of substance, with coherent unit `kg/mol`.
pub type MolarMass = Dimension<Z0, P1, Z0, Z0, Z0, N1, Z0>;
/// Electric dipole moment, charge times separation, with coherent unit `C·m`.
pub type ElectricDipoleMoment = Dimension<P1, Z0, P1, P1, Z0, Z0, Z0>;
/// Volumetric reaction rate: amount of substance per volume per time.
///
/// `MolarConcentration / Time`, the net production term a species balance
/// consumes.
pub type ReactionRate = Dimension<N3, Z0, N1, Z0, Z0, P1, Z0>;
/// Second-order concentration-based mass-action coefficient (m³/(mol·s)).
pub type SecondOrderRateCoefficient = Dimension<P3, Z0, N1, Z0, Z0, N1, Z0>;
/// Third-order concentration-based mass-action coefficient (m⁶/(mol²·s)).
pub type ThirdOrderRateCoefficient = Dimension<P6, Z0, N1, Z0, Z0, N2, Z0>;
/// Molar flux: amount of substance per area per time.
///
/// `ReactionRate * Length`, the surface transport term a species balance
/// exchanges across an interface.
pub type MolarFlux = Dimension<N2, Z0, N1, Z0, Z0, P1, Z0>;
/// Velocity.
pub type Velocity = Dimension<P1, Z0, N1, Z0, Z0, Z0, Z0>;
/// Reciprocal velocity, the dimension of a per-speed probability density.
pub type ReciprocalVelocity = Dimension<N1, Z0, P1, Z0, Z0, Z0, Z0>;
/// Temperature derivative of velocity, expressed as metres per second-kelvin.
pub type VelocityPerTemperature = Dimension<P1, Z0, N1, Z0, N1, Z0, Z0>;
/// Acceleration.
pub type Acceleration = Dimension<P1, Z0, N2, Z0, Z0, Z0, Z0>;
/// Frequency.
pub type Frequency = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0>;
/// Reciprocal time.
pub type ReciprocalTime = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0>;
/// Shear rate or strain rate, sharing the reciprocal-time exponents with frequency.
pub type ShearRate = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, ShearRateSemantics>;
/// Counting rate of samples, sharing the reciprocal-time exponents with frequency.
pub type SampleRate = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, SampleRateSemantics>;
/// Drug mass per body mass per time. The mass exponents cancel, leaving reciprocal time.
pub type BodyMassSpecificDoseRate =
    Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, BodyMassSpecificDoseRateSemantics>;
/// Reciprocal time squared, used by vorticity-squared metrics.
pub type ReciprocalTimeSquared = Dimension<Z0, Z0, N2, Z0, Z0, Z0, Z0>;
/// Pressure, the untagged scalar used where absolute and gauge are not distinguished.
pub type Pressure = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0>;
/// Absolute pressure, a point on the pressure axis.
pub type AbsolutePressure = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0, AbsolutePressureSemantics>;
/// Gauge pressure or any pressure difference.
pub type PressureDifference = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0, PressureDifferenceSemantics>;
/// Mechanical stress: internal force per unit area on an oriented surface.
///
/// Dimensionally pressure, semantically distinct. See [`StressSemantics`].
pub type Stress = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0, StressSemantics>;
/// Elastic modulus: a material's stress per unit strain.
///
/// Dimensionally pressure, semantically distinct. See [`ElasticModulusSemantics`].
pub type ElasticModulus = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0, ElasticModulusSemantics>;
/// Pressure rate, pressure per time.
pub type PressureRate = Dimension<N1, P1, N3, Z0, Z0, Z0, Z0>;
/// Force.
pub type Force = Dimension<P1, P1, N2, Z0, Z0, Z0, Z0>;
/// Linear momentum, mass times velocity, with coherent unit `N·s`.
pub type Momentum = Dimension<P1, P1, N1, Z0, Z0, Z0, Z0>;
/// Mass flow rate, mass per unit time, with coherent unit `kg/s`, sharing
/// the damping-coefficient exponents under a distinct semantic marker.
pub type MassFlowRate = Dimension<Z0, P1, N1, Z0, Z0, Z0, Z0, MassFlowRateSemantics>;
/// Moment of inertia, mass times squared radius, with coherent unit `kg·m²`.
pub type MomentOfInertia = Dimension<P2, P1, Z0, Z0, Z0, Z0, Z0>;
/// Angular momentum, moment of inertia times angular velocity, sharing the
/// action exponents under a distinct semantic marker.
pub type AngularMomentum = Dimension<P2, P1, N1, Z0, Z0, Z0, Z0, AngularMomentumSemantics>;
/// Pressure per electric current, used for pressure transducer gain.
pub type PressurePerElectricCurrent = Dimension<N1, P1, N2, N1, Z0, Z0, Z0>;
/// Pressure per electric potential, used for voltage-driven transducer gain.
pub type PressurePerElectricPotential = Dimension<N3, Z0, P1, P1, Z0, Z0, Z0>;
/// Electric potential per pressure, the reciprocal receive sensitivity.
pub type ElectricPotentialPerPressure = Dimension<P3, Z0, N1, N1, Z0, Z0, Z0>;
/// Length per electric potential, used for piezoelectric deflection.
pub type LengthPerElectricPotential = Dimension<N1, N1, P3, P1, Z0, Z0, Z0>;
/// Surface electric-charge density.
pub type SurfaceChargeDensity = Dimension<N2, Z0, P1, P1, Z0, Z0, Z0>;
/// Volume electric-charge density.
pub type VolumeChargeDensity = Dimension<N3, Z0, P1, P1, Z0, Z0, Z0>;
/// Mechanical spring stiffness, force per length.
pub type SpringStiffness = Dimension<Z0, P1, N2, Z0, Z0, Z0, Z0, SpringStiffnessSemantics>;
/// Mechanical damping coefficient, force times time per length.
pub type DampingCoefficient = Dimension<Z0, P1, N1, Z0, Z0, Z0, Z0>;
/// Mechanical impedance, force per velocity, with coherent unit `kg/s`.
pub type MechanicalImpedance = Dimension<Z0, P1, N1, Z0, Z0, Z0, Z0, MechanicalImpedanceSemantics>;
/// Flexural rigidity, with coherent unit `J`.
pub type FlexuralRigidity = Dimension<P2, P1, N2, Z0, Z0, Z0, Z0, FlexuralRigiditySemantics>;
/// Pressure gradient, pressure per length.
pub type PressureGradient = Dimension<N2, P1, N2, Z0, Z0, Z0, Z0>;
/// Hydraulic resistance, pressure per volumetric flow rate.
pub type HydraulicResistance = Dimension<N4, P1, N1, Z0, Z0, Z0, Z0>;
/// Hydraulic inertance, pressure per flow-rate derivative.
pub type HydraulicInertance = Dimension<N4, P1, Z0, Z0, Z0, Z0, Z0>;
/// Hydraulic compliance, volume per pressure.
pub type Compliance = Dimension<P4, N1, P2, Z0, Z0, Z0, Z0>;
/// Quadratic hydraulic resistance, pressure per squared volumetric flow rate.
pub type QuadraticHydraulicResistance = Dimension<N7, P1, Z0, Z0, Z0, Z0, Z0>;
/// Hydraulic conductance, volumetric flow rate per pressure.
pub type HydraulicConductance = Dimension<P4, N1, P1, Z0, Z0, Z0, Z0>;
/// Energy.
pub type Energy = Dimension<P2, P1, N2, Z0, Z0, Z0, Z0>;
/// Energy per area.
pub type EnergyPerArea = Dimension<Z0, P1, N2, Z0, Z0, Z0, Z0>;
/// Surface or interfacial tension, force per length.
pub type SurfaceTension = Dimension<Z0, P1, N2, Z0, Z0, Z0, Z0, SurfaceTensionSemantics>;
/// Absorbed dose or specific energy.
pub type AbsorbedDose = Dimension<P2, Z0, N2, Z0, Z0, Z0, Z0>;
/// Specific energy.
///
/// This names the absorbed-dose dimension because both are coherent SI `J/kg`
/// quantities. Turbulent kinetic energy and kinematic pressure are separate
/// markers on the same exponents; use those types where the distinction matters.
pub type SpecificEnergy = AbsorbedDose;
/// Turbulent kinetic energy per unit mass.
pub type TurbulentKineticEnergy =
    Dimension<P2, Z0, N2, Z0, Z0, Z0, Z0, TurbulentKineticEnergySemantics>;
/// Kinematic pressure `p/ρ`.
pub type KinematicPressure = Dimension<P2, Z0, N2, Z0, Z0, Z0, Z0, KinematicPressureSemantics>;
/// Absorbed dose rate, equivalently power per mass.
pub type AbsorbedDoseRate = Dimension<P2, Z0, N3, Z0, Z0, Z0, Z0>;
/// Turbulent dissipation rate ε, distinct from an absorbed dose rate.
pub type TurbulentDissipationRate =
    Dimension<P2, Z0, N3, Z0, Z0, Z0, Z0, TurbulentDissipationRateSemantics>;
/// Specific absorption rate, the radiofrequency-dosimetry name for absorbed
/// dose rate. `W/kg` and `Gy/s` are the same coherent SI dimension, so this is
/// an alias rather than a distinct axis.
pub type SpecificAbsorptionRate = AbsorbedDoseRate;
/// Energy per amount of substance.
pub type MolarEnergy = Dimension<P2, P1, N2, Z0, Z0, N1, Z0>;
/// Heat capacity per amount of substance.
pub type MolarHeatCapacity = Dimension<P2, P1, N2, Z0, N1, N1, Z0>;
/// Power.
pub type Power = Dimension<P2, P1, N3, Z0, Z0, Z0, Z0>;
