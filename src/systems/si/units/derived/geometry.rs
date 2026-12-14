use crate::{
    systems::si::dimensions,
    unit::{
        LinearUnit, Power, Prefixed, Unit,
        prefixes::{Deca, Deci, Hecto},
        private::Sealed,
    },
};
use typenum::{P2, P3};

use super::super::{Centimeter, Kilometer, Meter, Millimeter};

linear_units! {
    /// Radian per metre, the coherent unit of angular wavenumber.
    RadianPerMeter, AngularWavenumber, "rad/m", 1.0;
    /// Square millimetre, the area of a millimetre raised to the second power.
    SquareMillimeter, Area, "mm²", <Power<Millimeter, P2> as Unit<dimensions::Area>>::SCALE;
    /// Square centimetre, the area of a centimetre raised to the second power.
    SquareCentimeter, Area, "cm²", <Power<Centimeter, P2> as Unit<dimensions::Area>>::SCALE;
    /// Square decimetre, the area of a decimetre raised to the second power.
    SquareDecimeter, Area, "dm²", <Power<Prefixed<Deci, Meter>, P2> as Unit<dimensions::Area>>::SCALE;
    /// Square decametre, the area of a decametre raised to the second power.
    ///
    /// The same area as the [are](super::super::Are), spelled with the metric
    /// power notation.
    SquareDecameter, Area, "dam²", <Power<Prefixed<Deca, Meter>, P2> as Unit<dimensions::Area>>::SCALE;
    /// Square hectometre, the area of a hectometre raised to the second power.
    ///
    /// The same area as the [hectare](super::super::Hectare), spelled with the
    /// metric power notation.
    SquareHectometer, Area, "hm²", <Power<Prefixed<Hecto, Meter>, P2> as Unit<dimensions::Area>>::SCALE;
    /// Square kilometre, the area of a kilometre raised to the second power.
    SquareKilometer, Area, "km²", <Power<Kilometer, P2> as Unit<dimensions::Area>>::SCALE;
    /// Cubic millimetre, the volume of a millimetre raised to the third power.
    CubicMillimeter, Volume, "mm³", <Power<Millimeter, P3> as Unit<dimensions::Volume>>::SCALE;
    /// Cubic centimetre, the volume of a centimetre raised to the third power.
    ///
    /// The same volume as the millilitre.
    CubicCentimeter, Volume, "cm³", <Power<Centimeter, P3> as Unit<dimensions::Volume>>::SCALE;
    /// Cubic decimetre, the volume of a decimetre raised to the third power.
    ///
    /// The same volume as the [litre](super::super::Liter).
    CubicDecimeter, Volume, "dm³", <Power<Prefixed<Deci, Meter>, P3> as Unit<dimensions::Volume>>::SCALE;
}

/// Square metre, the coherent SI unit of area.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareMeter;
impl Sealed for SquareMeter {}
impl crate::unit::private::Named for SquareMeter {}
impl crate::unit::UnitDimension for SquareMeter {
    type Dimension = dimensions::Area;
}

impl LinearUnit<dimensions::Area> for SquareMeter {
    const SYMBOL: &'static str = "m²";
    const SCALE: f64 = 1.0;
}

/// Per metre, the coherent SI unit of reciprocal length.
#[derive(Clone, Copy, Debug, Default)]
pub struct PerMeter;
impl Sealed for PerMeter {}
impl crate::unit::private::Named for PerMeter {}
impl crate::unit::UnitDimension for PerMeter {
    type Dimension = dimensions::ReciprocalLength;
}

impl LinearUnit<dimensions::ReciprocalLength> for PerMeter {
    const SYMBOL: &'static str = "m⁻¹";
    const SCALE: f64 = 1.0;
}

/// Dioptre, the coherent SI unit of optical power.
///
/// Shares the `m⁻¹` scale with `PerMeter` but reads the `OpticalPower`
/// dimension, so a lens prescription cannot be assigned where a wavenumber
/// is meant.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dioptre;
impl Sealed for Dioptre {}
impl crate::unit::private::Named for Dioptre {}
impl crate::unit::UnitDimension for Dioptre {
    type Dimension = dimensions::OpticalPower;
}

impl LinearUnit<dimensions::OpticalPower> for Dioptre {
    const SYMBOL: &'static str = "dpt";
    const SCALE: f64 = 1.0;
}

/// Square metre per kilogram, the coherent SI unit of area per mass.
#[derive(Clone, Copy, Debug, Default)]
pub struct SquareMeterPerKilogram;
impl Sealed for SquareMeterPerKilogram {}
impl crate::unit::private::Named for SquareMeterPerKilogram {}
impl crate::unit::UnitDimension for SquareMeterPerKilogram {
    type Dimension = dimensions::AreaPerMass;
}

impl LinearUnit<dimensions::AreaPerMass> for SquareMeterPerKilogram {
    const SYMBOL: &'static str = "m²/kg";
    const SCALE: f64 = 1.0;
}

/// Cubic metre, the coherent SI unit of volume.
#[derive(Clone, Copy, Debug, Default)]
pub struct CubicMeter;
impl Sealed for CubicMeter {}
impl crate::unit::private::Named for CubicMeter {}
impl crate::unit::UnitDimension for CubicMeter {
    type Dimension = dimensions::Volume;
}

impl LinearUnit<dimensions::Volume> for CubicMeter {
    const SYMBOL: &'static str = "m³";
    const SCALE: f64 = 1.0;
}

/// Per cubic metre, the coherent SI unit of number density.
#[derive(Clone, Copy, Debug, Default)]
pub struct PerCubicMeter;
impl Sealed for PerCubicMeter {}
impl crate::unit::private::Named for PerCubicMeter {}
impl crate::unit::UnitDimension for PerCubicMeter {
    type Dimension = dimensions::NumberDensity;
}

impl LinearUnit<dimensions::NumberDensity> for PerCubicMeter {
    const SYMBOL: &'static str = "m⁻³";
    const SCALE: f64 = 1.0;
}
