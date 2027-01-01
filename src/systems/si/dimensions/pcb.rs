//! PCB layout, thermal resistance, and transmission-line per-unit-length dimensions.

use typenum::{N1, N2, N3, P1, P2, P3, P4, Z0};

use crate::dimension::{
    CapacitancePerLengthSemantics, ConductancePerLengthSemantics, Dimension,
    InductancePerLengthSemantics, ResistancePerLengthSemantics, SheetResistanceSemantics,
};

use super::SurfaceDensity;

/// Thermal resistance (`K/W`, `Θ·M⁻¹·L⁻²·T³`).
pub type ThermalResistance = Dimension<N2, N1, P3, Z0, P1, Z0, Z0>;
/// Sheet resistance (`Ω/sq`), semantically distinct from lumped [`super::ElectricalImpedance`].
pub type SheetResistance = Dimension<P2, P1, N3, N2, Z0, Z0, Z0, SheetResistanceSemantics>;
/// Areal / surface mass density (`kg/m²`, copper weight `oz/ft²`), aliasing [`SurfaceDensity`].
pub type SurfaceMassDensity = SurfaceDensity;
/// Transmission-line series resistance per unit length (`Ω/m`).
pub type ResistancePerLength = Dimension<P1, P1, N3, N2, Z0, Z0, Z0, ResistancePerLengthSemantics>;
/// Transmission-line series inductance per unit length (`H/m`), distinct from [`super::MagneticPermeability`].
pub type InductancePerLength = Dimension<P1, P1, N2, N2, Z0, Z0, Z0, InductancePerLengthSemantics>;
/// Transmission-line shunt capacitance per unit length (`F/m`), distinct from [`super::Permittivity`].
pub type CapacitancePerLength =
    Dimension<N3, N1, P4, P2, Z0, Z0, Z0, CapacitancePerLengthSemantics>;
/// Transmission-line shunt conductance per unit length (`S/m`), distinct from [`super::ElectricalConductivity`].
pub type ConductancePerLength =
    Dimension<N3, N1, P3, P2, Z0, Z0, Z0, ConductancePerLengthSemantics>;
