//! Extended and semantic SI dimension aliases.

use typenum::{N1, N2, N3, N4, N5, P1, P2, P3, P4, Z0};

use crate::dimension::{
    ActivityConcentrationSemantics, ActivitySemantics, AngularAccelerationSemantics,
    AngularVelocitySemantics, AngularWavenumberSemantics, ApparentPowerSemantics,
    CapillaryNumberSemantics, CavitationNumberSemantics, CourantNumberSemantics,
    DeanNumberSemantics, DeborahNumberSemantics, DecadicMolarAttenuationSemantics,
    DecayConstantSemantics, Dimension, DoseEquivalentRateSemantics, DoseEquivalentSemantics,
    ElasticComplianceSemantics, EnergyDensitySemantics, FirstOrderRateConstantSemantics,
    GridSpacingSemantics, IndexOffsetSemantics, IndexPositionSemantics, InformationSemantics,
    KinematicViscositySemantics, LuminanceSemantics, LuminousFluxSemantics, MachNumberSemantics,
    MassDiffusivitySemantics, NapierianMolarAttenuationSemantics, NormalizedFrequencySemantics,
    OpticalPowerSemantics, PecletNumberSemantics, PhotonFluxDensitySemantics, PhotonFluxSemantics,
    PowerSpectralDensitySemantics, PrandtlNumberSemantics, PressureCoefficientSemantics,
    RadianceSemantics, RadiantIntensitySemantics, RadiationExposureSemantics,
    ReactivePowerSemantics, ReynoldsNumberSemantics, RoughnessPlusSemantics, SolidAngleSemantics,
    StrouhalNumberSemantics, TorqueSemantics, TurnoverRateSemantics, VolumeFractionSemantics,
    WallDistancePlusSemantics, WallVelocityPlusSemantics, WeberNumberSemantics,
    WomersleyNumberSemantics,
};

use super::{
    EnergyPerArea, LengthPerElectricPotential, MolarHeatCapacity, Pressure, PressureGradient,
    ReciprocalLength, SurfaceChargeDensity,
};

