linear_units! {
    /// Pascal, the coherent SI unit of pressure.
    Pascal, Pressure | Stress | ElasticModulus | AbsolutePressure | PressureDifference, "Pa", 1.0;
    /// Pascal per second, the coherent SI unit of pressure rate.
    PascalPerSecond, PressureRate, "Pa/s", 1.0;
    /// Newton, the coherent SI unit of force.
    Newton, Force, "N", 1.0;
    /// Newton second, the coherent SI unit of linear momentum.
    NewtonSecond, Momentum, "N·s", 1.0;
    /// Kilogram square meter, the coherent SI unit of moment of inertia.
    KilogramSquareMeter, MomentOfInertia, "kg·m²", 1.0;
    /// Joule, the coherent SI unit of energy.
    Joule, Energy | FlexuralRigidity, "J", 1.0;
    /// Joule per square metre, the coherent SI unit of energy per area.
    JoulePerSquareMeter, EnergyPerArea, "J/m²", 1.0;
    /// Millijoule per square centimetre, a common optical pulse fluence unit.
    ///
    /// One mJ/cm² equals 10 J/m².
    ///
    /// ```compile_fail
    /// use aequitas::systems::si::{quantities::Intensity, units::MillijoulePerSquareCentimeter};
    /// let _ = Intensity::from_unit::<MillijoulePerSquareCentimeter>(1.0_f64);
    /// ```
    /// ```compile_fail
    /// use aequitas::systems::si::{quantities::SurfaceTension, units::MillijoulePerSquareCentimeter};
    /// let _ = SurfaceTension::from_unit::<MillijoulePerSquareCentimeter>(1.0_f64);
    /// ```
    MillijoulePerSquareCentimeter, EnergyPerArea, "mJ/cm²", 10.0;
    /// Newton per metre, the coherent SI unit of surface tension.
    NewtonPerMeter, SurfaceTension | SpringStiffness | ForcePerLength, "N/m", 1.0;
    /// Kilonewton per metre, one thousand newtons per metre (line load).
    KilonewtonPerMeter, ForcePerLength | SpringStiffness, "kN/m", 1_000.0;
    /// Newton per cubic metre, the coherent SI unit of body-force density.
    NewtonPerCubicMeter, ForcePerVolume, "N/m³", 1.0;
    /// Kilonewton per cubic metre, one thousand newtons per cubic metre.
    KilonewtonPerCubicMeter, ForcePerVolume, "kN/m³", 1_000.0;
    /// Kilogram per second, the coherent SI unit of mechanical damping coefficient.
    KilogramPerSecond, DampingCoefficient | MechanicalImpedance | MassFlowRate, "kg/s", 1.0;
    /// Reciprocal pascal, the coherent SI unit of elastic compliance (`m²/N`).
    PerPascal, ElasticCompliance, "Pa⁻¹", 1.0;
}
