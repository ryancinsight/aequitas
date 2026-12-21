//! Additional units for typed quantities.

use super::non_si::{HOUR_IN_SECONDS, LITER_IN_CUBIC_METERS, MINUTE_IN_SECONDS};

linear_units! {
    /// Byte, exactly eight bits (IEC 80000-13).
    Byte, Information, "B", 8.0;
    /// One sample per second.
    SamplePerSecond, SampleRate, "Sa/s", 1.0;
    /// Square metre per cubic second, the coherent unit of a turbulent dissipation rate.
    SquareMeterPerSecondCubed, TurbulentDissipationRate, "m²/s³", 1.0;
    /// Square metre per mole, the coherent molar attenuation unit.
    SquareMeterPerMole, NapierianMolarAttenuation | DecadicMolarAttenuation, "m²/mol", 1.0;
    /// Litre per mole per centimetre, equal to 0.1 m²/mol.
    ///
    /// `1 L·mol⁻¹·cm⁻¹ = (10⁻³ m³) / (10⁻² m) / mol`.
    LiterPerMoleCentimeter, DecadicMolarAttenuation | NapierianMolarAttenuation, "L/(mol·cm)",
        LITER_IN_CUBIC_METERS / 1.0e-2;
    /// Microgram per kilogram per minute.
    ///
    /// `1 µg = 10⁻⁹ kg` and `1 min = 60 s`, so the coherent scale is `10⁻⁹/60` s⁻¹.
    MicrogramPerKilogramMinute, BodyMassSpecificDoseRate, "µg/(kg·min)", 1.0e-9 / MINUTE_IN_SECONDS;
    /// Milligram per kilogram per hour.
    ///
    /// `1 mg = 10⁻⁶ kg` and `1 h = 3600 s`, so the coherent scale is `10⁻⁶/3600` s⁻¹.
    MilligramPerKilogramHour, BodyMassSpecificDoseRate, "mg/(kg·h)", 1.0e-6 / HOUR_IN_SECONDS;
    /// Reciprocal kilogram, the coherent SI unit of reciprocal mass.
    PerKilogram, ReciprocalMass, "1/kg", 1.0;
    /// Reciprocal gram, equal to `1000 / kg`.
    PerGram, ReciprocalMass, "1/g", 1.0e3;
    /// Second per square metre, the coherent SI unit of time per area.
    SecondPerSquareMeter, TimePerArea, "s/m²", 1.0;
    /// Second per square millimetre, equal to `10⁶ s/m²`.
    SecondPerSquareMillimeter, TimePerArea, "s/mm²", 1.0e6;
    /// Square millimetre per second, equal to `10⁻⁶ m²/s`.
    SquareMillimeterPerSecond, AreaPerTime | MassDiffusivity | KinematicViscosity, "mm²/s", 1.0e-6;
    /// Watt per square centimetre, equal to `10⁴ W/m²`.
    WattPerSquareCentimeter, Intensity, "W/cm²", 1.0e4;
    /// Metre to the fourth power, the coherent SI unit of second moment of area.
    MeterToFourth, SecondMomentOfArea, "m⁴", 1.0;
    /// Newton square metre, the coherent SI unit of beam flexural rigidity `EI`.
    NewtonSquareMeter, BeamFlexuralRigidity, "N·m²", 1.0;
}