/// Power per unit length (W/m).
pub type PowerPerLength = Dimension<P1, P1, N3, Z0, Z0, Z0, Z0>;
/// Product of power and frequency (W·Hz).
pub type PowerFrequency = Dimension<P2, P1, N4, Z0, Z0, Z0, Z0>;
/// Heat capacity.
pub type HeatCapacity = Dimension<P2, P1, N2, Z0, N1, Z0, Z0>;
/// Specific heat capacity.
pub type SpecificHeatCapacity = Dimension<P2, Z0, N2, Z0, N1, Z0, Z0>;
/// Thermal conductivity.
pub type ThermalConductivity = Dimension<P1, P1, N3, Z0, N1, Z0, Z0>;
/// Thermal diffusivity.
pub type ThermalDiffusivity = AreaPerTime;
/// Area per time, including planar flow rate per unit width.
pub type AreaPerTime = Dimension<P2, Z0, N1, Z0, Z0, Z0, Z0>;
/// Mass density.
pub type MassDensity = Dimension<N3, P1, Z0, Z0, Z0, Z0, Z0>;
/// Temperature derivative of mass density, expressed as kilograms per cubic
/// metre-kelvin.
pub type MassDensityPerTemperature = Dimension<N3, P1, Z0, Z0, N1, Z0, Z0>;
/// Mass-density rate, mass per volume per time.
pub type MassDensityRate = Dimension<N3, P1, N1, Z0, Z0, Z0, Z0>;
/// Dynamic viscosity.
pub type DynamicViscosity = Dimension<N1, P1, N1, Z0, Z0, Z0, Z0>;
/// Kinematic viscosity, sharing the `m²/s` exponents with thermal diffusivity
/// under its own marker. Convert with `KinematicViscosity::from_diffusivity`.
pub type KinematicViscosity = Dimension<P2, Z0, N1, Z0, Z0, Z0, Z0, KinematicViscositySemantics>;
/// Mass diffusivity, sharing the `m²/s` exponents with thermal diffusivity
/// under a distinct semantic marker.
pub type MassDiffusivity = Dimension<P2, Z0, N1, Z0, Z0, Z0, Z0, MassDiffusivitySemantics>;
/// Optical power, sharing the `m⁻¹` exponents with reciprocal length under a
/// distinct semantic marker.
pub type OpticalPower = Dimension<N1, Z0, Z0, Z0, Z0, Z0, Z0, OpticalPowerSemantics>;
/// Volumetric flow rate.
pub type VolumetricFlowRate = Dimension<P3, Z0, N1, Z0, Z0, Z0, Z0>;
/// Acoustic impedance.
pub type AcousticImpedance = Dimension<N2, P1, N1, Z0, Z0, Z0, Z0>;
/// Power per area, also called intensity.
pub type Intensity = Dimension<Z0, P1, N3, Z0, Z0, Z0, Z0>;
/// Power per volume.
pub type VolumetricPowerDensity = Dimension<N1, P1, N3, Z0, Z0, Z0, Z0>;
/// Spatial gradient of volumetric power density, expressed as power per metre
/// to the fourth power.
pub type VolumetricPowerDensityGradient = Dimension<N2, P1, N3, Z0, Z0, Z0, Z0>;
/// Energy per volume, the historical untagged alias of [`Pressure`].
///
/// [`EnergyDensity`] is the tagged energy-per-volume quantity. This alias
/// stays interchangeable with pressure so existing 0.11 code keeps compiling.
pub type EnergyPerVolume = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0>;
/// Energy per volume, distinct from pressure.
pub type EnergyDensity = Dimension<N1, P1, N2, Z0, Z0, Z0, Z0, EnergyDensitySemantics>;
/// Temperature derivative of reciprocal length, expressed as inverse
/// metre-kelvin.
pub type ReciprocalLengthPerTemperature = Dimension<N1, Z0, Z0, Z0, N1, Z0, Z0>;
/// Action, the product of energy and time.
pub type Action = Dimension<P2, P1, N1, Z0, Z0, Z0, Z0>;
/// Newtonian gravitational constant, volume per mass per time squared.
pub type GravitationalConstant = Dimension<P3, N1, N2, Z0, Z0, Z0, Z0>;
/// Standard gravitational parameter, the product of `G` and a central mass.
pub type StandardGravitationalParameter = Dimension<P3, Z0, N2, Z0, Z0, Z0, Z0>;
/// Reciprocal amount of substance.
pub type ReciprocalAmountOfSubstance = Dimension<Z0, Z0, Z0, Z0, Z0, N1, Z0>;
/// Electric permittivity, capacitance per length.
pub type Permittivity = Dimension<N3, N1, P4, P2, Z0, Z0, Z0>;
/// Magnetic permeability, inductance per length.
pub type MagneticPermeability = Dimension<P1, P1, N2, N2, Z0, Z0, Z0>;
/// Activity of a radionuclide in decays per second.
pub type Activity = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, ActivitySemantics>;
/// Decay constant, the per-nucleus decay probability rate, sharing the
/// reciprocal-time exponents with frequency under a distinct semantic marker.
pub type DecayConstant = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, DecayConstantSemantics>;
/// Inverse time tagged for catalytic turnover per active site.
pub type TurnoverRate = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, TurnoverRateSemantics>;
/// First-order rate constant `k` in `dA/dt = −k·A`, sharing the
/// reciprocal-time exponents with frequency under a distinct semantic marker.
pub type FirstOrderRateConstant =
    Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, FirstOrderRateConstantSemantics>;
/// Activity per volume.
pub type ActivityConcentration =
    Dimension<N3, Z0, N1, Z0, Z0, Z0, Z0, ActivityConcentrationSemantics>;
