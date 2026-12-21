linear_units! {
    /// Mole per cubic metre, the coherent SI unit of molar concentration.
    MolePerCubicMeter, MolarConcentration, "mol/m³", 1.0;
    /// Kilogram per mole, the coherent SI unit of molar mass.
    KilogramPerMole, MolarMass, "kg/mol", 1.0;
    /// Mole per cubic metre per second, the coherent SI unit of volumetric
    /// reaction rate.
    MolePerCubicMeterSecond, ReactionRate, "mol/(m³·s)", 1.0;
    /// Mole per square metre per second, the coherent SI unit of molar flux.
    MolePerSquareMeterSecond, MolarFlux, "mol/(m²·s)", 1.0;
    /// Metre per second, the coherent SI unit of velocity.
    MeterPerSecond, Velocity, "m/s", 1.0;
    /// Metre per second-kelvin, the coherent SI unit of a velocity temperature
    /// derivative.
    MeterPerSecondKelvin, VelocityPerTemperature, "m/(s·K)", 1.0;
    /// Metre per second squared, the coherent SI unit of acceleration.
    MeterPerSecondSquared, Acceleration, "m/s²", 1.0;
    /// Hertz, the coherent SI unit of frequency.
    Hertz, Frequency | SampleRate, "Hz", 1.0;
    /// Per second, the coherent SI unit of reciprocal time.
    PerSecond, ReciprocalTime | FirstOrderRateConstant | DecayConstant
        | ShearRate | SampleRate | BodyMassSpecificDoseRate, "s⁻¹", 1.0;
    /// m³/(mol·s), the coherent second-order mass-action coefficient unit.
    CubicMeterPerMoleSecond, SecondOrderRateCoefficient, "m³/(mol·s)", 1.0;
    /// L/(mol·s), the conventional second-order coefficient unit (M⁻¹·s⁻¹).
    LiterPerMoleSecond, SecondOrderRateCoefficient, "L/(mol·s)", super::super::non_si::LITER_IN_CUBIC_METERS;
    /// m⁶/(mol²·s), the coherent third-order mass-action coefficient unit.
    SexticMeterPerSquareMoleSecond, ThirdOrderRateCoefficient, "m⁶/(mol²·s)", 1.0;
    /// L²/(mol²·s), the conventional third-order coefficient unit (M⁻²·s⁻¹).
    SquareLiterPerSquareMoleSecond, ThirdOrderRateCoefficient, "L²/(mol²·s)", 1.0e-6;
}
