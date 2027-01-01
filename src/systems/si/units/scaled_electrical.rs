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
    /// Volt per millimetre (`10³ V/m`), a common PCB creepage/clearance field unit.
    VoltPerMillimeter, ElectricFieldStrength, "V/mm", 1.0e3;
    /// Kilovolt per millimetre (`10⁶ V/m`), the standard dielectric breakdown strength unit.
    KilovoltPerMillimeter, ElectricFieldStrength, "kV/mm", 1.0e6;
    /// Nanohenry per metre (`10⁻⁹ H/m`), a common PCB trace inductance-per-length unit.
    NanohenryPerMeter, InductancePerLength, "nH/m", 1.0e-9;
    /// Picofarad per metre (`10⁻¹² F/m`), a common PCB trace capacitance-per-length unit.
    PicofaradPerMeter, CapacitancePerLength, "pF/m", 1.0e-12;
}