/// Radiation-weighted dose, dimensionally energy per mass.
pub type DoseEquivalent = Dimension<P2, Z0, N2, Z0, Z0, Z0, Z0, DoseEquivalentSemantics>;
/// Radiation-weighted dose per time.
pub type DoseEquivalentRate = Dimension<P2, Z0, N3, Z0, Z0, Z0, Z0, DoseEquivalentRateSemantics>;
/// Ionizing radiation exposure in charge of one sign produced per mass of air.
pub type RadiationExposure = Dimension<Z0, N1, P1, P1, Z0, Z0, Z0, RadiationExposureSemantics>;
/// Solid angle, stored in steradians.
pub type SolidAngle = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, SolidAngleSemantics>;
/// Magnetic flux, electric potential times time.
pub type MagneticFlux = Dimension<P2, P1, N2, N1, Z0, Z0, Z0>;
/// Inductance, magnetic flux per electric current.
pub type Inductance = Dimension<P2, P1, N2, N2, Z0, Z0, Z0>;
/// Luminous flux, luminous intensity integrated over solid angle.
pub type LuminousFlux = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, P1, LuminousFluxSemantics>;
/// Incident luminous flux per surface area.
pub type Illuminance = Dimension<N2, Z0, Z0, Z0, Z0, Z0, P1>;
/// Catalytic activity, amount transformed per unit time.
pub type CatalyticActivity = Dimension<Z0, Z0, N1, Z0, Z0, P1, Z0>;
/// Surface mass density, mass per area.
pub type SurfaceDensity = Dimension<N2, P1, Z0, Z0, Z0, Z0, Z0>;
/// Specific volume, volume per mass.
pub type SpecificVolume = Dimension<P3, N1, Z0, Z0, Z0, Z0, Z0>;
/// Electric current per cross-sectional area.
pub type CurrentDensity = Dimension<N2, Z0, Z0, P1, Z0, Z0, Z0>;
/// Magnetic field strength, current per length.
pub type MagneticFieldStrength = Dimension<N1, Z0, Z0, P1, Z0, Z0, Z0>;
/// Luminance, luminous intensity per projected area.
pub type Luminance = Dimension<N2, Z0, Z0, Z0, Z0, Z0, P1, LuminanceSemantics>;
/// Moment of force, expressed in newton metres.
pub type Torque = Dimension<P2, P1, N2, Z0, Z0, Z0, Z0, TorqueSemantics>;
/// Angular velocity or angular frequency, expressed in radians per second.
pub type AngularVelocity = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, AngularVelocitySemantics>;
/// Angular acceleration, change of angular velocity per unit time.
pub type AngularAcceleration = Dimension<Z0, Z0, N2, Z0, Z0, Z0, Z0, AngularAccelerationSemantics>;
/// Electric potential difference per length.
pub type ElectricFieldStrength = Dimension<P1, P1, N3, N1, Z0, Z0, Z0>;
/// Radiant flux per solid angle.
pub type RadiantIntensity = Dimension<P2, P1, N3, Z0, Z0, Z0, Z0, RadiantIntensitySemantics>;
/// Radiant flux per projected area per solid angle.
pub type Radiance = Dimension<Z0, P1, N3, Z0, Z0, Z0, Z0, RadianceSemantics>;
/// Catalytic activity per volume.
pub type CatalyticActivityConcentration = Dimension<N3, Z0, N1, Z0, Z0, P1, Z0>;
/// Reactive power, expressed in var or volt amperes.
pub type ReactivePower = Dimension<P2, P1, N3, Z0, Z0, Z0, Z0, ReactivePowerSemantics>;
/// Apparent power, expressed in volt amperes.
pub type ApparentPower = Dimension<P2, P1, N3, Z0, Z0, Z0, Z0, ApparentPowerSemantics>;
/// Luminous flux per radiant power.
pub type LuminousEfficacy = Dimension<N2, N1, P3, Z0, Z0, Z0, P1>;
/// Amount of information, stored in bits.
pub type Information = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, InformationSemantics>;
/// Wavenumber, inverse wavelength.
pub type Wavenumber = ReciprocalLength;
/// Angular wavenumber `2π/λ`, expressed in radians per metre, sharing the
/// reciprocal-length exponents with wavenumber under a distinct semantic
/// marker.
pub type AngularWavenumber = Dimension<N1, Z0, Z0, Z0, Z0, Z0, Z0, AngularWavenumberSemantics>;
/// Mass of a constituent per volume of a mixture.
pub type MassConcentration = MassDensity;
/// Angular frequency of a periodic phenomenon.
pub type AngularFrequency = AngularVelocity;
/// Heat flow per unit area.
pub type HeatFluxDensity = Intensity;
/// Incident radiant flux per unit area.
pub type Irradiance = Intensity;
/// Thermodynamic entropy.
pub type Entropy = HeatCapacity;
/// Entropy per mass.
pub type SpecificEntropy = SpecificHeatCapacity;
/// Entropy per amount of substance.
pub type MolarEntropy = MolarHeatCapacity;
/// Electric displacement, electric flux per area.
pub type ElectricDisplacement = SurfaceChargeDensity;
/// Ratio of radiant exitance to the fourth power of absolute temperature.
pub type StefanBoltzmannCoefficient = Dimension<Z0, P1, N3, Z0, N4, Z0, Z0>;
/// Volume fraction, a dimensionless quantity restricted to the unit interval at construction.
pub type VolumeFraction = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, VolumeFractionSemantics>;
/// Reynolds number.
pub type ReynoldsNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, ReynoldsNumberSemantics>;
/// Dean number.
pub type DeanNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, DeanNumberSemantics>;
/// Womersley number.
pub type WomersleyNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, WomersleyNumberSemantics>;
/// Mach number.
pub type MachNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, MachNumberSemantics>;
/// Cavitation number.
pub type CavitationNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, CavitationNumberSemantics>;
/// Pressure coefficient.
pub type PressureCoefficient = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, PressureCoefficientSemantics>;
/// Courant number.
pub type CourantNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, CourantNumberSemantics>;
/// Prandtl number.
pub type PrandtlNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, PrandtlNumberSemantics>;
/// Péclet number.
pub type PecletNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, PecletNumberSemantics>;
/// Strouhal number.
pub type StrouhalNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, StrouhalNumberSemantics>;
/// Weber number.
pub type WeberNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, WeberNumberSemantics>;
/// Deborah number.
pub type DeborahNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, DeborahNumberSemantics>;
/// Capillary number.
pub type CapillaryNumber = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, CapillaryNumberSemantics>;
/// Wall distance y⁺.
pub type WallDistancePlus = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, WallDistancePlusSemantics>;
/// Friction velocity units u⁺.
pub type WallVelocityPlus = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, WallVelocityPlusSemantics>;
/// Roughness Reynolds number kₛ⁺.
pub type RoughnessPlus = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, RoughnessPlusSemantics>;
/// Decadic molar attenuation coefficient, L²·N⁻¹.
pub type DecadicMolarAttenuation =
    Dimension<P2, Z0, Z0, Z0, Z0, N1, Z0, DecadicMolarAttenuationSemantics>;
