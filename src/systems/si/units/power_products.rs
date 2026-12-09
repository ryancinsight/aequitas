//! Power-derived units with scales delegated to composed units.

use crate::{
    systems::si::dimensions,
    unit::{Product, Quotient, Unit},
};

use super::{Centimeter, Hertz, Megahertz, Meter, Milliwatt, Watt};

linear_units! {
    /// Watt per metre.
    WattPerMeter, PowerPerLength, "W/m",
        <Quotient<Watt, Meter> as Unit<dimensions::PowerPerLength>>::SCALE;
    /// Milliwatt per centimetre.
    MilliwattPerCentimeter, PowerPerLength, "mW/cm",
        <Quotient<Milliwatt, Centimeter> as Unit<dimensions::PowerPerLength>>::SCALE;
    /// Watt hertz.
    WattHertz, PowerFrequency, "W*Hz",
        <Product<Watt, Hertz> as Unit<dimensions::PowerFrequency>>::SCALE;
    /// Milliwatt megahertz.
    MilliwattMegahertz, PowerFrequency, "mW*MHz",
        <Product<Milliwatt, Megahertz> as Unit<dimensions::PowerFrequency>>::SCALE;
}
