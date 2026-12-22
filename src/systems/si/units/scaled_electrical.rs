linear_units! {
    /// Millivolt, a common electric-potential unit.
    Millivolt, ElectricPotential, "mV", 1.0e-3;
    /// Millisiemens, a common electric-conductance unit.
    Millisiemens, ElectricConductance, "mS", 1.0e-3;
    /// Microfarad, a common capacitance unit.
    Microfarad, Capacitance, "µF", 1.0e-6;
    /// Millisiemens per square centimetre, a common electric-conductance-per-area unit.
    MillisiemensPerSquareCentimeter, ConductancePerArea, "mS/cm²", 10.0;
    /// Microfarad per square centimetre, a common capacitance-per-area unit.
    MicrofaradPerSquareCentimeter, CapacitancePerArea, "µF/cm²", 1.0e-2;
    /// Microampere per square centimetre, the membrane-model current density.
    ///
    /// `1 µA/cm² = 1e-6 A / 1e-4 m² = 1e-2 A/m²`, the product of 1 mS/cm² and
    /// 1 mV in Hodgkin–Huxley-type membrane equations.
    MicroamperePerSquareCentimeter, CurrentDensity, "µA/cm²", 1.0e-2;
}