/// Napierian molar attenuation coefficient, L²·N⁻¹.
pub type NapierianMolarAttenuation =
    Dimension<P2, Z0, Z0, Z0, Z0, N1, Z0, NapierianMolarAttenuationSemantics>;
/// Voltage power spectral density, V²/Hz.
pub type VoltageNoisePsd = Dimension<P4, P2, N5, N2, Z0, Z0, Z0>;
/// Current power spectral density, A²/Hz.
pub type CurrentNoisePsd = Dimension<Z0, Z0, P1, P2, Z0, Z0, Z0>;
/// Length power spectral density, m²/Hz.
pub type LengthNoisePsd = Dimension<P2, Z0, P1, Z0, Z0, Z0, Z0>;
/// Pressure power spectral density, Pa²/Hz.
pub type PressureNoisePsd = Dimension<N2, P2, N3, Z0, Z0, Z0, Z0>;
/// Force per length (line load), aliasing [`EnergyPerArea`].
///
/// Matches `Force / Length`. Distinct from tagged [`SurfaceTension`](super::SurfaceTension) and
/// [`SpringStiffness`](super::SpringStiffness).
pub type ForcePerLength = EnergyPerArea;
/// Force per area (traction or areal load), aliasing [`Pressure`].
///
/// Matches `Force / Area`. Distinct from tagged [`Stress`](super::Stress) and
/// [`ElasticModulus`](super::ElasticModulus).
pub type ForcePerArea = Pressure;
/// Force per volume (3-D body-force density, `ρg`), aliasing [`PressureGradient`].
///
/// Matches `Force / Volume`. Shares [`PressureGradient`] so `f − ∇p` adds
/// directly in momentum equations.
pub type ForcePerVolume = PressureGradient;
/// Normalized frequency in cycles per sample (`f / f_s`), restricted to `[0, 0.5]` at construction.
pub type NormalizedFrequency = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, NormalizedFrequencySemantics>;
/// Affine pixel or voxel index coordinate; adds an [`IndexOffset`] and cannot be scaled by a bare scalar.
pub type IndexPosition = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, IndexPositionSemantics>;
/// Signed offset in pixel or voxel index units.
pub type IndexOffset = Dimension<Z0, Z0, Z0, Z0, Z0, Z0, Z0, IndexOffsetSemantics>;
/// Physical length per pixel or voxel index step.
pub type GridSpacing = Dimension<P1, Z0, Z0, Z0, Z0, Z0, Z0, GridSpacingSemantics>;
/// Reciprocal mass (`M⁻¹`).
pub type ReciprocalMass = Dimension<Z0, N1, Z0, Z0, Z0, Z0, Z0>;
/// Time per area (`T L⁻²`), such as diffusion-weighting b-value.
pub type TimePerArea = Dimension<N2, Z0, P1, Z0, Z0, Z0, Z0>;
/// Diffusion-weighting b-factor, aliasing [`TimePerArea`].
pub type DiffusionWeighting = TimePerArea;
/// Second moment of area (`L⁴`).
pub type SecondMomentOfArea = Dimension<P4, Z0, Z0, Z0, Z0, Z0, Z0>;
/// Beam flexural rigidity `EI` (`M L³ T⁻²`, coherent unit `N·m²`).
pub type BeamFlexuralRigidity = Dimension<P3, P1, N2, Z0, Z0, Z0, Z0>;
/// Electrical resistivity (Ω·m), reciprocal of [`ElectricalConductivity`](super::ElectricalConductivity).
pub type ElectricalResistivity = Dimension<P3, P1, N3, N2, Z0, Z0, Z0>;
/// Power spectral density (W/Hz), dimensionally energy with distinct semantics.
pub type PowerSpectralDensity =
    Dimension<P2, P1, N2, Z0, Z0, Z0, Z0, PowerSpectralDensitySemantics>;
/// Squared-power spectral density (W²/Hz), supporting [`super::super::spectral::NoiseEquivalentPower`].
pub type PowerNoisePsd = Dimension<P4, P2, N5, Z0, Z0, Z0, Z0>;
/// Elastic compliance (Pa⁻¹ = m²/N), reciprocal of [`ElasticModulus`](super::ElasticModulus).
pub type ElasticCompliance = Dimension<P1, N1, P2, Z0, Z0, Z0, Z0, ElasticComplianceSemantics>;
/// Piezoelectric charge or strain constant `d` (C/N = m/V), aliasing [`LengthPerElectricPotential`].
pub type PiezoelectricChargeConstant = LengthPerElectricPotential;
/// Piezoelectric stress constant `e` (C/m² = N/(V·m)), aliasing [`SurfaceChargeDensity`].
pub type PiezoelectricStressConstant = SurfaceChargeDensity;
/// Piezoelectric voltage constant `g` (V·m/N = m²/C).
pub type PiezoelectricVoltageConstant = Dimension<P2, Z0, N1, N1, Z0, Z0, Z0>;
/// Piezoelectric stiffness constant `h` (V/m = N/C), aliasing [`ElectricFieldStrength`].
pub type PiezoelectricStiffnessConstant = ElectricFieldStrength;
/// Optical or radiation detector responsivity (A/W).
pub type Responsivity = Dimension<N2, N1, P3, P1, Z0, Z0, Z0>;
/// Photon rate (photon/s), semantically distinct from [`Frequency`](super::Frequency) and [`Activity`].
pub type PhotonFlux = Dimension<Z0, Z0, N1, Z0, Z0, Z0, Z0, PhotonFluxSemantics>;
/// Photon flux per unit area (photon/(m²·s)).
pub type PhotonFluxDensity = Dimension<N2, Z0, N1, Z0, Z0, Z0, Z0, PhotonFluxDensitySemantics>;
